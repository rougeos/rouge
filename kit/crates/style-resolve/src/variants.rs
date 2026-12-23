//! Variants (`dark:`, `hover:`, `before:` …): which ones we map, their nesting order, and the
//! split of a class into its variants and its utility.

pub(crate) const VARIANTS: &[(&str, &str)] = &[
    ("dark", "dark"), ("inactive", "inactive"), ("translucent", "translucent"), ("sm", "sm"), ("md", "md"), ("lg", "lg"), ("xl", "xl"), ("2xl", "xxl"),
    ("disabled", "disabled"), ("aria-disabled", "disabled"), ("open", "open"), ("aria-expanded", "open"),
    ("checked", "checked"), ("aria-checked", "checked"), ("selected", "selected"), ("aria-selected", "selected"),
    ("highlighted", "highlighted"), ("invalid", "invalid"), ("aria-invalid", "invalid"),
    ("hover", "hover"), ("group-hover", "hover"), ("active", "press"), ("group-active", "group_press"), ("adjacent-active", "adjacent_press"), ("group-focus-visible", "group_focus_visible"), ("focus", "focus"), ("focus-visible", "focus_visible"),
    ("placeholder", "placeholder"), ("selection", "selection"),
];
/// Nesting order, outermost first (as in resolve.mjs).
pub(crate) fn rank(p: &str) -> u8 {
    match p {
        "dark" | "inactive" | "translucent" => 0,
        "sm" | "md" | "lg" | "xl" | "xxl" => 1,
        "open" | "checked" | "selected" | "highlighted" | "invalid" | "disabled" => 2,
        "placeholder" | "selection" => 4,
        _ => 3,
    }
}
/// Which part of a style lies over which where two apply at once, the lowest first: the core's own
/// order (`kit_core::style::Style::resolve`), with the interaction states, which the backend paints
/// over the rest, on top. A set of variants is a sum of these bits, and of two sets that apply the
/// larger number is the one on top (as in variants.mjs).
const LAYERS: &[&str] = &[
    "open", "checked", "selected", "highlighted", "invalid", "disabled", "sm", "md", "lg", "xl", "xxl", "translucent", "inactive", "dark",
    "hover", "press", "group_press", "adjacent_press", "group_focus_visible", "focus", "focus_visible", "placeholder", "selection",
];
/// A path's variants as a set.
pub(crate) fn layers_of(path: &[&str]) -> u32 {
    path.iter().filter_map(|p| LAYERS.iter().position(|l| l == p)).fold(0, |m, i| m | 1 << i)
}
/// The path of a set of variants, outermost first: one path for one set, however it was written.
pub(crate) fn path_of(layers: u32) -> Vec<&'static str> {
    let mut path: Vec<&str> = LAYERS.iter().enumerate().rev().filter(|(i, _)| layers & 1 << i != 0).map(|(_, p)| *p).collect();
    path.sort_by_key(|p| rank(p));
    path
}
/// Whether a style has a part for these variants together: two component states, or two
/// interaction states, have none.
pub(crate) fn has_part(path: &[&str]) -> bool {
    [2, 3].iter().all(|r| path.iter().filter(|p| rank(p) == *r).count() <= 1)
}
/// A text field's pseudo-element variants: the one property each may set, and where it goes.
pub(crate) fn pseudo(p: &str) -> Option<(&'static str, &'static str)> {
    match p {
        "placeholder" => Some(("color", "ph")),
        "selection" => Some(("fill", "sel")),
        _ => None,
    }
}
pub(crate) fn state_props(s: &str) -> Option<&'static [&'static str]> {
    match s {
        "hover" => Some(&["fill", "bc", "scale"]),
        "press" => Some(&["fill", "bc", "scale", "color", "off"]),
        "group_press" | "adjacent_press" => Some(&["fill", "bc"]),
        "group_focus_visible" => Some(&["ring"]),
        "focus" => Some(&["fill", "bc", "ring"]),
        "focus_visible" => Some(&["ring"]),
        _ => None,
    }
}
pub(crate) fn variant_error(v: &str) -> &'static str {
    if v == "focus-within" { "a descendant's focus is not available; style the focused element itself" }
    else if v.starts_with("peer") { "peer-* variants are not mapped; a neighbour's press is adjacent-active:" }
    else if v.starts_with("group-") { "only group-hover, group-active and group-focus-visible are mapped" }
    else if ["first", "last", "odd", "even", "only"].contains(&v) { "structural variants (first:, odd: ...) are not mapped; use the index in code" }
    else if ["before", "after", "marker", "file"].contains(&v) { "pseudo-elements" }
    else if ["motion-safe", "motion-reduce"].contains(&v) { "reduced motion is applied by the platform" }
    else if v == "starting" || v.starts_with("data-") { "enter and exit styles are our enter-* and exit-* classes" }
    else { "this variant is not mapped" }
}

/// `dark:hover:bg-[a:b]` -> (["dark", "hover"], "bg-[a:b]").
pub fn split_variants(cls: &str) -> (Vec<&str>, &str) {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0i32, 0);
    for (i, c) in cls.char_indices() {
        match c {
            '[' | '(' => depth += 1,
            ']' | ')' => depth -= 1,
            ':' if depth == 0 => {
                parts.push(&cls[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    (parts, &cls[start..])
}
