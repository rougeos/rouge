//! The inspect interface's review requests: what tools need to look at, measure and adjust an
//! interface precisely (the canvas's control API, `kit/apps/canvas/AGENTS.md`). They sit next to
//! the basic requests of [`crate::inspect`] and are answered here, in the core, from three things
//! a backend gives through [`crate::inspect::Inspector`]: where elements were drawn
//! ([`Layout`]), and read or write access to the core's tree and [`Overrides`] on the drawing
//! thread.
//!
//! | Request | Answer |
//! | --- | --- |
//! | `{"op":"layout"}` | Every drawn element: key, rectangle in window points, text baseline, font; the device scale and the window size. |
//! | `{"op":"node","id":S}` | One element: kind, role, label, text, source, its path from the root, children, declared and resolved style, font, overrides. |
//! | `{"op":"nodes"}` | The core's tree, compactly (id, kind, role, label, text, source, children). |
//! | `{"op":"force","id":S,"states":{"press":true}}` | Forces states on an element (`overrides.rs`); `false` releases one. |
//! | `{"op":"override","id":S,"style":{…},"replace":false,"label":"px-3"}` | Tries a style on an element; `"style":null` removes it. |
//! | `{"op":"overrides"}` | The overrides in effect. |
//! | `{"op":"clear"}`, `{"op":"clear","id":S}` | Removes every override, or one element's. |
//! | `{"op":"resize","width":W,"height":H}` | Asks for the window's content to be this size in points; answers `{"width","height"}`, the size it was given (never below the window's minimum). |
//! | `{"op":"commands"}` | The app's commands as it last published them: each command's title, state and shortcuts, the bindings, the menus (`kit/docs/commands.md`); `null` when the app publishes none. |

use serde::Serialize;
use serde_json::{Value, json};

use crate::describe;
use crate::inspect::Inspector;
use crate::overrides::{Overrides, StyleOverride};
use crate::style::{Env, Style};
use crate::tree::Tree;

/// Where the elements were drawn in the last presented frame.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Layout {
    /// Device pixels per point.
    pub scale: f32,
    /// The window's content size in points.
    pub window: [f32; 2],
    pub elements: Vec<Placed>,
}

/// One drawn element.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Placed {
    /// The element's key: the `id` prop, or `n<id>`.
    pub id: String,
    /// `[x, y, width, height]` in window points, as drawn (after scale and offsets).
    pub rect: [f32; 4],
    /// For text: the first line's baseline, in window points.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline: Option<f32>,
    /// For text: the size of the laid-out text, `[width, height]` in points.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_size: Option<[f32; 2]>,
    /// For text: the font as drawn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font: Option<DrawnFont>,
    /// The element's own scale (a magnified ancestor's is in `rect`).
    pub scale: f32,
    /// It clips its content.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub clips: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct DrawnFont {
    pub size: f32,
    pub weight: f32,
    pub line_height: f32,
    pub letter_spacing: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
}

/// Read access to the core's state on the drawing thread.
pub struct CoreView<'a> {
    pub tree: &'a Tree,
    pub overrides: &'a Overrides,
    pub env: Env,
}

/// Write access: after the closure, the backend draws again (at once: not an animated change).
pub struct CoreEdit<'a> {
    pub tree: &'a mut Tree,
    pub overrides: &'a mut Overrides,
    pub env: Env,
}

pub type ReadFn = Box<dyn FnOnce(CoreView<'_>) -> Result<Value, String> + Send>;
pub type EditFn = Box<dyn FnOnce(CoreEdit<'_>) -> Result<Value, String> + Send>;

/// Answers a review request, or `None` if `op` is not one.
pub fn handle(ins: &dyn Inspector, op: &str, v: &Value) -> Option<Result<Value, String>> {
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    let surface = s("surface");
    let surface = surface.as_deref();
    Some(match op {
        "layout" => ins.layout(surface).and_then(|l| serde_json::to_value(l).map_err(|e| e.to_string())),
        "node" => match s("id") {
            Some(id) => ins.read_core(Box::new(move |c: CoreView| describe::node_json(c.tree, c.overrides, &id, &c.env))),
            None => Err("node needs an id".into()),
        },
        "nodes" => ins.read_core(Box::new(|c: CoreView| Ok(describe::nodes_json(c.tree)))),
        "commands" => ins.root(surface).and_then(|root| ins.read_core(Box::new(move |c: CoreView| Ok(c.tree.commands_in(root).clone())))),
        "resize" => {
            let n = |k: &str| v.get(k).and_then(Value::as_f64).filter(|x| *x >= 1.0).map(|x| x as f32);
            match (n("width"), n("height")) {
                (Some(w), Some(h)) => ins.resize(w, h, surface).map(|(w, h)| json!({"width": w, "height": h})),
                _ => Err("resize needs a width and a height in points".into()),
            }
        }
        "overrides" => ins.read_core(Box::new(|c: CoreView| Ok(c.overrides.list()))),
        "force" => {
            let Some(id) = s("id") else { return Some(Err("force needs an id".into())) };
            let states: Vec<(String, bool)> = match v.get("states") {
                Some(Value::Object(m)) => m.iter().map(|(k, x)| (k.clone(), x.as_bool().unwrap_or(false))).collect(),
                Some(Value::Array(a)) => a.iter().filter_map(|x| x.as_str().map(|n| (n.to_string(), true))).collect(),
                _ => return Some(Err("force needs states: {\"press\": true} or [\"press\"]".into())),
            };
            ins.write_core(Box::new(move |c: CoreEdit| {
                c.overrides.force(c.tree, &id, &states)?;
                Ok(json!({"id": id, "states": c.overrides.get(&id).map(|o| o.states.names()).unwrap_or_default()}))
            }))
        }
        "override" => {
            let Some(id) = s("id") else { return Some(Err("override needs an id".into())) };
            let style = match v.get("style") {
                None | Some(Value::Null) => None,
                Some(raw) => match Style::from_json(&raw.to_string()) {
                    Ok(st) => Some(StyleOverride { style: st, raw: raw.clone(), replace: v.get("replace").and_then(Value::as_bool).unwrap_or(false), label: s("label") }),
                    Err(e) => return Some(Err(format!("override: not a style object: {e}"))),
                },
            };
            ins.write_core(Box::new(move |c: CoreEdit| {
                c.overrides.set_style(c.tree, &id, style)?;
                Ok(c.overrides.list())
            }))
        }
        "clear" => {
            let id = s("id");
            ins.write_core(Box::new(move |c: CoreEdit| {
                c.overrides.clear(c.tree, id.as_deref());
                Ok(c.overrides.list())
            }))
        }
        _ => return None,
    })
}
