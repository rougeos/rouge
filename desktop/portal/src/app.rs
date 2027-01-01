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
    let (id, _) = unit.strip_prefix("app-flatpak-")?.strip_suffix(".scope")?.rsplit_once('-')?;
    named(id)
}

/// The app of `app-ID.service` or `app-ID@N.service`, the units of an app of ours that runs in no
/// sandbox (kit_core::launch, `unit_name` and `start_unit_name`).
pub fn of_unit(unit: &str) -> Option<String> {
    let name = unit.strip_prefix("app-")?.strip_suffix(".service")?;
    let (id, number) = name.split_once('@').map_or((name, None), |(id, number)| (id, Some(number)));
    let is_start = number.is_none_or(|number| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()));
    is_start.then(|| named(id)).flatten()
}

fn named(escaped: &str) -> Option<String> {
    let id = escaped.replace("\\x2d", "-");
    is_app_id(&id).then_some(id)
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
}
