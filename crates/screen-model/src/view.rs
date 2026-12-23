//! What the window keeps to itself: nothing here is the supervisor's.

use ssr_types::app::{ProfileKind, Skin};

/// The four pages. Every skin shows on a tab's page all that the standard
/// skin shows there (ADR 0041).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tab {
    #[default]
    Status,
    Profile,
    Upmix,
    Settings,
}

impl Tab {
    pub const ALL: [Self; 4] = [Self::Status, Self::Profile, Self::Upmix, Self::Settings];

    /// The end of the tab's control key: `nav-<name>`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Status => "status",
            Self::Profile => "profile",
            Self::Upmix => "upmix",
            Self::Settings => "settings",
        }
    }
}

/// What the shell's updater holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateState {
    /// The running version.
    pub current: String,
    /// A version downloaded and waiting for a restart.
    pub ready: Option<String>,
}

/// The playground is entered after a warning and left after two offers to
/// stay (ADR 0047, 법칙 9 and 10). While one of them is up, nothing has been
/// sent yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkinQuestion {
    /// The warning before the playground.
    Enter,
    /// Leaving for `to`: first the benefits that would be lost.
    Leave { to: Skin },
    /// Then the discount.
    LeaveAgain { to: Skin },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewState {
    pub tab: Tab,
    /// The output list under the status page's head is open.
    pub outputs_open: bool,
    /// The output kind whose settings the profile page shows. `None` follows
    /// `Snapshot::profile`, so a new window shows the kind in use. Opening
    /// one sends nothing.
    pub profile_tab: Option<ProfileKind>,
    /// The kept error's sentence the user closed; shown again once it changes.
    pub dismissed: Option<String>,
    /// Login autostart as the OS last said it; `None` until read.
    pub autostart: Option<bool>,
    /// The autostart value being set; `None` when no change is in flight.
    pub autostart_wanted: Option<bool>,
    /// `None` until the shell has said it.
    pub update: Option<UpdateState>,
    pub skin_question: Option<SkinQuestion>,
}
