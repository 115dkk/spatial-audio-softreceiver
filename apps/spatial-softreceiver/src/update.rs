//! The installed app's updates (Velopack): the startup hooks, an update
//! downloaded earlier that waits for a restart, and the thread that looks at
//! the GitHub releases.
//!
//! `release.yml` packs the app with `vpk`: `Setup.exe` puts the app, the
//! guard, the setup tool and the driver package under
//! `%LOCALAPPDATA%\SpatialSoftReceiver`, and gives the Start Menu shortcut
//! the AUMID the toasts need. Velopack runs the app with `--veloapp-*`
//! arguments for its hooks; [`startup`] answers those and exits inside.
//! Updates come from the repository's GitHub releases, prereleases included
//! (every 0.x is one): the newest release that carries `releases.win.json`.
//! A downloaded update is applied when the user asks (the settings screen),
//! or at the next plain launch, never behind a running session.
//! `SSR_UPDATE_SOURCE` is a test-only override: when present it selects a local
//! release directory, never an HTTP URL. `--update-once --result <file>` is a
//! headless CI probe; `applied` means the updater accepted the exit-wait request,
//! not that the replacement has already completed.
//!
//! The real module needs the `updater` feature (see Cargo.toml); without it
//! the same names are stubs.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ssr_types::app::{Language, NextAction, UserError};

use crate::log;

pub use real::*;
pub use screen_model::UpdateState;

#[cfg(any(test, all(windows, feature = "updater")))]
#[derive(Debug, PartialEq, Eq)]
enum Source {
    Github,
    Local(std::path::PathBuf),
}

#[cfg(any(test, all(windows, feature = "updater")))]
impl Source {
    fn select(value: Option<std::ffi::OsString>) -> Result<Self, String> {
        match value {
            None => Ok(Self::Github),
            Some(value) if value.is_empty() => Err("SSR_UPDATE_SOURCE is empty".to_owned()),
            Some(value) => Ok(Self::Local(value.into())),
        }
    }
}

#[derive(Default, Debug, serde::Serialize)]
struct OnceResult {
    checked: bool,
    found: Option<String>,
    applied: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

impl OnceResult {
    fn write(&self, path: &std::path::Path) -> Result<(), String> {
        use std::io::Write as _;
        // std::fs::rename replaces an existing file on Windows too. Keep the
        // temporary file on the same volume, sync it and close it before rename.
        let mut name = path
            .file_name()
            .ok_or("result path has no file name")?
            .to_os_string();
        name.push(format!(".{}.tmp", std::process::id()));
        let temporary = path.with_file_name(name);
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|error| format!("result temporary file: {error}"))?;
        let written = (|| -> Result<(), String> {
            serde_json::to_writer(&mut file, self).map_err(|error| error.to_string())?;
            file.write_all(b"\n").map_err(|error| error.to_string())?;
            file.sync_all().map_err(|error| error.to_string())?;
            drop(file);
            std::fs::rename(&temporary, path).map_err(|error| error.to_string())
        })();
        if written.is_err() {
            let _ = std::fs::remove_file(&temporary);
        }
        written.map_err(|error| format!("result {}: {error}", path.display()))
    }
}

/// Check, download and request apply, then let main exit immediately. No guard,
/// GPUI, background polling or wait for the replacement process is involved.
pub fn run_once(path: &std::path::Path) -> Result<(), String> {
    let mut result = OnceResult::default();
    // Fail before requesting an update if the report cannot be written.
    result.write(path)?;
    let outcome = real::check_once(&mut result);
    if let Err(error) = &outcome {
        result.error = Some(error.clone());
    }
    result.write(path)?;
    outcome
}

impl Updater {
    pub fn apply(&self, language: Language, quit: impl FnOnce()) -> Result<(), UserError> {
        self.apply_once(|| apply(language, self.pending(), quit))
    }

    fn apply_once(&self, start: impl FnOnce() -> Result<(), UserError>) -> Result<(), UserError> {
        if self.applying.swap(true, Ordering::AcqRel) {
            return Ok(());
        }
        start().inspect_err(|_| self.applying.store(false, Ordering::Release))
    }
}

/// The screen's `apply_update` request: without a downloaded update, or when the updater does not start,
/// the error in `language`; otherwise `quit` runs, since the updater is now
/// waiting for the exit.
fn apply(
    language: Language,
    pending: Option<Arc<Pending>>,
    quit: impl FnOnce(),
) -> Result<(), UserError> {
    let Some(pending) = pending else {
        return Err(user_error(ssr_i18n::shell::update_none_downloaded(
            language,
        )));
    };
    finish(
        language,
        pending.apply_after_exit(),
        pending.version(),
        quit,
    )
}

fn finish(
    language: Language,
    applied: Result<(), ApplyError>,
    version: &str,
    quit: impl FnOnce(),
) -> Result<(), UserError> {
    applied.map_err(|error| user_error(&error.render(language)))?;
    log::line(&format!(
        "update: the updater waits for the exit; quitting to apply {version}"
    ));
    quit();
    Ok(())
}

fn user_error(message: &str) -> UserError {
    UserError {
        message: message.to_owned(),
        next: NextAction::None,
    }
}

/// Why a downloaded update was not applied; rendered in the user's language
/// by the shell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApplyError {
    /// This build was made without the `updater` feature.
    NotBuilt,
    /// Velopack's updater could not be started.
    Failed(String),
}

impl ApplyError {
    pub fn render(&self, language: Language) -> String {
        match self {
            Self::NotBuilt => ssr_i18n::shell::update_not_built(language).to_owned(),
            Self::Failed(detail) => ssr_i18n::shell::update_apply_failed(language, detail),
        }
    }
}

#[cfg(all(windows, feature = "updater"))]
mod real {
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use velopack::sources::{FileSource, GithubSource, NoneSource};
    use velopack::{UpdateCheck, UpdateManager, VelopackApp, VelopackAsset};

    use super::UpdateState;
    use crate::log;

    /// Where the releases are.
    pub const REPO_URL: &str = "https://github.com/115dkk/spatial-audio-softreceiver";
    /// The Application User Model ID of the app, its shortcut (`vpk --aumid`)
    /// and the toasts.
    pub const APP_USER_MODEL_ID: &str = ssr_sys::toast::APP_USER_MODEL_ID;
    /// The first check waits for the app to settle.
    const FIRST_CHECK: Duration = Duration::from_secs(20);
    const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);

    fn manager() -> Result<UpdateManager, String> {
        let manager = match super::Source::select(std::env::var_os("SSR_UPDATE_SOURCE"))? {
            super::Source::Github => {
                UpdateManager::new(GithubSource::new(REPO_URL, None, true), None, None)
            }
            super::Source::Local(path) => {
                if !path.is_dir() {
                    return Err(format!(
                        "SSR_UPDATE_SOURCE is not a directory: {}",
                        path.display()
                    ));
                }
                UpdateManager::new(FileSource::new(path), None, None)
            }
        };
        manager.map_err(|error| format!("update manager: {error}"))
    }

    pub(super) fn check_once(result: &mut super::OnceResult) -> Result<(), String> {
        let manager = manager()?;
        let update = manager
            .check_for_updates()
            .map_err(|error| format!("check: {error}"))?;
        result.checked = true;
        if let UpdateCheck::UpdateAvailable(update) = update {
            result.found = Some(update.TargetFullRelease.Version.clone());
            manager
                .download_updates(&update, None)
                .map_err(|error| format!("download: {error}"))?;
            let pending = Pending {
                manager,
                asset: update.TargetFullRelease,
            };
            pending
                .apply_after_exit()
                .map_err(|error| format!("apply: {error:?}"))?;
            result.applied = true;
        }
        Ok(())
    }

    /// Velopack's startup: the hooks (the process exits inside for those) and
    /// the process AUMID. The first thing `main` does. The uninstall hook gives
    /// the default roles back from the restore point, so an app being removed
    /// does not leave them on its endpoint.
    pub fn startup(state_dir: &Path) {
        let restore_dir = state_dir.to_path_buf();
        VelopackApp::build()
            .set_auto_apply_on_startup(false)
            .set_app_user_model_id(APP_USER_MODEL_ID)
            .on_before_uninstall_fast_callback(move |_| {
                // Hooks run before the shell opens its log.
                log::Log::open(&restore_dir);
                log::line("update: before-uninstall hook");
                // On a thread of its own: the host's COM calls want one.
                let _ =
                    thread::spawn(move || crate::shell::last_resort_restore(&restore_dir, false))
                        .join();
            })
            .run();
    }

    /// Velopack sets the process identity only if it can locate an install.
    pub(crate) fn sets_identity() -> bool {
        UpdateManager::new(NoneSource {}, None, None).is_ok()
    }

    /// Applies an update downloaded by an earlier run and starts the app again
    /// without arguments (the new instance starts its own guard). Returns only
    /// when there is none, the app is not an installed one, or the apply failed
    /// (logged): the launch then goes on as usual.
    pub fn apply_pending() {
        let Ok(manager) = UpdateManager::new(NoneSource {}, None, None) else {
            return;
        };
        let Some(asset) = manager.get_update_pending_restart() else {
            return;
        };
        log::line(&format!(
            "update: applying the downloaded {} and restarting",
            asset.Version
        ));
        if let Err(error) =
            manager.apply_updates_and_restart_with_args(&asset, Vec::<String>::new())
        {
            log::line(&format!(
                "update: {} could not be applied: {error}",
                asset.Version
            ));
        }
    }

    /// A downloaded update, ready to apply.
    pub struct Pending {
        manager: UpdateManager,
        asset: VelopackAsset,
    }

    impl std::fmt::Debug for Pending {
        fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter
                .debug_struct("Pending")
                .field("version", &self.asset.Version)
                .field("file", &self.asset.FileName)
                .finish_non_exhaustive()
        }
    }

    impl Pending {
        pub fn version(&self) -> &str {
            &self.asset.Version
        }

        /// Starts Velopack's updater, which waits for this process to exit (at
        /// most 60 s), applies the update and starts the app again without
        /// arguments. The caller quits the app after this returns.
        pub fn apply_after_exit(&self) -> Result<(), super::ApplyError> {
            self.manager
                .wait_exit_then_apply_updates(&self.asset, false, true, Vec::<String>::new())
                .map_err(|error| super::ApplyError::Failed(error.to_string()))
        }
    }

    /// The update check thread's handle. Clones share it.
    #[derive(Clone, Debug)]
    pub struct Updater {
        state_dir: PathBuf,
        pub(super) applying: super::Arc<super::AtomicBool>,
        pending: Arc<Mutex<Option<Arc<Pending>>>>,
    }

    impl Updater {
        /// Starts the thread: a first check after [`FIRST_CHECK`], then one
        /// every [`CHECK_EVERY`]. An available update is downloaded at once and
        /// `notify` is called with the new state. The thread ends quietly when
        /// the app is not an installed one (a development run, the CI smoke
        /// test).
        pub fn spawn(state_dir: PathBuf, notify: impl Fn(&UpdateState) + Send + 'static) -> Self {
            let updater = Self {
                state_dir,
                pending: Arc::new(Mutex::new(None)),
                applying: Default::default(),
            };
            let shared = updater.clone();
            thread::spawn(move || shared.check_loop(notify));
            updater
        }

        pub fn state_dir(&self) -> &Path {
            &self.state_dir
        }

        pub fn state(&self) -> UpdateState {
            UpdateState {
                current: env!("CARGO_PKG_VERSION").to_owned(),
                ready: self.pending().map(|pending| pending.version().to_owned()),
            }
        }

        pub fn pending(&self) -> Option<Arc<Pending>> {
            self.pending.lock().ok().and_then(|pending| pending.clone())
        }

        fn check_loop(&self, notify: impl Fn(&UpdateState)) {
            thread::sleep(FIRST_CHECK);
            let manager = match manager() {
                Ok(manager) => manager,
                Err(error) => {
                    log::line(&format!(
                        "update: not an installed app ({error}); no update checks"
                    ));
                    return;
                }
            };
            loop {
                match manager.check_for_updates() {
                    Ok(UpdateCheck::UpdateAvailable(update)) => {
                        let version = update.TargetFullRelease.Version.clone();
                        log::line(&format!("update: {version} is available; downloading"));
                        match manager.download_updates(&update, None) {
                            Ok(()) => {
                                if let Ok(mut pending) = self.pending.lock() {
                                    *pending = Some(Arc::new(Pending {
                                        manager: manager.clone(),
                                        asset: update.TargetFullRelease.clone(),
                                    }));
                                }
                                log::line(&format!(
                                    "update: {version} downloaded; waiting for a restart"
                                ));
                                notify(&self.state());
                            }
                            Err(error) => {
                                log::line(&format!(
                                    "update: {version} could not be downloaded: {error}"
                                ));
                            }
                        }
                    }
                    Ok(UpdateCheck::NoUpdateAvailable | UpdateCheck::RemoteIsEmpty) => {}
                    Err(error) => log::line(&format!("update: the check failed: {error}")),
                }
                thread::sleep(CHECK_EVERY);
            }
        }
    }
}

#[cfg(not(all(windows, feature = "updater")))]
mod real {
    use std::path::{Path, PathBuf};

    use super::UpdateState;
    use crate::log;

    /// Where the releases are.
    pub const REPO_URL: &str = "https://github.com/115dkk/spatial-audio-softreceiver";
    /// The Application User Model ID of the app, its shortcut and the toasts.
    pub const APP_USER_MODEL_ID: &str = "io.github.115dkk.spatial-softreceiver";

    pub(super) fn check_once(_result: &mut super::OnceResult) -> Result<(), String> {
        Err("updater unavailable: requires Windows and the updater feature".to_owned())
    }

    #[cfg(windows)]
    pub(crate) fn sets_identity() -> bool {
        false
    }

    /// Nothing: this build has no updater.
    pub fn startup(_state_dir: &Path) {}

    /// Nothing: this build has no updater.
    pub fn apply_pending() {}

    /// A downloaded update, ready to apply; never exists in this build.
    #[derive(Debug)]
    pub struct Pending(());

    impl Pending {
        pub fn version(&self) -> &str {
            ""
        }

        pub fn apply_after_exit(&self) -> Result<(), super::ApplyError> {
            Err(super::ApplyError::NotBuilt)
        }
    }

    /// The update check thread's handle; no thread in this build.
    #[derive(Clone, Debug)]
    pub struct Updater {
        state_dir: PathBuf,
        pub(super) applying: super::Arc<super::AtomicBool>,
    }

    impl Updater {
        pub fn spawn(state_dir: PathBuf, _notify: impl Fn(&UpdateState) + Send + 'static) -> Self {
            log::line("update: built without the updater feature; no update checks");
            Self {
                state_dir,
                applying: Default::default(),
            }
        }

        pub fn state_dir(&self) -> &Path {
            &self.state_dir
        }

        pub fn state(&self) -> UpdateState {
            UpdateState {
                current: env!("CARGO_PKG_VERSION").to_owned(),
                ready: None,
            }
        }

        pub fn pending(&self) -> Option<std::sync::Arc<Pending>> {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_selection_never_falls_back_from_an_override() {
        assert_eq!(Source::select(None), Ok(Source::Github));
        assert_eq!(
            Source::select(Some("local releases".into())),
            Ok(Source::Local("local releases".into()))
        );
        assert!(Source::select(Some("".into())).is_err());
    }

    #[test]
    fn once_result_json_covers_success_absence_and_failure() {
        let mut result = OnceResult {
            checked: true,
            ..OnceResult::default()
        };
        assert_eq!(
            serde_json::to_string(&result).unwrap(),
            r#"{"checked":true,"found":null,"applied":false}"#
        );
        result.found = Some("0.0.2".into());
        result.applied = true;
        assert_eq!(
            serde_json::to_string(&result).unwrap(),
            r#"{"checked":true,"found":"0.0.2","applied":true}"#
        );
        result.applied = false;
        result.error = Some("download: failed\nquoted \"detail\"".into());
        let json = serde_json::to_string(&result).unwrap();
        assert!(!json.contains('\n'));
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&json).unwrap()["applied"],
            false
        );
    }

    #[test]
    fn result_replaces_previous_content_with_one_line() {
        let path =
            std::env::temp_dir().join(format!("ssr-update-result-{}.json", std::process::id()));
        std::fs::write(
            &path,
            "old content that is much longer than the new report\nold line\n",
        )
        .unwrap();
        let result = OnceResult::default();
        result.write(&path).unwrap();
        result.write(&path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            text,
            "{\"checked\":false,\"found\":null,\"applied\":false}\n"
        );
        std::fs::remove_file(path).unwrap();
    }

    #[cfg(not(all(windows, feature = "updater")))]
    #[test]
    fn unavailable_updater_reports_failure() {
        let mut result = OnceResult::default();
        assert!(
            real::check_once(&mut result)
                .unwrap_err()
                .contains("updater unavailable")
        );
        assert!(!result.checked);
        assert!(!result.applied);
    }

    #[test]
    fn apply_errors_render_in_both_languages_and_keep_the_detail() {
        assert_eq!(
            ApplyError::NotBuilt.render(Language::Ko),
            "이 버전에는 업데이트 기능이 없습니다."
        );
        assert_eq!(
            ApplyError::NotBuilt.render(Language::En),
            "This version has no update feature."
        );
        let failed = ApplyError::Failed("exit code 3".to_owned());
        assert_eq!(
            failed.render(Language::Ko),
            "업데이트를 적용하지 못했습니다: exit code 3"
        );
        assert_eq!(
            failed.render(Language::En),
            "Could not apply the update: exit code 3"
        );
    }

    #[test]
    fn an_update_error_speaks_the_language_and_never_quits() {
        let mut quit = false;
        let error = apply(Language::En, None, || quit = true).unwrap_err();
        assert_eq!(error.message, "There is no downloaded update.");
        assert_eq!(error.next, NextAction::None);
        let error = apply(Language::Ko, None, || quit = true).unwrap_err();
        assert_eq!(error.message, "받아 둔 업데이트가 없습니다.");
        let failed = || Err(ApplyError::Failed("exit code 3".to_owned()));
        let error = finish(Language::En, failed(), "1.2.3", || quit = true).unwrap_err();
        assert_eq!(error.message, "Could not apply the update: exit code 3");
        let error = finish(Language::Ko, failed(), "1.2.3", || quit = true).unwrap_err();
        assert_eq!(error.message, "업데이트를 적용하지 못했습니다: exit code 3");
        assert!(!quit, "a failed apply must not quit the app");
    }

    #[test]
    fn clones_skip_duplicate_applies_and_retry_only_after_failure() {
        let updater = Updater::spawn(Default::default(), |_| {});
        let other = updater.clone();
        let duplicate = || other.apply_once(|| panic!("duplicate update"));
        assert!(
            updater
                .apply_once(|| {
                    duplicate()?;
                    Err(user_error("failed"))
                })
                .is_err()
        );
        let mut started = false;
        updater
            .apply_once(|| {
                started = true;
                duplicate()
            })
            .unwrap();
        assert!(started);
        duplicate().unwrap();
    }

    #[test]
    fn a_started_updater_quits_the_app() {
        let mut quit = false;
        finish(Language::Ko, Ok(()), "1.2.3", || quit = true).unwrap();
        assert!(quit);
    }
}
