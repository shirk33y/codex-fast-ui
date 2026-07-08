use std::env;
use std::error::Error;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("e2e") => run_e2e(args.collect()),
        Some("-h") | Some("--help") | None => {
            print_help();
            Ok(())
        }
        Some(command) => Err(format!("unknown xtask command: {command}").into()),
    }
}

fn run_e2e(args: Vec<String>) -> Result<()> {
    let repo_root = repo_root()?;
    let mut filter = None;
    let mut libtest_args = Vec::new();
    let mut build = true;
    let mut build_only = false;
    let mut clean = false;
    let mut passthrough = false;

    for arg in args {
        if passthrough {
            libtest_args.push(arg);
            continue;
        }

        match arg.as_str() {
            "--" => passthrough = true,
            "--no-build" => build = false,
            "--build-only" => build_only = true,
            "--clean" => clean = true,
            "-h" | "--help" => {
                print_e2e_help();
                return Ok(());
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown e2e option: {value}").into());
            }
            value => {
                if filter.replace(value.to_string()).is_some() {
                    return Err("only one test filter is supported before --".into());
                }
            }
        }
    }

    let target_root = repo_root.join("target/dx-test/chromiumoxide-live-submit");
    let dx_target_dir = target_root.join("cargo");
    let bundle_root = target_root.join("bundle");
    let bundle_web_dir = bundle_root.clone();
    let log_dir = target_root.join("logs");

    if clean {
        remove_dir_if_exists(&bundle_root)?;
    }
    if build {
        build_e2e_bundle(&repo_root, &dx_target_dir, &bundle_root, &log_dir)?;
        write_bundle_stamp(&bundle_web_dir)?;
    }
    ensure_server_bundle(&bundle_web_dir)?;

    if build_only {
        println!("e2e bundle ready: {}", bundle_web_dir.display());
        return Ok(());
    }

    run_e2e_tests(
        &repo_root,
        &bundle_web_dir,
        &log_dir,
        filter.as_deref(),
        libtest_args,
    )
}

fn build_e2e_bundle(
    repo_root: &Path,
    dx_target_dir: &Path,
    bundle_root: &Path,
    log_dir: &Path,
) -> Result<()> {
    let mut tailwind = Command::new("scripts/build-tailwind.sh");
    run_command(
        repo_root,
        &mut tailwind,
        "build tailwind",
        &log_dir.join("build-tailwind.log"),
    )?;

    let mut command = Command::new("dx");
    command
        .arg("bundle")
        .arg("--web")
        .arg("--release")
        .arg("--fullstack")
        .arg("true")
        .arg("--force-sequential")
        .arg("true")
        .arg("--debug-symbols")
        .arg("false")
        .arg("--out-dir")
        .arg(bundle_root)
        .arg("--no-default-features")
        .env("CARGO_TARGET_DIR", dx_target_dir)
        .env("CARGO_BUILD_TARGET_DIR", dx_target_dir);
    run_command(repo_root, &mut command, "dx bundle", &log_dir.join("dx-bundle.log"))
}

fn run_e2e_tests(
    repo_root: &Path,
    bundle_web_dir: &Path,
    log_dir: &Path,
    filter: Option<&str>,
    mut libtest_args: Vec<String>,
) -> Result<()> {
    let mut command = Command::new("cargo");
    command
        .arg("test")
        .arg("--features")
        .arg("chromiumoxide-e2e")
        .arg("--test")
        .arg("e2e_chromiumoxide_live_submit");
    if let Some(filter) = filter {
        command.arg(filter);
    }
    command
        .arg("--")
        .arg("--ignored")
        .arg("--nocapture")
        .arg("--test-threads=1")
        .args(libtest_args.drain(..))
        .env("CODEX_FAST_UI_E2E_BUNDLE_DIR", bundle_web_dir);
    run_command(
        repo_root,
        &mut command,
        "cargo test e2e_chromiumoxide_live_submit",
        &log_dir.join("cargo-test-e2e-chromiumoxide-live-submit.log"),
    )
}

fn ensure_server_bundle(bundle_web_dir: &Path) -> Result<()> {
    let server = bundle_web_dir.join("server");
    let public = bundle_web_dir.join("public");
    let autoscroll = public.join("autoscroll.js");
    if !server.is_file() {
        return Err(format!("missing Dioxus server binary: {}", server.display()).into());
    }
    if !public.is_dir() {
        return Err(format!("missing Dioxus public directory: {}", public.display()).into());
    }
    if !contains_file_matching(&public, |path| {
        path.extension().and_then(|value| value.to_str()) == Some("js")
            && path
                .file_name()
                .and_then(|value| value.to_str())
                .is_some_and(|name| name.starts_with("codex-fast-ui"))
    })? {
        return Err(format!("missing browser app JS under {}", public.display()).into());
    }
    if !contains_file_matching(&public, |path| {
        path.extension().and_then(|value| value.to_str()) == Some("wasm")
    })? {
        return Err(format!("missing browser app WASM under {}", public.display()).into());
    }
    if !autoscroll.is_file() {
        return Err(format!("missing browser support asset: {}", autoscroll.display()).into());
    }
    Ok(())
}

fn write_bundle_stamp(bundle_web_dir: &Path) -> Result<()> {
    fs::write(bundle_web_dir.join(".bundle-stamp"), b"ok\n")?;
    Ok(())
}

fn contains_file_matching(
    root: &Path,
    matches: impl Fn(&Path) -> bool + Copy,
) -> Result<bool> {
    for entry in std::fs::read_dir(root)? {
        let path = entry?.path();
        if path.is_dir() {
            if contains_file_matching(&path, matches)? {
                return Ok(true);
            }
        } else if matches(&path) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn run_command(repo_root: &Path, command: &mut Command, label: &str, log_path: &Path) -> Result<()> {
    if let Some(parent) = log_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut log = File::create(log_path)?;
    writeln!(log, "label: {label}")?;
    writeln!(log, "command: {command:?}")?;
    writeln!(log)?;
    let stderr = Stdio::from(log.try_clone()?);

    println!("xtask: {label} (log: {})", log_path.display());
    let status = command
        .current_dir(repo_root)
        .stdin(Stdio::inherit())
        .stdout(Stdio::from(log))
        .stderr(stderr)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        eprintln!("xtask: {label} failed; last log lines:");
        print_log_tail(log_path, 80)?;
        Err(format!("{label} failed with {status}; log: {}", log_path.display()).into())
    }
}

fn print_log_tail(path: &Path, max_lines: usize) -> Result<()> {
    let mut file = File::open(path)?;
    let len = file.metadata()?.len();
    file.seek(SeekFrom::Start(len.saturating_sub(64 * 1024)))?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let lines: Vec<&str> = contents.lines().collect();
    for line in lines.iter().skip(lines.len().saturating_sub(max_lines)) {
        eprintln!("{line}");
    }
    Ok(())
}

fn repo_root() -> Result<PathBuf> {
    let output = Command::new("git")
        .arg("rev-parse")
        .arg("--show-toplevel")
        .output()?;
    if !output.status.success() {
        return Err("git rev-parse --show-toplevel failed".into());
    }
    Ok(PathBuf::from(
        String::from_utf8(output.stdout)?.trim().to_string(),
    ))
}

fn remove_dir_if_exists(path: &Path) -> Result<()> {
    match std::fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn print_help() {
    println!(
        "Usage:\n  cargo xtask e2e [TEST_FILTER] [-- --LIBTEST_ARG ...]\n\nCommands:\n  e2e    Build the Dioxus server bundle and run chromiumoxide Rust E2E tests"
    );
}

fn print_e2e_help() {
    println!(
        "Usage:\n  cargo xtask e2e [TEST_FILTER] [OPTIONS] [-- --LIBTEST_ARG ...]\n\nOptions:\n  --no-build    Reuse the existing Dioxus bundle\n  --build-only  Build the Dioxus bundle without running tests\n  --clean       Remove the previous bundle before building"
    );
}
