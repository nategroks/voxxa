//! The church installers carry the app only,
//! not the developer tools `voxxad` and `voxxa-eval`.
//!
//! tauri-cli 2.10 picks the binaries to bundle in `get_binaries`
//! (tauri-cli `src/interface/rust.rs`): every `[[bin]]` entry whose
//! `required-features` are all enabled for `tauri build`, plus every entry
//! of `src/bin/` it has not seen yet. So a tool is left out only when it
//! needs a feature that `tauri build` does not enable AND it lives outside
//! `src/bin/`. These checks keep both conditions true.

use std::path::Path;

const MANIFEST: &str = include_str!("../Cargo.toml");

/// The `key = value` lines of each `[[bin]]` table, in file order.
fn bin_tables() -> Vec<Vec<(String, String)>> {
    let mut tables = Vec::new();
    let mut current: Option<Vec<(String, String)>> = None;
    for line in MANIFEST.lines().map(str::trim) {
        if line.starts_with('[') {
            tables.extend(current.take());
            if line == "[[bin]]" {
                current = Some(Vec::new());
            }
        } else if let (Some(table), Some((key, value))) = (&mut current, line.split_once('=')) {
            table.push((key.trim().to_string(), value.trim().to_string()));
        }
    }
    tables.extend(current);
    tables
}

fn get<'a>(table: &'a [(String, String)], key: &str) -> Option<&'a str> {
    (table.iter())
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

#[test]
fn both_tools_need_the_cli_feature_and_live_outside_src_bin() {
    let tables = bin_tables();
    for tool in ["\"voxxad\"", "\"voxxa-eval\""] {
        let table = (tables.iter())
            .find(|t| get(t, "name") == Some(tool))
            .unwrap_or_else(|| panic!("no [[bin]] entry for {tool}"));
        assert_eq!(
            get(table, "required-features"),
            Some(r#"["cli"]"#),
            "{tool}"
        );
        let path = get(table, "path").unwrap_or_else(|| panic!("{tool} has no path"));
        assert!(path.starts_with("\"src/cli/"), "{tool}: {path}");
    }
    // The app itself needs no feature: it is the installer's main binary.
    let app = (tables.iter())
        .find(|t| get(t, "name") == Some("\"voxxa\""))
        .expect("the app's [[bin]] entry");
    assert_eq!(get(app, "required-features"), None);
}

/// The line of the `[features]` table that names `feature`.
fn feature(feature: &str) -> &'static str {
    let features = (MANIFEST.split("\n[features]").nth(1))
        .expect("a [features] table")
        .split("\n[")
        .next()
        .unwrap();
    (features.lines().map(str::trim))
        .find(|l| l.split('=').next().map(str::trim) == Some(feature))
        .unwrap_or_else(|| panic!("no {feature} feature"))
}

#[test]
fn the_cli_feature_is_off_by_default() {
    let default = feature("default");
    assert!(!default.contains("cli"), "{default}");
}

/// Whisper on the graphics card is a dev build for now. It
/// stays out of `default`, and no workflow turns it on, by name or with every feature: the runners
/// have no Vulkan SDK, and no installer has it yet.
#[test]
fn the_graphics_card_feature_is_a_dev_build() {
    assert_eq!(
        feature("gpu-vulkan"),
        r#"gpu-vulkan = ["whisper-rs/vulkan"]"#
    );
    assert!(!feature("default").contains("gpu"));
    let workflows = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows");
    let mut seen = 0;
    for file in std::fs::read_dir(workflows).expect("the workflows folder") {
        let path = file.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        for word in ["gpu-vulkan", "all-features", "whisper-rs/vulkan"] {
            assert!(!text.contains(word), "{} names {word}", path.display());
        }
        seen += 1;
    }
    assert!(seen >= 3, "only {seen} workflow files");
}

#[test]
fn nothing_lives_in_src_bin() {
    // tauri-cli bundles every entry of src/bin/ that no [[bin]] entry
    // already names, whatever its features.
    let bin = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("bin");
    assert!(!bin.exists(), "{} must not exist", bin.display());
}
