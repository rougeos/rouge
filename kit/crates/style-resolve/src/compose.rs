//! The properties several classes make together, as CSS makes them through variables: a ring's
//! width and its color, a shadow and its color, a gradient's direction, colors and positions, an
//! offset's two axes (COMPOSED in properties.mjs).

use super::*;

pub(crate) struct Composed {
    /// The trigger of the classes that draw it (a color only waits for one).
    trigger: &'static str,
    /// Each style property it becomes, with the variables it reads.
    keys: &'static [(&'static str, &'static [&'static str])],
}

pub(crate) const COMPOSED: &[Composed] = &[
    Composed {
        trigger: "box",
        keys: &[("ring", &["ring_w", "ring_color", "ring_inset", "ring_offset"]), ("shadow", &["shadow", "inset_shadow", "shadow_color", "inset_shadow_color"])],
    },
    Composed { trigger: "grad", keys: &[("grad", &["grad_a", "grad_c", "from", "via", "to", "from_pos", "via_pos", "to_pos"])] },
    Composed { trigger: "translate", keys: &[("off", &["tx", "ty"])] },
];

/// What a style property made of several classes is called in a message.
pub(crate) fn name_of(key: &str) -> &str {
    match key { "grad" => "gradient", "off" => "offset", k => k }
}

impl Composed {
    /// A class that draws it, or sets it whole (`bg-none`, `translate-none`).
    pub(crate) fn declares(&self, d: &D) -> bool {
        match d { D::Trigger(t) => *t == self.trigger, D::Set(k, _) => self.keys.iter().any(|(key, _)| key == k), _ => false }
    }

    /// A class that draws it or says a part of it.
    pub(crate) fn touches(&self, d: &D) -> bool {
        self.declares(d) || matches!(d, D::Var(v, _) if self.keys.iter().any(|(_, vars)| vars.contains(v)))
    }

    /// Whether these classes say `key` themselves (`shadow-md` says nothing of a ring).
    pub(crate) fn says(&self, key: &str, ds: &[&D]) -> bool {
        ds.iter().any(|d| self.declares(d))
            && self.keys.iter().any(|(k, vars)| *k == key && ds.iter().any(|d| match d { D::Var(v, _) => vars.contains(v), D::Set(k, _) => *k == key, D::Trigger(t) => *t != "box" && *t == self.trigger, _ => false }))
    }

    /// What it draws, from the declaration on top and the variables of every class that applies.
    pub(crate) fn draw(&self, decl: &D, vars: &Map<String, Value>) -> Result<Vec<(&'static str, Value)>, String> {
        if let D::Set(k, v) = decl { return Ok(vec![(*k, v.clone())]) }
        let num = |k: &str| vars.get(k).and_then(Value::as_f64);
        let mut out = Vec::new();
        match self.trigger {
            // As CSS: a class that declares box-shadow (shadow-*, inset-shadow-*, ring-N) composes
            // the shadow variables; colour classes only set variables.
            "box" => {
                let layers = |k: &str| -> Vec<Value> {
                    let color = vars.get(&format!("{k}_color")).filter(|c| !c.is_null());
                    let mut list = vars.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
                    if let Some(c) = color { for s in &mut list { s[4] = c.clone() } }
                    list
                };
                // The inset shadows first, as CSS composes them (a theme shadow keeps its order).
                if ["shadow", "inset_shadow", "shadow_color", "inset_shadow_color"].iter().any(|k| vars.contains_key(*k)) {
                    out.push(("shadow", Value::Array(layers("inset_shadow").into_iter().chain(layers("shadow")).collect())));
                }
                match num("ring_w") {
                    // A ring of no width, which takes away the one under it.
                    Some(w) if w <= 0.0 => out.push(("ring", json!([0, 0, "#00000000"]))),
                    Some(_) if num("ring_offset").is_some_and(|o| o > 0.0) => return Err("not supported: ring offsets".into()),
                    Some(w) => {
                        let Some(c) = vars.get("ring_color").filter(|c| !c.is_null()) else { return Err("not supported: a shadow or ring in currentColor (give it a colour)".into()) };
                        // An inset ring is drawn inside the edge: offset by minus its width.
                        out.push(("ring", json!([w, if vars.contains_key("ring_inset") { -w } else { 0.0 }, c])));
                    }
                    None => {}
                }
            }
            "translate" => out.push(("off", json!([num("tx").unwrap_or(0.0), num("ty").unwrap_or(0.0)]))),
            // No stops: CSS draws nothing.
            _ if !["from", "via", "to"].iter().any(|k| vars.contains_key(*k)) => out.push(("grad", json!({"a": 180, "s": []}))),
            _ => {
                if ["from", "via", "to"].iter().any(|k| vars.get(*k) == Some(&json!("current"))) { return Err("not supported: gradient stop in currentColor".into()) }
                let clear = json!("#00000000");
                let stop = |k: &str, at: f64| json!([vars.get(&format!("{k}_pos")).cloned().unwrap_or(json!(at)), vars.get(k).unwrap_or(&clear)]);
                let mut stops = vec![stop("from", 0.0)];
                if vars.get("via").is_some_and(|v| !v.is_null()) { stops.push(stop("via", 0.5)) }
                stops.push(stop("to", 1.0));
                let mut g = json!({"a": vars.get("grad_a").cloned().unwrap_or(json!(180.0)), "s": stops});
                if let Some(c) = vars.get("grad_c").filter(|c| !c.is_null()) { g["c"] = c.clone() }
                out.push(("grad", g));
            }
        }
        Ok(out)
    }
}
