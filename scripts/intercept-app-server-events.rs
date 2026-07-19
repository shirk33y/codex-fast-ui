#!/usr/bin/env rust-script
//! ```cargo
//! [package]
//! edition = "2021"
//!
//! [dependencies]
//! anyhow = "1"
//! chrono = { version = "0.4", default-features = false, features = ["clock"] }
//! clap = { version = "4", features = ["derive"] }
//! futures-util = "0.3"
//! serde_json = "1"
//! tokio = { version = "1", features = ["macros", "process", "rt-multi-thread", "time"] }
//! tokio-tungstenite = "0.24"
//! url = "2"
//! ```
// #DESCRIPTION: Capture Codex app-server JSON-RPC frames for replaying progressive rendering.
// #USAGE: ./scripts/intercept-app-server-events.rs --prompt "Say hello" [--model MODEL] [--effort low]

use anyhow::{anyhow, bail, Context, Result};
use chrono::Local;
use clap::Parser;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::env;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::net::TcpStream;
use tokio::process::{Child, Command};
use tokio::time::{sleep, timeout};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};
use url::Url;

const DEFAULT_WS_URL: &str = "ws://127.0.0.1:10130";
const DEFAULT_OUT_DIR: &str = ".agents/artifacts/0164-intercept-app-server-events";
const DEFAULT_PROMPT: &str = "Reply with a short paragraph, then a fenced code block, then one final sentence. Stream naturally if possible.";

#[derive(Parser, Debug)]
#[command(
    about = "Capture real Codex app-server event frames with replay timestamps.",
    version
)]
struct Args {
    #[arg(long, default_value = DEFAULT_WS_URL)]
    ws_url: String,

    #[arg(long)]
    no_start: bool,

    #[arg(long)]
    keep_app_server: bool,

    #[arg(long)]
    thread_id: Option<String>,

    #[arg(long)]
    prompt: Option<String>,

    #[arg(long)]
    prompt_file: Option<PathBuf>,

    #[arg(long)]
    cwd: Option<PathBuf>,

    #[arg(long)]
    model: Option<String>,

    #[arg(long)]
    effort: Option<String>,

    #[arg(long, default_value = "read-only")]
    sandbox: String,

    #[arg(long, default_value = "never")]
    approval_policy: String,

    #[arg(long)]
    no_raw_events: bool,

    #[arg(long, default_value_t = 300)]
    turn_timeout_sec: u64,

    #[arg(long, default_value_t = 1000)]
    drain_quiet_ms: u64,

    #[arg(long, default_value = DEFAULT_OUT_DIR)]
    out_dir: PathBuf,

    #[arg(long)]
    codex_home_source: Option<PathBuf>,

    #[arg(long)]
    share_live_codex_home: bool,
}

type Ws = WebSocketStream<MaybeTlsStream<TcpStream>>;

struct AppServerClient {
    ws: Ws,
    next_id: i64,
    recorder: Recorder,
    incoming: Vec<TimedFrame>,
}

#[derive(Clone)]
struct TimedFrame {
    elapsed_ms: u128,
    frame: Value,
}

struct Recorder {
    file: BufWriter<File>,
    started_at: Instant,
    sequence: u64,
}

struct StartedAppServer {
    child: Child,
    log_path: PathBuf,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let run_dir = create_run_dir(&args.out_dir)?;
    let cwd = resolve_existing_path(
        args.cwd
            .clone()
            .unwrap_or(env::current_dir().context("failed to resolve current directory")?),
    )?;
    let prompt = read_prompt(&args)?;
    let frames_path = run_dir.join("frames.jsonl");
    let recorder = Recorder::new(&frames_path)?;

    let mut app_server = if args.no_start {
        None
    } else {
        Some(start_app_server(&args, &run_dir, &cwd).await?)
    };

    let mut client = match AppServerClient::connect(&args.ws_url, recorder).await {
        Ok(client) => client,
        Err(error) => {
            stop_app_server(&args, app_server.take()).await?;
            return Err(error);
        }
    };

    let result = capture_turn(&args, &mut client, &cwd, &prompt).await;
    let stop_result = stop_app_server(&args, app_server.take()).await;
    let capture = result?;
    stop_result?;

    let capture_path = run_dir.join("capture.json");
    write_json(&capture_path, &capture)?;

    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "runDir": run_dir,
            "frames": frames_path,
            "capture": capture_path,
            "threadId": capture["threadId"],
            "turnId": capture["turnId"],
            "incomingFrames": capture["incomingFrameCount"],
            "methodCounts": capture["methodCounts"],
        }))?
    );

    Ok(())
}

async fn capture_turn(
    args: &Args,
    client: &mut AppServerClient,
    cwd: &Path,
    prompt: &str,
) -> Result<Value> {
    client.initialize().await?;

    let thread_id = match args.thread_id.as_deref() {
        Some(thread_id) if !thread_id.trim().is_empty() => {
            client
                .request(
                    "thread/resume",
                    thread_resume_params(args, cwd, thread_id),
                    Duration::from_secs(30),
                )
                .await
                .with_context(|| format!("failed to resume thread {thread_id}"))?;
            thread_id.to_string()
        }
        _ => {
            let result = client
                .request(
                    "thread/start",
                    thread_start_params(args, cwd),
                    Duration::from_secs(30),
                )
                .await
                .context("failed to start app-server thread")?;
            result["thread"]["id"]
                .as_str()
                .ok_or_else(|| anyhow!("thread/start returned no thread id"))?
                .to_string()
        }
    };

    let turn_start_index = client.incoming.len();
    let turn_result = client
        .request(
            "turn/start",
            turn_start_params(args, cwd, &thread_id, prompt),
            Duration::from_secs(args.turn_timeout_sec),
        )
        .await
        .context("failed to start app-server turn")?;
    let turn_id = turn_result["turn"]["id"].as_str().map(str::to_string);

    let completion = wait_for_turn_completion(
        client,
        turn_start_index,
        turn_id.as_deref(),
        Duration::from_secs(args.turn_timeout_sec),
    )
    .await?;

    drain_until_quiet(client, Duration::from_millis(args.drain_quiet_ms)).await?;

    let thread_read = client
        .request(
            "thread/read",
            json!({"threadId": thread_id, "includeTurns": true}),
            Duration::from_secs(30),
        )
        .await
        .context("failed to read completed thread")?;

    let turn_records = &client.incoming[turn_start_index..];
    Ok(json!({
        "schemaVersion": 1,
        "wsUrl": args.ws_url,
        "cwd": cwd,
        "threadId": thread_id,
        "turnId": turn_id,
        "prompt": prompt,
        "model": args.model,
        "effort": args.effort,
        "sandbox": args.sandbox,
        "approvalPolicy": args.approval_policy,
        "experimentalRawEvents": !args.no_raw_events,
        "incomingFrameCount": client.incoming.len(),
        "turnIncomingFrameCount": turn_records.len(),
        "turnElapsedMs": elapsed_span_ms(turn_records),
        "methodCounts": method_counts(&client.incoming),
        "turnMethodCounts": method_counts(turn_records),
        "turnStartResult": turn_result,
        "completionFrame": completion,
        "threadRead": thread_read,
    }))
}

impl AppServerClient {
    async fn connect(ws_url: &str, recorder: Recorder) -> Result<Self> {
        let (ws, _) = connect_async(ws_url)
            .await
            .with_context(|| format!("failed to open websocket {ws_url}"))?;
        Ok(Self {
            ws,
            next_id: 1,
            recorder,
            incoming: Vec::new(),
        })
    }

    async fn initialize(&mut self) -> Result<()> {
        self.request(
            "initialize",
            json!({
                "clientInfo": {
                    "name": "codex_fast_ui_event_interceptor",
                    "title": "Codex Fast UI Event Interceptor",
                    "version": "0.1.0",
                },
                "capabilities": {
                    "experimentalApi": true,
                },
            }),
            Duration::from_secs(10),
        )
        .await?;
        self.notify("initialized", json!({})).await
    }

    async fn request(
        &mut self,
        method: &str,
        params: Value,
        timeout_for: Duration,
    ) -> Result<Value> {
        let request_id = self.next_id;
        self.next_id += 1;
        self.send_json(json!({
            "id": request_id,
            "method": method,
            "params": params,
        }))
        .await?;

        let deadline = Instant::now() + timeout_for;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                bail!("{method} timed out after {}s", timeout_for.as_secs());
            }
            let frame = timeout(remaining, self.recv_json()).await??;
            if frame.get("id").and_then(Value::as_i64) == Some(request_id)
                && frame.get("method").is_none()
            {
                if let Some(error) = frame.get("error") {
                    bail!("{method} failed: {error}");
                }
                return Ok(frame.get("result").cloned().unwrap_or(Value::Null));
            }
            if is_server_request(&frame) {
                self.respond_to_server_request(&frame).await?;
            }
        }
    }

    async fn notify(&mut self, method: &str, params: Value) -> Result<()> {
        self.send_json(json!({
            "method": method,
            "params": params,
        }))
        .await
    }

    async fn send_json(&mut self, frame: Value) -> Result<()> {
        self.recorder.record("out", &frame)?;
        self.ws
            .send(Message::Text(serde_json::to_string(&frame)?))
            .await
            .context("failed to send websocket frame")
    }

    async fn recv_json(&mut self) -> Result<Value> {
        loop {
            let Some(message) = self.ws.next().await else {
                bail!("websocket closed");
            };
            match message.context("failed to receive websocket frame")? {
                Message::Text(text) => {
                    let frame: Value = serde_json::from_str(&text)
                        .with_context(|| format!("failed to parse websocket JSON: {text}"))?;
                    let elapsed_ms = self.recorder.record("in", &frame)?;
                    self.incoming.push(TimedFrame {
                        elapsed_ms,
                        frame: frame.clone(),
                    });
                    return Ok(frame);
                }
                Message::Binary(bytes) => {
                    let text = String::from_utf8(bytes).context("binary frame was not UTF-8")?;
                    let frame: Value = serde_json::from_str(&text)
                        .with_context(|| format!("failed to parse websocket JSON: {text}"))?;
                    let elapsed_ms = self.recorder.record("in", &frame)?;
                    self.incoming.push(TimedFrame {
                        elapsed_ms,
                        frame: frame.clone(),
                    });
                    return Ok(frame);
                }
                Message::Ping(payload) => {
                    self.ws
                        .send(Message::Pong(payload))
                        .await
                        .context("failed to send websocket pong")?;
                }
                Message::Pong(_) => {}
                Message::Close(frame) => bail!("websocket closed: {frame:?}"),
                Message::Frame(_) => {}
            }
        }
    }

    async fn respond_to_server_request(&mut self, frame: &Value) -> Result<()> {
        let id = frame
            .get("id")
            .and_then(Value::as_i64)
            .ok_or_else(|| anyhow!("server request had no numeric id: {frame}"))?;
        let method = frame.get("method").and_then(Value::as_str).unwrap_or("");
        let params = frame.get("params").cloned().unwrap_or_else(|| json!({}));
        let result = match method {
            "item/commandExecution/requestApproval" | "item/fileChange/requestApproval" => {
                json!({"decision": "accept"})
            }
            "item/permissions/requestApproval" => {
                json!({
                    "permissions": params.get("permissions").cloned().unwrap_or_else(|| json!({})),
                    "scope": "turn",
                })
            }
            "request/userInput" => json!({"answers": []}),
            _ => json!({}),
        };
        self.send_json(json!({"id": id, "result": result})).await
    }
}

impl Recorder {
    fn new(path: &Path) -> Result<Self> {
        let file = File::create(path)
            .with_context(|| format!("failed to create frame log {}", path.display()))?;
        Ok(Self {
            file: BufWriter::new(file),
            started_at: Instant::now(),
            sequence: 0,
        })
    }

    fn record(&mut self, direction: &str, frame: &Value) -> Result<u128> {
        self.sequence += 1;
        let elapsed_ms = self.started_at.elapsed().as_millis();
        let unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .context("system clock is before UNIX epoch")?
            .as_millis();
        let row = json!({
            "schemaVersion": 1,
            "sequence": self.sequence,
            "direction": direction,
            "atUnixMs": unix_ms,
            "elapsedMs": elapsed_ms,
            "id": frame.get("id").cloned().unwrap_or(Value::Null),
            "method": frame.get("method").cloned().unwrap_or(Value::Null),
            "frame": frame,
        });
        serde_json::to_writer(&mut self.file, &row).context("failed to write frame row")?;
        self.file
            .write_all(b"\n")
            .context("failed to terminate frame row")?;
        self.file.flush().context("failed to flush frame log")?;
        Ok(elapsed_ms)
    }
}

async fn wait_for_turn_completion(
    client: &mut AppServerClient,
    start_index: usize,
    turn_id: Option<&str>,
    timeout_for: Duration,
) -> Result<Value> {
    if let Some(frame) = find_completion(&client.incoming[start_index..], turn_id) {
        return Ok(frame);
    }

    let deadline = Instant::now() + timeout_for;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            bail!("turn did not complete within {}s", timeout_for.as_secs());
        }
        let frame = timeout(remaining, client.recv_json()).await??;
        if is_server_request(&frame) {
            client.respond_to_server_request(&frame).await?;
            continue;
        }
        if is_completion_for(&frame, turn_id) {
            return Ok(frame);
        }
    }
}

async fn drain_until_quiet(client: &mut AppServerClient, quiet_for: Duration) -> Result<()> {
    loop {
        match timeout(quiet_for, client.recv_json()).await {
            Ok(Ok(frame)) if is_server_request(&frame) => {
                client.respond_to_server_request(&frame).await?;
            }
            Ok(Ok(_)) => {}
            Ok(Err(err)) => return Err(err),
            Err(_) => return Ok(()),
        }
    }
}

fn find_completion(records: &[TimedFrame], turn_id: Option<&str>) -> Option<Value> {
    records
        .iter()
        .find(|record| is_completion_for(&record.frame, turn_id))
        .map(|record| record.frame.clone())
}

fn is_completion_for(frame: &Value, turn_id: Option<&str>) -> bool {
    matches!(
        frame.get("method").and_then(Value::as_str),
        Some("turn/completed" | "turn/aborted")
    ) && turn_id
        .map(|expected| frame_turn_id(frame) == Some(expected))
        .unwrap_or(true)
}

fn frame_turn_id(frame: &Value) -> Option<&str> {
    let params = frame.get("params")?;
    params
        .get("turnId")
        .and_then(Value::as_str)
        .or_else(|| params.get("turn")?.get("id")?.as_str())
}

fn is_server_request(frame: &Value) -> bool {
    frame.get("id").is_some() && frame.get("method").is_some()
}

fn thread_start_params(args: &Args, cwd: &Path) -> Value {
    json!({
        "cwd": cwd,
        "model": optional_text(args.model.as_deref()),
        "modelProvider": Value::Null,
        "approvalPolicy": args.approval_policy,
        "sandbox": optional_text(Some(args.sandbox.as_str())),
        "threadSource": "user",
        "experimentalRawEvents": !args.no_raw_events,
    })
}

fn thread_resume_params(args: &Args, cwd: &Path, thread_id: &str) -> Value {
    json!({
        "threadId": thread_id,
        "cwd": cwd,
        "model": optional_text(args.model.as_deref()),
        "modelProvider": Value::Null,
        "approvalPolicy": args.approval_policy,
        "sandbox": optional_text(Some(args.sandbox.as_str())),
    })
}

fn turn_start_params(args: &Args, cwd: &Path, thread_id: &str, prompt: &str) -> Value {
    json!({
        "threadId": thread_id,
        "cwd": cwd,
        "input": [{"type": "text", "text": prompt}],
        "model": optional_text(args.model.as_deref()),
        "effort": optional_text(args.effort.as_deref()),
    })
}

fn optional_text(value: Option<&str>) -> Value {
    match value.filter(|text| !text.trim().is_empty()) {
        Some(text) => Value::String(text.to_string()),
        None => Value::Null,
    }
}

fn method_counts(records: &[TimedFrame]) -> Value {
    let mut counts = serde_json::Map::new();
    for record in records {
        if let Some(method) = record.frame.get("method").and_then(Value::as_str) {
            let count = counts.get(method).and_then(Value::as_u64).unwrap_or(0) + 1;
            counts.insert(method.to_string(), Value::from(count));
        }
    }
    Value::Object(counts)
}

fn elapsed_span_ms(records: &[TimedFrame]) -> Value {
    match (records.first(), records.last()) {
        (Some(first), Some(last)) => {
            Value::from(last.elapsed_ms.saturating_sub(first.elapsed_ms) as u64)
        }
        _ => Value::Null,
    }
}

fn read_prompt(args: &Args) -> Result<String> {
    if let Some(path) = &args.prompt_file {
        return fs::read_to_string(path)
            .with_context(|| format!("failed to read prompt file {}", path.display()));
    }
    Ok(args
        .prompt
        .clone()
        .unwrap_or_else(|| DEFAULT_PROMPT.to_string()))
}

fn create_run_dir(base_dir: &Path) -> Result<PathBuf> {
    let run_id = format!(
        "{}-{}",
        Local::now().format("%Y%m%d-%H%M%S"),
        std::process::id()
    );
    let base_dir = resolve_path(base_dir)?;
    let run_dir = base_dir.join(run_id);
    fs::create_dir_all(&run_dir)
        .with_context(|| format!("failed to create run dir {}", run_dir.display()))?;
    Ok(run_dir)
}

fn resolve_existing_path(path: PathBuf) -> Result<PathBuf> {
    let path = resolve_path(&path)?;
    path.canonicalize()
        .with_context(|| format!("failed to canonicalize {}", path.display()))
}

fn resolve_path(path: &Path) -> Result<PathBuf> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    Ok(env::current_dir()
        .context("failed to resolve current directory")?
        .join(path))
}

async fn start_app_server(args: &Args, run_dir: &Path, cwd: &Path) -> Result<StartedAppServer> {
    let url =
        Url::parse(&args.ws_url).with_context(|| format!("invalid ws URL {}", args.ws_url))?;
    if !matches!(url.scheme(), "ws" | "wss") {
        bail!("app-server URL must use ws:// or wss://");
    }
    if url.port_or_known_default() == Some(10000) {
        bail!("refusing to start app-server on interactive UI port 10000");
    }

    let log_path = run_dir.join("app-server.log");
    let log = File::create(&log_path)
        .with_context(|| format!("failed to create app-server log {}", log_path.display()))?;
    let log_err = log
        .try_clone()
        .context("failed to clone app-server log handle")?;

    let codex_home = if args.share_live_codex_home {
        source_codex_home(args)?
    } else {
        prepare_isolated_codex_home(args, run_dir)?
    };

    let mut child = Command::new("codex")
        .arg("app-server")
        .arg("--listen")
        .arg(&args.ws_url)
        .current_dir(cwd)
        .env("CODEX_HOME", &codex_home)
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err))
        .spawn()
        .context("failed to spawn codex app-server")?;

    wait_for_app_server(&url, &mut child)
        .await
        .with_context(|| {
            format!(
                "app-server did not become ready; inspect {}",
                log_path.display()
            )
        })?;

    Ok(StartedAppServer { child, log_path })
}

async fn wait_for_app_server(url: &Url, child: &mut Child) -> Result<()> {
    let host = url.host_str().unwrap_or("127.0.0.1").to_string();
    let port = url
        .port_or_known_default()
        .ok_or_else(|| anyhow!("app-server URL has no port"))?;
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(status) = child.try_wait().context("failed to poll app-server")? {
            bail!("app-server exited early with {status}");
        }
        if TcpStream::connect((host.as_str(), port)).await.is_ok() {
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!("timed out waiting for {}:{}", host, port);
        }
        sleep(Duration::from_millis(250)).await;
    }
}

async fn stop_app_server(args: &Args, app_server: Option<StartedAppServer>) -> Result<()> {
    let Some(mut app_server) = app_server else {
        return Ok(());
    };
    if args.keep_app_server {
        eprintln!(
            "left app-server running; log: {}",
            app_server.log_path.display()
        );
        return Ok(());
    }
    if app_server
        .child
        .try_wait()
        .context("failed to poll app-server before shutdown")?
        .is_none()
    {
        app_server
            .child
            .kill()
            .await
            .context("failed to stop app-server")?;
    }
    Ok(())
}

fn prepare_isolated_codex_home(args: &Args, run_dir: &Path) -> Result<PathBuf> {
    let source = source_codex_home(args)?;
    let target = run_dir.join("codex-home");
    fs::create_dir_all(&target)
        .with_context(|| format!("failed to create isolated CODEX_HOME {}", target.display()))?;

    for entry in fs::read_dir(&source)
        .with_context(|| format!("failed to read CODEX_HOME {}", source.display()))?
    {
        let entry = entry.context("failed to inspect CODEX_HOME entry")?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if should_skip_codex_home_file(&name) {
            continue;
        }
        let file_type = entry
            .file_type()
            .with_context(|| format!("failed to inspect {}", entry.path().display()))?;
        if file_type.is_file() || file_type.is_symlink() {
            fs::copy(entry.path(), target.join(name.as_ref()))
                .with_context(|| format!("failed to copy CODEX_HOME file {name}"))?;
        } else if file_type.is_dir() && should_copy_codex_home_dir(&name) {
            copy_dir_filtered(&entry.path(), &target.join(name.as_ref()))
                .with_context(|| format!("failed to copy CODEX_HOME directory {name}"))?;
        }
    }

    Ok(target)
}

fn source_codex_home(args: &Args) -> Result<PathBuf> {
    if let Some(path) = &args.codex_home_source {
        return Ok(path.clone());
    }
    if let Some(path) = env::var_os("CODEX_HOME") {
        return Ok(PathBuf::from(path));
    }
    let home = env::var_os("HOME").ok_or_else(|| anyhow!("HOME is not set"))?;
    Ok(PathBuf::from(home).join(".codex"))
}

fn should_skip_codex_home_file(name: &str) -> bool {
    name.starts_with("state_")
        || name.ends_with(".sqlite")
        || name.ends_with(".sqlite-shm")
        || name.ends_with(".sqlite-wal")
        || name.ends_with(".lock")
}

fn should_copy_codex_home_dir(name: &str) -> bool {
    matches!(name, "agents" | "hooks" | "rules" | "skills")
}

fn copy_dir_filtered(source: &Path, target: &Path) -> Result<()> {
    fs::create_dir_all(target)
        .with_context(|| format!("failed to create directory {}", target.display()))?;
    for entry in fs::read_dir(source)
        .with_context(|| format!("failed to read directory {}", source.display()))?
    {
        let entry = entry.context("failed to inspect directory entry")?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if should_skip_codex_home_file(&name) {
            continue;
        }
        let source_path = entry.path();
        let target_path = target.join(name.as_ref());
        let file_type = entry
            .file_type()
            .with_context(|| format!("failed to inspect {}", source_path.display()))?;
        if file_type.is_dir() {
            copy_dir_filtered(&source_path, &target_path)?;
        } else if file_type.is_file() || file_type.is_symlink() {
            fs::copy(&source_path, &target_path)
                .with_context(|| format!("failed to copy {}", source_path.display()))?;
        }
    }
    Ok(())
}

fn write_json(path: &Path, value: &Value) -> Result<()> {
    let file =
        File::create(path).with_context(|| format!("failed to create {}", path.display()))?;
    let mut writer = BufWriter::new(file);
    serde_json::to_writer_pretty(&mut writer, value)
        .with_context(|| format!("failed to write {}", path.display()))?;
    writer.write_all(b"\n")?;
    Ok(())
}
