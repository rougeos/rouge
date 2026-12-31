//! The ids kept for the image's own apps (T527): nothing under one of them is
//! installed from any source. The list is the image's, and Flatpak holds to
//! it too; here it is read so that the App Store can say so before it is
//! tried. Whether the file is root's cannot be seen from inside the service's
//! unit, and Flatpak checks that at each install.

use crate::wire::Or;
use std::io::ErrorKind;
use std::path::Path;

pub const LIST: &str = rouge_peer::RESERVED_IDS;
pub use rouge_peer::{is_under, reserved_ids as names};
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
