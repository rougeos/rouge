//! What is mounted where, as the kernel lists it.

fn unescape(s: &str) -> String {
    // mountinfo escapes space, tab, newline and backslash as \ooo.
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 4 <= b.len() {
            if let Ok(n) = u8::from_str_radix(&s[i + 1..i + 4], 8) {
                out.push(n);
                i += 4;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The mount points, in the order the kernel made them.
fn mounts() -> Vec<String> {
    let text = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    text.lines().filter_map(|l| l.split(' ').nth(4).map(unescape)).collect()
}

pub fn is_mounted(path: &str) -> bool {
    mounts().iter().any(|p| p == path)
}

/// Whether anything is mounted below `path` (not on it).
pub fn has_under(path: &str) -> bool {
    let pre = format!("{}/", path.trim_end_matches('/'));
    mounts().iter().any(|p| p.starts_with(&pre))
}

/// The names in the folder's top.
pub fn root_entries(home: &str) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(home)
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned())).collect())
        .unwrap_or_default();
    v.sort();
    v
}
