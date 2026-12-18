//! Variants this resolver maps that the conformance list alone does not explain.
use kit_style_resolve::Resolver;

/// `adjacent-active:`: a neighbour group's press, the fill and the border only, into the core's
/// `adjacent_press` state; `peer-*` stays an error that points at it.
#[test]
fn adjacent_active() {
    let r = Resolver::new(None);
    let (s, issues) = r.resolve(&["bg-black", "adjacent-active:bg-transparent", "dark:adjacent-active:border-white"]);
    assert!(issues.is_empty(), "{issues:?}");
    assert_eq!(s["fill"], "#000000ff");
    assert_eq!(s["adjacent_press"]["fill"], "#00000000");
    assert_eq!(s["dark"]["adjacent_press"]["bc"], "#ffffffff");
    assert!(s.get("group_press").is_none());
    let style: kit_core::style::Style = serde_json::from_value(s).expect("the core reads it");
    assert!(style.adjacent_press.as_ref().is_some_and(|a| a.fill.is_some()));

    let (_, issues) = r.resolve(&["adjacent-active:text-white"]);
    assert_eq!(issues.len(), 1, "only the fill and the border may be set: {issues:?}");
    let (_, issues) = r.resolve(&["peer-active:bg-black"]);
    assert!(issues.iter().any(|i| i.message.contains("adjacent-active:")), "{issues:?}");
}
