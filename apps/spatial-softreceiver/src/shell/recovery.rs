//! Recovery shared by startup, shutdown and the uninstall hook.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use ssr_guard::language;
use ssr_sys::WindowsHost;
use ssr_sys::host::{APP_OUTPUTS_FILE, RESTORE_POINT_FILE};
use ssr_types::Host;
use supervisor::app_outputs::{self, AppOutputs};
use supervisor::restore_point::{self, RestorePoint};

use crate::{control::Note, log, paths};

/// Leave the durable point intact if the COM worker stalls or panics.
pub(super) fn startup_restore(state_dir: &Path) -> (Vec<Note>, bool) {
    let mut host = windows_host(state_dir);
    host.defer_restore_point_removal();
    restore_notes(state_dir, host)
}

/// A late control thread can still take roles after we give them back.
pub(crate) fn last_resort_restore(state_dir: &Path, keep_point: bool) {
    let mut host = windows_host(state_dir);
    if keep_point {
        host.defer_restore_point_removal();
    }
    restore_notes(state_dir, host);
}

fn restore_notes(state_dir: &Path, mut host: WindowsHost) -> (Vec<Note>, bool) {
    let mut notes = Vec::new();
    let mut restored = false;
    let path = state_dir.join(RESTORE_POINT_FILE);
    match fs::read_to_string(&path) {
        Ok(text) => match RestorePoint::from_json(&text) {
            Ok(point) => {
                let (messages, complete) =
                    restore_point::restore_messages_checked(&point, &mut host);
                restored = complete;
                notes.extend(messages.into_iter().map(Note::Supervisor));
                if complete {
                    log::line(
                        "shell: last resort: restored endpoints and roles from the restore point",
                    );
                } else {
                    log::line("shell: last resort: recovery incomplete; retained restore point");
                }
            }
            Err(error) => {
                log::line(&format!("shell: last resort: {}: {error}", path.display()));
                notes.push(Note::RestoreReadFailed {
                    detail: error.to_string(),
                });
            }
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            log::line("shell: last resort: there is no restore point; the roles are not ours");
        }
        Err(error) => {
            log::line(&format!(
                "shell: last resort: {} cannot be read: {error}",
                path.display()
            ));
            notes.push(Note::RestoreReadFailed {
                detail: error.to_string(),
            });
        }
    }

    let app_path = state_dir.join(APP_OUTPUTS_FILE);
    match host.read_app_outputs() {
        Ok(Some(text)) => match AppOutputs::from_json(&text) {
            Ok(mut record) if record.app_pid == Some(std::process::id()) => {
                notes.extend(
                    app_outputs::undo(&mut record, &mut host)
                        .into_iter()
                        .map(Note::Supervisor),
                );
                record.app_pid = None;
                let write = if record.apps.is_empty() {
                    host.write_app_outputs(None)
                } else {
                    host.write_app_outputs(Some(&record.to_json()))
                };
                if let Err(error) = write {
                    log::line(&format!(
                        "shell: last resort: {} cannot be updated: {error}",
                        app_path.display()
                    ));
                }
            }
            Ok(_) => {}
            Err(error) => log::line(&format!(
                "shell: last resort: {}: {error}",
                app_path.display()
            )),
        },
        Ok(None) => {}
        Err(error) => log::line(&format!(
            "shell: last resort: {} cannot be read: {error}",
            app_path.display()
        )),
    }
    let language = language::resolve_in(state_dir, ssr_i18n::system_language());
    for note in &notes {
        log::line(&format!("shell: last resort: {}", note.render(language)));
    }
    (notes, restored)
}

pub(super) fn consume_guard_marker(state_dir: &Path) -> Option<ssr_guard::marker::Marker> {
    let path = state_dir.join(ssr_guard::marker::FILE);
    let marker = match ssr_guard::marker::read(&path) {
        Ok(marker) => marker,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => {
            log::line(&format!("shell: guard marker: {error}"));
            return None;
        }
    };
    if let Err(error) = fs::remove_file(&path) {
        log::line(&format!(
            "shell: guard marker could not be removed: {error}"
        ));
    }
    Some(marker)
}

/// The app executable's directory, where `ssr-setup.exe` and
/// `ssr-plughost.exe` ship beside it.
pub(super) fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}

/// The host adapter with `ssr-setup.exe` beside this executable.
pub(super) fn windows_host(state_dir: &Path) -> WindowsHost {
    WindowsHost::new(paths::setup_exe(&exe_dir()), state_dir.to_path_buf())
}
