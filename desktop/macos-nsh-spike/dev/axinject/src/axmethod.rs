//! A second walk, through the method-based NSAccessibility protocol only (`accessibilityChildren`,
//! `isAccessibilityElement`, `accessibilityRole`, ...), the way NSH's own macOS accessibility
//! tests walk its views (`crates/nsh-platform-macos/tests/accessibility.rs`).
//!
//! Why two walks: NSH sets every view's accessibility through AppKit's setters
//! (`setAccessibilityRole:` and so on), but its view class also overrides the older
//! attribute-based methods (`accessibilityAttributeNames`, `accessibilityAttributeValue:`, for
//! its `AXInvalid` attribute). Read through the attribute API, which the Rune job's walker
//! (`axdump.rs`) uses first, NSH's views answer role `AXUnknown` and ignored; read through the
//! methods they answer their real roles. Which of the two AppKit's accessibility server hands to
//! VoiceOver can only be settled from outside the process (the external walker, or VoiceOver),
//! which needs the window on the active Space.
//!
//! The output uses the same outline format as `axdump::outline`.

use objc2::{msg_send, rc::Retained, runtime::{AnyObject, Bool}, sel};
use objc2_foundation::NSArray;
use serde_json::{Map, Value, json};

use crate::axdump;

fn is_element(obj: &AnyObject) -> bool {
    axdump::guarded(|| {
        let b: Bool = unsafe { msg_send![obj, isAccessibilityElement] };
        b.as_bool()
    })
    .unwrap_or(false)
}

fn kids(obj: &AnyObject) -> Vec<Retained<AnyObject>> {
    let v: Option<Retained<NSArray<AnyObject>>> = axdump::guarded(|| unsafe { msg_send![obj, accessibilityChildren] }).flatten();
    v.map(|v| v.to_vec()).unwrap_or_default()
}

/// Children as a client walking the methods sees them: non-elements replaced by their children.
pub fn element_children(obj: &AnyObject, depth: u32) -> Vec<Retained<AnyObject>> {
    let mut out = vec![];
    if depth > 80 {
        return out;
    }
    for c in kids(obj) {
        if is_element(&c) { out.push(c) } else { out.extend(element_children(&c, depth + 1)) }
    }
    out
}

fn is_nsh(obj: &AnyObject) -> bool {
    axdump::class_name(obj).starts_with("Nsh")
}

pub fn record(obj: &AnyObject) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("class".into(), json!(axdump::class_name(obj)));
    m.insert("element".into(), json!(is_element(obj)));
    let mut a = Map::new();
    for name in axdump::METHOD_ATTRS {
        if *name == "AXFocusedUIElement" {
            continue;
        }
        if let Some(v) = axdump::method_attr(obj, name) {
            a.insert(name.to_string(), axdump::describe(&v, 0));
        }
    }
    a.insert("AXChildren".into(), json!({"count": kids(obj).len()}));
    m.insert("attributes".into(), Value::Object(a));
    // Actions: NSH gates press, show-menu, increment and decrement per view
    // (`isAccessibilitySelectorAllowed:`); AppKit's own controls answer through their attribute
    // lists, which are reliable for them.
    let cls = axdump::class_name(obj);
    let nsh_view = cls == "NshView" || cls == "NshContainer" || cls.starts_with("NshAccessibility");
    let actions: Vec<String> = if nsh_view {
        // NSView's own `isAccessibilitySelectorAllowed:` answers yes for every action and
        // parameterised attribute it implements; NSH decides only press, show-menu, increment and
        // decrement per view, so only those are meaningful here.
        let (acts, _, _) = axdump::method_caps(obj);
        m.insert("parameterized".into(), json!([]));
        acts.into_iter().filter(|a| ["AXPress", "AXShowMenu", "AXIncrement", "AXDecrement"].contains(&a.as_str())).collect()
    } else if cls.contains("AccessibilityElement") {
        let (acts, _, params) = axdump::method_caps(obj);
        m.insert("parameterized".into(), json!(params));
        acts
    } else {
        m.insert("parameterized".into(), json!(axdump::names(obj, "params")));
        axdump::names(obj, "actions")
    };
    let custom: Option<Retained<NSArray<AnyObject>>> = axdump::guarded(|| unsafe { msg_send![obj, accessibilityCustomActions] }).flatten();
    let custom: Vec<String> = custom
        .map(|c| {
            c.iter()
                .filter_map(|x| axdump::guarded(|| { let n: Option<Retained<objc2_foundation::NSString>> = unsafe { msg_send![&*x, name] }; n }).flatten())
                .map(|n| format!("custom:{n}"))
                .collect()
        })
        .unwrap_or_default();
    m.insert("actions".into(), json!(actions.into_iter().chain(custom).collect::<Vec<_>>()));
    m.insert("settable".into(), json!([]));
    let _ = sel!(accessibilityRole);
    m
}

pub fn tree(root: &AnyObject, max_depth: u32, max_children: usize) -> Value {
    let mut m = record(root);
    if max_depth > 0 {
        let kids = element_children(root, 0);
        let total = kids.len();
        let list: Vec<Value> = kids.iter().take(max_children).map(|c| tree(c, max_depth - 1, max_children)).collect();
        if total > max_children {
            m.insert("children_truncated".into(), json!(total - max_children));
        }
        m.insert("children".into(), Value::Array(list));
    }
    Value::Object(m)
}

/// The first element below `root` whose `attr` (read through the methods) is `key`.
pub fn find_by(root: &AnyObject, attr: &str, key: &str) -> Option<Retained<AnyObject>> {
    for c in element_children(root, 0) {
        let v = axdump::method_attr(&c, attr).map(|v| axdump::describe(&v, 0));
        if v.as_ref().and_then(|v| v.as_str()) == Some(key) {
            return Some(c);
        }
        if let Some(f) = find_by(&c, attr, key) {
            return Some(f);
        }
    }
    None
}

/// By identifier first, then by label, then by value (a menu's or list's options).
pub fn find(root: &AnyObject, key: &str) -> Option<Retained<AnyObject>> {
    find_by(root, "AXIdentifier", key)
        .or_else(|| find_by(root, "AXDescription", key))
        .or_else(|| find_by(root, "AXValue", key))
}
