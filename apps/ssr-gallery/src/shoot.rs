use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ImageEncoder, RgbaImage};
use screen_kit::stage::{Stage, is_emoji};
use skrifa::{FontRef, MetadataProvider as _};
use ssr_types::app::{Language, Skin};

use crate::scenes::{SKINS, Shell, Shot, skin_id};
use crate::steps::{Controls, recording_error};

// The built-in faces, not whatever fonts the runner has.
const PLEX: &[u8] = include_bytes!("../../../crates/screen-kit/fonts/IBMPlexSansKR-Medium.otf");
const PRETENDARD: &[u8] = include_bytes!("../../../crates/screen-kit/fonts/Pretendard-Medium.otf");

fn check_text(lines: &[String], skin: Skin, language: Language, errors: &mut Vec<String>) {
    let face = match skin {
        Skin::Standard | Skin::Pedal => PLEX,
        Skin::Console | Skin::Playground => PRETENDARD,
    };
    let glyphs = FontRef::new(face).expect("a built-in font reads").charmap();
    let mut hangul = false;
    let mut missing = BTreeSet::new();
    for line in lines {
        if line.contains(
            |c| matches!(c, '가'..='힣' | '\u{1100}'..='\u{11ff}' | '\u{3130}'..='\u{318f}'),
        ) {
            hangul = true;
            if language == Language::En {
                errors.push(format!("Hangul on an English page: {line:?}"));
            }
        }
        for c in line.chars() {
            if c.is_control() || (skin == Skin::Playground && is_emoji(c)) {
                continue;
            }
            // Harfrust shapes NBSP with the same face's space when absent
            // (Plex, e.g. the gap between a measurement and its unit).
            let glyph = if c == '\u{a0}' { ' ' } else { c };
            if glyphs.map(glyph).is_none() {
                missing.insert(c);
            }
        }
    }
    if !hangul && language == Language::Ko {
        errors.push("no Hangul on a Korean page".into());
    }
    if !missing.is_empty() {
        errors.push(format!("missing glyphs: {missing:?}"));
    }
}

/// Every run puts all of them on the gallery's branch, so they are worth
/// packing: half the size of a quick PNG with a channel for transparency.
fn save(image: &RgbaImage, path: &Path) -> Result<()> {
    let opaque: Vec<u8> = image
        .pixels()
        .flat_map(|it| [it[0], it[1], it[2]])
        .collect();
    let mut file = BufWriter::new(File::create(path)?);
    PngEncoder::new_with_quality(&mut file, CompressionType::Default, FilterType::Adaptive)
        .write_image(
            &opaque,
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgb8,
        )?;
    file.flush()?;
    Ok(())
}

fn capture(shot: Shot, out: &Path) -> Result<()> {
    let Shot {
        scene,
        skin,
        language,
        scheme,
    } = shot;
    let mut initial = scene.stage(skin, language, scheme);
    let mut right = 0_f32;
    let mut enlargements = 0;
    let mut stage = loop {
        let mut stage = Stage::open(initial.clone(), |screen, window, cx| {
            // The status history tells the time of day, and the playground's
            // tips come in any order.
            skin_console::hold_clock(cx, 12, 0);
            let name = scene.name.bytes().map(u64::from).sum();
            skin_playground::hold_tips(cx, name);
            screen::view(screen, window, cx).into()
        });
        let (x, below) = stage.overflow();
        right = right.max(x);
        // A settings action may itself be below the fold. Enlarge before
        // clicking, and once more if the action added content (e.g. a band).
        let mut extra = below;
        // A centered layout can leave a rounding pixel after expansion.
        let fits =
            |hidden: f32| skin == Skin::Pedal || hidden <= 0. || (enlargements > 0 && hidden <= 1.);
        if fits(extra) {
            if scene.shell == Shell::RefuseRecording {
                stage.refuse(recording_error(language));
            }
            let steps = scene.steps(skin).unwrap();
            for &step in steps {
                stage.step(step).with_context(|| format!("{step:?}"))?;
            }
            if !steps.is_empty() {
                // The controls stay locked for a moment after an answer (a held
                // intent has none and keeps them so).
                stage.wait(Duration::from_millis(1100));
            }
            let (x, below) = stage.overflow();
            right = right.max(x);
            if fits(below) {
                break stage;
            }
            extra = below;
        }
        ensure!(
            enlargements < 3,
            "page keeps growing: {}px + {extra}px",
            initial.size.1
        );
        initial.size.1 += extra.ceil();
        enlargements += 1;
    };
    let mut errors = Vec::new();
    if right != 0. {
        errors.push(format!("horizontal overflow: {right}px"));
    }
    let outside = stage.outside();
    if !outside.is_empty() {
        errors.push(format!("controls past the edge: {outside:?}"));
    }
    stage.listen_again();
    check_text(&stage.heard(), skin, language, &mut errors);
    let image = stage
        .picture()
        .context("GPUI headless rendering requires a Linux Vulkan driver")?;
    if image.pixels().all(|p| p == image.get_pixel(0, 0)) {
        errors.push("single-color image".into());
    }
    save(&image, &out.join(shot.path()))?;
    ensure!(errors.is_empty(), "{}", errors.join("; "));
    Ok(())
}

pub fn run(out: &Path, shots: &[Shot], jobs: usize) -> Result<()> {
    ensure!(
        cfg!(target_os = "linux"),
        "GPUI headless rendering is only available on Linux"
    );
    let start = Instant::now();
    for skin in SKINS {
        if shots.iter().any(|shot| shot.skin == skin) {
            fs::create_dir_all(out.join(skin_id(skin)))?;
        }
    }
    let next = AtomicUsize::new(0);
    let failures = std::thread::scope(|scope| {
        let mut workers = Vec::new();
        for _ in 0..jobs.min(shots.len()) {
            workers.push(scope.spawn(|| {
                let mut failures = Vec::new();
                while let Some(&shot) = shots.get(next.fetch_add(1, Ordering::Relaxed)) {
                    // GPUI's test controls report ambiguous IDs and focus failures by panicking.
                    let result = catch_unwind(AssertUnwindSafe(|| capture(shot, out)));
                    let error = match result {
                        Ok(Ok(())) => continue,
                        Ok(Err(error)) => format!("{error:#}"),
                        Err(payload) => payload
                            .downcast_ref::<String>()
                            .map(String::as_str)
                            .or_else(|| payload.downcast_ref::<&str>().copied())
                            .unwrap_or("stage panicked")
                            .to_owned(),
                    };
                    failures.push(format!("{}: {error}", shot.path()));
                }
                failures
            }));
        }
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap())
            .collect::<Vec<_>>()
    });
    eprintln!(
        "{} pictures, {} failed in {:.2?}",
        shots.len(),
        failures.len(),
        start.elapsed()
    );
    ensure!(failures.is_empty(), "\n  {}", failures.join("\n  "));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hangul_and_font_coverage_are_independent_checks() {
        let mut errors = Vec::new();
        check_text(
            &["12\u{a0}ms".into()],
            Skin::Standard,
            Language::Ko,
            &mut errors,
        );
        assert_eq!(errors, ["no Hangul on a Korean page"]);
        errors.clear();
        check_text(
            &["가\u{10ffff}".into()],
            Skin::Pedal,
            Language::En,
            &mut errors,
        );
        assert_eq!(errors.len(), 2);
        assert!(errors[0].contains("Hangul"));
        assert!(errors[1].contains("missing glyphs"));
    }

    #[test]
    fn emoji_are_exempt_only_in_the_playground() {
        let mut errors = Vec::new();
        let lines = ["🚀".into()];
        check_text(&lines, Skin::Playground, Language::En, &mut errors);
        assert!(errors.is_empty());
        check_text(&lines, Skin::Console, Language::En, &mut errors);
        assert_eq!(errors.len(), 1);
    }
}
