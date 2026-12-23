//! Static screen catalogs (ADR 0048). Only the base Korean text defines the API.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use toml::Value;

use super::{
    RUST_KEYWORDS, decoded_literal, format_rust, placeholders, root, rust_format, sorted_table,
    tokenize, valid_identifier, validate_pair, validate_rust_key,
};

fn field_name(key: &str, path: &str) -> String {
    assert!(valid_identifier(key), "{path}: invalid Rust identifier");
    let mut field = String::new();
    let bytes = key.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        // Split before a capital starting a word, but keep acronyms together.
        if byte.is_ascii_uppercase()
            && i > 0
            && bytes[i - 1] != b'_'
            && (!bytes[i - 1].is_ascii_uppercase()
                || bytes.get(i + 1).is_some_and(u8::is_ascii_lowercase))
        {
            field.push('_');
        }
        field.push(byte.to_ascii_lowercase() as char);
    }
    validate_rust_key(&field, path);
    field
}

fn child_type(parent: &str, field: &str) -> String {
    let mut name = if parent == "Text" {
        String::new()
    } else {
        parent.to_owned()
    };
    for word in field.split('_').filter(|word| !word.is_empty()) {
        name.push_str(&word[..1].to_ascii_uppercase());
        name.push_str(&word[1..]);
    }
    name
}

// Keep the original paths in diagnostics even when two different table paths
// collapse to the same type (e.g. profile.kindNames and profileKindNames).
fn register(names: &mut BTreeMap<String, String>, name: &str, path: &str) {
    assert!(
        valid_identifier(name),
        "{path}: invalid Rust identifier {name}"
    );
    assert!(
        !RUST_KEYWORDS.contains(&name),
        "{path}: reserved Rust keyword {name}"
    );
    if let Some(other) = names.insert(name.to_owned(), path.to_owned()) {
        panic!("{path}: {name} conflicts with {other}");
    }
}

fn screen_fields(main: &Value) -> Value {
    let mut fields = main["screen"].clone();
    for key in ["names", "common"] {
        assert!(
            fields.get(key).is_none(),
            "screen.{key}: conflicts with {key}"
        );
        fields
            .as_table_mut()
            .unwrap()
            .insert(key.into(), main[key].clone());
    }
    fields
}

fn fields<'a>(ty: &str, value: &'a Value) -> Vec<(&'a str, &'a Value)> {
    let mut fields: Vec<_> = sorted_table(value).into_iter().collect();
    if ty == "Text" {
        fields.sort_by_key(|(key, _)| match *key {
            "names" => 0,
            "common" => 1,
            _ => 2,
        });
    }
    fields
}

fn write_struct(
    output: &mut String,
    types: &mut BTreeMap<String, String>,
    ty: &str,
    path: &str,
    ko: &Value,
) {
    register(types, ty, path);
    writeln!(output, "#[derive(Debug)]\npub struct {ty} {{").unwrap();
    let mut names = BTreeMap::new();
    if ty == "Text" {
        register(&mut names, "language", "Text.language");
        output.push_str("pub language: Language,\n");
    }
    let mut children = Vec::new();
    for (key, value) in fields(ty, ko) {
        let path = format!("{path}.{key}");
        let field = field_name(key, &path);
        register(&mut names, &field, &path);
        let field_type = match value {
            Value::String(text) => {
                writeln!(output, "#[doc = {text:?}]").unwrap();
                let tokens = tokenize(text, &path);
                let count = placeholders(&tokens).len();
                if count == 0 {
                    "&'static str".to_owned()
                } else {
                    // Keep the whole signature visible next to the source sentence.
                    if count >= 5 {
                        output.push_str("#[allow(clippy::type_complexity)]\n");
                    }
                    let args = vec!["&dyn Display"; count].join(", ");
                    format!("fn({args}) -> String")
                }
            }
            Value::Table(_) => {
                let child = child_type(ty, &field);
                children.push((child.clone(), path, value));
                child
            }
            Value::Array(items) if items.first().is_some_and(Value::is_table) => {
                let child = format!("{}Item", child_type(ty, &field));
                // Every row must be representable by the same item struct.
                for (index, row) in items.iter().enumerate().skip(1) {
                    validate_pair(&format!("{path}[{index}]"), &items[0], row);
                }
                let slice = format!("&'static [{child}]");
                children.push((child, format!("{path}[0]"), &items[0]));
                slice
            }
            Value::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    let path = format!("{path}[{index}]");
                    let text = item
                        .as_str()
                        .unwrap_or_else(|| panic!("{path}: expected a string"));
                    assert!(
                        placeholders(&tokenize(text, &path)).is_empty(),
                        "{path}: string arrays cannot contain placeholders"
                    );
                }
                "&'static [&'static str]".to_owned()
            }
            _ => panic!("{path}: unsupported screen value"),
        };
        writeln!(output, "pub {field}: {field_type},").unwrap();
    }
    output.push_str("}\n\n");
    for (child, path, value) in children {
        write_struct(output, types, &child, &path, value);
    }
}

fn write_value(out: &mut String, ty: &str, ko: &Value, value: &Value, language: &str) {
    match value {
        Value::String(text) => {
            let base = tokenize(ko.as_str().unwrap(), ty);
            let args = placeholders(&base);
            let tokens = tokenize(text, ty);
            if args.is_empty() {
                write!(out, "{:?}", decoded_literal(&tokens)).unwrap();
            } else {
                write!(
                    out,
                    "|{}| format!({:?})",
                    args.join(", "),
                    rust_format(&tokens)
                )
                .unwrap();
            }
        }
        Value::Table(_) => {
            writeln!(out, "{ty} {{").unwrap();
            if ty == "Text" {
                writeln!(out, "language: Language::{language},").unwrap();
            }
            for (key, child) in fields(ty, value) {
                let field = field_name(key, ty);
                write!(out, "{field}: ").unwrap();
                write_value(out, &child_type(ty, &field), &ko[key], child, language);
                out.push_str(",\n");
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push_str("&[");
            let item_type = format!("{ty}Item");
            for (index, item) in items.iter().enumerate() {
                write_value(out, &item_type, &ko[index], item, language);
                out.push_str(", ");
            }
            out.push(']');
        }
        _ => panic!("{ty}: unsupported screen value"),
    }
}

// Overrides are validated against the unflattened catalog before generation.
fn overlay(base: &mut Value, over: &Value) {
    if let Value::Table(table) = over {
        for (key, child) in table {
            overlay(&mut base[key], child);
        }
    } else {
        *base = over.clone();
    }
}

pub(super) fn generate(ko: &Value, en: &Value, play_ko: &Value, play_en: &Value) -> String {
    let mut out = String::from(
        "// Generated from i18n/*.toml and i18n/playground/*.toml. Do not edit by hand.\n\
         // Regenerate with `SSR_I18N_BLESS=1 cargo test -p ssr-i18n`.\n\n\
         use core::fmt::Display;\nuse ssr_types::app::Language;\n\n",
    );
    let mut types = BTreeMap::new();
    for name in ["Language", "Display", "String"] {
        register(&mut types, name, "built-in catalog type");
    }
    let base = screen_fields(ko);
    write_struct(&mut out, &mut types, "Text", "screen", &base);
    let catalogs = [("Ko", ko, play_ko), ("En", en, play_en)];
    for playground in [false, true] {
        for (language, main, play) in catalogs {
            let mut catalog = main.clone();
            let prefix = if playground {
                overlay(&mut catalog, &play["over"]);
                "PLAYGROUND_"
            } else {
                ""
            };
            write!(
                out,
                "pub static {prefix}{}: Text = ",
                language.to_ascii_uppercase()
            )
            .unwrap();
            write_value(&mut out, "Text", &base, &screen_fields(&catalog), language);
            out.push_str(";\n\n");
        }
    }
    write_struct(&mut out, &mut types, "Own", "own", &play_ko["own"]);
    for (language, _, play) in catalogs {
        write!(
            out,
            "pub static OWN_{}: Own = ",
            language.to_ascii_uppercase()
        )
        .unwrap();
        write_value(&mut out, "Own", &play_ko["own"], &play["own"], language);
        out.push_str(";\n\n");
    }
    format_rust(&out)
}

#[test]
fn skins_select_complete_static_catalogs() {
    use ssr_i18n::{playground_text, screen, screen_text};
    use ssr_types::app::{Language, Skin};

    for (language, base, play, own) in [
        (
            Language::Ko,
            &screen::KO,
            &screen::PLAYGROUND_KO,
            &screen::OWN_KO,
        ),
        (
            Language::En,
            &screen::EN,
            &screen::PLAYGROUND_EN,
            &screen::OWN_EN,
        ),
    ] {
        for skin in [Skin::Standard, Skin::Pedal, Skin::Console] {
            assert!(std::ptr::eq(screen_text(language, skin), base));
        }
        assert!(std::ptr::eq(screen_text(language, Skin::Playground), play));
        assert!(std::ptr::eq(playground_text(language), own));
        assert_eq!(base.language, language);
        assert_eq!(play.language, language);
        assert_eq!(own.tips.len(), 50);
        assert_ne!(base.common.turn_on, play.common.turn_on);
        assert_eq!(base.endpoints[0].purpose, play.endpoints[0].purpose);
        assert_eq!((base.format.channels)(&8), (play.format.channels)(&8));
    }
}

#[test]
fn invalid_or_ambiguous_screen_names_report_the_key_path() {
    for (source, reason) in [
        ("bad-key = 'x'", "identifier"),
        ("1key = 'x'", "identifier"),
        ("Type = 'x'", "reserved Rust keyword"),
        ("language = 'x'", "conflicts with Text.language"),
        (
            "noInput = 'x'\nno_input = 'y'",
            "conflicts with sample.noInput",
        ),
        (
            "[profile.kindNames]\n[profileKindNames]",
            "conflicts with sample.profile.kindNames",
        ),
        (
            "[[rows]]\nname = 'x'\n[rowsItem]",
            "conflicts with sample.rows[0]",
        ),
        ("items = ['{arg}']", "cannot contain placeholders"),
        ("rows = [{a = 'x'}, {b = 'y'}]", "key tree differs"),
    ] {
        let ko: Value = toml::from_str(source).unwrap();
        super::assert_rejected(
            || {
                write_struct(
                    &mut String::new(),
                    &mut BTreeMap::new(),
                    "Text",
                    "sample",
                    &ko,
                )
            },
            reason,
        );
    }
}

#[test]
fn screen_shapes_and_overlays_keep_the_base_korean_argument_order() {
    let ko: Value = toml::from_str(
        r#"
        [names]
        product = '제품'
        [common]
        action = '동작'
        [screen]
        title = '제목'
        [screen.profile.kindNames]
        noInput = '{first} {second} {first}'
        items = ['{{하나}}', '둘']
        rows = [{ name = '이름', purpose = '용도 {count}' }]
    "#,
    )
    .unwrap();
    let en: Value = toml::from_str(
        r#"
        [names]
        product = 'Product'
        [common]
        action = 'Action'
        [screen]
        title = 'Title'
        [screen.profile.kindNames]
        noInput = '{second} then {first}'
        items = ['{{one}}', 'two']
        rows = [{ name = 'Name', purpose = 'Purpose {count}' }]
    "#,
    )
    .unwrap();
    let play: Value = toml::from_str(
        r#"
        [over.names]
        product = 'New product'
        [over.common]
        action = 'New action'
        [over.screen.profile.kindNames]
        noInput = 'New: {second} {first}'
        [own]
        tips = ['Tip']
    "#,
    )
    .unwrap();
    validate_pair("catalog", &ko, &en);
    super::validate_playground_catalogs(&play, &play, &ko, &en);
    let generated = generate(&ko, &en, &play, &play);
    for expected in [
        "pub kind_names: ProfileKindNames,",
        "#[doc = \"{first} {second} {first}\"]",
        "pub no_input: fn(&dyn Display, &dyn Display) -> String,",
        "pub items: &'static [&'static str],",
        "pub rows: &'static [ProfileKindNamesRowsItem],",
        "pub struct ProfileKindNamesRowsItem {",
        "pub purpose: fn(&dyn Display) -> String,",
        "purpose: |count| format!(\"Purpose {count}\")",
        "no_input: |first, second| format!(\"{second} then {first}\")",
    ] {
        assert!(generated.contains(expected), "missing {expected}");
    }
    let (main, playground) = generated.split_once("pub static PLAYGROUND_KO").unwrap();
    assert!(!main.contains("New"));
    for expected in [
        "product: \"New product\"",
        "action: \"New action\"",
        "no_input: |first, second| format!(\"New: {second} {first}\")",
    ] {
        assert_eq!(playground.matches(expected).count(), 2, "{expected}");
    }
    assert!(playground.contains("items: &[\"{하나}\", \"둘\"]"));
    assert!(playground.contains("items: &[\"{one}\", \"two\"]"));
}

/// The code that shows the screen's text, without comments.
fn screen_sources() -> String {
    fn read(dir: &Path, all: &mut String) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
            .map(|entry| entry.unwrap().path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                read(&path, all);
            } else if path.extension().is_some_and(|it| it == "rs") {
                for line in std::fs::read_to_string(&path).unwrap().lines() {
                    all.push_str(line.split("//").next().unwrap());
                    all.push('\n');
                }
            }
        }
    }
    let mut all = String::new();
    for it in [
        "apps/spatial-softreceiver",
        "apps/ssr-gallery",
        "crates/screen",
        "crates/screen-fixtures",
        "crates/screen-kit",
        "crates/screen-model",
        "crates/skin-console",
        "crates/skin-pedal",
        "crates/skin-playground",
        "crates/skin-standard",
    ] {
        read(&root().join(it).join("src"), &mut all);
    }
    all
}

/// What stands before a field that is read: the macro is the playground's, for
/// the names of its features.
const READS: [&str; 3] = [".", "feature!(", "feature!(pro"];

/// Some expression reads the field: `.name`, but not the method `.name()`.
fn is_read(sources: &str, field: &str) -> bool {
    let name = |c: char| c.is_alphanumeric() || c == '_';
    sources.match_indices(field).any(|(at, _)| {
        let after = &sources[at + field.len()..];
        let before = sources[..at].trim_end();
        READS.iter().any(|it| before.ends_with(it))
            && !after.starts_with(name)
            && !after.trim_start().starts_with('(')
    })
}

fn collect_unread(path: &str, value: &Value, sources: &str, unread: &mut Vec<String>) {
    let Value::Table(_) = value else { return };
    for (key, child) in sorted_table(value) {
        let path = format!("{path}.{key}");
        if is_read(sources, &field_name(key, &path)) {
            collect_unread(&path, child, sources, unread);
        } else {
            unread.push(path);
        }
    }
}

#[test]
fn every_screen_text_has_a_reader() {
    let sources = screen_sources();
    let mut unread = Vec::new();
    collect_unread(
        "screen",
        &super::read_catalog("ko")["screen"],
        &sources,
        &mut unread,
    );
    collect_unread(
        "playground.own",
        &super::read_playground_catalog("ko")["own"],
        &sources,
        &mut unread,
    );
    assert!(unread.is_empty(), "no code shows these: {unread:#?}");
}

#[test]
fn a_method_or_a_longer_name_is_not_a_reader() {
    assert!(is_read("t.nav\n    .status)", "status"));
    assert!(is_read("(t.angles)(&1)", "angles"));
    assert!(!is_read("child.status()", "status"));
    assert!(!is_read("t.status_line", "status"));
    assert!(!is_read("let status = 1;", "status"));
}
