#![forbid(unsafe_code)]
// A release build has no console window; a debug build keeps one, so the CI's
// smoke test can show what it printed.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

//! Spatial SoftReceiver: the GPUI shell around the supervisor (ADR 0001, 0048).

use spatial_softreceiver::paths::{Args, CommandLine};
use spatial_softreceiver::update;

fn main() {
    // Velopack's hooks and AUMID come before anything else (its process
    // may end here, for a hook); a pending update is applied only on a
    // plain launch, below.
    #[cfg(windows)]
    let state_dir = spatial_softreceiver::paths::state_dir(std::env::var_os("LOCALAPPDATA"));
    #[cfg(windows)]
    update::startup(&state_dir);
    let args = match CommandLine::parse(std::env::args_os().skip(1)) {
        Ok(CommandLine::App(args)) => args,
        Ok(CommandLine::UpdateOnce { result }) => {
            std::process::exit(match update::run_once(&result) {
                Ok(()) => 0,
                Err(message) => {
                    eprintln!("Spatial SoftReceiver: {message}");
                    1
                }
            });
        }
        Err(message) => {
            eprintln!("Spatial SoftReceiver: {message}");
            std::process::exit(2);
        }
    };
    #[cfg(windows)]
    if args.smoke.is_none() && !args.guarded {
        spatial_softreceiver::with_update_locks(&state_dir, update::apply_pending);
        match start_guard(args, &state_dir) {
            Ok(()) => return,
            Err(message) => {
                eprintln!("Spatial SoftReceiver: {message}");
                spatial_softreceiver::log::line(&format!("guard: {message}; running directly"));
            }
        }
    }
    run(args);
}

#[cfg(windows)]
fn start_guard(args: Args, state_dir: &std::path::Path) -> Result<(), String> {
    use std::process::{Command, Stdio};

    let app = std::env::current_exe().map_err(|error| format!("app path: {error}"))?;
    let exe_dir = app.parent().ok_or("the app has no parent directory")?;
    spatial_softreceiver::log::Log::open(state_dir);
    let mut command = Command::new(spatial_softreceiver::paths::guard_exe(exe_dir));
    command
        .arg("--state-dir")
        .arg(state_dir)
        .arg("--app")
        .arg(app)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if args.minimized {
        command.arg("--minimized");
    }
    command
        .spawn()
        .map(drop)
        .map_err(|error| format!("the guard did not start: {error}"))
}

#[cfg(windows)]
fn run(args: Args) {
    let code = spatial_softreceiver::shell::run(args).unwrap_or_else(|message| {
        eprintln!("Spatial SoftReceiver: {message}");
        spatial_softreceiver::log::line(&format!("shell: {message}"));
        1
    });
    std::process::exit(code);
}

#[cfg(not(windows))]
fn run(_args: Args) {
    eprintln!("Spatial SoftReceiver는 Windows에서만 돕니다.");
    std::process::exit(1);
}
