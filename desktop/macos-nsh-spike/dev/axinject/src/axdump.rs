// Copied unchanged from the Rune job (spike/macos-rune, desktop/macos-rune-spike/app/axdump), so
// both frameworks' dumps come from the same walker.

//! In-process accessibility dump for macOS: walks this process's own windows through the
//! NSAccessibility protocol (the attribute-based API that AppKit's accessibility server answers
//! for assistive apps such as VoiceOver), so the tree an assistive app would get can be read
//! without any system permission.
//!
//! For every element it records the role, subrole, identifier, label and value attributes,
//! whether it is ignored, every attribute name with whether it is settable, the parameterised
//! attribute names, the action names and, for text roles, sample answers to the parameterised
//! text attributes. `unignored_tree` flattens ignored elements the way an assistive app sees them.

#[cfg(target_os = "macos")]
mod imp {
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, Bool};
    use objc2::{ClassType, msg_send};
    use objc2_foundation::{NSArray, NSAttributedString, NSNumber, NSPoint, NSRange, NSString, NSValue};
    use serde_json::{Map, Value, json};

    const SHALLOW: &[&str] = &[
        "AXParent", "AXWindow", "AXTopLevelUIElement", "AXVisibleChildren", "AXSelectedChildren",
        "AXRows", "AXVisibleRows", "AXSelectedRows", "AXColumns", "AXVisibleColumns", "AXTitleUIElement",
        "AXServesAsTitleForUIElements", "AXLinkedUIElements", "AXContents", "AXFocusedUIElement",
        "AXMainWindow", "AXFocusedWindow", "AXWindows", "AXMenuBar", "AXExtrasMenuBar",
        "AXHorizontalScrollBar", "AXVerticalScrollBar", "AXTabs", "AXDefaultButton", "AXCancelButton",
        "AXCloseButton", "AXMinimizeButton", "AXZoomButton", "AXFullScreenButton", "AXToolbarButton",
        "AXProxy", "AXGrowArea", "AXSharedTextUIElements", "AXSharedCharacterRange", "AXChildrenInNavigationOrder",
        "AXCustomRotors", "AXCustomActions", "AXIncrementButton", "AXDecrementButton", "AXSearchButton",
        "AXClearButton", "AXHeader", "AXSplitters", "AXDocument", "AXURL", "AXActivationPoint",
    ];

    fn is_kind(obj: &AnyObject, cls: &AnyClass) -> bool {
        let b: Bool = unsafe { msg_send![obj, isKindOfClass: cls] };
        b.as_bool()
    }

    fn responds(obj: &AnyObject, sel: objc2::runtime::Sel) -> bool {
        let b: Bool = unsafe { msg_send![obj, respondsToSelector: sel] };
        b.as_bool()
    }

    fn nsstr(s: &str) -> Retained<NSString> { NSString::from_str(s) }

    fn any<T: objc2::Message>(r: Retained<T>) -> Retained<AnyObject> { unsafe { Retained::cast_unchecked(r) } }

    /// Runs an Objective-C call, turning an exception (an attribute the element refuses) into None.
    pub fn guarded<R>(f: impl FnOnce() -> R) -> Option<R> {
        objc2::exception::catch(std::panic::AssertUnwindSafe(f)).ok()
    }

    pub fn attr(obj: &AnyObject, name: &str) -> Option<Retained<AnyObject>> {
        let n = nsstr(name);
        let v: Option<Retained<AnyObject>> = guarded(|| unsafe { msg_send![obj, accessibilityAttributeValue: &*n] }).flatten();
        if v.is_some() { return v }
        method_attr(obj, name)
    }

    /// Whether the element answers a method of the method-based NSAccessibility protocol
    /// (AccessKit's nodes implement only that protocol, and gate it per node).
    pub fn allowed(obj: &AnyObject, sel: objc2::runtime::Sel) -> bool {
        if !responds(obj, sel) { return false }
        if responds(obj, objc2::sel!(isAccessibilitySelectorAllowed:)) {
            return guarded(|| { let b: Bool = unsafe { msg_send![obj, isAccessibilitySelectorAllowed: sel] }; b.as_bool() }).unwrap_or(false);
        }
        true
    }

    pub const METHOD_ATTRS: &[&str] = &["AXRole", "AXSubrole", "AXRoleDescription", "AXIdentifier", "AXDescription", "AXTitle",
        "AXValue", "AXHelp", "AXPlaceholderValue", "AXSelectedText", "AXMinValue", "AXMaxValue", "AXEnabled", "AXFocused",
        "AXNumberOfCharacters", "AXInsertionPointLineNumber", "AXSelectedTextRange", "AXVisibleCharacterRange", "AXFrame",
        "AXIndex", "AXFocusedUIElement", "AXSelected", "AXExpanded", "AXRequired"];

    /// An attribute read through the method-based protocol, boxed like the attribute-based API does.
    pub fn method_attr(obj: &AnyObject, name: &str) -> Option<Retained<AnyObject>> {
        use objc2::sel;
        let obj_getter = |s: objc2::runtime::Sel| -> Option<Retained<AnyObject>> {
            if !allowed(obj, s) { return None }
            guarded(|| unsafe { msg_send![obj, performSelector: s] }).flatten()
        };
        macro_rules! boolean { ($sel:ident) => {{
            if !allowed(obj, sel!($sel)) { None } else {
                guarded(|| { let b: Bool = unsafe { msg_send![obj, $sel] }; b.as_bool() })
                    .map(|b| any((NSNumber::new_bool(b))))
            }
        }}; }
        macro_rules! integer { ($sel:ident) => {{
            if !allowed(obj, sel!($sel)) { None } else {
                guarded(|| { let i: isize = unsafe { msg_send![obj, $sel] }; i })
                    .map(|i| any((NSNumber::new_isize(i))))
            }
        }}; }
        macro_rules! range { ($sel:ident) => {{
            if !allowed(obj, sel!($sel)) { None } else {
                guarded(|| { let r: NSRange = unsafe { msg_send![obj, $sel] }; r })
                    .map(|r| any(unsafe { NSValue::valueWithRange(r) }))
            }
        }}; }
        match name {
            "AXRole" => obj_getter(sel!(accessibilityRole)),
            "AXSubrole" => obj_getter(sel!(accessibilitySubrole)),
            "AXRoleDescription" => obj_getter(sel!(accessibilityRoleDescription)),
            "AXIdentifier" => obj_getter(sel!(accessibilityIdentifier)),
            "AXDescription" => obj_getter(sel!(accessibilityLabel)),
            "AXTitle" => obj_getter(sel!(accessibilityTitle)),
            "AXValue" => obj_getter(sel!(accessibilityValue)),
            "AXHelp" => obj_getter(sel!(accessibilityHelp)),
            "AXPlaceholderValue" => obj_getter(sel!(accessibilityPlaceholderValue)),
            "AXSelectedText" => obj_getter(sel!(accessibilitySelectedText)),
            "AXMinValue" => obj_getter(sel!(accessibilityMinValue)),
            "AXMaxValue" => obj_getter(sel!(accessibilityMaxValue)),
            "AXFocusedUIElement" => obj_getter(sel!(accessibilityFocusedUIElement)),
            "AXEnabled" => boolean!(isAccessibilityEnabled),
            "AXFocused" => boolean!(isAccessibilityFocused),
            "AXSelected" => boolean!(isAccessibilitySelected),
            "AXExpanded" => boolean!(isAccessibilityExpanded),
            "AXRequired" => boolean!(isAccessibilityRequired),
            "AXNumberOfCharacters" => integer!(accessibilityNumberOfCharacters),
            "AXInsertionPointLineNumber" => integer!(accessibilityInsertionPointLineNumber),
            "AXIndex" => integer!(accessibilityIndex),
            "AXSelectedTextRange" => range!(accessibilitySelectedTextRange),
            "AXVisibleCharacterRange" => range!(accessibilityVisibleCharacterRange),
            "AXFrame" => {
                if !allowed(obj, sel!(accessibilityFrame)) { return None }
                let r = guarded(|| { let r: objc2_foundation::NSRect = unsafe { msg_send![obj, accessibilityFrame] }; r })?;
                Some(any(unsafe { NSValue::valueWithRect(r) }))
            }
            _ => None,
        }
    }

    /// Actions, settable attributes and parameterised attributes the method-based protocol offers.
    pub fn method_caps(obj: &AnyObject) -> (Vec<String>, Vec<String>, Vec<String>) {
        use objc2::sel;
        let pick = |list: &[(objc2::runtime::Sel, &str)]| list.iter().filter(|(s, _)| allowed(obj, *s)).map(|(_, n)| n.to_string()).collect::<Vec<_>>();
        let actions = pick(&[(sel!(accessibilityPerformPress), "AXPress"), (sel!(accessibilityPerformIncrement), "AXIncrement"),
            (sel!(accessibilityPerformDecrement), "AXDecrement"), (sel!(accessibilityPerformShowMenu), "AXShowMenu"),
            (sel!(accessibilityPerformConfirm), "AXConfirm"), (sel!(accessibilityPerformCancel), "AXCancel"),
            (sel!(accessibilityPerformPick), "AXPick"), (sel!(accessibilityPerformRaise), "AXRaise")]);
        let settable = pick(&[(sel!(setAccessibilityValue:), "AXValue"), (sel!(setAccessibilityFocused:), "AXFocused"),
            (sel!(setAccessibilitySelectedTextRange:), "AXSelectedTextRange"), (sel!(setAccessibilitySelectedText:), "AXSelectedText"),
            (sel!(setAccessibilitySelected:), "AXSelected"), (sel!(setAccessibilityExpanded:), "AXExpanded")]);
        let params = pick(&[(sel!(accessibilityStringForRange:), "AXStringForRange"), (sel!(accessibilityAttributedStringForRange:), "AXAttributedStringForRange"),
            (sel!(accessibilityFrameForRange:), "AXBoundsForRange"), (sel!(accessibilityLineForIndex:), "AXLineForIndex"),
            (sel!(accessibilityRangeForLine:), "AXRangeForLine"), (sel!(accessibilityRangeForPosition:), "AXRangeForPosition"),
            (sel!(accessibilityRangeForIndex:), "AXRangeForIndex"), (sel!(accessibilityStyleRangeForIndex:), "AXStyleRangeForIndex"),
            (sel!(accessibilityRTFForRange:), "AXRTFForRange")]);
        (actions, settable, params)
    }

    pub fn attr_string(obj: &AnyObject, name: &str) -> Option<String> {
        attr(obj, name).and_then(|v| match describe(&v, 0) { Value::String(s) => Some(s), _ => None })
    }

    pub fn param_attr(obj: &AnyObject, name: &str, param: &AnyObject) -> Option<Retained<AnyObject>> {
        let n = nsstr(name);
        let v: Option<Retained<AnyObject>> = guarded(|| unsafe { msg_send![obj, accessibilityAttributeValue: &*n, forParameter: param] }).flatten();
        if v.is_some() { return v }
        // Method-based protocol.
        use objc2::sel;
        let rng = || -> NSRange { unsafe { msg_send![param, rangeValue] } };
        let num = || -> isize { unsafe { msg_send![param, integerValue] } };
        match name {
            "AXStringForRange" if allowed(obj, sel!(accessibilityStringForRange:)) => guarded(|| unsafe { msg_send![obj, accessibilityStringForRange: rng()] }).flatten(),
            "AXAttributedStringForRange" if allowed(obj, sel!(accessibilityAttributedStringForRange:)) => guarded(|| unsafe { msg_send![obj, accessibilityAttributedStringForRange: rng()] }).flatten(),
            "AXBoundsForRange" if allowed(obj, sel!(accessibilityFrameForRange:)) => guarded(|| { let r: objc2_foundation::NSRect = unsafe { msg_send![obj, accessibilityFrameForRange: rng()] }; any(unsafe { NSValue::valueWithRect(r) }) }),
            "AXLineForIndex" if allowed(obj, sel!(accessibilityLineForIndex:)) => guarded(|| { let i: isize = unsafe { msg_send![obj, accessibilityLineForIndex: num()] }; any((NSNumber::new_isize(i))) }),
            "AXRangeForLine" if allowed(obj, sel!(accessibilityRangeForLine:)) => guarded(|| { let r: NSRange = unsafe { msg_send![obj, accessibilityRangeForLine: num()] }; any(unsafe { NSValue::valueWithRange(r) }) }),
            "AXRangeForIndex" if allowed(obj, sel!(accessibilityRangeForIndex:)) => guarded(|| { let r: NSRange = unsafe { msg_send![obj, accessibilityRangeForIndex: num()] }; any(unsafe { NSValue::valueWithRange(r) }) }),
            "AXStyleRangeForIndex" if allowed(obj, sel!(accessibilityStyleRangeForIndex:)) => guarded(|| { let r: NSRange = unsafe { msg_send![obj, accessibilityStyleRangeForIndex: num()] }; any(unsafe { NSValue::valueWithRange(r) }) }),
            "AXRangeForPosition" if allowed(obj, sel!(accessibilityRangeForPosition:)) => guarded(|| { let p: NSPoint = unsafe { msg_send![param, pointValue] }; let r: NSRange = unsafe { msg_send![obj, accessibilityRangeForPosition: p] }; any(unsafe { NSValue::valueWithRange(r) }) }),
            _ => None,
        }
    }

    pub fn names(obj: &AnyObject, sel: &str) -> Vec<String> {
        let arr: Option<Retained<NSArray<NSString>>> = guarded(|| unsafe {
            match sel {
                "attrs" => msg_send![obj, accessibilityAttributeNames],
                "params" => msg_send![obj, accessibilityParameterizedAttributeNames],
                _ => msg_send![obj, accessibilityActionNames],
            }
        }).flatten();
        arr.map(|a| a.iter().map(|s| s.to_string()).collect()).unwrap_or_default()
    }

    pub fn settable(obj: &AnyObject, name: &str) -> bool {
        let n = nsstr(name);
        guarded(|| { let b: Bool = unsafe { msg_send![obj, accessibilityIsAttributeSettable: &*n] }; b.as_bool() }).unwrap_or(false)
    }

    pub fn ignored(obj: &AnyObject) -> bool {
        guarded(|| { let b: Bool = unsafe { msg_send![obj, accessibilityIsIgnored] }; b.as_bool() }).unwrap_or(false)
    }

    pub fn perform(obj: &AnyObject, action: &str) {
        use objc2::sel;
        // Method-based protocol first (AccessKit's nodes answer only that), then the attribute API.
        let done = match action {
            "AXPress" if allowed(obj, sel!(accessibilityPerformPress)) => guarded(|| { let _: Bool = unsafe { msg_send![obj, accessibilityPerformPress] }; }),
            "AXIncrement" if allowed(obj, sel!(accessibilityPerformIncrement)) => guarded(|| { let _: Bool = unsafe { msg_send![obj, accessibilityPerformIncrement] }; }),
            "AXDecrement" if allowed(obj, sel!(accessibilityPerformDecrement)) => guarded(|| { let _: Bool = unsafe { msg_send![obj, accessibilityPerformDecrement] }; }),
            _ => None,
        };
        if done.is_some() { return }
        let n = nsstr(action);
        if guarded(|| { let _: () = unsafe { msg_send![obj, accessibilityPerformAction: &*n] }; }).is_none() { eprintln!("axdump: exception in {action}") }
    }

    pub fn set_attr(obj: &AnyObject, name: &str, value: &AnyObject) {
        use objc2::sel;
        let done = match name {
            "AXValue" if allowed(obj, sel!(setAccessibilityValue:)) => guarded(|| { let _: () = unsafe { msg_send![obj, setAccessibilityValue: value] }; }),
            "AXFocused" if allowed(obj, sel!(setAccessibilityFocused:)) => guarded(|| { let b: Bool = unsafe { msg_send![value, boolValue] }; let _: () = unsafe { msg_send![obj, setAccessibilityFocused: b] }; }),
            "AXSelectedTextRange" if allowed(obj, sel!(setAccessibilitySelectedTextRange:)) => guarded(|| { let r: NSRange = unsafe { msg_send![value, rangeValue] }; let _: () = unsafe { msg_send![obj, setAccessibilitySelectedTextRange: r] }; }),
            _ => None,
        };
        if done.is_some() { return }
        let n = nsstr(name);
        if guarded(|| { let _: () = unsafe { msg_send![obj, accessibilitySetValue: value, forAttribute: &*n] }; }).is_none() { eprintln!("axdump: exception setting {name}") }
    }

    pub fn class_name(obj: &AnyObject) -> String { obj.class().name().to_string_lossy().into_owned() }

    pub fn children(obj: &AnyObject) -> Vec<Retained<AnyObject>> {
        if let Some(v) = attr(obj, "AXChildren") {
            if is_kind(&v, NSArray::<AnyObject>::class()) {
                let arr: &NSArray<AnyObject> = unsafe { &*(Retained::as_ptr(&v) as *const NSArray<AnyObject>) };
                if arr.len() > 0 { return arr.iter().collect() }
            }
        }
        // Elements that implement only the method-based NSAccessibility protocol.
        if responds(obj, objc2::sel!(accessibilityChildren)) {
            let v: Option<Retained<NSArray<AnyObject>>> = guarded(|| unsafe { msg_send![obj, accessibilityChildren] }).flatten();
            if let Some(v) = v { return v.iter().collect() }
        }
        vec![]
    }

    /// The application element with only its windows below it (the menu bar is left out: it
    /// lists the user's recent items, which must not end up in a public dump).
    pub fn app_tree(app: &AnyObject, max_depth: u32, max_children: usize) -> Value {
        let mut m = record(app);
        let kids: Vec<Value> = app_windows(app).iter().map(|c| unignored_tree(c, max_depth, max_children)).collect();
        m.insert("children".into(), Value::Array(kids));
        Value::Object(m)
    }

    /// Search below the app's windows only.
    pub fn find_in_windows(app: &AnyObject, id: &str) -> Option<Retained<AnyObject>> {
        for w in app_windows(app) {
            if let Some(f) = find_by_identifier(&w, id) { return Some(f) }
        }
        None
    }

    /// The app's windows as the accessibility API lists them (`AXWindows`, else its window
    /// children); when it answers none (seen for an inactive app early on), its visible
    /// `NSWindow`s, which are accessibility elements themselves.
    pub fn app_windows(app: &AnyObject) -> Vec<Retained<AnyObject>> {
        let mut out: Vec<Retained<AnyObject>> = vec![];
        if let Some(v) = attr(app, "AXWindows") {
            if is_kind(&v, NSArray::<AnyObject>::class()) {
                let arr: &NSArray<AnyObject> = unsafe { &*(Retained::as_ptr(&v) as *const NSArray<AnyObject>) };
                out = arr.iter().collect();
            }
        }
        if out.is_empty() {
            out = unignored_children(app).into_iter().filter(|c| attr_string(c, "AXRole").as_deref() == Some("AXWindow")).collect();
        }
        if out.is_empty() {
            let ws: Option<Retained<NSArray<AnyObject>>> = guarded(|| unsafe { msg_send![app, windows] }).flatten();
            if let Some(ws) = ws {
                out = ws.iter().filter(|w| guarded(|| { let b: Bool = unsafe { msg_send![&**w, isVisible] }; b.as_bool() }).unwrap_or(false)).collect();
            }
        }
        out
    }

    /// Children as an assistive app sees them: ignored elements are replaced by their children.
    pub fn unignored_children(obj: &AnyObject) -> Vec<Retained<AnyObject>> {
        let mut out = vec![];
        for c in children(obj) {
            if ignored(&c) { out.extend(unignored_children(&c)) } else { out.push(c) }
        }
        out
    }

    fn short_ref(obj: &AnyObject) -> Value {
        let role = attr(obj, "AXRole").map(|v| describe(&v, 9)).unwrap_or(Value::Null);
        let id = attr(obj, "AXIdentifier").map(|v| describe(&v, 9)).unwrap_or(Value::Null);
        json!({"ref": class_name(obj), "role": role, "id": id})
    }

    pub fn describe(v: &AnyObject, depth: u32) -> Value {
        if is_kind(v, NSString::class()) {
            let s: &NSString = unsafe { &*(v as *const AnyObject as *const NSString) };
            let s = s.to_string();
            return Value::String(if s.chars().count() > 300 { format!("{}…", s.chars().take(300).collect::<String>()) } else { s });
        }
        if is_kind(v, NSAttributedString::class()) {
            let s: &NSAttributedString = unsafe { &*(v as *const AnyObject as *const NSAttributedString) };
            return json!({"attributed": s.string().to_string()});
        }
        if is_kind(v, NSNumber::class()) {
            let n: &NSNumber = unsafe { &*(v as *const AnyObject as *const NSNumber) };
            let f = n.as_f64();
            return if f.fract() == 0.0 && f.abs() < 1e15 { json!(f as i64) } else { json!(f) };
        }
        if is_kind(v, NSValue::class()) {
            let d: Option<Retained<NSString>> = guarded(|| unsafe { msg_send![v, description] });
            return Value::String(d.map(|d| d.to_string()).unwrap_or_default());
        }
        if is_kind(v, NSArray::<AnyObject>::class()) {
            let arr: &NSArray<AnyObject> = unsafe { &*(v as *const AnyObject as *const NSArray<AnyObject>) };
            if depth > 0 || arr.len() > 40 { return json!({"count": arr.len()}) }
            return Value::Array(arr.iter().map(|e| describe(&e, depth + 1)).collect());
        }
        if responds(v, objc2::sel!(accessibilityAttributeNames)) && depth < 9 {
            return short_ref(v);
        }
        let d: Option<Retained<NSString>> = guarded(|| unsafe { msg_send![v, description] });
        Value::String(format!("<{}> {}", class_name(v), d.map(|d| d.to_string()).unwrap_or_default()))
    }

    /// One element's record, without children.
    pub fn record(obj: &AnyObject) -> Map<String, Value> {
        let mut m = Map::new();
        m.insert("class".into(), json!(class_name(obj)));
        m.insert("ignored".into(), json!(ignored(obj)));
        let attrs = names(obj, "attrs");
        let mut a = Map::new();
        let mut settable_list = vec![];
        for name in &attrs {
            if name == "AXChildren" {
                a.insert(name.clone(), json!({"count": children(obj).len()}));
            } else if SHALLOW.contains(&name.as_str()) {
                let v = attr(obj, name);
                a.insert(name.clone(), match v {
                    None => Value::Null,
                    Some(v) if is_kind(&v, NSArray::<AnyObject>::class()) => {
                        let arr: &NSArray<AnyObject> = unsafe { &*(Retained::as_ptr(&v) as *const NSArray<AnyObject>) };
                        json!({"count": arr.len()})
                    }
                    Some(v) => if responds(&v, objc2::sel!(accessibilityAttributeNames)) { short_ref(&v) } else { describe(&v, 1) },
                });
            } else {
                a.insert(name.clone(), attr(obj, name).map(|v| describe(&v, 0)).unwrap_or(Value::Null));
            }
            if settable(obj, name) { settable_list.push(name.clone()) }
        }
        // Fill in what only the method-based protocol answers (AccessKit's nodes).
        for name in METHOD_ATTRS {
            if a.get(*name).is_some_and(|v| !v.is_null()) { continue }
            if let Some(v) = method_attr(obj, name) {
                let d = if *name == "AXFocusedUIElement" { short_ref(&v) } else { describe(&v, 0) };
                a.insert(name.to_string(), d);
            }
        }
        if !a.contains_key("AXChildren") { a.insert("AXChildren".into(), json!({"count": children(obj).len()})); }
        // Only for NSAccessibilityElement subclasses (AccessKit's nodes): AppKit's own views and
        // cells answer every accessibilityPerform* selector through NSObject's defaults, so the
        // method list would claim actions they do not have; their attribute lists are authoritative.
        let element_class = objc2::runtime::AnyClass::get(c"NSAccessibilityElement");
        let (m_actions, m_settable, m_params) = match element_class {
            Some(c) if is_kind(obj, c) => method_caps(obj),
            _ => (vec![], vec![], vec![]),
        };
        let merge = |mut v: Vec<String>, w: Vec<String>| { for x in w { if !v.contains(&x) { v.push(x) } } v };
        m.insert("attributes".into(), Value::Object(a));
        m.insert("settable".into(), json!(merge(settable_list, m_settable)));
        let params = merge(names(obj, "params"), m_params);
        m.insert("parameterized".into(), json!(params));
        m.insert("actions".into(), json!(merge(names(obj, "actions"), m_actions)));
        if !params.is_empty() { m.insert("text_samples".into(), text_samples(obj, &params)); }
        m
    }

    /// Sample answers to the parameterised text attributes an assistive app uses for text.
    fn text_samples(obj: &AnyObject, params: &[String]) -> Value {
        let mut out = Map::new();
        let n = attr(obj, "AXNumberOfCharacters").and_then(|v| describe(&v, 0).as_i64()).unwrap_or(0).max(0) as usize;
        let len = n.min(5);
        let range = unsafe { NSValue::valueWithRange(NSRange::new(0, len)) };
        let one = unsafe { NSValue::valueWithRange(NSRange::new(0, n.min(1))) };
        let zero = NSNumber::new_isize(0);
        for p in params {
            let v = match p.as_str() {
                "AXStringForRange" | "AXAttributedStringForRange" | "AXRTFForRange" => param_attr(obj, p, &range),
                "AXBoundsForRange" | "AXStyleRangeForIndex_" => param_attr(obj, p, &one),
                "AXLineForIndex" | "AXRangeForLine" | "AXRangeForIndex" | "AXStyleRangeForIndex" => param_attr(obj, p, &zero),
                "AXRangeForPosition" => {
                    let f = attr(obj, "AXPosition");
                    let pt = f.map(|v| { let p: NSPoint = unsafe { msg_send![&*v, pointValue] }; p }).unwrap_or(NSPoint::new(0.0, 0.0));
                    let pv = unsafe { NSValue::valueWithPoint(NSPoint::new(pt.x + 4.0, pt.y + 4.0)) };
                    param_attr(obj, p, &pv)
                }
                _ => { out.insert(p.clone(), json!("(not sampled)")); continue }
            };
            out.insert(p.clone(), v.map(|v| describe(&v, 1)).unwrap_or(Value::Null));
        }
        Value::Object(out)
    }

    /// The tree an assistive app sees, from `root` down (ignored elements flattened).
    pub fn unignored_tree(root: &AnyObject, max_depth: u32, max_children: usize) -> Value {
        let mut m = record(root);
        if max_depth > 0 {
            let kids = unignored_children(root);
            let total = kids.len();
            let list: Vec<Value> = kids.iter().take(max_children).map(|c| unignored_tree(c, max_depth - 1, max_children)).collect();
            if total > max_children { m.insert("children_truncated".into(), json!(total - max_children)); }
            m.insert("children".into(), Value::Array(list));
        }
        Value::Object(m)
    }

    /// Depth-first search for an element whose AXIdentifier equals `id` (unignored tree).
    pub fn find_by_identifier(root: &AnyObject, id: &str) -> Option<Retained<AnyObject>> {
        for c in unignored_children(root) {
            if attr_string(&c, "AXIdentifier").as_deref() == Some(id) { return Some(c) }
            if let Some(f) = find_by_identifier(&c, id) { return Some(f) }
        }
        None
    }

    /// Depth-first search for the first element matching a predicate (unignored tree).
    pub fn find(root: &AnyObject, pred: &dyn Fn(&AnyObject) -> bool) -> Option<Retained<AnyObject>> {
        for c in unignored_children(root) {
            if pred(&c) { return Some(c) }
            if let Some(f) = find(&c, pred) { return Some(f) }
        }
        None
    }

    /// One line per element: indentation, role/subrole, identifier, title or description, value.
    pub fn outline(v: &Value, depth: usize, out: &mut String) {
        let a = &v["attributes"];
        let s = |k: &str| match &a[k] { Value::String(s) => s.clone(), Value::Null => String::new(), o => o.to_string() };
        let mut line = format!("{}{}", "  ".repeat(depth), s("AXRole"));
        let sub = s("AXSubrole");
        if !sub.is_empty() { line += &format!("/{sub}") }
        for (k, label) in [("AXIdentifier", "id"), ("AXTitle", "title"), ("AXDescription", "desc"), ("AXValue", "value")] {
            let x = s(k);
            if !x.is_empty() { line += &format!(" {label}={:?}", if x.chars().count() > 50 { format!("{}…", x.chars().take(50).collect::<String>()) } else { x }) }
        }
        let acts: Vec<String> = v["actions"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).map(|x| x.trim_start_matches("AX").to_string()).collect()).unwrap_or_default();
        if !acts.is_empty() { line += &format!(" actions=[{}]", acts.join(",")) }
        let set: Vec<String> = v["settable"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).map(|x| x.trim_start_matches("AX").to_string()).collect()).unwrap_or_default();
        if !set.is_empty() { line += &format!(" settable=[{}]", set.join(",")) }
        let np = v["parameterized"].as_array().map(|a| a.len()).unwrap_or(0);
        if np > 0 { line += &format!(" params={np}") }
        line += &format!("  <{}>", v["class"].as_str().unwrap_or(""));
        out.push_str(&line);
        out.push('\n');
        if let Some(n) = v["children_truncated"].as_u64() { out.push_str(&format!("{}… {} more children not walked\n", "  ".repeat(depth + 1), n)) }
        if let Some(kids) = v["children"].as_array() { for k in kids { outline(k, depth + 1, out) } }
    }
}

#[cfg(target_os = "macos")]
pub use imp::*;
