//! The shell's pieces from folders (README, "The shell's pieces from
//! folders"): one file `NAME.shell` a piece, `key = value` lines, read once
//! at start from the image's folder, then the machine's.

use std::{
    collections::BTreeMap,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
};

use crate::shell::ShellProc;

/// The default folders, lowest first; both root's.
pub const DEFAULT_FOLDERS: [&str; 2] = ["/usr/share/rouge/shell.d", "/etc/rouge/shell.d"];

const MAX_FILE: u64 = 4096;
const DEFAULT_ORDER: u32 = 500;
const MAX_ORDER: u32 = 999;

/// Whether a folder or file of the default folders may be trusted: owned
/// by root and writable by nobody else.
pub fn trusted(uid: u32, mode: u32) -> Result<(), &'static str> {
    if uid != 0 {
        return Err("not owned by root");
    }
    if mode & 0o022 != 0 {
        return Err("writable by others than root");
    }
    Ok(())
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// A piece's file, read: `None` if it removes the piece.
fn parse(path: &Path, strict: bool) -> Result<Option<(u32, Vec<String>)>, String> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("not a file".into());
    }
    if strict {
        trusted(meta.uid(), meta.mode())?;
    }
    if meta.len() > MAX_FILE {
        return Err(format!("larger than {MAX_FILE} bytes"));
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let text = String::from_utf8(bytes).map_err(|_| "not UTF-8".to_string())?;
    if text.trim().is_empty() {
        return Ok(None);
    }
    let (mut command, mut order) = (None, None);
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("line {}: not `key = value`", n + 1));
        };
        let (key, value) = (key.trim(), value.trim());
        let slot = match key {
            "command" => &mut command,
            "order" => &mut order,
            _ => return Err(format!("line {}: unknown key `{key}`", n + 1)),
        };
        if slot.is_some() {
            return Err(format!("line {}: `{key}` given twice", n + 1));
        }
        *slot = Some(value.to_string());
    }
    let command = command.ok_or("no `command`")?;
    let argv: Vec<String> = command.split_whitespace().map(str::to_string).collect();
    let program = argv.first().ok_or("an empty `command`")?;
    if !program.starts_with('/') {
        return Err(format!("the program `{program}` is not an absolute path"));
    }
    match std::fs::metadata(program) {
        Ok(m) if m.is_file() && m.permissions().mode() & 0o111 != 0 => {}
        Ok(_) => return Err(format!("the program `{program}` is not an executable file")),
        Err(e) => return Err(format!("the program `{program}`: {e}")),
    }
    let order = match order {
        None => DEFAULT_ORDER,
        Some(o) => match o.parse::<u32>() {
            Ok(o) if o <= MAX_ORDER => o,
            _ => return Err(format!("`order` must be 0 to {MAX_ORDER}, not `{o}`")),
        },
    };
    Ok(Some((order, argv)))
}

/// The pieces the folders declare, in the order they start. `strict`: the
/// default folders, whose folders and files must be root's.
pub fn read(folders: &[PathBuf], strict: bool) -> Vec<ShellProc> {
    // By name, the file of the latest folder that has one.
    let mut files: BTreeMap<String, PathBuf> = BTreeMap::new();
    for folder in folders {
        let meta = match std::fs::metadata(folder) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => {
                tracing::warn!("shell pieces folder {}: {e}; skipped", folder.display());
                continue;
            }
        };
        if strict && let Err(why) = trusted(meta.uid(), meta.mode()) {
            tracing::warn!("shell pieces folder {}: {why}; skipped", folder.display());
            continue;
        }
        let entries = match std::fs::read_dir(folder) {
            Ok(e) => e,
            Err(e) => {
                tracing::warn!("shell pieces folder {}: {e}; skipped", folder.display());
                continue;
            }
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".shell")) else {
                continue;
            };
            files.insert(name.to_string(), path);
        }
    }
    let mut pieces: Vec<(u32, String, Vec<String>)> = Vec::new();
    for (name, path) in files {
        if !valid_name(&name) {
            tracing::warn!("shell piece {}: the name must be letters, digits and `-`, at most 64; skipped", path.display());
            continue;
        }
        match parse(&path, strict) {
            Ok(Some((order, argv))) => pieces.push((order, name, argv)),
            Ok(None) => tracing::info!("shell piece `{name}` removed by {}", path.display()),
            Err(why) => tracing::warn!("shell piece {}: {why}; skipped", path.display()),
        }
    }
    pieces.sort();
    pieces.into_iter().map(|(_, name, argv)| ShellProc::piece(name, argv)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_root_owned_and_root_writable_is_trusted() {
        assert!(trusted(0, 0o100644).is_ok());
        assert!(trusted(0, 0o040755).is_ok());
        assert!(trusted(0, 0o100600).is_ok());
        assert_eq!(trusted(1000, 0o100644), Err("not owned by root"));
        assert_eq!(trusted(0, 0o100664), Err("writable by others than root"));
        assert_eq!(trusted(0, 0o100646), Err("writable by others than root"));
        assert_eq!(trusted(0, 0o041777), Err("writable by others than root"));
        assert_eq!(trusted(1000, 0o100600), Err("not owned by root"));
    }

    #[test]
    fn names() {
        assert!(valid_name("menu-bar"));
        assert!(valid_name("background2"));
        assert!(!valid_name(""));
        assert!(!valid_name("a b"));
        assert!(!valid_name("a.b"));
        assert!(!valid_name(&"a".repeat(65)));
    }
}
