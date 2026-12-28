//! The ids kept for the image's own apps (T527): nothing under one of them is
//! installed from any source. The list is the image's, and Flatpak holds to
//! it too; here it is read so that the App Store can say so before it is
//! tried. Whether the file is root's cannot be seen from inside the service's
//! unit, and Flatpak checks that at each install.

use crate::wire::Or;
use std::io::ErrorKind;
use std::path::Path;

pub const LIST: &str = "/usr/share/rouge/flatpak/reserved-ids";
const HEADER: &str = "rouge-reserved-ids 1";
/// The rule of an image without the list.
const BEFORE: &str = "com.rougeos.";

/// Whether an id is kept. `is_ours`: the source is one of ours. Not known when
/// the list is there and has a fault: Flatpak then refuses every install.
pub fn is_kept(list: &Path, id: &str, is_ours: bool) -> Or<bool> {
    // It goes when T527 is in the image.
    if matches!(std::fs::symlink_metadata(list), Err(e) if e.kind() == ErrorKind::NotFound) {
        return Ok(id.starts_with(BEFORE) && !is_ours);
    }
    let names = names(list).ok_or_else(|| {
        rouge_peer::log!("rouge-apps: the list of the ids kept for the system cannot be read");
        "not-known"
    })?;
    Ok(is_under(id, &names))
}

/// A name stands for itself and for every name under it.
pub fn is_under(id: &str, names: &[String]) -> bool {
    names.iter().any(|n| id.strip_prefix(n.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with('.')))
}

/// The names of the list. None: it cannot be read.
pub fn names(list: &Path) -> Option<Vec<String>> {
    read(list, HEADER)
}

/// The names of a list of the image's, one a line after its header. None for one
/// that is not there or has a fault.
pub fn read(list: &Path, header: &str) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(list).ok()?;
    let mut lines = text.lines();
    if lines.next() != Some(header) {
        return None;
    }
    let names: Vec<String> = lines.filter(|l| !l.is_empty() && !l.starts_with('#')).map(String::from).collect();
    let is_name = |n: &String| n.contains('.') && n.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')));
    (!names.is_empty() && names.iter().all(is_name)).then_some(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_stands_for_what_is_under_it() {
        let file = std::env::temp_dir().join(format!("rouge-apps-reserved-{}", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let kept = |id: &str, is_ours| is_kept(&file, id, is_ours);
        assert_eq!((kept("com.rougeos.Files", false), kept("com.rougeos.Files", true), kept("org.example.X", false)), (Ok(true), Ok(false), Ok(false)), "no list");
        std::fs::write(&file, "rouge-reserved-ids 1\n# x\n\ncom.rougeos\n").unwrap();
        for (id, is) in [("com.rougeos.Files", true), ("com.rougeos.a.b", true), ("com.rougeosx.Files", false), ("org.com.rougeos", false), ("COM.rougeos.Files", false)] {
            assert_eq!((kept(id, false), kept(id, true)), (Ok(is), Ok(is)), "{id}");
        }
        for fault in ["", "rouge-reserved-ids 2\ncom.rougeos\n", "rouge-reserved-ids 1\n# none\n", "rouge-reserved-ids 1\ncom.rougeos\nx y.z\n", "rouge-reserved-ids 1\ncom..x\n"] {
            std::fs::write(&file, fault).unwrap();
            assert_eq!(kept("org.example.X", false), Err("not-known"), "{fault:?}");
        }
        std::fs::remove_file(&file).unwrap();
    }
}
