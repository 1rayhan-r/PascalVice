//! `MAP.md` against the tree: what it names exists, and what it should name is in it.

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The path at the start of each list line: "- `path`: ...".
fn entries(map: &str) -> Vec<&str> {
    map.lines()
        .filter_map(|line| line.strip_prefix("- `")?.split('`').next())
        .collect()
}

fn names(dir: &str, wanted: impl Fn(&Path) -> bool) -> Vec<String> {
    let folder = root().join(dir);
    std::fs::read_dir(&folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| wanted(path))
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn every_path_in_the_map_exists() {
    let map = std::fs::read_to_string(root().join("MAP.md")).unwrap();
    let missing: Vec<_> = entries(&map)
        .into_iter()
        .filter(|path| !root().join(path).exists())
        .collect();
    assert!(
        missing.is_empty(),
        "MAP.md names what is not there: {missing:?}"
    );
}

#[test]
fn the_map_names_every_part_of_the_tree() {
    let map = std::fs::read_to_string(root().join("MAP.md")).unwrap();
    let entries = entries(&map);
    let mut expected = Vec::new();
    for dir in ["apps", "crates", "tools", "third-party"] {
        expected.extend(
            names(dir, Path::is_dir)
                .into_iter()
                .map(|name| format!("{dir}/{name}/")),
        );
    }
    let is_text = |path: &Path| path.extension().is_some_and(|e| e == "md" || e == "txt");
    expected.extend(
        names("docs", is_text)
            .into_iter()
            .map(|name| format!("docs/{name}")),
    );
    expected.extend(
        names("", is_text)
            .into_iter()
            .filter(|name| name != "MAP.md"),
    );
    let missing: Vec<_> = expected
        .iter()
        .filter(|path| !entries.contains(&path.as_str()))
        .collect();
    assert!(missing.is_empty(), "add to MAP.md: {missing:?}");
}
