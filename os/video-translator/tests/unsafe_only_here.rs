//! Unsafe code stays in src/border: the rest reads what strangers wrote.
use std::path::{Path, PathBuf};

fn sources(folder: &Path, into: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, into);
        } else if path.extension().is_some_and(|it| it == "rs") {
            into.push(path);
        }
    }
}

#[test]
fn unsafe_code_is_in_the_border_only() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    assert!(files.len() > 5, "the sources were not found");
    for file in files {
        let name = file.strip_prefix(&root).unwrap().to_str().unwrap().to_owned();
        if name.starts_with("border/") {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap();
        let code = text.lines().filter(|line| !line.trim_start().starts_with("//"));
        let found = code
            .filter(|line| line.replace("unsafe_code", "").contains("unsafe"))
            .count();
        assert_eq!(found, 0, "{name} has unsafe code");
        // lib.rs lets the border have it; nothing else may let anything.
        let allowed = text.matches("allow(unsafe_code)").count();
        assert_eq!(allowed, (name == "lib.rs") as usize, "{name} allows unsafe code");
        if name.starts_with("formats/") || name == "bits.rs" || name == "recording.rs" {
            assert!(
                text.contains("#![forbid(unsafe_code)]"),
                "{name} does not forbid unsafe code"
            );
        }
    }
}
