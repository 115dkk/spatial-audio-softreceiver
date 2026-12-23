use gpui_kit::{AnyElement, App, Pixels, Window, px};
use screen_kit::{Frame, Scheme};

use crate::theme::Palette;

/// What another skin lays over the console (ADR 0047, 법칙 1). The console
/// draws the same page and the same handles under any trim, so whatever is
/// reached on it is reached under the trim too. Every method has an empty
/// default.
///
/// A trim that changes by itself (a tip, a toast) redraws the console by
/// notifying [`Frame::screen`].
pub trait Trim: 'static {
    /// The colours, with the primary action, the command search's edge and
    /// the mark of the open page among them.
    fn palette(&self, scheme: Scheme) -> Palette {
        Palette::of(scheme)
    }

    /// Beside the product's name in the sidebar. `short` when the window is too
    /// low for all a trim may put there.
    fn beside_brand(&self, _frame: &Frame, _short: bool) -> Option<AnyElement> {
        None
    }

    /// Under the brand, above the pages.
    fn under_brand(
        &self,
        _frame: &Frame,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Option<AnyElement> {
        None
    }

    /// At the sidebar's foot, above the engine's card; whole where the window
    /// is not `short`. Where it is low, the engine's card gives way to it.
    fn over_engine_card(
        &self,
        _frame: &Frame,
        _short: bool,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Option<AnyElement> {
        None
    }

    /// The width of the command search in the top bar, for words longer than
    /// the console's. Not asked for in a narrow window.
    fn search_width(&self, _frame: &Frame) -> Pixels {
        px(218.)
    }

    /// Fills the box under the command search, whose edge is what shows of
    /// it; its corners are 8 px. [`Palette::search_edge`] is under it.
    fn search_edge(&self, _frame: &Frame) -> Option<AnyElement> {
        None
    }

    /// In the top bar, before the power button. Not asked for in a narrow
    /// window.
    fn header_extras(
        &self,
        _frame: &Frame,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Option<AnyElement> {
        None
    }

    /// Between the top bar and the page, over its full width; it does not
    /// scroll away.
    fn under_header(
        &self,
        _frame: &Frame,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Option<AnyElement> {
        None
    }

    /// Behind the page, under every panel. It does not scroll, and what
    /// leaves the page's area is cut.
    fn behind_page(&self, _frame: &Frame) -> Option<AnyElement> {
        None
    }

    /// A chip inside the control with this handle, after its words: a page of
    /// the sidebar (`nav-upmix`), a tab (`profile-tab-speakers`) or a button
    /// (`record`, `outputs-toggle`).
    fn chip(&self, _handle: &str, _frame: &Frame) -> Option<AnyElement> {
        None
    }

    /// Over everything: dialogs and toasts.
    fn overlay(&self, _frame: &Frame, _window: &mut Window, _cx: &mut App) -> Option<AnyElement> {
        None
    }

    /// A dialog of the trim is open, so Ctrl+K does not open the command
    /// palette over it.
    fn is_asking(&self, _cx: &App) -> bool {
        false
    }
}

/// The console by itself.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Plain;

impl Trim for Plain {}
