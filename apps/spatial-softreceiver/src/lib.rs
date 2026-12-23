#![forbid(unsafe_code)]

//! Spatial SoftReceiver: the GPUI shell around the supervisor (ADR 0001, 0048).
//!
//! The library holds what the binary runs, so the integration tests can reach
//! the parts that build on every OS:
//!
//! * [`control`]: the control thread that owns the [`supervisor::Supervisor`],
//!   and the [`control::Bridge`] the shell sends intents through.
//! * [`settings`]: `settings.json` in the state directory.
//! * [`paths`]: the state directory, `ssr-setup.exe`, and the command line.
//! * [`log`]: `app.log` in the state directory.
//! * [`plugin_host`]: the supervisor's plugin host port, `ssr-plughost.exe`
//!   on Windows (ADR 0035).
//! * `launcher` (Windows): starts the engine on the driver ring and WASAPI.
//! * `shell` (Windows): the GPUI backend, event pump, tray and window.
//! * `update` (Windows): Velopack's install hooks and the update check.

pub mod control;
pub mod log;
pub mod paths;
pub mod plugin_host;
pub mod settings;
pub mod tray;

#[cfg(windows)]
mod asio_transport;
#[cfg(windows)]
pub mod launcher;
#[cfg(windows)]
pub mod shell;
pub mod update;

#[cfg(any(windows, test))]
mod desktop;
#[cfg(windows)]
pub use desktop::with_update_locks;
#[cfg(any(windows, test))]
mod ending;
