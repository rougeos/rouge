//! What a unit is, and the app it belongs to, from its name. A unit's name
//! is whatever a person's program chose, so it is data: only an app's id,
//! parsed out of the names a launcher gives, goes to the journal.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    App,
    Container,
    Service,
    Scope,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Kind::App => "app",
            Kind::Container => "container",
            Kind::Service => "service",
            Kind::Scope => "scope",
        }
    }
}

/// The name of a .scope or .service that systemd would take: its own set of
/// characters, so that it needs no quoting anywhere.
pub fn is_unit(name: &str) -> bool {
    (name.ends_with(".scope") || name.ends_with(".service")) && is_plain(name)
}

/// The name of a .slice, by the same measure: it is part of a unit's path,
/// which is written into the list.
pub fn is_slice(name: &str) -> bool {
    name.ends_with(".slice") && is_plain(name)
}

fn is_plain(name: &str) -> bool {
    name.len() <= 255 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b":_.\\@-".contains(&b))
}

/// The app id in `app-<launcher>-<id>-<n>.scope`, `app-<launcher>-<id>@<n>.service`
/// and `app-<id>@<n>.service` (systemd's "Desktop Environments" page): an id
/// is a reverse domain name of at least three parts. Also in
/// `rouge-x11@<id>-<n>.service`, the X server of one start of an app
/// (os/docs/x11-apps.md), so that the question has one line for the app.
pub fn app_id(unit: &str) -> Option<String> {
    let stem = if let Some(start) = unit.strip_prefix("rouge-x11@") {
        start.strip_suffix(".service")?.rsplit_once('-')?.0
    } else {
        let rest = unit.strip_prefix("app-")?;
        match rest.strip_suffix(".scope") {
            Some(s) => s.rsplit_once('-')?.0,
            None => {
                let s = rest.strip_suffix(".service")?;
                s.split_once('@').map_or(s, |(a, _)| a)
            }
        }
    };
    // A `-` inside an id is written \x2d, so the last `-` ends the launcher.
    let id = stem.rsplit_once('-').map_or(stem, |(_, id)| id);
    let id = id.replace("\\x2d", "-");
    let parts: Vec<&str> = id.split('.').collect();
    let good = |p: &&str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    (parts.len() >= 3 && id.len() <= 255 && parts.iter().all(good)).then_some(id)
}

pub fn kind(unit: &str) -> Kind {
    if app_id(unit).is_some() {
        Kind::App
    } else if unit.starts_with("libpod-") {
        Kind::Container
    } else if unit.ends_with(".service") {
        Kind::Service
    } else {
        Kind::Scope
    }
}

/// How a unit is named in the journal: the app's id, or what kind of thing
/// it is. Never the unit's own name.
pub fn for_journal(unit: &str) -> String {
    app_id(unit).unwrap_or_else(|| format!("a {}", kind(unit).word()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_of_apps() {
        for (unit, id) in [
            ("app-flatpak-org.mozilla.firefox-123.scope", "org.mozilla.firefox"),
            ("app-rouge-com.rougeos.Files-7.scope", "com.rougeos.Files"),
            ("app-com.rougeos.Files@autostart.service", "com.rougeos.Files"),
            ("app-flatpak-com.example.my\\x2dapp-9.scope", "com.example.my-app"),
            ("rouge-x11@com.example.my\\x2dapp-9.service", "com.example.my-app"),
        ] {
            assert_eq!(app_id(unit).as_deref(), Some(id), "{unit}");
        }
    }

    #[test]
    fn a_name_that_is_not_an_apps_is_not_told() {
        for unit in ["report.pdf.scope", "My-Taxes.service", "app-x-tax.pdf-1.scope", "app-x-a..b-1.scope", "libpod-0123.scope", "rouge-x11@tax.pdf-1.service", "rouge-x11@org.example.A.service"] {
            assert_eq!(app_id(unit), None, "{unit}");
            assert!(for_journal(unit).starts_with("a "), "{unit}");
        }
        assert_eq!(kind("libpod-0123.scope"), Kind::Container);
    }

    #[test]
    fn units() {
        assert!(is_unit("app-flatpak-org.a.b-1.scope"));
        assert!(!is_unit("app.slice"));
        assert!(!is_unit("x y.service"));
        assert!(!is_unit("x\n.service"));
        assert!(!is_unit("x/y.scope"));
        assert!(is_slice("app-x.slice"));
        assert!(!is_slice("x\t1.slice"));
        assert!(!is_slice("x\n.slice"));
    }
}
