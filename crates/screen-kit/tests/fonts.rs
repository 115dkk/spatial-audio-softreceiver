#![forbid(unsafe_code)]

use std::fmt::Write as _;
use std::path::Path;

use sha2::{Digest, Sha256};

/// The files are the ones the README names, and none is missing from it.
#[test]
fn the_fonts_are_the_ones_the_readme_names() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("fonts");
    let readme = std::fs::read_to_string(folder.join("README.md")).unwrap();
    let mut seen = 0;
    for entry in std::fs::read_dir(&folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|it| it != "otf") {
            continue;
        }
        let name = path.file_name().unwrap().to_str().unwrap();
        let digest = Sha256::digest(std::fs::read(&path).unwrap());
        let hex = digest.iter().fold(String::new(), |mut hex, byte| {
            write!(hex, "{byte:02x}").unwrap();
            hex
        });
        assert!(
            readme.contains(&format!("| `{name}` | `{hex}` |")),
            "{name} is {hex}, which the README does not say"
        );
        seen += 1;
    }
    assert_eq!(seen, 6);
}
