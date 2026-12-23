//! The two typefaces, built into the program (`fonts/README.md`).

use std::borrow::Cow;

use gpui_kit::{App, Result};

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

pub(crate) fn files() -> Vec<Cow<'static, [u8]>> {
    FACES.into_iter().map(Cow::Borrowed).collect()
}

/// Call once, before the first window.
pub fn install(cx: &mut App) -> Result<()> {
    cx.text_system().add_fonts(files())
}
