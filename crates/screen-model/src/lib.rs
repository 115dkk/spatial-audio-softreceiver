#![forbid(unsafe_code)]

//! The screens' logic without a toolkit (ADR 0048).
//!
//! A screen sends intents and shows snapshots; it decides nothing (ADR 0001).
//! What lies between the two is the same for every skin and is kept here, so
//! it is tested without a window and no skin can drift from another:
//!
//! * [`controller`]: one intent at a time, the wait for the snapshot that
//!   follows it, and how long an error stays.
//! * [`view`]: the state that is the window's own, such as the open tab.
//! * [`power`], [`entrance`], [`banner`], [`status`], [`health`]: how the
//!   engine is, in words and a [`Tone`], and what the reader can do about it.
//! * [`profile`], [`upmix`], [`settings`], [`facts`]: what the other pages say,
//!   which choices are open and why another is not.
//! * [`map`]: where the directions, their names and the sounds go.
//! * [`mod@format`]: numbers and formats as they are printed.

pub mod banner;
pub mod controller;
pub mod entrance;
pub mod facts;
pub mod format;
pub mod health;
pub mod map;
pub mod power;
pub mod profile;
pub mod settings;
pub mod silent;
pub mod status;
mod tone;
pub mod upmix;
pub mod view;

pub use ssr_i18n::screen::Text;
pub use tone::{Tone, Word};

pub use controller::{Band, Begin, Controller, Moment};
pub use view::{SkinQuestion, Tab, UpdateState, ViewState};
