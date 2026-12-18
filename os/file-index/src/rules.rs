//! What is left out of the index (spec 33 section 2.2; D175).
//!
//! Hidden names (a name that starts with a dot) are always left out, with
//! everything below a hidden folder: that is not a rule, it is the index's
//! definition. The rules file adds what is known to hold nothing a person
//! looks for. One rule a line; `#` starts a comment:
//!
//! ```text
//! folder NAME          a folder of exactly this name, anywhere
//! folder-glob PATTERN  a folder whose name matches (`*` any run, `?` one byte)
//! file-glob PATTERN    a file whose name matches
//! marker NAME          a folder that holds an entry of this name
//!                      (CACHEDIR.TAG, pyvenv.cfg)
//! ```
//!
//! A folder that is left out is left out with all it holds, itself included.
//! An unknown kind of rule is an error, so that a typo is not silently a
//! rule that matches nothing.

pub const DEFAULT_PATH: &str = "/usr/share/rouge/file-index/rules";

#[derive(Debug, Default, Clone)]
pub struct Rules {
    folders: Vec<Vec<u8>>,
    folder_globs: Vec<Vec<u8>>,
    file_globs: Vec<Vec<u8>>,
    markers: Vec<Vec<u8>>,
}

impl Rules {
    pub fn parse(text: &str) -> Result<Rules, String> {
        let mut r = Rules::default();
        for (n, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let (kind, arg) = line.split_once(char::is_whitespace).ok_or(format!("line {}: a rule needs a value", n + 1))?;
            let arg = arg.trim().as_bytes().to_vec();
            if arg.is_empty() || arg.contains(&b'/') {
                return Err(format!("line {}: a value is one name, without '/'", n + 1));
            }
            match kind {
                "folder" => r.folders.push(arg),
                "folder-glob" => r.folder_globs.push(arg),
                "file-glob" => r.file_globs.push(arg),
                "marker" => r.markers.push(arg),
                _ => return Err(format!("line {}: unknown rule {kind:?}", n + 1)),
            }
        }
        Ok(r)
    }

    pub fn load(path: &str) -> Result<Rules, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        Rules::parse(&text).map_err(|e| format!("{path}: {e}"))
    }

    /// Whether an entry of a folder's listing is left out by its own name.
    pub fn leaves_out(&self, name: &[u8], dir: bool) -> bool {
        if name.first() == Some(&b'.') {
            return true;
        }
        if dir {
            self.folders.iter().any(|f| f == name) || self.folder_globs.iter().any(|g| glob(g, name))
        } else {
            self.file_globs.iter().any(|g| glob(g, name))
        }
    }

    /// Whether a folder whose listing holds `name` is left out.
    pub fn is_marker(&self, name: &[u8]) -> bool {
        self.markers.iter().any(|m| m == name)
    }
}

/// `*` matches any run of bytes, `?` one byte; nothing else is special.
pub fn glob(p: &[u8], s: &[u8]) -> bool {
    let (mut pi, mut si) = (0, 0);
    let (mut star, mut mark) = (None, 0);
    while si < s.len() {
        if pi < p.len() && (p[pi] == b'?' || p[pi] == s[si]) {
            pi += 1;
            si += 1;
        } else if pi < p.len() && p[pi] == b'*' {
            star = Some(pi);
            mark = si;
            pi += 1;
        } else if let Some(sp) = star {
            pi = sp + 1;
            mark += 1;
            si = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs() {
        assert!(glob(b"*.pyc", b"a.pyc"));
        assert!(glob(b"*.pyc", b".pyc"));
        assert!(!glob(b"*.pyc", b"a.pyc.txt"));
        assert!(glob(b"*~", b"notes.txt~"));
        assert!(glob(b"a?c*", b"abcdef"));
        assert!(!glob(b"a?c", b"ac"));
        assert!(glob(b"*.egg-info", b"pkg.egg-info"));
    }

    #[test]
    fn hidden_names_are_always_out_and_rules_add_to_them() {
        let r = Rules::parse("# c\nfolder node_modules\nfolder-glob *.egg-info\nfile-glob *.pyc # bytecode\nmarker CACHEDIR.TAG\n").unwrap();
        assert!(r.leaves_out(b".git", true));
        assert!(r.leaves_out(b".bashrc", false));
        assert!(r.leaves_out(b"node_modules", true));
        assert!(!r.leaves_out(b"node_modules", false));
        assert!(!r.leaves_out(b"Node_Modules", true));
        assert!(r.leaves_out(b"x.egg-info", true));
        assert!(r.leaves_out(b"m.pyc", false));
        assert!(!r.leaves_out(b"report.pdf", false));
        assert!(r.is_marker(b"CACHEDIR.TAG"));
        assert!(!r.is_marker(b"cachedir.tag"));
    }

    #[test]
    fn a_bad_rule_is_an_error() {
        assert!(Rules::parse("folders node_modules").is_err());
        assert!(Rules::parse("folder").is_err());
        assert!(Rules::parse("folder a/b").is_err());
    }

    #[test]
    fn the_shipped_rules_parse() {
        let text = include_str!("../rules");
        let r = Rules::parse(text).unwrap();
        assert!(r.leaves_out(b"node_modules", true));
        assert!(r.is_marker(b"CACHEDIR.TAG"));
    }
}
