//! Windows' text size (Settings > Accessibility > Text size), which is apart
//! from the display's scale and which GPUI does not read (ADR 0048).

use windows::UI::ViewManagement::UISettings;

/// The size that stands now, 1 to 2.25.
pub fn scale() -> windows::core::Result<f32> {
    // A new object each time: whether an old one sees a change is not
    // documented, only that it raises an event when the user makes one.
    Ok(UISettings::new()?.TextScaleFactor()? as f32)
}

#[cfg(test)]
mod tests {
    #[test]
    fn windows_tells_a_text_size_in_its_own_range() {
        let scale = super::scale().unwrap();
        assert!((1. ..=2.25).contains(&scale), "{scale}");
    }
}
