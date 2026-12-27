//! What names an app.

/// The longest id, in bytes.
const LONGEST: usize = 255;

/// An app's id, as the compositor takes it: elements of letters, digits, `_` and `-`, two at the
/// least, with a dot between them.
pub fn is_app_id(id: &str) -> bool {
    let is_element = |element: &str| !element.is_empty() && element.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-');
    id.len() <= LONGEST && id.contains('.') && id.split('.').all(is_element)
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
