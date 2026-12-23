//! The first line of each part and stdout are consumed by ui-gallery.yml.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use screen_kit::Scheme;
use ssr_types::app::Skin;

use crate::scenes::{
    GROUPS, LANGUAGES, SCENES, SKINS, Scenario, language_id, scheme_id, shots, skin_id, skin_name,
};

const BODY_LIMIT: usize = 65_000;

#[derive(clap::Args, Debug)]
pub struct Links {
    #[arg(long)]
    base: String,
    #[arg(long)]
    tree: String,
    #[arg(long)]
    run: String,
    #[arg(long)]
    run_number: u64,
    #[arg(long)]
    commit: String,
    #[arg(long, allow_hyphen_values = true)]
    source: String,
}

fn pictures(dir: &Path) -> Result<BTreeSet<String>> {
    let mut present = BTreeSet::new();
    for entry in fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if kind.is_file() && name.ends_with(".png") {
            present.insert(name);
        } else if kind.is_dir() {
            for entry in fs::read_dir(entry.path())? {
                let file = entry?.file_name();
                let file = file.to_string_lossy();
                if file.ends_with(".png") {
                    present.insert(format!("{name}/{file}"));
                }
            }
        }
    }
    Ok(present)
}

fn check_shots(dir: &Path) -> Result<usize> {
    let mut present = pictures(dir)?;
    let mut problems = Vec::new();
    let expected = shots();
    for shot in &expected {
        let name = shot.path();
        if !present.remove(&name) {
            problems.push(format!("missing {name}"));
        } else {
            let meta = fs::symlink_metadata(dir.join(&name))?;
            if !meta.is_file() || meta.len() == 0 {
                problems.push(format!("empty {name}"));
            }
        }
    }
    problems.extend(
        present
            .into_iter()
            .map(|name| format!("not in scenes.rs: {name}")),
    );
    ensure!(
        problems.is_empty(),
        "{}:\n  {}",
        dir.display(),
        problems.join("\n  ")
    );
    Ok(expected.len())
}

pub fn check(dir: &Path) -> Result<()> {
    let count = check_shots(dir)?;
    let sha = "f".repeat(40);
    let repository = format!("{}/{}", "o".repeat(39), "r".repeat(100));
    let longest = Links {
        base: format!("https://raw.githubusercontent.com/{repository}/{sha}/pr-99999"),
        tree: format!("https://github.com/{repository}/tree/{sha}/pr-99999"),
        run: format!("https://github.com/{repository}/actions/runs/99999999999"),
        run_number: 99999,
        commit: sha,
        source: "x".repeat(255),
    };
    let mut counts = Vec::new();
    for skin in SKINS {
        let parts = parts(&longest, skin, SCENES, BODY_LIMIT)?;
        counts.push(format!("{} {}", skin_id(skin), parts.len()));
    }
    println!(
        "ssr-gallery: {} skins, {} scenes, {count} pictures, all present; parts at the longest addresses: {}",
        SKINS.len(),
        SCENES.len(),
        counts.join(", ")
    );
    Ok(())
}

pub fn write(dir: &Path, skin: Skin, links: Links, out: &Path) -> Result<()> {
    check_shots(dir)?;
    let parts = parts(&links, skin, SCENES, BODY_LIMIT)?;
    fs::create_dir_all(out)?;
    for (i, part) in parts.iter().enumerate() {
        fs::write(out.join(format!("part-{}.md", i + 1)), part)?;
    }
    println!("{}", parts.len());
    Ok(())
}

// Branch names must not close the code element or mention a user.
fn code(value: &str) -> String {
    let mut out = String::from("<code>");
    for c in value.chars() {
        match c {
            '&' | '<' | '>' | '"' | '\'' | '`' | '@' => write!(out, "&#{};", u32::from(c)).unwrap(),
            _ => out.push(c),
        }
    }
    out.push_str("</code>");
    out
}

fn block(scene: &Scenario, base: &str) -> String {
    let (width, height) = scene.size;
    let tab = scene
        .tab
        .map(|tab| format!(", {}", tab.name()))
        .unwrap_or_default();
    let mut text = format!(
        "<details><summary><b>{}</b> · <code>{}</code> · {width}×{height} · {}{tab}</summary>\n\n| | 한국어 | English |\n|:-:|:-:|:-:|\n",
        scene.title, scene.name, scene.fixture
    );
    for &scheme in scene.schemes {
        let label = match scheme {
            Scheme::Light => "밝게",
            Scheme::Dark => "어둡게",
        };
        write!(text, "| {label} |").unwrap();
        for language in LANGUAGES {
            write!(
                text,
                " ![{} {} {}]({base}/{}) |",
                scene.name,
                language_id(language),
                scheme_id(scheme),
                scene.file(language, scheme)
            )
            .unwrap();
        }
        text.push('\n');
    }
    text.push_str("\n</details>\n");
    text
}

fn parts(links: &Links, skin: Skin, scenes: &[Scenario], limit: usize) -> Result<Vec<String>> {
    let id = skin_id(skin);
    let name = skin_name(skin);
    let url = |s: &str| format!("{}/{id}", s.strip_suffix('/').unwrap_or(s));
    let base = url(&links.base);
    let tree = url(&links.tree);
    let run = format!("실행 [#{}]({})", links.run_number, links.run);
    let short = code(&links.commit.chars().take(7).collect::<String>());
    let source = code(&links.source);
    let own: Vec<_> = scenes.iter().filter(|s| s.steps(skin).is_some()).collect();
    let count = own
        .iter()
        .map(|s| s.schemes.len() * LANGUAGES.len())
        .sum::<usize>();
    let others = SKINS
        .into_iter()
        .filter(|&other| other != skin)
        .map(skin_name)
        .collect::<Vec<_>>()
        .join(", ");
    let header = |index: usize, total: usize| {
        if index > 1 {
            return format!(
                "<!-- ui-gallery {id} part {index} -->\n**화면 갤러리, {name} 스킨 ({index}/{total})** · {run} · 커밋 {short}\n"
            );
        }
        let split = if total > 1 {
            format!(
                " 본문 하나에 다 들어가지 않아 {total}부분으로 나눴고, 나머지 부분은 이 이슈의 댓글에 있습니다."
            )
        } else {
            String::new()
        };
        format!(
            "<!-- ui-gallery {id} -->\n**화면 갤러리, {name} 스킨** · {run} · 커밋 {short} ({source})\n\n\
            앱의 모든 화면 상태를 {name} 스킨으로, 한국어와 영어, 밝은 팔레트와 어두운 팔레트에서 찍었습니다. 앱을 띄우지 않고, `crates/screen-fixtures`의 시험 자료를 실제 화면 코드로 그려 GPUI 무대에서 찍은 것입니다. 장면을 펼쳐 보고, 사진을 누르면 원래 크기로 열립니다. 다른 스킨({others})은 제목 끝에 그 스킨 이름이 붙은 이슈에 있습니다.\n\n\
            장면 {}개, 사진 {count}장 · [원본 PNG]({tree}) · 실행의 `ui-gallery` 아티팩트에도 같은 사진이 있습니다.{split}\n\n\
            장면 표는 `apps/ssr-gallery/src/scenes.rs`입니다. 새 화면 상태가 생기면 그 표에 장면을 추가하고, 새 스냅샷이 필요하면 `crates/screen-fixtures`에 시험 자료를 추가하십시오.\n",
            own.len()
        )
    };

    // Match JS string lengths, including surrogate pairs. Reserve two digits
    // for the total until all the cuts between scenes are known.
    let length = |s: &str| s.encode_utf16().count();
    let mut packed = vec![String::new()];
    let mut used = length(&header(1, 99));
    ensure!(used <= limit, "the gallery heading does not fit one part");
    for &(group, title) in GROUPS {
        let mut started = false;
        for scene in own.iter().filter(|s| s.group == group) {
            let text = block(scene, &base);
            let mut heading = if started {
                String::new()
            } else {
                format!("\n### {title}\n\n")
            };
            if used + length(&heading) + length(&text) > limit {
                packed.push(String::new());
                used = length(&header(packed.len(), 99));
                if started {
                    heading = format!("\n### {title} (이어서)\n\n");
                }
            }
            used += length(&heading) + length(&text);
            ensure!(used <= limit, "a scene in {title} does not fit one part");
            let part = packed.last_mut().unwrap();
            part.push_str(&heading);
            part.push_str(&text);
            started = true;
        }
    }
    let total = packed.len();
    ensure!(
        total <= 99,
        "the gallery needs {total} parts; at most 99 are written"
    );
    for (i, part) in packed.iter_mut().enumerate() {
        part.insert_str(0, &header(i + 1, total));
    }
    Ok(packed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn links() -> Links {
        Links {
            base: "raw/".into(),
            tree: "tree/".into(),
            run: "run".into(),
            run_number: 7,
            commit: "abcdef012345".into(),
            source: "a&<>\"'`@🚀".into(),
        }
    }

    #[test]
    fn one_part_with_escaped_ref_and_skin_relative_images() {
        let bodies = parts(&links(), Skin::Standard, &SCENES[..1], BODY_LIMIT).unwrap();
        assert_eq!(bodies.len(), 1);
        let body = &bodies[0];
        assert!(body.starts_with("<!-- ui-gallery standard -->\n**화면 갤러리, 기본 스킨** · 실행 [#7](run) · 커밋 <code>abcdef0</code> (<code>a&#38;&#60;&#62;&#34;&#39;&#96;&#64;🚀</code>)\n"));
        assert!(body.contains("장면 1개, 사진 4장 · [원본 PNG](tree/standard)"));
        assert!(body.contains("\n### 처음 설정\n\n<details>"));
        assert!(body.ends_with(
            "![setup-welcome en dark](raw/standard/setup-welcome.en.dark.png) |\n\n</details>\n"
        ));
    }

    #[test]
    fn cut_only_between_scenes_and_repeat_the_group_heading() {
        let links = links();
        let limit = 1200;
        let bodies = parts(&links, Skin::Console, &SCENES[..4], limit).unwrap();
        assert!(bodies.len() > 1);
        assert!(bodies[0].contains("</details>"));
        assert!(bodies[1].starts_with("<!-- ui-gallery console part 2 -->\n"));
        assert!(bodies[1].contains("\n### 처음 설정 (이어서)\n\n"));
        assert_eq!(bodies.concat().matches("<details>").count(), 4);
        for body in bodies {
            assert!(body.encode_utf16().count() <= limit);
            assert!(body.ends_with("</details>\n"));
        }
        let huge = Links {
            base: "x".repeat(limit),
            ..links
        };
        assert!(parts(&huge, Skin::Console, &SCENES[..1], limit).is_err());
    }
}
