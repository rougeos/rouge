//! The rule from a control group's path to a kind of caller: a pure
//! function, tested by table. From the parked who service's rule (T113),
//! without its "desktop" and "system app" classes, which any unsandboxed
//! process of the user can claim.

use crate::{refuse, Kind, Refused, Sandbox};

/// The cgroup v2 path in `/proc/PID/cgroup` (the `0::` line).
pub fn cgroup_path(text: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(text).ok()?;
    // One line: the text up to its newline, nothing else taken off (a group's
    // name may end in a space; the inode check would refuse it, but the
    // path should be the kernel's).
    let path = text.split('\n').find_map(|l| l.strip_prefix("0::"))?;
    let ok = path.starts_with('/')
        && path.len() < crate::CGROUP_MAX
        && !path.split('/').any(|s| s == "." || s == "..")
        && !path.contains('\0');
    ok.then_some(path)
}

/// An application id as Flatpak allows it: dot-separated elements of
/// `[A-Za-z0-9_-]`, at least two, none empty, at most 255 bytes.
pub fn valid_app_id(id: &str) -> bool {
    id.len() <= 255
        && id.split('.').count() >= 2
        && id.split('.').all(|e| !e.is_empty() && e.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-'))
}

/// The app of a Flatpak scope, `app-flatpak-<id>-<n>.scope`. Flatpak
/// escapes the id as a unit name: a '-' in it is written `\x2d` (seen on our
/// image, T213: `app-flatpak-org.rouge.Test.Hy\x2dPhen-1208778736.scope`), so
/// the id ends at the last '-'. Escapes are decoded (two lower-case hex
/// digits, as systemd writes them); the decoded id must be a valid one.
fn flatpak_app(seg: &str) -> Option<String> {
    let body = seg.strip_prefix("app-flatpak-")?.strip_suffix(".scope")?;
    let (id, n) = body.rsplit_once('-')?;
    let id = unescape(id)?;
    (!n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()) && valid_app_id(&id)).then_some(id)
}

/// A unit name's `\xHH` escapes decoded; None for a malformed one.
fn unescape(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' {
            let hex = b.get(i + 1..i + 4)?;
            let lower = |c: u8| c.is_ascii_digit() || (b'a'..=b'f').contains(&c);
            if hex[0] != b'x' || !lower(hex[1]) || !lower(hex[2]) {
                return None;
            }
            out.push(u8::from_str_radix(std::str::from_utf8(&hex[1..]).ok()?, 16).ok()?);
            i += 4;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Whether a process with this mount list (`/proc/PID/mountinfo`) is in a
/// Flatpak sandbox: Flatpak binds a file of its own over `/.flatpak-info`,
/// for every app and every sub-sandbox, and an app can neither mount nor
/// unmount. Only the mount point says so (the fifth field, whole): a mount's
/// root and source can hold any text. None for a list that is not a whole
/// one: empty (the process has ended), cut short, or with a line that is
/// not a mount's.
pub fn has_flatpak_mark(list: &[u8]) -> Option<bool> {
    let list = list.strip_suffix(b"\n")?;
    let mut found = false;
    for line in list.split(|b| *b == b'\n') {
        let mut fields = line.split(|b| *b == b' ');
        found |= unescape_octal(fields.nth(4)?)? == b"/.flatpak-info";
        // The mount's options, then some or no tags, then a lone dash.
        fields.next()?;
        fields.find(|f| f == b"-")?;
    }
    Some(found)
}

/// The mount's number in a descriptor's `/proc/self/fdinfo`.
pub fn mount_of(fdinfo: &[u8]) -> Option<&[u8]> {
    fdinfo.split(|b| *b == b'\n').find_map(|l| l.strip_prefix(b"mnt_id:\t"))
}

/// The filesystem's type in the line of the mount `id` of a mount list.
pub fn mount_type<'a>(list: &'a [u8], id: &[u8]) -> Option<&'a [u8]> {
    list.split(|b| *b == b'\n').find_map(|line| {
        let mut fields = line.split(|b| *b == b' ');
        if fields.next()? != id {
            return None;
        }
        fields.find(|f| *f == b"-")?;
        fields.next()
    })
}

/// A mount list's `\ooo` escapes (a space, a tab, a newline, a backslash)
/// decoded; None for a malformed one.
fn unescape_octal(field: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(field.len());
    let mut rest = field;
    while let Some((&b, after)) = rest.split_first() {
        rest = after;
        if b != b'\\' {
            out.push(b);
            continue;
        }
        let digits = rest.get(..3)?;
        if !digits.iter().all(|d| (b'0'..=b'7').contains(d)) {
            return None;
        }
        let n = digits.iter().fold(0u32, |n, d| n * 8 + u32::from(d - b'0'));
        out.push(u8::try_from(n).ok()?);
        rest = &rest[3..];
    }
    Some(out)
}

fn slice_uid(seg: &str) -> Option<u32> {
    let n = seg.strip_prefix("user-")?.strip_suffix(".slice")?;
    if n.is_empty() || !n.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    n.parse().ok()
}

/// Another program's words or a person's, fit to be shown in a line of ours: no
/// control character, none that turns the direction of writing, and `most`
/// characters.
pub fn clean(s: &str, most: usize) -> String {
    let turns = |c: char| matches!(c, '\u{200E}' | '\u{200F}' | '\u{061C}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{2028}' | '\u{2029}');
    let shown = s.chars().map(|c| if c.is_control() { ' ' } else { c }).filter(|c| !turns(*c));
    let s: String = shown.skip_while(|c| c.is_whitespace()).take(most).collect();
    s.trim_end().into()
}

/// The kind of a caller of user ID `uid` whose control group is `path`.
pub fn classify(path: &str, uid: u32) -> Result<Kind, Refused> {
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if segs.iter().any(|s| *s == "machine.slice") {
        return Err(refuse("a virtual machine or a container"));
    }
    match segs.first().copied() {
        Some("user.slice") => {
            let owner = segs.get(1).and_then(|s| slice_uid(s)).ok_or_else(|| refuse("a user slice with no user"))?;
            // A scope with a Flatpak name anywhere makes it a sandbox: here the
            // name can only take rights away. Who shows or takes it as the
            // app's own says what a forged one is worth (accounts, reauth.rs).
            if let Some(seg) = segs.iter().find(|s| s.starts_with("app-flatpak-")) {
                let app_id = flatpak_app(seg).ok_or_else(|| refuse("a Flatpak scope with no valid app id"))?;
                if owner != uid {
                    return Err(refuse("a sandbox of another user"));
                }
                return Ok(Kind::User { sandbox: Sandbox::Flatpak { app_id } });
            }
            if uid == 0 {
                return Ok(Kind::Root);
            }
            if owner != uid {
                return Err(refuse("a process in another user's slice"));
            }
            Ok(Kind::User { sandbox: Sandbox::None })
        }
        Some("system.slice") => {
            if uid == 0 {
                return Ok(Kind::Root);
            }
            let unit = segs[1..].iter().find(|s| !s.ends_with(".slice")).ok_or_else(|| refuse("a system slice with no unit"))?;
            Ok(Kind::System { unit: unit.to_string() })
        }
        Some("init.scope") if segs.len() == 1 && uid == 0 => Ok(Kind::Root),
        _ => Err(refuse("a control group no rule knows")),
    }
}
