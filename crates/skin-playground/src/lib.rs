#![forbid(unsafe_code)]

//! The playground skin: the console under overblown SaaS copy, a parody
//! (ADR 0047).
//!
//! The page, its controls and every number are the console's
//! ([`skin_console::view_with`]). This crate lays its own colours and parts
//! over it ([`trim`]) and keeps what the parts show ([`hype`]): the tip, the
//! toasts, and which feature has asked for a favour. Nothing here decides
//! anything the product needs. An intent has been taken by the supervisor
//! before anything is asked, and every dialog can be closed (법칙 3).

mod button;
mod card;
mod emoji;
mod features;
mod hype;
mod modal;
mod paint;
mod theme;
mod tip;
mod toast;
mod trim;
mod warning;

use std::rc::Rc;

use gpui_kit::{AnyView, App, AppContext as _, Entity, Window};
use screen_kit::Screen;

pub use hype::hold_tips;
pub use warning::warning;

/// The skin's view of `screen`, for the app's root view and the stage.
pub fn view(screen: Entity<Screen>, window: &mut Window, cx: &mut App) -> AnyView {
    let hype = cx.new(|cx| hype::Hype::new(screen.clone(), window, cx));
    skin_console::view_with(screen, Rc::new(trim::Playground { hype }), window, cx)
}
