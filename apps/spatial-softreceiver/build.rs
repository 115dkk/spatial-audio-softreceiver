#![forbid(unsafe_code)]

//! GPUI supplies the manifest. Only the executable's icon and version go here.

use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=icons/icon.ico");
    let version = env!("CARGO_PKG_VERSION");
    let numbers = concat!(
        env!("CARGO_PKG_VERSION_MAJOR"),
        ",",
        env!("CARGO_PKG_VERSION_MINOR"),
        ",",
        env!("CARGO_PKG_VERSION_PATCH"),
        ",0"
    );
    let rc = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("receiver.rc");
    let icon = env!("CARGO_MANIFEST_DIR").replace('\\', "/");
    // GPUI's Windows platform loads icon ordinal 1.
    fs::write(
        &rc,
        format!(
            r#"
1 ICON "{icon}/icons/icon.ico"
1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
FILEOS 0x40004
FILETYPE 1
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "ProductName", "Spatial SoftReceiver\0"
            VALUE "FileDescription", "Spatial SoftReceiver\0"
            VALUE "FileVersion", "{version}\0"
            VALUE "ProductVersion", "{version}\0"
            VALUE "OriginalFilename", "spatial-softreceiver.exe\0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#
        ),
    )
    .unwrap();
    embed_resource::compile_for(rc, ["spatial-softreceiver"], embed_resource::NONE)
        .manifest_required()
        .expect("compile Windows resources");
}
