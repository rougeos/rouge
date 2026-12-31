//! The inspect interface: how tests and agent tools see and drive a running app, whatever
//! draws it. A backend implements [`Inspector`]; [`serve`] exposes it on a Unix socket as one
//! JSON request per line and one JSON reply per line (`docs/protocol.md`, "Inspect").
//!
//! Tests and tools use only this, never a renderer's own inspection tools
//! (specs/13-app-framework.md, section 2).

use std::io::{BufRead, BufReader, Write};
use std::sync::Arc;

use serde::Serialize;
use serde_json::{Value, json};

use crate::style::Color;

/// One node of the accessibility tree as an assistive technology or an agent sees it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct InspectNode {
    /// The node's stable id (the `id` prop), if it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Our role name (ARIA's), or `group`.
    pub role: String,
    /// The accessible name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The accessible description, if it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A text field's text, or another value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// `[x, y, width, height]` in points, relative to the window's content.
    pub bounds: [f32; 4],
    /// States such as `focused`, `checked`, `disabled`, `selected`, `focusable`; a column header
    /// sorting its table says `ascending` or `descending`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub states: Vec<String>,
    /// A text field's words marked as misspelled, in order, as the platform's checker marked
    /// them (T317); none in a field that is not checked, and never in a secure field.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub misspelled: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<InspectNode>,
}

impl InspectNode {
    /// The first node with this id, depth first.
    pub fn find(&self, id: &str) -> Option<&InspectNode> {
        if self.id.as_deref() == Some(id) {
            return Some(self);
        }
        self.children.iter().find_map(|c| c.find(id))
    }
}

/// What is drawn for one node in the last frame, while it moves: the values an animation is
/// passing through, not the ones it is heading for.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Drawn {
    /// `[x, y, width, height]` in window points, as drawn.
    pub bounds: [f32; 4],
    /// Where its layout is heading: the bounds it will have at rest.
    pub target: [f32; 4],
    /// Its own opacity as drawn, its entrance or exit included (0 to 1).
    pub opacity: f32,
    /// Its scale as drawn, its entrance or exit included (1 at rest).
    pub scale: f32,
    /// Its fill colour as drawn, `#rrggbbaa`, if it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    /// Some property of it is still moving.
    pub moving: bool,
    /// It has been removed and is playing its exit.
    pub exiting: bool,
    /// A draggable element (docs/drags.md): `offset`, how far from the app's placement it is drawn
    /// now, and `held`, whether a press holds it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dragging: Option<Value>,
}

/// What can be done to a node by id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// What a click or Return does.
    Press,
    Focus,
}

impl Action {
    pub fn parse(s: &str) -> Option<Action> {
        match s {
            "press" | "click" => Some(Action::Press),
            "focus" => Some(Action::Focus),
            _ => None,
        }
    }
}

/// The requests that take a window take one of several by its `id` (T820), or a shell surface in an
/// app of shell surfaces by its name (T543): `surface` (`docs/backend.md`, "The inspect interface").
/// Without one they take the window the person used last, or the one surface shown, and answer an
/// error when no surface or several are.
pub trait Inspector: Send + Sync {
    /// The accessibility tree of the window; in an app of shell surfaces, a `shell` root with a
    /// `shellSurface` node per surface, each holding its content.
    fn tree(&self, surface: Option<&str>) -> Result<InspectNode, String>;
    /// Performs an action on the node with this id.
    fn act(&self, id: &str, action: Action, surface: Option<&str>) -> Result<(), String>;
    /// Runs the item of the window's menu bar with this number, as the desktop's bar does: sends the app
    /// [`crate::protocol::Event::MenuItem`].
    fn menu_item(&self, _number: u32, _surface: Option<&str>) -> Result<(), String> {
        Err("this backend cannot run a menu's item".into())
    }
    /// Writes an image of the window's content to `path` (PNG): the whole window, or only the
    /// area `[x, y, width, height]` in window points.
    fn snapshot(&self, path: &str, area: Option<[f32; 4]>, surface: Option<&str>) -> Result<(), String>;
    /// Waits until nothing is animating and no work is pending, or `timeout_s` passes; in every
    /// window when none is named.
    fn wait_idle(&self, timeout_s: f64, surface: Option<&str>) -> Result<(), String>;
    /// How many frames have been presented.
    fn frames(&self, surface: Option<&str>) -> Result<u64, String>;
    /// Draws one more frame, even with nothing changed, and answers once it is on screen: what
    /// a picture taken after it shows is at least everything applied before the request
    /// (`docs/protocol.md`, "Inspect"). The answer: `frame`, the sequence number of the frame
    /// drawn for it; `batch`, the last batch applied before it; `shown`, `"display"` when the
    /// display system confirmed the frame was shown (with `shownAt`, ms on the window's clock),
    /// `"sent"` when the platform gives no such confirmation and the frame was only handed to
    /// it; or `discarded: true` when the window hid or lost its surface first.
    fn present(&self, _timeout_s: f64) -> Result<Value, String> {
        Err("this backend cannot present on request".into())
    }
    /// Draws the window in the light (`Some(false)`) or dark (`Some(true)`) appearance, or
    /// follows the system again (`None`). Stands in for the desktop's colour-scheme signal.
    fn appearance(&self, _dark: Option<bool>) -> Result<(), String> {
        Err("this backend cannot switch the appearance".into())
    }
    /// Test only: draws the window as if the system asked for reduced motion (`Some(true)`) or
    /// did not (`Some(false)`), or follows the system again (`None`). Stands in for the
    /// accessibility setting, which a test cannot change.
    fn reduced_motion(&self, _on: Option<bool>) -> Result<(), String> {
        Err("this backend cannot override reduced motion".into())
    }
    /// In the checks' build only: the window's animation clock runs at `scale` of real time
    /// (`None`: at real time), so that a check sees more frames of a motion on a slow machine
    /// (T2600).
    #[cfg(feature = "test-hooks")]
    fn motion_scale(&self, _scale: Option<f32>) -> Result<(), String> {
        Err("this backend cannot slow its animation clock".into())
    }
    /// Tests only: `set` stands in for the desktop's word on the accent (`Some(None)` follows the
    /// desktop again). Answers the accent in light as it is, and as it was in the program's first
    /// frame.
    fn accent(&self, _set: Option<Option<Color>>) -> Result<[Color; 2], String> {
        Err("this backend follows no accent".into())
    }
    /// What is drawn now for each of these ids, all from the same frame, in order; `None` for
    /// an id with nothing drawn. Tests sample motion with it (docs/backend.md).
    fn drawn(&self, _ids: &[String], _surface: Option<&str>) -> Result<Vec<Option<Drawn>>, String> {
        Err("this backend cannot report what it draws".into())
    }
    // The review requests (crate::review) need these three.
    /// Where the elements were drawn in the last frame, and the device scale.
    fn layout(&self, _surface: Option<&str>) -> Result<crate::review::Layout, String> {
        Err("this backend cannot report its layout".into())
    }
    /// The root of the tree that a request for `surface` is about ([`crate::tree::Tree::roots`]).
    fn root(&self, _surface: Option<&str>) -> Result<crate::NodeId, String> {
        Ok(crate::ROOT)
    }
    /// Runs `f` on the drawing thread with read access to the core's tree and overrides.
    fn read_core(&self, _f: crate::review::ReadFn) -> Result<Value, String> {
        Err("this backend gives no access to the core's tree".into())
    }
    /// Runs `f` on the drawing thread with write access, then applies the focus effects it
    /// queued and draws again.
    fn write_core(&self, _f: crate::review::EditFn) -> Result<Value, String> {
        Err("this backend gives no access to the core's tree".into())
    }
    /// Asks for the window's content to be this size in points (a test or review tool's request;
    /// the platform may refuse), and answers the size the window was given: never smaller than
    /// the minimum it states (kit.minSize; kit/docs/shell-surfaces.md).
    fn resize(&self, _width: f32, _height: f32, _surface: Option<&str>) -> Result<(f32, f32), String> {
        Err("this backend cannot resize its window".into())
    }
    /// The window's animation clock, for pictures of a movement at exact times (`kit-canvas
    /// film`; off-screen only). With `advance_ms`, the clock stops following real time (from the
    /// first such call), moves by that many milliseconds once the app has answered the input sent
    /// before, and the frame of that time is drawn before the answer: the clock's seconds. With
    /// 0, the frame is drawn and no time passes. Answers the animation time in seconds. Without it, the clock follows real time again.
    /// The app's own timers go by real time throughout.
    fn clock(&self, _advance_ms: Option<f32>, _surface: Option<&str>) -> Result<f64, String> {
        Err("this backend cannot move its clock".into())
    }
    /// A pointer or key input as a person makes it, through the renderer's own input path
    /// (off-screen only): the pointer put on a node, pressed, let go, or a key typed into what
    /// has the focus.
    fn input(&self, _input: &Input, _surface: Option<&str>) -> Result<(), String> {
        Err("this backend cannot take input".into())
    }
    /// Virtual lists, for checks that no frame shows an empty row slot (D70). Without `record`,
    /// the current state: for each list, the rows the last presented frame showed and which of
    /// them were empty slots. With `record: true`, starts recording every presented frame (its
    /// time, and the empty slots it showed per list) and the waits for rows; `record: false`
    /// stops and returns the recording (`docs/lists.md`, "Checking it").
    fn lists(&self, _record: Option<bool>) -> Result<Value, String> {
        Err("this backend cannot report its lists".into())
    }
    /// The window's busy state (docs/threads.md): whether the app is answering, since when it has
    /// not, and each period it did not past the limit. Answered without the interface thread.
    fn busy(&self) -> Result<Value, String> {
        Err("this backend cannot report a busy state".into())
    }
    /// What the process holds, by who holds it (T541): the core's tree (the entries of each of
    /// its tables) and the backend's own, and the allocator's bytes in use against those it
    /// keeps free. Answered with no window too. `trim`: the allocator first gives back what it
    /// can, to measure how much of what it holds is free (a measurement's, not an app's).
    fn memory(&self, _trim: bool) -> Result<Value, String> {
        Err("this backend cannot report its memory".into())
    }
    /// The delay of the recent drags (docs/protocol.md, "Drag delay"): for each pointer input
    /// of a `track` gesture, the time to the frame that showed it and the stages between, and
    /// the frame intervals meanwhile. Read only, recorded always, answered without the
    /// interface thread.
    fn drags(&self) -> Result<Value, String> {
        Err("this backend cannot report drags".into())
    }
    /// Scrolls the scroll area or list with this id to `y` points from its top: at once
    /// (`glide_ms` none), or gliding there over about `glide_ms` milliseconds, as a fling does.
    fn scroll(&self, _id: &str, _y: f32, _glide_ms: Option<f32>) -> Result<(), String> {
        Err("this backend cannot scroll by id".into())
    }
    /// Every element drawn in the last frame that is not at rest: entering or leaving, or with
    /// any change still playing (place, size, opacity, colour, transform); one that draws
    /// nothing is left out. Each with its `id` (or the backend's key), `path`, `opacity` as drawn (its
    /// own times its layer's), `bounds`, and `target` when it differs. The first-frame checks
    /// read it (tests/lib/frames.py).
    fn unsettled(&self, _surface: Option<&str>) -> Result<Value, String> {
        Err("this backend cannot report what is moving".into())
    }
    /// The window itself, as the platform has it: `titleBar` (`shown` or `hidden`, as the app
    /// asked), `frameless` (the window has no title bar of the platform's: the request changed
    /// it here), `controls`, the frames of the window's own controls that are over the app's
    /// content (`[x, y, width, height]` in window points, from the start: macOS's three buttons
    /// in a window without its title bar; none in full screen, under a title bar of the
    /// platform's, or where the platform has none), and `fullScreen`. `windows`: the `id` of each one
    /// open (null for one that has none), in the order they opened.
    fn window(&self, _surface: Option<&str>) -> Result<Value, String> {
        Err("this backend cannot report its window".into())
    }
}

/// What `input` sends: at the node with this id, or a key by its name ("tab", "escape", "a").
#[derive(Debug, PartialEq, Eq)]
pub enum Input {
    Hover(String),
    Down(String),
    Up(String),
    Click(String),
    Key(String),
}

impl Input {
    /// The input of a request's `type`, with its `id` or `name`.
    pub fn parse(kind: &str, id: Option<String>, name: Option<String>) -> Result<Input, String> {
        let at = |id: Option<String>| id.ok_or_else(|| format!("input {kind} needs an id"));
        match kind {
            "hover" => Ok(Input::Hover(at(id)?)),
            "down" => Ok(Input::Down(at(id)?)),
            "up" => Ok(Input::Up(at(id)?)),
            "click" | "press" => Ok(Input::Click(at(id)?)),
            "key" => Ok(Input::Key(name.ok_or("input key needs a name")?)),
            _ => Err(format!("unknown input type {kind:?}")),
        }
    }
}

/// Which of an app's shell surfaces a request for `surface` takes (T543): `declared`, each
/// surface's name and whether it is asked to be shown, in order. The one named, which must be
/// shown; without a name, the one shown, and an error when none or several are.
pub fn surface_for(surface: Option<&str>, declared: &[(&str, bool)]) -> Result<Option<usize>, String> {
    let names = |shown_only: bool| declared.iter().filter(|d| d.1 || !shown_only).map(|d| d.0).collect::<Vec<_>>().join(", ");
    match surface {
        Some(n) => {
            let i = declared.iter().position(|d| d.0 == n).ok_or_else(|| format!("no shell surface {n:?} (declared: {})", names(false)))?;
            if declared[i].1 { Ok(Some(i)) } else { Err(format!("shell surface {n:?} is not shown")) }
        }
        None => {
            let shown: Vec<usize> = (0..declared.len()).filter(|&i| declared[i].1).collect();
            match shown.as_slice() {
                [one] => Ok(Some(*one)),
                [] => Err(format!("no shell surface is shown (declared: {})", names(false))),
                many => Err(format!("{} shell surfaces are shown ({}): name one with \"surface\"", many.len(), names(true))),
            }
        }
    }
}

/// Answers one request line.
pub fn handle(ins: &dyn Inspector, line: &str) -> Value {
    let reply = (|| -> Result<Value, String> {
        let v: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        let surface = s("surface");
        let surface = surface.as_deref();
        match v.get("op").and_then(Value::as_str).unwrap_or("") {
            "tree" => Ok(serde_json::to_value(ins.tree(surface)?).map_err(|e| e.to_string())?),
            "act" => {
                let id = s("id").ok_or("act needs an id")?;
                let action = s("action").unwrap_or_else(|| "press".into());
                ins.act(&id, Action::parse(&action).ok_or_else(|| format!("unknown action {action}"))?, surface)?;
                Ok(json!(true))
            }
            "menuitem" => {
                let number = v.get("number").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()).ok_or("menuitem needs a number")?;
                ins.menu_item(number, surface)?;
                Ok(json!(true))
            }
            "snapshot" => {
                // The area: a node's bounds (`id`), a rectangle (`rect`), or the whole window.
                let area = if let Some(id) = s("id") {
                    let tree = ins.tree(surface)?;
                    let n = tree.find(&id).ok_or_else(|| format!("no node {id}"))?;
                    Some(n.bounds)
                } else if let Some(r) = v.get("rect").and_then(Value::as_array) {
                    let at = |i: usize| r.get(i).and_then(Value::as_f64).map(|x| x as f32).ok_or("rect is [x, y, width, height]");
                    Some([at(0)?, at(1)?, at(2)?, at(3)?])
                } else {
                    None
                };
                if let Some(a) = area
                    && (a[2] <= 0.0 || a[3] <= 0.0)
                {
                    return Err("the area to snapshot is empty".into());
                }
                ins.snapshot(&s("path").ok_or("snapshot needs a path")?, area, surface)?;
                Ok(json!(true))
            }
            "appearance" => {
                let dark = match v.get("dark") {
                    None | Some(Value::Null) => None,
                    Some(Value::Bool(b)) => Some(*b),
                    Some(o) => return Err(format!("appearance: dark is true, false or null, not {o}")),
                };
                ins.appearance(dark)?;
                Ok(json!(true))
            }
            "reduced_motion" => {
                let on = match v.get("on") {
                    None | Some(Value::Null) => None,
                    Some(Value::Bool(b)) => Some(*b),
                    Some(o) => return Err(format!("reduced_motion: on is true, false or null, not {o}")),
                };
                ins.reduced_motion(on)?;
                Ok(json!(true))
            }
            #[cfg(feature = "test-hooks")]
            "motion_scale" => {
                let scale = match v.get("scale") {
                    None | Some(Value::Null) => None,
                    Some(k) => Some(k.as_f64().filter(|k| (0.05..=1.0).contains(k)).ok_or("motion_scale: scale is from 0.05 to 1, or null")? as f32),
                };
                ins.motion_scale(scale)?;
                Ok(json!(true))
            }
            "accent" => {
                let set = match v.get("color") {
                    None => None,
                    Some(Value::Null) => Some(None),
                    Some(c) => Some(Some(c.as_str().and_then(Color::parse_hex).ok_or("accent: color is #rrggbb or null")?)),
                };
                let [now, first] = ins.accent(set)?.map(|c| format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b));
                Ok(json!({ "now": now, "first": first }))
            }
            "idle" => {
                ins.wait_idle(v.get("timeout").and_then(Value::as_f64).unwrap_or(5.0), surface)?;
                Ok(json!(true))
            }
            "frames" => Ok(json!(ins.frames(surface)?)),
            "present" => ins.present(v.get("timeout").and_then(Value::as_f64).unwrap_or(10.0)),
            "drawn" => {
                // One node (`id`: its state or null), or several from the same frame (`ids`: an
                // object by id).
                if let Some(id) = s("id") {
                    let one = ins.drawn(std::slice::from_ref(&id), surface)?.into_iter().next().flatten();
                    return serde_json::to_value(one).map_err(|e| e.to_string());
                }
                let ids: Vec<String> = v
                    .get("ids")
                    .and_then(Value::as_array)
                    .ok_or("drawn needs an id or ids")?
                    .iter()
                    .map(|x| x.as_str().map(str::to_string).ok_or("drawn: ids are strings"))
                    .collect::<Result<_, _>>()?;
                let got = ins.drawn(&ids, surface)?;
                let mut out = serde_json::Map::new();
                for (id, d) in ids.into_iter().zip(got) {
                    out.insert(id, serde_json::to_value(d).map_err(|e| e.to_string())?);
                }
                Ok(Value::Object(out))
            }
            "lists" => ins.lists(v.get("record").and_then(Value::as_bool)),
            "busy" => ins.busy(),
            "memory" => ins.memory(v.get("trim").and_then(Value::as_bool).unwrap_or(false)),
            // Off-screen pictures (crate::picture): kept by the core, whichever backend renders.
            "pictures" => crate::picture::report(s("path").as_deref()),
            "drags" => ins.drags(),
            "scroll" => {
                let id = s("id").ok_or("scroll needs an id")?;
                let y = v.get("y").and_then(Value::as_f64).ok_or("scroll needs y")? as f32;
                ins.scroll(&id, y, v.get("glide").and_then(Value::as_f64).map(|g| g as f32))?;
                Ok(json!(true))
            }
            "unsettled" => ins.unsettled(surface),
            "clock" => {
                let advance = match v.get("advance") {
                    None | Some(Value::Null) => None,
                    Some(ms) => Some(ms.as_f64().filter(|ms| (0.0..=10_000.0).contains(ms)).ok_or("clock advances by 0 to 10000 ms")? as f32),
                };
                Ok(json!({"t": ins.clock(advance, surface)?}))
            }
            "input" => {
                let kind = s("type").ok_or("input needs a type")?;
                ins.input(&Input::parse(&kind, s("id"), s("name"))?, surface)?;
                Ok(json!(true))
            }
            "window" => ins.window(surface),
            o => crate::review::handle(ins, o, &v).unwrap_or_else(|| Err(format!("unknown inspect op {o:?}"))),
        }
    })();
    match reply {
        Ok(r) => json!({"ok": r}),
        Err(e) => json!({"error": e}),
    }
}

/// Serves the inspect interface on a Unix socket at `path`, on a thread of its own, one thread
/// per client. The socket is removed first if it exists.
#[cfg(unix)]
pub fn serve(path: &str, ins: Arc<dyn Inspector>) -> std::io::Result<()> {
    use std::os::unix::net::UnixListener;
    let _ = std::fs::remove_file(path);
    let listener = UnixListener::bind(path)?;
    std::thread::Builder::new().name("inspect".into()).spawn(move || {
        for conn in listener.incoming() {
            let Ok(conn) = conn else { continue };
            let ins = ins.clone();
            let _ = std::thread::Builder::new().name("inspect-client".into()).spawn(move || {
                let Ok(mut out) = conn.try_clone() else { return };
                for line in BufReader::new(conn).lines() {
                    let Ok(line) = line else { break };
                    if line.trim().is_empty() {
                        continue;
                    }
                    let reply = handle(ins.as_ref(), &line);
                    // In one piece: written by its parts, each bracket and name was a write of its own (T1394).
                    if out.write_all(format!("{reply}\n").as_bytes()).is_err() {
                        break;
                    }
                }
            });
        }
    })?;
    Ok(())
}
