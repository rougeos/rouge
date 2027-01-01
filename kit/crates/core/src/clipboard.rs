//! What goes through the clipboard as files (T3076; docs/protocol.md, `copy` and `readClipboard`):
//! the checks of what an app copies, and the reading of a `text/uri-list` that any program put there.
//! Nothing here opens a file.

use std::path::Path;

/// The names of the files of one copy together, in bytes, at most. More is refused, never cut.
pub const MAX_NAMES: usize = 1 << 20;
/// The text of one copy, or of one read, at most.
pub const MAX_TEXT: usize = 1 << 20;
/// A `text/uri-list` as it comes, at most: names of `MAX_NAMES` bytes written with every byte as
/// `%XX`, each on a line of its own, are less than this.
pub const MAX_LIST: usize = 8 << 20;
/// The kind of a list of files.
pub const URI_LIST: &str = "text/uri-list";
/// The kinds that are plain text, the one to ask for first.
pub const TEXT_KINDS: [&str; 5] = ["text/plain;charset=utf-8", "text/plain", "UTF8_STRING", "STRING", "TEXT"];

/// Why a list, a text or a copy is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The names of the files are more than [`MAX_NAMES`].
    ManyFiles,
    /// The text is more than [`MAX_TEXT`].
    LongText,
    /// A file of the list has a name that is not text, which a caller of strings cannot be given.
    NotText,
    /// A copied path is not a whole one from the root, or holds a NUL.
    NotAPath,
}

impl Refused {
    /// The word an app tells this refusal by (`readClipboard`'s `error`).
    pub fn reason(self) -> &'static str {
        match self {
            Refused::ManyFiles | Refused::LongText => "tooLarge",
            Refused::NotText => "unreadableName",
            // (Of a copy alone: a read never meets it.)
            Refused::NotAPath => "notAPath",
        }
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Refused::ManyFiles => "the names of the files are more than 1 MiB",
            Refused::LongText => "the text is more than 1 MiB",
            Refused::NotText => "a file's name is not text",
            Refused::NotAPath => "a file's path must be absolute and hold no NUL",
        })
    }
}

/// Whether the clipboard's `kinds` hold a list of files.
pub fn has_files(kinds: &[String]) -> bool {
    kinds.iter().any(|k| k.eq_ignore_ascii_case(URI_LIST))
}

/// The kind of `kinds` to read as plain text, if any is.
pub fn text_kind(kinds: &[String]) -> Option<&str> {
    TEXT_KINDS.iter().find_map(|want| kinds.iter().find(|k| k.eq_ignore_ascii_case(want))).map(String::as_str)
}

/// A copy of `files`, checked: each a whole path from the root, and with `text` within the bounds.
/// The answer is the text that goes beside the list: `text`, or the files' names, a line each.
pub fn copy_text(files: &[String], text: Option<String>) -> Result<String, Refused> {
    if files.iter().any(|f| !f.starts_with('/') || f.contains('\0')) {
        return Err(Refused::NotAPath);
    }
    if files.iter().map(String::len).sum::<usize>() > MAX_NAMES {
        return Err(Refused::ManyFiles);
    }
    let text = text.unwrap_or_else(|| {
        let name = |f: &String| Path::new(f).file_name().and_then(|n| n.to_str()).unwrap_or(f).to_string();
        files.iter().map(name).collect::<Vec<_>>().join("\n")
    });
    if text.len() > MAX_TEXT {
        return Err(Refused::LongText);
    }
    Ok(text)
}

/// The local files of a `text/uri-list` (RFC 2483), in their order. A line that is not a `file:` URI
/// of this machine with a whole path, written as a URI writes one, is left out.
pub fn files_of(list: &[u8]) -> Result<Vec<String>, Refused> {
    if list.len() > MAX_LIST {
        return Err(Refused::ManyFiles);
    }
    // (Some programs end what they send with NULs.)
    let end = list.iter().rposition(|&b| b != 0).map_or(0, |at| at + 1);
    let mut files = Vec::new();
    let mut names = 0;
    for line in list[..end].split(|&b| b == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let Some(path) = path_of(line) else { continue };
        names += path.len();
        if names > MAX_NAMES {
            return Err(Refused::ManyFiles);
        }
        files.push(String::from_utf8(path).map_err(|_| Refused::NotText)?);
    }
    Ok(files)
}

/// The bytes of the path that one line names, if it names a local file.
fn path_of(line: &[u8]) -> Option<Vec<u8>> {
    let (scheme, rest) = line.split_at_checked(7)?;
    if !scheme.eq_ignore_ascii_case(b"file://") {
        return None;
    }
    let (host, path) = rest.split_at(rest.iter().position(|&b| b == b'/')?);
    if !host.is_empty() && !host.eq_ignore_ascii_case(b"localhost") {
        return None;
    }
    let mut out = Vec::with_capacity(path.len());
    let mut bytes = path.iter().copied();
    while let Some(b) = bytes.next() {
        match b {
            // A query or a fragment: a name writes these as `%3F` and `%23`.
            b'?' | b'#' | 0 => return None,
            b'%' => {
                let mut digit = || (bytes.next()? as char).to_digit(16);
                let byte = (digit()? * 16 + digit()?) as u8;
                // No name holds a NUL or a slash.
                if byte == 0 || byte == b'/' {
                    return None;
                }
                out.push(byte);
            }
            _ => out.push(b),
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(list: &str) -> Vec<String> {
        files_of(list.as_bytes()).unwrap()
    }

    #[test]
    fn local_files_in_their_order() {
        assert_eq!(
            files("# comment\r\nfile:///a/b%20c\r\nFILE://localhost/d\nfile:///%C3%A9%25%23%3F\r\n"),
            ["/a/b c", "/d", "/é%#?"]
        );
        assert_eq!(files("file:///a\0\0"), ["/a"]);
    }

    #[test]
    fn what_is_no_local_file_is_left_out() {
        for line in [
            "https://example.org/a", "file://other/a", "file:/a", "file:a", "file://", "file://localhost",
            "/a", "file:///a%", "file:///a%2", "file:///a%zz", "file:///a%00b", "file:///a%2Fb", "file:///a?x",
            "file:///a#x", "file:///a\0b", " file:///a", "",
        ] {
            assert_eq!(files(&format!("{line}\r\nfile:///ok\r\n")), ["/ok"], "{line:?}");
        }
    }

    #[test]
    fn a_name_that_is_not_text_is_said() {
        assert_eq!(files_of(b"file:///a%FF"), Err(Refused::NotText));
        assert_eq!(files_of(b"file:///a\xff"), Err(Refused::NotText));
    }

    #[test]
    fn more_than_the_bounds_is_refused_and_never_cut() {
        let line = format!("file:///{}\r\n", "a".repeat(1023));
        assert_eq!(files_of(line.repeat(1024).as_bytes()).unwrap().len(), 1024);
        assert_eq!(files_of(line.repeat(1025).as_bytes()), Err(Refused::ManyFiles));
        assert_eq!(files_of(&vec![b'#'; MAX_LIST + 1]), Err(Refused::ManyFiles));
    }

    #[test]
    fn a_copy_takes_whole_paths_and_names_them() {
        let list = ["/a/b".to_string(), "/c".to_string()];
        assert_eq!(copy_text(&list, None).unwrap(), "b\nc");
        assert_eq!(copy_text(&list, Some("t".into())).unwrap(), "t");
        for path in ["a", "", "/a\0"] {
            assert_eq!(copy_text(&[path.to_string()], None), Err(Refused::NotAPath));
        }
        assert_eq!(copy_text(&[format!("/{}", "a".repeat(MAX_NAMES))], None), Err(Refused::ManyFiles));
        assert_eq!(copy_text(&list, Some("a".repeat(MAX_TEXT + 1))), Err(Refused::LongText));
        assert_eq!(copy_text(&list, Some("a".repeat(MAX_TEXT))).unwrap().len(), MAX_TEXT);
    }

    #[test]
    fn the_kinds() {
        let kinds: Vec<String> = ["TEXT", "text/plain", "Text/URI-List"].map(String::from).to_vec();
        assert!(has_files(&kinds));
        assert_eq!(text_kind(&kinds), Some("text/plain"));
        assert_eq!(text_kind(&["image/png".to_string()]), None);
    }
}
