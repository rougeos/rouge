//! The one rule from a unit's name to an app, for the desktop's helper too. It reads nothing.

/// The longest app id.
pub const MAX_ID: usize = 255;

/// Whether `id` can be an app's: short enough, and without characters that would break a line or turn
/// the text around.
pub fn is_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= MAX_ID && !id.chars().any(is_taken_out)
}

pub(crate) fn is_taken_out(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// The app that a unit is named after: `app-ID.service`, `app-ID@ANY.service` or `app-ID-ANY.scope`,
/// each with or without a launcher's name before the id, as the compositor reads it. A `-` in a name
/// is written `\x2d`, so that one more is always between two names.
pub fn app_of(unit: &str) -> Option<String> {
    let (names, kind) = unit.strip_prefix("app-")?.rsplit_once('.')?;
    let names = match kind {
        "service" => names.split_once('@').map_or(names, |(names, _)| names),
        "scope" => names.rsplit_once('-')?.0,
        _ => return None,
    };
    unescaped(names.rsplit_once('-').map_or(names, |(_, id)| id), "\\x").filter(|id| is_id(id))
}

/// `text` with each byte that is written as `mark` and two digits put back.
fn unescaped(text: &str, mark: &str) -> Option<String> {
    let mut parts = text.split(mark);
    let mut out = parts.next()?.as_bytes().to_vec();
    for part in parts {
        out.push(u8::from_str_radix(part.get(..2)?, 16).ok()?);
        out.extend(&part.as_bytes()[2..]);
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_of_a_unit() {
        for (unit, app) in [
            ("app-org.example.Photos.service", "org.example.Photos"),
            ("app-org.example.Photos@1.service", "org.example.Photos"),
            ("app-vlc@1.service", "vlc"),
            (r"app-org.example.An\x2dApp@1.service", "org.example.An-App"),
            ("app-shell-org.example.Photos-12.scope", "org.example.Photos"),
            ("app-flatpak-org.example.Photos-12.scope", "org.example.Photos"),
            (r"app-caf\xc3\xa9@1.service", "caf\u{e9}"),
            // Whatever a launcher is called, the id is what follows the last name's `-`.
            ("app-desktop-shell-org.example.Photos-12.scope", "org.example.Photos"),
        ] {
            assert_eq!(app_of(unit).as_deref(), Some(app), "{unit}");
        }
        for unit in ["dbus.service", "app-.service", "app-org.example.Photos.scope", "app-org.example.Photos.slice", r"app-a\x0a@1.service", r"app-a\xff@1.service", r"app-a\x2"] {
            assert_eq!(app_of(unit), None, "{unit}");
        }
    }
}
