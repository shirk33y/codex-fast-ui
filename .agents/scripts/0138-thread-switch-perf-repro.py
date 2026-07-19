#!/usr/bin/env python3
#DESCRIPTION: Reproduce long-thread switch stalls with agent-browser profiling.
#USAGE: CODEX_FAST_UI_PERF_ARTIFACT_DIR=.agents/artifacts/NNNN-name .agents/scripts/0138-thread-switch-perf-repro.py

import asyncio
import base64
import hashlib
import json
import os
import signal
import socket
import struct
import subprocess
import sys
import threading
import time
import urllib.request
import uuid
from pathlib import Path


REPO = Path(__file__).resolve().parents[2]
ARTIFACT_DIR = Path(
    os.environ.get(
        "CODEX_FAST_UI_PERF_ARTIFACT_DIR",
        REPO / ".agents/artifacts/0138-thread-switch-perf-repro",
    )
)
UI_PORT = int(os.environ.get("CODEX_FAST_UI_PERF_UI_PORT", "10140"))
APP_PORT = int(os.environ.get("CODEX_FAST_UI_PERF_APP_SERVER_PORT", "10141"))
TURN_COUNT = int(os.environ.get("CODEX_FAST_UI_PERF_TURNS", "180"))
SWITCH_COUNT = int(os.environ.get("CODEX_FAST_UI_PERF_SWITCHES", "12"))
MARKDOWN_SECTIONS = int(os.environ.get("CODEX_FAST_UI_PERF_MARKDOWN_SECTIONS", "1"))
MARKDOWN_CODE_LINES = int(os.environ.get("CODEX_FAST_UI_PERF_MARKDOWN_CODE_LINES", "24"))
SESSION = os.environ.get("CODEX_FAST_UI_PERF_BROWSER_SESSION", f"cfu-thread-switch-perf-{uuid.uuid4().hex}")
DX_TARGET_DIR = REPO / "target/dx-test/thread-switch-perf-repro"
DX_BUNDLE_DIR = ARTIFACT_DIR / "bundle"
DX_PROFILE = os.environ.get("CODEX_FAST_UI_PERF_DX_PROFILE", "wasm-profiling").strip()
KEEP_WASM_NAMES = os.environ.get("CODEX_FAST_UI_PERF_KEEP_WASM_NAMES", "1") != "0"
BROWSER_READY_TIMEOUT_MS = int(os.environ.get("CODEX_FAST_UI_PERF_BROWSER_READY_TIMEOUT_MS", "180000"))
BROWSER_COMMAND_TIMEOUT_SECONDS = int(
    os.environ.get("CODEX_FAST_UI_PERF_BROWSER_COMMAND_TIMEOUT_SECONDS", "90")
)

THREAD_A = "thread-perf-alpha"
THREAD_B = "thread-perf-beta"
LAST_TURN_INDEX = max(0, TURN_COUNT - 1)


def run(args, **kwargs):
    result = subprocess.run(args, cwd=REPO, text=True, capture_output=True, **kwargs)
    if result.returncode != 0:
        raise RuntimeError(
            f"command failed: {' '.join(args)}\nstdout:\n{result.stdout}\nstderr:\n{result.stderr}"
        )
    return result.stdout.strip()


def port_is_free(port):
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
        sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        try:
            sock.bind(("127.0.0.1", port))
        except OSError:
            return False
    return True


def wait_for_http(url, proc, log_path):
    deadline = time.monotonic() + 180
    while time.monotonic() < deadline:
        if proc.poll() is not None:
            print(log_path.read_text(errors="replace")[-12000:], file=sys.stderr)
            raise RuntimeError(f"UI server exited before {url} became ready")
        try:
            with urllib.request.urlopen(url, timeout=1) as response:
                if response.status < 500:
                    return
        except Exception:
            pass
        if log_path.exists():
            text = log_path.read_text(errors="replace")[-12000:]
            if "Build failed" in text or "could not compile" in text:
                print(text, file=sys.stderr)
                raise RuntimeError("dx serve build failed")
        time.sleep(1)
    print(log_path.read_text(errors="replace")[-12000:], file=sys.stderr)
    raise RuntimeError(f"timed out waiting for {url}")


def user_item(item_id, text):
    return {"type": "userMessage", "id": item_id, "content": [{"type": "text", "text": text}]}


def agent_item(item_id, text):
    return {"type": "agentMessage", "id": item_id, "text": text}


def command_item(item_id, index):
    output = "\n".join(f"line {line:03}: output chunk for turn {index:03}" for line in range(30))
    return {
        "type": "commandExecution",
        "id": item_id,
        "command": f"printf 'turn {index:03}'",
        "status": "completed",
        "aggregatedOutput": output,
        "exitCode": 0,
        "durationMs": 1500 + index,
    }


def markdown_body(label, index):
    sections = [f"### {label} assistant turn {index:03}\n"]
    for section in range(MARKDOWN_SECTIONS):
        bullets = "\n".join(
            f"- {label} rendered markdown bullet {index:03}.{section:03}.{n}" for n in range(8)
        )
        table = "\n".join(
            f"| row-{n} | {index * 1000 + section * 10 + n} | {label} generated cell |"
            for n in range(4)
        )
        code = "\n".join(
            f"    let value_{n} = input.wrapping_mul({n + 3}).wrapping_add({index + section + n});"
            for n in range(MARKDOWN_CODE_LINES)
        )
        sections.append(
            f"#### Section {index:03}.{section:03}\n\n"
            f"{bullets}\n\n"
            "| name | value | note |\n|---|---:|---|\n"
            f"{table}\n\n"
            "```rust\n"
            f"fn turn_{index:03}_{section:03}(input: usize) -> usize {{\n{code}\n    value_{MARKDOWN_CODE_LINES - 1}\n}}\n"
            "```\n\n"
            f"Final paragraph for {label} {index:03}.{section:03} with enough text to force markdown work.\n"
        )
    return "\n".join(sections)


def turns_for(thread_id):
    label = "Alpha" if thread_id == THREAD_A else "Beta"
    turns = []
    for index in range(TURN_COUNT):
        items = [
            user_item(f"{thread_id}-user-{index}", f"{label} user message {index:03}"),
            agent_item(f"{thread_id}-agent-{index}", markdown_body(label, index)),
        ]
        if index % 10 == 0:
            items.append(command_item(f"{thread_id}-command-{index}", index))
        turns.append({"id": f"{thread_id}-turn-{index}", "durationMs": 200 + index, "items": items})
    return turns


THREAD_CACHE = {
    THREAD_A: turns_for(THREAD_A),
    THREAD_B: turns_for(THREAD_B),
}


def thread_summary(thread_id):
    label = "Alpha" if thread_id == THREAD_A else "Beta"
    offset = 0 if thread_id == THREAD_A else 10000
    return {
        "id": thread_id,
        "name": f"{label} perf thread",
        "preview": f"{TURN_COUNT} turns for switch repro",
        "cwd": str(REPO),
        "recencyAt": int(time.time() * 1000) - offset,
        "status": {"type": "idle", "activeFlags": []},
    }


def thread_payload(thread_id):
    payload = thread_summary(thread_id)
    payload["turns"] = THREAD_CACHE[thread_id]
    return payload


def response_for(message):
    method = message.get("method")
    request_id = message.get("id")
    params = message.get("params") or {}
    print(f"{method} {json.dumps(params, sort_keys=True)[:500]}", flush=True)
    if request_id is None:
        return None
    if method == "model/list":
        result = {
            "data": [
                {
                    "id": "perf-model",
                    "model": "perf-model",
                    "displayName": "Perf Model",
                    "isDefault": True,
                    "supportedReasoningEfforts": ["low", "medium", "high"],
                }
            ],
            "nextCursor": None,
        }
    elif method == "thread/list":
        result = {"data": [thread_payload(THREAD_A), thread_payload(THREAD_B)], "nextCursor": None}
    elif method in {"thread/read", "thread/resume"}:
        result = {"thread": thread_payload(params.get("threadId") or THREAD_A)}
    elif method == "thread/loaded/list":
        result = {"data": [], "nextCursor": None}
    else:
        result = {}
    return {"id": request_id, "result": result}


async def read_headers(reader):
    data = b""
    while b"\r\n\r\n" not in data:
        chunk = await reader.read(1024)
        if not chunk:
            raise ConnectionError("connection closed during handshake")
        data += chunk
    return data.decode("utf-8", "replace")


async def write_handshake(writer, headers):
    key = ""
    for line in headers.split("\r\n"):
        if line.lower().startswith("sec-websocket-key:"):
            key = line.split(":", 1)[1].strip()
    accept = base64.b64encode(
        hashlib.sha1((key + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11").encode()).digest()
    ).decode()
    writer.write(
        (
            "HTTP/1.1 101 Switching Protocols\r\n"
            "Upgrade: websocket\r\n"
            "Connection: Upgrade\r\n"
            f"Sec-WebSocket-Accept: {accept}\r\n\r\n"
        ).encode()
    )
    await writer.drain()


async def read_frame(reader):
    header = await reader.readexactly(2)
    opcode = header[0] & 0x0F
    masked = bool(header[1] & 0x80)
    length = header[1] & 0x7F
    if length == 126:
        length = struct.unpack("!H", await reader.readexactly(2))[0]
    elif length == 127:
        length = struct.unpack("!Q", await reader.readexactly(8))[0]
    mask = await reader.readexactly(4) if masked else b""
    payload = await reader.readexactly(length)
    if masked:
        payload = bytes(byte ^ mask[index % 4] for index, byte in enumerate(payload))
    return opcode, payload


async def write_text(writer, payload):
    data = payload.encode()
    if len(data) < 126:
        header = bytes([0x81, len(data)])
    elif len(data) < 65536:
        header = bytes([0x81, 126]) + struct.pack("!H", len(data))
    else:
        header = bytes([0x81, 127]) + struct.pack("!Q", len(data))
    writer.write(header + data)
    await writer.drain()


async def handle_connection(reader, writer):
    try:
        await write_handshake(writer, await read_headers(reader))
        while True:
            opcode, payload = await read_frame(reader)
            if opcode == 0x8:
                break
            if opcode != 0x1:
                continue
            response = response_for(json.loads(payload.decode()))
            if response is not None:
                await write_text(writer, json.dumps(response))
    except Exception as exc:
        print(f"connection closed: {exc}", flush=True)
    finally:
        writer.close()
        await writer.wait_closed()


async def run_server():
    server = await asyncio.start_server(handle_connection, "127.0.0.1", APP_PORT)
    print(f"fake app-server listening on ws://127.0.0.1:{APP_PORT}", flush=True)
    async with server:
        await server.serve_forever()


def start_server_thread(log_path):
    def target():
        with log_path.open("w") as log:
            sys.stdout = log
            sys.stderr = log
            asyncio.run(run_server())

    thread = threading.Thread(target=target, daemon=True)
    thread.start()
    time.sleep(0.5)


def browser(args, log_path, timeout_seconds=BROWSER_COMMAND_TIMEOUT_SECONDS):
    command = ["agent-browser", "--session", SESSION, *args]
    env = os.environ.copy()
    env["AGENT_BROWSER_DEFAULT_TIMEOUT"] = str(BROWSER_READY_TIMEOUT_MS)
    with log_path.open("a") as log:
        try:
            result = subprocess.run(
                command,
                cwd=REPO,
                env=env,
                text=True,
                stdout=subprocess.PIPE,
                stderr=log,
                timeout=timeout_seconds,
            )
        except subprocess.TimeoutExpired as error:
            log.write(f"timed out after {timeout_seconds}s: {' '.join(command)}\n")
            if error.stdout:
                log.write(error.stdout)
            raise RuntimeError(f"agent-browser timed out after {timeout_seconds}s") from error
        if result.stdout:
            log.write(result.stdout)
    if result.returncode != 0:
        raise RuntimeError(f"agent-browser failed: {' '.join(command)}")
    return result.stdout.strip()


def summarize_trace(trace_path):
    data = json.loads(trace_path.read_text(errors="replace"))
    events = data.get("traceEvents", data if isinstance(data, list) else [])
    totals = {}
    long_events = []
    nodes = {}
    parent_by_id = {}
    sample_counts = {}
    longest = None
    for event in events:
        if event.get("name") == "ProfileChunk":
            chunk = event.get("args", {}).get("data", {})
            profile = chunk.get("cpuProfile") or {}
            for node in profile.get("nodes") or []:
                node_id = node.get("id")
                if node_id is None:
                    continue
                nodes[node_id] = node
                if node.get("parent") is not None:
                    parent_by_id[node_id] = node.get("parent")
            for sample in profile.get("samples") or []:
                sample_counts[sample] = sample_counts.get(sample, 0) + 1
        dur = event.get("dur")
        if event.get("ph") != "X" or not isinstance(dur, (int, float)):
            continue
        ms = dur / 1000
        name = event.get("name", "(unknown)")
        totals[name] = totals.get(name, 0) + ms
        if longest is None or dur > longest.get("dur", 0):
            longest = event
        if ms >= 50:
            long_events.append((ms, name, event.get("cat", "")))
    top_totals = sorted(totals.items(), key=lambda item: item[1], reverse=True)[:20]
    top_long = sorted(long_events, reverse=True)[:20]

    def frame_name(node_id):
        node = nodes.get(node_id) or {}
        call = node.get("callFrame") or {}
        function_name = call.get("functionName") or "(anonymous)"
        url = call.get("url") or ""
        line = call.get("lineNumber")
        if url:
            return f"{function_name} @ {url}:{line}"
        return function_name

    def stack_for(node_id, limit=18):
        stack = []
        current = node_id
        while current is not None and len(stack) < limit:
            stack.append(frame_name(current))
            current = parent_by_id.get(current)
        return stack

    top_samples = [
        {
            "samples": count,
            "frame": frame_name(node_id),
            "stack": stack_for(node_id, 10),
        }
        for node_id, count in sorted(sample_counts.items(), key=lambda item: item[1], reverse=True)[:25]
    ]
    return {
        "topTotalsMs": top_totals,
        "longEventsMs": top_long,
        "longEventCount": len(long_events),
        "longestEvent": {
            "name": longest.get("name"),
            "durationMs": longest.get("dur", 0) / 1000,
            "category": longest.get("cat", ""),
        }
        if longest
        else None,
        "topCpuSamples": top_samples,
    }


def main():
    if not port_is_free(UI_PORT) or not port_is_free(APP_PORT):
        raise SystemExit(f"test ports must be free: ui={UI_PORT} app={APP_PORT}")

    if ARTIFACT_DIR.exists() and any(ARTIFACT_DIR.iterdir()):
        raise SystemExit(f"artifact directory must be empty: {ARTIFACT_DIR}")
    ARTIFACT_DIR.mkdir(parents=True, exist_ok=True)
    fake_log = ARTIFACT_DIR / "fake-app-server.log"
    ui_log = ARTIFACT_DIR / "dx-bundle.log"
    browser_log = ARTIFACT_DIR / "agent-browser.log"
    profile_path = ARTIFACT_DIR / "agent-browser-profile.json"
    summary_path = ARTIFACT_DIR / "summary.json"

    start_server_thread(fake_log)
    run(["scripts/build-tailwind.sh"])

    env = os.environ.copy()
    env.update(
        {
            "CODEX_APP_SERVER_WS": f"ws://127.0.0.1:{APP_PORT}",
            "CARGO_TARGET_DIR": str(DX_TARGET_DIR),
            "CARGO_BUILD_TARGET_DIR": str(DX_TARGET_DIR),
        }
    )
    DX_TARGET_DIR.mkdir(parents=True, exist_ok=True)
    bundle_args = [
        "dx",
        "bundle",
        "--web",
        "--fullstack",
        "true",
        "--force-sequential",
        "true",
        "--debug-symbols",
        "true",
        "--out-dir",
        str(DX_BUNDLE_DIR),
        "--no-default-features",
    ]
    if DX_PROFILE:
        bundle_args.extend(["--profile", DX_PROFILE])
    else:
        bundle_args.append("--release")
    if KEEP_WASM_NAMES:
        bundle_args.append("--keep-names")
    with ui_log.open("w") as log:
        result = subprocess.run(bundle_args, cwd=REPO, env=env, text=True, stdout=log, stderr=log)
        if result.returncode != 0:
            raise RuntimeError(f"dx bundle failed; see {ui_log}")
        server_path = (DX_BUNDLE_DIR / "server").resolve()
        public_path = (DX_BUNDLE_DIR / "public").resolve()
        dx = subprocess.Popen(
            ["setsid", str(server_path)],
            cwd=DX_BUNDLE_DIR.resolve(),
            env={
                **env,
                "IP": "127.0.0.1",
                "PORT": str(UI_PORT),
                "DIOXUS_PUBLIC_PATH": str(public_path),
            },
            stdout=log,
            stderr=log,
            text=True,
        )

    profiler_started = False
    failure = None
    summary = {
        "uiPort": UI_PORT,
        "appServerPort": APP_PORT,
        "dxProfile": DX_PROFILE or None,
        "keepWasmNames": KEEP_WASM_NAMES,
        "turnCountPerThread": TURN_COUNT,
        "switchCount": SWITCH_COUNT,
        "markdownSectionsPerMessage": MARKDOWN_SECTIONS,
        "markdownCodeLinesPerSection": MARKDOWN_CODE_LINES,
    }
    try:
        wait_for_http(f"http://127.0.0.1:{UI_PORT}/", dx, ui_log)
        browser(["close"], browser_log)
        browser(["open", f"http://127.0.0.1:{UI_PORT}/"], browser_log)
        browser(["eval", "localStorage.clear(); sessionStorage.clear(); true"], browser_log)
        browser(["reload"], browser_log)
        browser(["wait", f'[data-testid="sidebar-thread-row"][data-thread-id="{THREAD_A}"]'], browser_log)
        browser(["network", "requests", "--clear"], browser_log)
        browser(["profiler", "start"], browser_log)
        profiler_started = True
        switch_result = browser(
            [
                "eval",
                f"""
(async () => {{
  window.__cfuLongTasks = [];
  try {{
    new PerformanceObserver((list) => {{
      window.__cfuLongTasks.push(...list.getEntries().map((entry) => ({{
        name: entry.name,
        startTime: entry.startTime,
        duration: entry.duration
      }})));
    }}).observe({{entryTypes: ['longtask']}});
  }} catch (_error) {{}}
  const ids = [{json.dumps(THREAD_B)}, {json.dumps(THREAD_A)}];
  const durations = [];
  const waitFor = (id) => new Promise((resolve, reject) => {{
    const start = performance.now();
    const tick = () => {{
      const selected = document.querySelector('[data-testid="conversation-scroll"]')?.getAttribute('data-thread-id');
      const loaded = document.body.innerText.includes(id === {json.dumps(THREAD_A)} ? 'Alpha assistant turn {LAST_TURN_INDEX:03}' : 'Beta assistant turn {LAST_TURN_INDEX:03}');
      if (selected === id && loaded) return resolve(performance.now() - start);
      if (performance.now() - start > 30000) return reject(new Error('timeout waiting for ' + id));
      requestAnimationFrame(tick);
    }};
    tick();
  }});
  for (let index = 0; index < {SWITCH_COUNT}; index++) {{
    const id = ids[index % ids.length];
    const row = document.querySelector(`[data-testid="sidebar-thread-row"][data-thread-id="${{id}}"]`);
    const button = row?.querySelector('[data-testid="sidebar-thread-select"]');
    if (!button) throw new Error('missing thread button ' + id);
    const start = performance.now();
    button.click();
    const waitMs = await waitFor(id);
    durations.push({{index, id, clickToLoadedMs: performance.now() - start, waitMs}});
    await new Promise((resolve) => setTimeout(resolve, 100));
  }}
  return JSON.stringify({{
    durations,
    longTasks: window.__cfuLongTasks,
    rows: document.querySelectorAll('[data-testid="sidebar-thread-row"]').length,
    turns: document.querySelectorAll('[data-testid="conversation-turn"]').length,
    url: location.href
  }});
}})()
""",
            ],
            browser_log,
        )
        browser(["profiler", "stop", str(profile_path)], browser_log)
        profiler_started = False
        requests = browser(["network", "requests"], browser_log)
        parsed_switch = json.loads(json.loads(switch_result))
        summary.update(
            outcome="completed",
            switchResult=parsed_switch,
            traceSummary=summarize_trace(profile_path),
            networkRequests=requests.splitlines()[-200:],
        )
    except Exception as error:
        failure = str(error)
        summary.update(outcome="failed", error=failure)
    finally:
        if profiler_started:
            try:
                browser(["profiler", "stop", str(profile_path)], browser_log, timeout_seconds=15)
            except Exception as error:
                summary["profileStopError"] = str(error)
        if profile_path.exists():
            summary["traceSummary"] = summarize_trace(profile_path)
        summary_path.write_text(json.dumps(summary, indent=2), encoding="utf-8")
        print(f"repro artifacts: {ARTIFACT_DIR}")
        print(json.dumps(summary, indent=2)[:8000])
        try:
            browser(["close"], browser_log, timeout_seconds=15)
        except Exception:
            pass
        if dx.poll() is None:
            os.killpg(dx.pid, signal.SIGTERM)
            try:
                dx.wait(timeout=10)
            except subprocess.TimeoutExpired:
                os.killpg(dx.pid, signal.SIGKILL)
    if failure:
        raise SystemExit(failure)


if __name__ == "__main__":
    main()
