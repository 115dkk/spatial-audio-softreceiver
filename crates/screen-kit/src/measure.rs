//! The one measure of every length on the screen.
//!
//! Windows has a text size of its own beside the display's scale (Settings >
//! Accessibility > Text size, 100 to 225 %). GPUI follows the display's and
//! knows nothing of this one. The skins are written in lengths of the design,
//! and [`px`] turns one into the window's pixels, so a larger text brings its
//! rows, its controls and its margins along, as WebView2 did (ADR 0048).

use std::cell::Cell;

use gpui_kit::{App, Entity, Pixels, Size, Window};

use crate::Screen;

/// The rem of GPUI and of the controls in `gpui_kit::base`.
const REM: f32 = 16.;

/// The least room the skins can do with: every control in it can be reached.
/// (The least window is taller, `window_sizes` in the shell.)
pub const LEAST: Size<f32> = Size {
    width: 720.,
    height: 360.,
};

thread_local! {
    /// Windows' setting holds for the whole app, and all of its drawing is on
    /// this thread. Tests have a thread, and a size, each.
    static SCALE: Cell<f32> = const { Cell::new(1.) };
}

/// A length of the design at the text size the user chose. The skins use this
/// and never `gpui_kit::px` (`ssr-policy` checks).
pub fn px(design: f32) -> Pixels {
    gpui_kit::px(design * SCALE.get())
}

/// The way back: how much of the design these pixels are, for what is
/// measured on the screen and compared with the design's numbers.
pub fn design(pixels: Pixels) -> f32 {
    f32::from(pixels) / SCALE.get()
}

/// The window's size in lengths of the design: the text at twice its size
/// leaves the layout half the window.
pub fn viewport(window: &Window) -> Size<f32> {
    window.viewport_size().map(design)
}

/// The root view calls this before anything measures. A window too small for
/// the least layout at the size that was asked for gets the size that fits.
pub fn follow_text_size(screen: &Entity<Screen>, window: &mut Window, cx: &App) {
    let asked = screen.read(cx).text_scale();
    let scale = fitting(asked, window.viewport_size().map(f32::from));
    SCALE.set(scale);
    window.set_rem_size(gpui_kit::px(REM * scale));
}

fn fitting(asked: f32, window: Size<f32>) -> f32 {
    let fits = (window.width / LEAST.width).min(window.height / LEAST.height);
    asked.min(fits.max(1.))
}

#[cfg(test)]
mod tests {
    use gpui_kit::size;

    use super::*;

    #[test]
    fn a_text_too_large_for_the_window_takes_the_size_that_fits() {
        assert_eq!(fitting(1., size(1280., 800.)), 1.);
        assert_eq!(fitting(1.5, size(1280., 800.)), 1.5);
        // As wide as the least layout, then as high.
        assert_eq!(fitting(2.25, size(1080., 1000.)), 1.5);
        assert_eq!(fitting(2.25, size(1620., 540.)), 1.5);
        // Never smaller than without the setting.
        assert_eq!(fitting(2., size(500., 300.)), 1.);
    }

    #[test]
    fn a_length_comes_back_as_it_was_written() {
        SCALE.set(1.5);
        assert_eq!(px(14.), gpui_kit::px(21.));
        assert_eq!(design(px(14.)), 14.);
        SCALE.set(1.);
    }
}
