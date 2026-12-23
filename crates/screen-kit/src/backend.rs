use std::path::PathBuf;

use gpui_kit::{App, SharedString, Task};
use ssr_types::app::{Intent, UserError};

/// The app's two fixed web addresses. The screen names one; the shell has
/// the address (ADR 0047, 법칙 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    Repo,
    Sponsors,
}

/// What a file dialog lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileKind {
    pub name: SharedString,
    /// Without the dot.
    pub extensions: &'static [&'static str],
}

/// What the shell does for the screen (ADR 0001, 0048). Snapshots, meters and
/// the updater's news come the other way, through [`crate::Screen`].
pub trait Backend: 'static {
    /// Gives `intent` to the supervisor. The answer comes before the snapshot
    /// that follows it.
    fn dispatch(&self, intent: Intent, cx: &mut App) -> Task<Result<(), UserError>>;

    /// `None` when the user closes the dialog.
    fn pick_folder(&self, title: SharedString, cx: &mut App) -> Task<Option<PathBuf>>;

    /// `None` when the user closes the dialog.
    fn pick_file(&self, title: SharedString, kind: FileKind, cx: &mut App)
    -> Task<Option<PathBuf>>;

    /// Whether the app starts at login; `None` when the OS does not say.
    fn autostart(&self, cx: &mut App) -> Task<Option<bool>>;

    /// Answers with what the OS holds afterwards and, when that is not what was
    /// asked for, why.
    fn set_autostart(&self, enabled: bool, cx: &mut App)
    -> Task<(Option<bool>, Option<UserError>)>;

    fn open_link(&self, link: Link, cx: &mut App);

    /// Quits and applies the downloaded update; answers only when it cannot.
    fn apply_update(&self, cx: &mut App) -> Task<Result<(), UserError>>;
}
