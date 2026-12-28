#![forbid(unsafe_code)]

//! What every skin is built from, on GPUI (ADR 0048).
//!
//! * [`Screen`]: the entity that holds the controller, carries intents to the
//!   shell and outlives the window. A skin renders a [`Frame`] of it.
//! * [`Backend`]: what the shell does for the screen.
//! * [`print()`]: text that ends its lines between Korean words.
//! * [`art()`]: a drawing written as SVG, rasterized once per size and scale,
//!   for the shading GPUI does not paint itself.
//! * [`moving()`]: a part of the page that keeps the meters' pace, over a page
//!   that is drawn less often.
//! * [`px`]: every length, at the text size chosen in Windows.
//! * [`fonts`]: the two typefaces, built in.
//! * `stage` (feature `stage`): a headless window for tests and the gallery.
//!
//! Controls come from `gpui_kit::base` (unstyled behaviour, keyboard and
//! accessibility); each skin gives them its own look. A control's `ElementId`
//! is its handle for tests and the gallery (ADR 0041).

mod art;
mod backend;
pub mod fonts;
mod live;
mod measure;
mod print;
mod screen;
#[cfg(feature = "stage")]
pub mod stage;

pub use art::{Art, art};
pub use backend::{Backend, FileKind, Link};
pub use gpui_kit::accesskit::Live as Announce;
pub use live::{Live, moving};
pub use measure::{LEAST, design, follow_text_size, px, viewport};
pub use print::{Lip, Print, print};
pub use screen::{Frame, Scheme, Screen};
pub use screen_model as model;
