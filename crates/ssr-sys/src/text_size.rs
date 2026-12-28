//! Windows' text size (Settings > Accessibility > Text size), 1 to 2.25. It is
//! apart from the display's scale, and GPUI does not read it (ADR 0048).

use windows::Foundation::TypedEventHandler;
use windows::UI::ViewManagement::UISettings;
use windows::core::{IInspectable, Ref, Result};

/// Tells of every change for as long as it lives.
#[derive(Debug)]
pub struct TextSizeWatch {
    settings: UISettings,
    token: i64,
}

impl TextSizeWatch {
    /// `changed` runs on a thread of the system's.
    pub fn start(changed: impl Fn(f32) + Send + 'static) -> Result<Self> {
        let settings = UISettings::new()?;
        let handler = TypedEventHandler::new(
            move |settings: Ref<'_, UISettings>, _: Ref<'_, IInspectable>| {
                changed(scale(settings.ok()?)?);
                Ok(())
            },
        );
        let token = settings.TextScaleFactorChanged(&handler)?;
        Ok(Self { settings, token })
    }

    /// The size that stands now.
    pub fn scale(&self) -> Result<f32> {
        scale(&self.settings)
    }
}

impl Drop for TextSizeWatch {
    fn drop(&mut self) {
        let _ = self.settings.RemoveTextScaleFactorChanged(self.token);
    }
}

fn scale(settings: &UISettings) -> Result<f32> {
    Ok(settings.TextScaleFactor()? as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_tells_a_text_size_in_its_own_range() {
        let watch = TextSizeWatch::start(|_| ()).unwrap();
        let scale = watch.scale().unwrap();
        assert!((1. ..=2.25).contains(&scale), "{scale}");
    }
}
