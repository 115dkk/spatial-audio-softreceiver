#![forbid(unsafe_code)]

//! The console skin: the engine on this PC watched like an operated service
//! (ADR 0041, 콘솔의 법칙). Health first, the processing flow as a map, every
//! number with its unit and basis, every action also a command.
//!
//! What the controls do is the shared controller's (`screen_kit::Screen`);
//! this crate only draws, plus the view state of its own window: the command
//! palette, the narrow window's menu, the minute being read and the traces.
//!
//! The playground (ADR 0047) lays its own parts over the same drawing:
//! [`view_with`] and [`Trim`].

mod choose;
mod clock;
mod console;
mod controls;
mod dial;
mod draw;
mod entrances;
mod finder;
mod flow;
mod glyph;
mod history;
mod kpi;
mod map;
mod parts;
mod profile_page;
mod settings;
mod setup;
mod shell;
mod sidebar;
mod status;
mod theme;
mod tip;
mod trim;
mod upmix_page;

use std::rc::Rc;

use gpui_kit::{AnyView, App, AppContext as _, Entity, Window};
use screen_kit::Screen;

pub use clock::hold_clock;
pub use theme::{Palette, Tint};
pub use trim::Trim;

/// The skin's view of `screen`, for the app's root view and the stage.
pub fn view(screen: Entity<Screen>, window: &mut Window, cx: &mut App) -> AnyView {
    view_with(screen, Rc::new(trim::Plain), window, cx)
}

/// The console under another skin's trim.
pub fn view_with(
    screen: Entity<Screen>,
    trim: Rc<dyn Trim>,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| console::Console::new(screen, trim, window, cx))
        .into()
}
