//! The rule from a control group's path to a kind of caller: a pure
//! function, tested by table. From the parked who service's rule (T113),
//! without its "desktop" and "system app" classes, which any unsandboxed
//! process of the user can claim.

use crate::{refuse, Kind, Refused, Sandbox};

/// The cgroup v2 path in `/proc/PID/cgroup` (the `0::` line).
pub fn cgroup_path(text: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(text).ok()?;
    let path = text.lines().find_map(|l| l.strip_prefix("0::"))?.trim_end();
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

/// The app of a Flatpak scope, `app-flatpak-<id>-<n>.scope` (Flatpak does
/// not escape the id, which may hold '-': everything up to the last '-').
fn flatpak_app(seg: &str) -> Option<String> {
    let body = seg.strip_prefix("app-flatpak-")?.strip_suffix(".scope")?;
    let (id, n) = body.rsplit_once('-')?;
    (!n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()) && valid_app_id(id)).then(|| id.to_string())
}

fn slice_uid(seg: &str) -> Option<u32> {
    let n = seg.strip_prefix("user-")?.strip_suffix(".slice")?;
    if n.is_empty() || !n.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    n.parse().ok()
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
            // A scope with a Flatpak name anywhere makes it a sandbox: the
            // name can only take rights away, so a forged one costs nothing.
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
