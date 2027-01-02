//! What names an app.

/// The longest id, in bytes.
const LONGEST: usize = 255;

/// An app's id, as the compositor takes it: elements of letters, digits, `_` and `-`, two at the
/// least, with a dot between them.
pub fn is_app_id(id: &str) -> bool {
    let is_element = |element: &str| !element.is_empty() && element.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-');
    id.len() <= LONGEST && id.contains('.') && id.split('.').all(is_element)
}

/// The app of `app-flatpak-ID-N.scope`, the control group that Flatpak puts each start of an app in.
/// A `-` in an id is written `\x2d`.
pub fn of_scope(unit: &str) -> Option<String> {
    let (id, number) = unit.strip_prefix("app-flatpak-")?.strip_suffix(".scope")?.rsplit_once('-')?;
    let is_start = !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
    is_start.then(|| named(id)).flatten()
}

/// The app of `app-ID.service` or `app-ID@N.service`, the units of an app of ours that runs in no
/// sandbox (kit_core::launch, `unit_name` and `start_unit_name`).
pub fn of_unit(unit: &str) -> Option<String> {
    let name = unit.strip_prefix("app-")?.strip_suffix(".service")?;
    let (id, number) = name.split_once('@').map_or((name, None), |(id, number)| (id, Some(number)));
    let is_start = number.is_none_or(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()));
    is_start.then(|| named(id)).flatten()
}

/// The id as a unit's name writes it. A plain `-` there parts other things, so it is of no id
/// (Flatpak and our launcher both write an id's own as `\x2d`).
fn named(escaped: &str) -> Option<String> {
    let id = escaped.replace("\\x2d", "-");
    (!escaped.contains('-') && is_app_id(&id)).then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_is_named_as_the_compositor_takes_it() {
        for id in ["org.example.Film", "a.b", "org.example.An-App_2"] {
            assert!(is_app_id(id), "{id}");
        }
        for id in ["", "Film", ".", "a.", ".a", "a..b", "a.b/c", "a.b c", "a.b\n", "a.é", &format!("a.{}", "b".repeat(254))] {
            assert!(!is_app_id(id), "{id}");
        }
    }

    #[test]
    fn a_unit_or_a_scope_with_a_plain_hyphen_in_its_id_names_no_app() {
        assert_eq!(of_unit(r"app-org.example.my\x2dapp.service").as_deref(), Some("org.example.my-app"));
        assert_eq!(of_scope(r"app-flatpak-org.example.Two\x2dWords-1317544038.scope").as_deref(), Some("org.example.Two-Words"));
        // (`app-LAUNCHER-ID.service`, as other desktops write them.)
        assert_eq!(of_unit("app-gnome-org.example.Tool.service"), None);
        for scope in ["app-flatpak-org.example.Two-Words-7.scope", "app-flatpak-org.example.Film-.scope", "app-flatpak-org.example.Film-x.scope"] {
            assert_eq!(of_scope(scope), None, "{scope}");
        }
    }
}
