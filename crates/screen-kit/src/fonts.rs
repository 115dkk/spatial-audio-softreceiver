//! The two typefaces, built into the program (`fonts/README.md`).

use std::borrow::Cow;
use std::sync::{Arc, LazyLock};

use gpui_kit::{App, Font, FontFeatures, FontWeight, Result, font};

/// The standard skin's typeface and the pedal's print: 400, 500, 600, 700.
pub const PLEX: &str = "IBM Plex Sans KR";
/// The console's and the playground's: 500 and 700.
pub const PRETENDARD: &str = "Pretendard";

const FACES: [&[u8]; 6] = [
    include_bytes!("../fonts/IBMPlexSansKR-Regular.otf"),
    include_bytes!("../fonts/IBMPlexSansKR-Medium.otf"),
    include_bytes!("../fonts/IBMPlexSansKR-SemiBold.otf"),
    include_bytes!("../fonts/IBMPlexSansKR-Bold.otf"),
    include_bytes!("../fonts/Pretendard-Medium.otf"),
    include_bytes!("../fonts/Pretendard-Bold.otf"),
];

const KERN: &str = "kern";
static KERNED: LazyLock<FontFeatures> =
    LazyLock::new(|| FontFeatures(Arc::new(vec![(KERN.to_owned(), 1)])));

/// The same features, with the pairs of letters set closer or further apart as
/// the typeface asks. GPUI leaves that out on Windows, where DirectWrite does
/// it only when told to.
pub(crate) fn kerned(features: &FontFeatures) -> FontFeatures {
    if features.0.is_empty() {
        return KERNED.clone();
    }
    if features.0.iter().any(|(tag, _)| tag == KERN) {
        return features.clone();
    }
    let mut all = features.0.to_vec();
    all.push((KERN.to_owned(), 1));
    FontFeatures(Arc::new(all))
}

/// One of the two typefaces, for text a `canvas` shapes itself.
pub fn face(family: &'static str, weight: FontWeight) -> Font {
    Font {
        weight,
        features: KERNED.clone(),
        ..font(family)
    }
}

pub(crate) fn files() -> Vec<Cow<'static, [u8]>> {
    FACES.into_iter().map(Cow::Borrowed).collect()
}

/// Call once, before the first window.
pub fn install(cx: &mut App) -> Result<()> {
    cx.text_system().add_fonts(files())
}
