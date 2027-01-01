//! The core's inspect interface, implemented on Rune's own inspect socket.
//!
//! Rune's tooling serves a JSON-RPC socket with its accessibility tree, actions, frame capture
//! and waits. The backend starts Rune with that socket at a private path next to ours and
//! translates: our requests become Rune's methods, and Rune's accessibility dump becomes our
//! [`InspectNode`]s with our role names. Nothing outside this file knows Rune's socket exists.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

use kit_core::NodeId;
use kit_core::inspect::{Action, Drawn, Input, InspectNode, Inspector};
use kit_core::protocol::Event;
use kit_core::review::{CoreEdit, CoreView, DrawnFont, EditFn, Layout, Placed, ReadFn};
use kit_core::role::Role;
use kit_core::style::{Color, Env};
use serde_json::{Value, json};

use crate::host::{Host, OWN_WINDOW, Slot};
use crate::{drawers, windows};

/// Where Rune's own socket goes, for our socket at `path`.
pub fn renderer_socket(path: &str) -> String {
    format!("{path}.renderer")
}

pub struct RuneInspector {
    socket: String,
}

impl RuneInspector {
    pub fn new(ours: &str) -> RuneInspector {
        RuneInspector { socket: renderer_socket(ours) }
    }

    fn call(&self, method: &str, params: Value, timeout: Duration) -> Result<Value, String> {
        // Rune opens its socket once its loop runs; wait for it a little.
        let start = Instant::now();
        let mut s = loop {
            match UnixStream::connect(&self.socket) {
                Ok(s) => break s,
                // A path over the system's limit (103 bytes on macOS, 107 on Linux) never connects:
                // said at once. The renderer itself binds such a path, through an alias.
                Err(e) if e.kind() == std::io::ErrorKind::InvalidInput || start.elapsed() > Duration::from_secs(10) => {
                    return Err(format!("renderer inspect socket {} ({} bytes): {e}", self.socket, self.socket.len()));
                }
                Err(_) => std::thread::sleep(Duration::from_millis(20)),
            }
        };
        s.set_read_timeout(Some(timeout)).map_err(|e| e.to_string())?;
        let mut req = json!({"jsonrpc": "2.0", "id": 1, "method": method});
        if !params.is_null() {
            req["params"] = params;
        }
        writeln!(s, "{req}").map_err(|e| e.to_string())?;
        let mut line = String::new();
        BufReader::new(s).read_line(&mut line).map_err(|e| e.to_string())?;
        let v: Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
        if let Some(err) = v.get("error") {
            return Err(err.get("message").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| err.to_string()));
        }
        Ok(v.get("result").cloned().unwrap_or(Value::Null))
    }

    /// The renderer's dump of one window. One that has opened and is not drawn yet has no tree to
    /// give (kit/patches/rune, `undrawn-window-tree`): asked again until it is drawn.
    fn tree(&self, params: Value) -> Result<Value, String> {
        let end = Instant::now() + Duration::from_secs(20);
        loop {
            let r = self.call("tree", params.clone(), Duration::from_secs(20))?;
            if r.get("tree").and_then(|t| t.get("accessibility")).is_none_or(|a| !a.is_null()) {
                return Ok(r);
            }
            if Instant::now() > end {
                return Err("the window has opened and is not drawn yet".into());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Waits, until `end`, for the window named to be idle as the renderer has it, or without a name for
    /// every window that shows something.
    fn wait_windows_idle(&self, surface: Option<&str>, end: Instant) -> Result<(), String> {
        let slots = match surface.map(|_| target(surface)).transpose()? {
            Some(Target::Window(slot)) => vec![slot],
            _ => windows::on_screen(),
        };
        // With none open the app's own answers, as it does for an app of one window.
        for slot in if slots.is_empty() { vec![OWN_WINDOW] } else { slots } {
            let left = end.saturating_duration_since(Instant::now()).as_secs_f64().max(0.5);
            let of = Target::Window(slot);
            let waited = self.call("wait", of.address(json!({"idle": true, "timeout": left})), Duration::from_secs_f64(left + 5.0));
            // Closed meanwhile: nothing to wait for.
            if slot == OWN_WINDOW || windows::is_open(slot) {
                waited?;
            }
        }
        Ok(())
    }

    /// A shell surface's idle. The renderer's own `wait` takes windows only; for a window it
    /// answers on the first turn of its loop that is idle with a frame presented. Here each read
    /// asks first whether the app has answered every event and every batch it sent is applied
    /// (busy.rs), then the overlay's idle and presented frame in the renderer's `windows` answer,
    /// and no picture is loading; reads are `IDLE_READ` apart, and two in a row must say idle with
    /// the same frame.
    ///
    /// Which condition closes which gap: a batch counts as outstanding until the overlay's loop
    /// has applied it (`busy::batch_applied` runs inside the update that marks the overlay
    /// changed), and that is asked before the overlay's state, so a batch applied before the
    /// read has already made the overlay busy when its state is read; one read covers the app's
    /// batches. The second read guards something narrower: a frame the overlay is about to draw
    /// for a reason that is not a batch of the app's (the renderer's own wakes: a timer, a
    /// picture arriving, a press's own look), read in the instant before its loop takes the
    /// wake. `IDLE_READ` is a frame at 60 Hz, and an unchanged frame count says nothing was drawn
    /// between the two reads. With KIT_SHELL_TRACE each read is said on standard error.
    fn wait_overlay_idle(&self, overlay: &str, timeout_s: f64) -> Result<(), String> {
        let end = Instant::now() + Duration::from_secs_f64(timeout_s);
        let mut before: Option<u64> = None;
        let mut last = Value::Null;
        while Instant::now() < end {
            let outstanding = crate::busy::outstanding();
            let r = self.call("windows", Value::Null, Duration::from_secs(5))?;
            let me = r
                .get("windows")
                .and_then(Value::as_array)
                .and_then(|a| a.iter().find(|w| w.get("key").and_then(Value::as_str) == Some(overlay)).cloned())
                .ok_or_else(|| format!("the renderer has no overlay {overlay}"))?;
            let frame = me.get("frame").and_then(Value::as_u64).unwrap_or(0);
            let loading = crate::image::loading();
            let said = me.get("idle").and_then(Value::as_bool).unwrap_or(false);
            let idle = said && frame > 0 && outstanding == (0, 0) && !loading;
            crate::shell::trace_at(&format!("idle read: overlay idle {said}, frame {frame}, outstanding {outstanding:?}, loading {loading}"));
            if idle && before == Some(frame) {
                return Ok(());
            }
            before = idle.then_some(frame);
            last = me;
            std::thread::sleep(IDLE_READ);
        }
        Err(format!("shell surface not idle after {timeout_s} s: {last}"))
    }
}

/// Between two reads of idle: a frame at 60 Hz.
const IDLE_READ: Duration = Duration::from_millis(16);

/// What a request takes.
enum Target {
    Window(Slot),
    /// A shell surface, by the renderer's name for its overlay.
    Surface(&'static str),
}

impl Target {
    /// `params` for the renderer, with what they address: nothing for the app's own window, which it
    /// takes by itself.
    fn address(&self, mut params: Value) -> Value {
        let name = match self {
            Target::Window(slot) => windows::key(*slot),
            Target::Surface(overlay) => Some(overlay.to_string()),
        };
        if let Some(name) = name {
            params["window"] = json!(name);
        }
        params
    }
}

/// What a request for `surface` takes. Of an app's windows, the one with that `id`, or without one
/// that the person used last (T820; the app's own when none is open). Of its shell surfaces, the one
/// of that name, or without one the only one asked to be shown, and an error when none or several
/// are (T543).
fn target(surface: Option<&str>) -> Result<Target, String> {
    if crate::shell::active() {
        let all = crate::shell::addressed();
        let declared: Vec<(&str, bool)> = all.iter().map(|a| (a.name.as_str(), a.overlay.is_some())).collect();
        let overlay = kit_core::inspect::surface_for(surface, &declared)?.and_then(|i| all[i].overlay);
        return overlay.map(Target::Surface).ok_or_else(|| "no shell surface is shown".into());
    }
    let Some(id) = surface else { return Ok(Target::Window(windows::used_last().map_or(OWN_WINDOW, |(slot, _)| slot))) };
    let open = windows::named();
    let named = open.iter().find(|(_, name)| name.as_deref() == Some(id));
    named.map(|(slot, _)| Target::Window(*slot)).ok_or_else(|| {
        let names: Vec<&str> = open.iter().filter_map(|(_, name)| name.as_deref()).collect();
        format!("no window with the id {id:?} is open (open: {}, with these ids: {})", open.len(), names.join(", "))
    })
}

/// The slot of the window or the shell surface that a request for `surface` takes.
fn slot_for(surface: Option<&str>) -> Result<Slot, String> {
    match target(surface)? {
        Target::Window(slot) => Ok(slot),
        Target::Surface(overlay) => crate::shell::slot_of(overlay).ok_or_else(|| "no shell surface is shown".to_string()),
    }
}

/// What `f` answers in the state that draws the window `slot`.
fn in_window<T: Send + 'static>(slot: Slot, f: impl FnOnce(&Host) -> T + Send + 'static) -> Result<T, String> {
    let (send, recv) = std::sync::mpsc::channel();
    let read = move |h: &mut Host, _tx: &mut rune::Tx| {
        let _ = send.send(f(h));
        false
    };
    match drawers::of_slot(slot) {
        Some(d) => d.update_if(read),
        None => crate::HANDLE.get().ok_or("not running")?.app.update_if(read),
    }
    recv.recv_timeout(Duration::from_secs(10)).map_err(|_| "the interface thread did not answer in 10 s".into())
}

/// The content of a tree the renderer dumped: the children of its accessibility root.
fn content_of(r: &Value) -> Result<Vec<InspectNode>, String> {
    let acc = r.get("tree").and_then(|t| t.get("accessibility")).ok_or("no accessibility tree")?;
    Ok(convert(acc).children)
}

/// `tree` with what the open popups hold (popups.rs): each one's elements under the element it opened
/// from, or at the end when that one is in no tree (a point's stand-in), in window points. Those of
/// the window `of`; in an app of shell surfaces every one, each in the surface it hangs from: another
/// may hold an element of the same id.
#[cfg(feature = "overlay-surfaces")]
fn with_popups(mut tree: InspectNode, of: Option<Slot>) -> Result<InspectNode, String> {
    if !crate::popups::enabled() {
        return Ok(tree);
    }
    for held in on_tree(|_| crate::popups::held())?.into_iter().filter(|held| of.is_none_or(|slot| slot == held.at)) {
        let v: Value = serde_json::from_str(&held.tree).map_err(|e| format!("a popup's tree: {e}"))?;
        let mut nodes = convert(&v).children;
        nodes.iter_mut().for_each(|n| shift(n, held.origin));
        let within = match &held.surface {
            Some(name) => tree.children.iter_mut().find(|c| c.id.as_ref() == Some(name)),
            None => Some(&mut tree),
        };
        let Some(within) = within else { continue };
        match find_mut(within, &held.anchor) {
            Some(n) => n.children.extend(nodes),
            None => within.children.extend(nodes),
        }
    }
    Ok(tree)
}

#[cfg(not(feature = "overlay-surfaces"))]
fn with_popups(tree: InspectNode, _of: Option<Slot>) -> Result<InspectNode, String> {
    Ok(tree)
}

#[cfg(feature = "overlay-surfaces")]
fn shift(n: &mut InspectNode, by: [f32; 2]) {
    n.bounds[0] += by[0];
    n.bounds[1] += by[1];
    n.children.iter_mut().for_each(|c| shift(c, by));
}

#[cfg(feature = "overlay-surfaces")]
fn find_mut<'a>(n: &'a mut InspectNode, id: &str) -> Option<&'a mut InspectNode> {
    if n.id.as_deref() == Some(id) {
        return Some(n);
    }
    n.children.iter_mut().find_map(|c| find_mut(c, id))
}

/// `tree` with the names of its password fields. The renderer's dump leaves such a field's name out
/// with its text, while a screen reader is given the name (T984); so is this: the one the app gave.
/// What was typed is nowhere in the tree. One whose text the app never has says `empty` or `filled`
/// (password.rs). `slot`: the window it is of; none for the shell surfaces together.
fn with_password_names(mut tree: InspectNode, slot: Option<Slot>) -> Result<InspectNode, String> {
    let mut unnamed = Vec::new();
    each_unnamed_field(&mut tree, &mut |n| unnamed.extend(n.id.clone()));
    if unnamed.is_empty() {
        return Ok(tree);
    }
    let names: HashMap<String, (Option<String>, Option<&'static str>)> = in_window(slot.unwrap_or(OWN_WINDOW), move |host| {
        let t = host.tree();
        let find = |id: &str| if slot.is_some() { t.find_key_in(host.root, id) } else { t.find_key(id) };
        let of = |id: &str| {
            let id = find(id)?;
            let holds = t.inputs.get(&id).filter(|i| i.password.is_some()).map(|i| if i.told.empty { "empty" } else { "filled" });
            Some((t.nodes.get(&id).filter(|n| n.props.secure)?.props.label.clone(), holds))
        };
        unnamed.into_iter().filter_map(|id| of(&id).map(|said| (id, said))).collect()
    })?;
    each_unnamed_field(&mut tree, &mut |n| {
        if let Some((label, holds)) = n.id.as_ref().and_then(|id| names.get(id)) {
            n.label = label.clone();
            n.states.extend(holds.map(String::from));
        }
    });
    Ok(tree)
}

/// `tree` without the recovery keys that are drawn (kit_core::recovery_keys): a screen reader is told them,
/// a program that looks at the window is not. The element that draws one says so itself, so the answer is
/// the same while it still shows a key that has just been wiped. A held key's text anywhere else is left
/// out too.
fn without_keys(mut tree: InspectNode) -> InspectNode {
    if tree.description.as_deref() == Some(kit_core::recovery_keys::MARK) {
        (tree.label, tree.description, tree.value) = (Some("recovery key, shown".into()), None, None);
        tree.children.clear();
    }
    for said in [&mut tree.label, &mut tree.description, &mut tree.value] {
        if said.as_deref().is_some_and(kit_core::recovery_keys::is_in) {
            *said = Some("recovery key, shown".into());
        }
    }
    tree.children = tree.children.into_iter().map(without_keys).collect();
    tree
}

fn each_unnamed_field<F: FnMut(&mut InspectNode)>(n: &mut InspectNode, f: &mut F) {
    if n.role == "textbox" && n.label.is_none() {
        f(n);
    }
    n.children.iter_mut().for_each(|c| each_unnamed_field(c, f));
}

/// What `f` answers on the thread that holds the tree.
fn on_tree<T: Send + 'static>(f: impl FnOnce(&Host) -> T + Send + 'static) -> Result<T, String> {
    in_window(OWN_WINDOW, f)
}

/// Rune's role names are AccessKit's in kebab case; ours are ARIA's.
fn our_role(rune: &str) -> String {
    let flat: String = rune.chars().filter(|c| *c != '-').collect();
    match flat.as_str() {
        "textinput" | "multilinetextinput" | "passwordinput" | "searchinput" => "textbox".into(),
        "label" | "paragraph" => "text".into(),
        "progressindicator" => "progressbar".into(),
        "scrollview" => "scroll".into(),
        "image" => "image".into(),
        "genericcontainer" | "group" | "window" | "pane" => "group".into(),
        "defaultbutton" => "button".into(),
        "radiobutton" => "radio".into(),
        "menuitemcheckbox" | "menuitemradio" => "menuitem".into(),
        "listboxoption" | "menulistoption" => "option".into(),
        // A separator that can be moved (a table column's resize handle) is AccessKit's splitter.
        "splitter" => "separator".into(),
        other => {
            let r = Role::parse(other);
            r.name().into()
        }
    }
}

/// Waits, until `until`, for the app to have answered the last input it was sent and the batches
/// it sent with that answer to be applied, and for no input to wait in the renderer's hold;
/// returns what is still outstanding (busy.rs, `input_outstanding`: not the streams a list or a
/// drag sends, which may never pause). The app is asked itself, so that the wait is its answer
/// time (a few ms), not the watchdog's pace: a check's presses in a row keep their own pace.
fn answers(until: Instant) -> (u64, u64) {
    let mut o = crate::busy::input_outstanding();
    let mut asked: Option<Instant> = None;
    // Input the renderer holds for the app's answer came before what waits here, as a person's
    // click before the next: it goes first.
    while (o != (0, 0) || crate::busy::input_waiting()) && Instant::now() < until {
        if o.0 > 0 && asked.is_none_or(|t| t.elapsed() >= Duration::from_millis(50)) {
            crate::busy::ask();
            asked = Some(Instant::now());
        }
        std::thread::sleep(Duration::from_millis(2));
        o = crate::busy::input_outstanding();
    }
    o
}

fn convert(v: &Value) -> InspectNode {
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    let b = v.get("bounds").and_then(Value::as_array);
    let at = |i: usize| b.and_then(|b| b.get(i)).and_then(Value::as_f64).unwrap_or(0.0) as f32;
    let raw = s("role").unwrap_or_default();
    let mut states: Vec<String> = v.get("states").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
    // The window's default button: a button, with a state that says so.
    if (raw.eq_ignore_ascii_case("default-button") || raw.eq_ignore_ascii_case("defaultbutton")) && !states.iter().any(|x| x == "default") {
        states.push("default".into())
    }
    // A column header's sort order, as a state: `ascending` or `descending`.
    if let Some(sd) = s("sort") {
        states.push(sd)
    }
    // A window frame an app draws (it has an id) keeps its role; the platform window is a group.
    let role = if raw.eq_ignore_ascii_case("window") && s("key").is_some() { "window".into() } else { our_role(&raw) };
    // An image element: its picture's state (`loading`, `shown`, `failed`) and its fit (image.rs).
    let image = s("key").as_deref().and_then(crate::image::inspect);
    if let Some((state, _)) = image {
        states.push(state.into());
    }
    InspectNode {
        id: s("key"),
        role,
        label: s("name"),
        description: s("description"),
        // A range control's value is its number when it has no text of its own.
        value: image.map(|(_, fit)| fit.to_string()).or_else(|| s("value")).or_else(|| v.get("range").and_then(|r| r.get(0)).and_then(Value::as_f64).map(|n| n.to_string())),
        bounds: [at(0), at(1), at(2), at(3)],
        states,
        // A text field's misspelled words, as the renderer's checker marked them (T317).
        misspelled: v.get("spellingErrors").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default(),
        children: v.get("children").and_then(Value::as_array).map(|a| a.iter().map(convert).collect()).unwrap_or_default(),
    }
}

impl Inspector for RuneInspector {
    fn tree(&self, surface: Option<&str>) -> Result<InspectNode, String> {
        // An app of shell surfaces has no window for the renderer to describe (shell.rs).
        // Each surface's content is the renderer's tree of its overlay, asked by the overlay's
        // name; a surface still opening may not be known to the renderer yet, and holds nothing.
        if crate::shell::active() {
            let tree = crate::shell::inspect_tree(|overlay, shown| match if shown { self.tree(json!({"window": overlay})) } else { self.call("tree", json!({"window": overlay}), Duration::from_secs(20)) } {
                Ok(r) => content_of(&r),
                Err(_) if !shown => Ok(vec![]),
                Err(e) => Err(format!("shell surface {overlay}: {e}")),
            })?;
            return Ok(without_keys(with_password_names(with_popups(tree, None)?, None)?));
        }
        let of = target(surface)?;
        let r = self.tree(of.address(json!({})))?;
        let acc = r.get("tree").and_then(|t| t.get("accessibility")).ok_or("no accessibility tree")?;
        let slot = match of {
            Target::Window(slot) => Some(slot),
            Target::Surface(_) => None,
        };
        Ok(without_keys(with_password_names(with_popups(convert(acc), slot)?, slot)?))
    }

    fn act(&self, id: &str, action: Action, surface: Option<&str>) -> Result<(), String> {
        let of = target(surface)?;
        let a = match action {
            Action::Press => "click",
            Action::Focus => "focus",
        };
        // An act names the node as it is once the app has answered the input sent before it,
        // as a person sees it before aiming (T440). The renderer only queues a press and hands
        // it to the app; until the app's answer is applied its tree is the one from before, and
        // a press on a control that answer enables is refused: two acts back to back, the first
        // enabling the second's control, failed that way. So the act first waits, up to
        // `ANSWER_WAIT`, until the app has answered every event (busy.rs: its pong) and every
        // batch it sent is applied, and acts anyway when that runs out.
        //
        // A refusal is then retried while an answer is outstanding, and for `REFUSED_FOR` after
        // none is (a commit can follow the pong that answered its event), within `ANSWER_WAIT`.
        // That is sound because a refusal changes nothing: the renderer checks the node before it
        // queues anything. A refusal that outlasts both is the answer, with what was waited for.
        const ANSWER_WAIT: Duration = Duration::from_secs(2);
        const REFUSED_FOR: Duration = Duration::from_millis(200);
        let start = Instant::now();
        let waited = || answers(start + ANSWER_WAIT);
        let mut o = waited();
        // In a popup: its own runtime, not the window's the renderer's `action` acts on.
        #[cfg(feature = "overlay-surfaces")]
        if crate::popups::enabled() {
            let at = match of {
                Target::Window(slot) => slot,
                Target::Surface(overlay) => crate::shell::slot_of(overlay).unwrap_or(OWN_WINDOW),
            };
            let key = id.to_string();
            match on_tree(move |_| crate::popups::act(at, &key, action))? {
                Some(true) => return Ok(()),
                Some(false) => return Err(format!("{id:?}, in a popup, declined {action:?}")),
                None => {}
            }
        }
        // A shell surface: the renderer's `action` takes windows only, so a press is a pointer
        // press at the node, through the renderer's own input path (its hit test, as a person's
        // press goes); nothing else is sent that way, and no other action is pretended.
        if let Target::Surface(_) = of {
            if action != Action::Press {
                return Err(format!(
                    "act {a:?} on a shell surface: the renderer takes actions on windows only, and on a surface only a press is sent, as a pointer press"
                ));
            }
            self.call("input", of.address(json!({"events": [{"type": "click", "key": id}]})), Duration::from_secs(20))?;
            return Ok(());
        }
        let mut answered_at = (o == (0, 0)).then(Instant::now);
        // Rune acts on a node of a given tree revision; ours acts by id on the current tree. When
        // the tree changes between reading the revision and acting (an animation, a commit), or
        // the window still has a commit or input queued, Rune refuses the stale revision and we
        // try again with the new one, a few ms later, for at least 20 tries and `ANSWER_WAIT`.
        let mut stale = 0;
        loop {
            let rev = self.tree(of.address(json!({})))?.get("revision").cloned().unwrap_or(json!(0));
            let e = match self.call("action", of.address(json!({"revision": rev, "key": id, "action": a})), Duration::from_secs(20)) {
                Ok(_) => return Ok(()),
                Err(e) => e,
            };
            if e.contains("stale tree revision") {
                // A commit or input the window has queued: it is gone by its next frame.
                stale += 1;
                if stale >= 20 && start.elapsed() >= ANSWER_WAIT {
                    return Err(e);
                }
                std::thread::sleep(Duration::from_millis(5));
                continue;
            }
            if !e.contains("declined action") {
                return Err(e);
            }
            let quiet = answered_at.map(|t| t.elapsed()).unwrap_or_default();
            if start.elapsed() >= ANSWER_WAIT || (o == (0, 0) && quiet >= REFUSED_FOR) {
                return Err(match o {
                    (0, 0) => format!("{e} (still refused {} ms after the app had answered the input before it)", quiet.as_millis()),
                    (ev, b) => format!("{e} (the app had not answered after {} ms: the last input {}, {b} batches not applied)", start.elapsed().as_millis(), if ev > 0 { "unanswered" } else { "answered" }),
                });
            }
            std::thread::sleep(Duration::from_millis(10));
            o = waited();
            if o == (0, 0) {
                answered_at.get_or_insert_with(Instant::now);
            } else {
                answered_at = None;
            }
        }
    }

    fn appearance(&self, dark: Option<bool>) -> Result<(), String> {
        // As the `appearance` request does.
        crate::HANDLE.get().ok_or("not running")?.set_look(dark);
        Ok(())
    }

    fn accent(&self, set: Option<Option<Color>>) -> Result<[Color; 2], String> {
        if let Some(chosen) = set {
            crate::accent::stand_in(chosen);
        }
        Ok([kit_core::accent::now(), crate::accent::of_first_frame().ok_or("nothing was drawn yet")?])
    }

    fn reduced_motion(&self, on: Option<bool>) -> Result<(), String> {
        // Read by the view, which hands it to the renderer for each build it makes.
        let h = crate::HANDLE.get().ok_or("not running")?;
        h.app.update_if(move |s: &mut crate::view::Host, _tx: &mut rune::Tx| {
            s.program.reduced_motion_override.set(on);
            false
        });
        h.update_each(|_s: &mut crate::view::Host, tx: &mut rune::Tx| {
            tx.instant();
            true
        });
        Ok(())
    }

    #[cfg(feature = "test-hooks")]
    fn motion_scale(&self, scale: Option<f32>) -> Result<(), String> {
        // Read by the view, which hands it to the renderer for each build it makes.
        let h = crate::HANDLE.get().ok_or("not running")?;
        h.app.update_if(move |s: &mut crate::view::Host, _tx: &mut rune::Tx| {
            s.program.motion_scale.set(scale);
            false
        });
        h.update_each(|_s: &mut crate::view::Host, _tx: &mut rune::Tx| true);
        Ok(())
    }

    fn clock(&self, advance_ms: Option<f32>, surface: Option<&str>) -> Result<f64, String> {
        let of = target(surface)?;
        // What the app was told before is answered, and its batches applied, before time moves.
        answers(Instant::now() + Duration::from_secs(2));
        let call = |params: Value| self.call("clock", of.address(params), Duration::from_secs(20));
        // Its animation time: `t` beside it goes by real time whatever the mode.
        let t = |r: Value| r.get("anim_t").and_then(Value::as_f64).ok_or_else(|| format!("the renderer's clock answered {r}"));
        let Some(ms) = advance_ms else { return t(call(json!({"mode": "wall"}))?) };
        // A frame at the time it is: what waits to be drawn starts its motion now, not after it.
        call(json!({"mode": "virtual", "advance": 0, "awaitFrame": true}))?;
        if ms == 0.0 {
            return t(call(json!({}))?);
        }
        call(json!({"advance": f64::from(ms) / 1000.0, "awaitFrame": true}))?;
        t(call(json!({}))?)
    }

    fn input(&self, input: &Input, surface: Option<&str>) -> Result<(), String> {
        let of = target(surface)?;
        answers(Instant::now() + Duration::from_secs(2));
        let event = match input {
            Input::Hover(id) => json!({"type": "move", "key": id}),
            Input::Down(id) => json!({"type": "down", "key": id}),
            Input::Up(id) => json!({"type": "up", "key": id}),
            Input::Click(id) => json!({"type": "click", "key": id}),
            Input::Key(name) => json!({"type": "key", "name": name}),
        };
        self.call("input", of.address(json!({"events": [event]})), Duration::from_secs(20)).map(|_| ())
    }

    fn lists(&self, record: Option<bool>) -> Result<Value, String> {
        Ok(crate::rows::report(record))
    }

    fn busy(&self) -> Result<Value, String> {
        Ok(crate::busy::report())
    }

    fn memory(&self, trim: bool) -> Result<Value, String> {
        // The tree is the interface thread's: asked there, which runs with no window too.
        let h = crate::HANDLE.get().ok_or("not running")?;
        let (send, recv) = std::sync::mpsc::channel();
        h.update_if(move |s: &mut crate::view::Host, _tx: &mut rune::Tx| {
            let mut c = s.tree().counts();
            c["template"] = crate::template::counts();
            c["rows"] = crate::rows::counts();
            let sh = crate::live::shared();
            c["shared"] = json!({ "values": sh.values.len(), "targets": sh.targets.len(), "offsets": sh.offsets.len(), "rects": sh.rects.len(),
                "scrolls": sh.scrolls.len(), "at_end": sh.at_end.len(), "ranges": sh.ranges.len(), "sizes": sh.sizes.len() });
            let _ = send.send(c);
            false
        });
        let mut tree = recv.recv_timeout(Duration::from_secs(10)).map_err(|_| "the interface thread did not answer in 10 s")?;
        // Each surface has its own: they are counted until the last has answered.
        let (send, recv) = std::sync::mpsc::channel();
        h.update_each(move |s: &mut crate::view::Host, _tx: &mut rune::Tx| {
            let _ = send.send(s.editors.len());
            false
        });
        let mut editors = 0;
        loop {
            match recv.recv_timeout(Duration::from_secs(10)) {
                Ok(n) => editors += n,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => return Err("the interface thread did not answer in 10 s".into()),
            }
        }
        tree["editors"] = json!(editors);
        let st = *crate::STATS.lock().unwrap();
        let forget = json!({ "times": st.forgets, "nodes": st.forgot_nodes, "us": st.forget_us, "max_us": st.max_forget_us });
        let (pictures, bytes) = kit_core::image::pixels_held();
        let pixels = json!({ "pictures": pictures, "bytes": bytes });
        Ok(json!({ "tree": tree, "malloc": malloc(trim), "forget": forget, "pixels": pixels }))
    }

    fn drags(&self) -> Result<Value, String> {
        Ok(crate::drags::report())
    }

    fn scroll(&self, id: &str, y: f32, glide_ms: Option<f32>) -> Result<(), String> {
        let h = crate::HANDLE.get().ok_or("not running")?;
        let (key, named) = (id.to_string(), id.to_string());
        let drawn = move |t: &kit_core::tree::Tree| t.nodes.iter().find(|(_, n)| n.key == named).map(|(id, _)| *id);
        h.update_where(drawn, move |_s: &mut crate::view::Host, tx: &mut rune::Tx| {
            match glide_ms {
                None => tx.scroll_to_instant(key, 0.0, y),
                Some(ms) => tx.scroll_to_glide(key, 0.0, y, rune::ScrollGlide::new().spring(rune::Spring::new(ms / 1000.0, 0.0)).pre_jump(false)),
            }
            false
        });
        Ok(())
    }

    fn snapshot(&self, path: &str, area: Option<[f32; 4]>, surface: Option<&str>) -> Result<(), String> {
        // The renderer draws no overlay to a picture of its own: a shell surface's picture is
        // what the display shows there (kitapp.surface_picture, docs/backend.md; T543).
        let of = target(surface)?;
        if let Target::Surface(o) = of {
            return Err(format!(
                "snapshot of shell surface {o}: the app draws no picture of a shell surface; take what the display shows there (kitapp.surface_picture)"
            ));
        }
        // Rune writes snapshots only under the working or temporary directory; ours take any
        // path, so render to a temporary file and move it.
        static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let tmp = std::env::temp_dir().join(format!("kit-snapshot-{}-{n}.png", std::process::id()));
        let tmp_s = tmp.to_str().ok_or("temporary path is not UTF-8")?;
        let mut params = json!({"path": tmp_s});
        if let Some(a) = area {
            params["rect"] = json!(a);
        }
        self.call("snap", of.address(params), Duration::from_secs(20))?;
        let r = std::fs::copy(&tmp, path).map(|_| ()).map_err(|e| format!("snapshot to {path}: {e}"));
        let _ = std::fs::remove_file(&tmp);
        r
    }

    fn wait_idle(&self, timeout_s: f64, surface: Option<&str>) -> Result<(), String> {
        if crate::shell::active() {
            let Target::Surface(overlay) = target(surface)? else { return Err("no shell surface is shown".into()) };
            return self.wait_overlay_idle(overlay, timeout_s);
        }
        // Idle includes pictures: none still loading (decoded off the frame's path, so the
        // renderer's own idle does not see them), then the frames their arrival asked for. And
        // it includes the app: the input it was sent answered, its batches applied, and no input
        // held for that answer (busy.rs, the input hold), within the timeout: the renderer's own
        // idle sees none of them, and a held click is still to come.
        //
        // And every size it was told (T2448): what is drawn to a measured size (`useViewSize`) is
        // not in the window until the app has answered. Not the other events that no input made: a
        // list that scrolls itself sends them without pause. Two reads in a row must find all this
        // with no other size told between them: a size is told after the layout, which may follow
        // the renderer saying idle, and an answer may be applied after it too.
        let end = std::time::Instant::now() + Duration::from_secs_f64(timeout_s);
        let mut asked: Option<Instant> = None;
        let mut before: Option<u64> = None;
        loop {
            answers(end);
            self.wait_windows_idle(surface, end)?;
            let (sizes, told) = crate::busy::size_outstanding();
            let loading = crate::image::loading();
            let held = crate::busy::input_waiting() || crate::busy::input_outstanding() != (0, 0);
            let quiet = sizes == (0, 0) && !loading && !held;
            if quiet && before == Some(told) {
                return Ok(());
            }
            before = quiet.then_some(told);
            if Instant::now() >= end {
                return match (loading, sizes.0) {
                    (true, _) => Err(format!("not idle after {timeout_s} s: a picture is still loading")),
                    (false, 0) => Ok(()),
                    (false, _) => Err(format!("not idle after {timeout_s} s: the app has not answered the size it was told")),
                };
            }
            // Asked, so that the wait is the app's answer time and not the watchdog's pace.
            if sizes.0 > 0 && asked.is_none_or(|t| t.elapsed() >= Duration::from_millis(50)) {
                crate::busy::ask();
                asked = Some(Instant::now());
            }
            std::thread::sleep(IDLE_READ);
        }
    }

    fn drawn(&self, ids: &[String], surface: Option<&str>) -> Result<Vec<Option<Drawn>>, String> {
        // Rune's tree dump lists every drawn element with its presented rectangle, the target
        // when it differs, and its opacity, scale and fill as drawn this frame. One dump answers
        // every id, so they come from the same frame.
        let of = target(surface)?;
        let slot = if let Target::Window(slot) = of { Some(slot) } else { None };
        let r = self.tree(of.address(json!({})))?;
        let els = r.get("tree").and_then(|t| t.get("elements")).and_then(Value::as_array).ok_or("no element list")?;
        Ok(ids
            .iter()
            .map(|id| {
                let is = |e: &&Value, k: &str| e.get(k).and_then(Value::as_str) == Some(id.as_str());
                els.iter().find(|e| is(e, "testId")).or_else(|| els.iter().find(|e| is(e, "key"))).map(|e| {
                    let mut d = drawn_of(e);
                    d.dragging = crate::draggable::dragging(id, slot);
                    d
                })
            })
            .collect())
    }

    fn unsettled(&self, surface: Option<&str>) -> Result<Value, String> {
        // From Rune's element dump: an element whose entrance, exit or any change is playing is
        // marked moving (or exiting). Where it is drawn against its target is not a sign: the
        // content of a scrolled area is drawn at its scroll offset, and a hidden scroll bar keeps
        // a target of nothing. One that draws nothing (invisible, or of no size) is left out; an
        // entrance that starts invisible is seen in the frames after.
        let r = self.tree(target(surface)?.address(json!({})))?;
        let els = r.get("tree").and_then(|t| t.get("elements")).and_then(Value::as_array).ok_or("no element list")?;
        Ok(Value::Array(
            els.iter()
                .filter_map(|e| {
                    let d = drawn_of(e);
                    let moving = e.get("moving").and_then(Value::as_bool).unwrap_or(false);
                    let empty = d.bounds[2] <= 0.0 || d.bounds[3] <= 0.0;
                    if d.opacity <= 0.001 || empty || !(moving || d.exiting) {
                        return None;
                    }
                    let id = e.get("testId").or_else(|| e.get("key")).and_then(Value::as_str).unwrap_or("");
                    let mut v = json!({"id": id, "path": e.get("path"), "opacity": d.opacity, "bounds": d.bounds});
                    if d.target != d.bounds {
                        v["target"] = json!(d.target);
                    }
                    if d.exiting {
                        v["exiting"] = json!(true);
                    }
                    Some(v)
                })
                .collect(),
        ))
    }

    fn present(&self, timeout_s: f64) -> Result<Value, String> {
        crate::present::request(timeout_s)
    }

    fn window(&self, surface: Option<&str>) -> Result<Value, String> {
        // Read on the drawing thread (macOS's main thread, where AppKit is).
        let slot = if crate::shell::active() {
            OWN_WINDOW
        } else {
            match target(surface)? {
                Target::Window(slot) => slot,
                Target::Surface(_) => OWN_WINDOW,
            }
        };
        in_window(slot, move |h| {
            let mut r = crate::window::report(slot);
            // The look the window was last drawn with: inactive (its `inactive:` styles), or not.
            if let Some(o) = r.as_object_mut() {
                o.insert("inactive".into(), json!(h.env.get().is_some_and(|e| e.inactive)));
                // What the app calls it (null: nothing, and it has the app's name).
                let tree = h.tree();
                let said = tree.window_props(h.root);
                o.insert("id".into(), json!(said.and_then(|w| w.id.as_ref())));
                o.insert("title".into(), json!(said.and_then(|w| w.title.as_ref())));
                o.insert("windows".into(), json!(windows::named().into_iter().map(|(_, id)| id).collect::<Vec<_>>()));
            }
            r
        })
    }

    fn frames(&self, surface: Option<&str>) -> Result<u64, String> {
        // A program of shell surfaces has no window of its own to count (the renderer's `hello`
        // stays at 0): the frames of all its surfaces, the ones not on the screen included.
        if crate::shell::active() {
            let r = self.call("windows", Value::Null, Duration::from_secs(5))?;
            let all = r.get("windows").and_then(Value::as_array).ok_or("the renderer lists no overlays")?;
            return Ok(all.iter().filter_map(|w| w.get("frame").and_then(Value::as_u64)).sum());
        }
        if let Target::Window(slot) = target(surface)?
            && let Some(key) = windows::key(slot)
        {
            let r = self.call("windows", Value::Null, Duration::from_secs(5))?;
            let of = r.get("windows").and_then(Value::as_array).and_then(|all| all.iter().find(|w| w.get("key").and_then(Value::as_str) == Some(&key)));
            return of.and_then(|w| w.get("frame")).and_then(Value::as_u64).ok_or_else(|| format!("no frame counter for {key}"));
        }
        let r = self.call("hello", Value::Null, Duration::from_secs(3))?;
        r.get("frame").and_then(Value::as_u64).ok_or_else(|| "no frame counter".into())
    }

    // The review requests (kit_core::review): Rune's element dump for the layout, and the
    // core's state reached on the drawing thread through the app handle.

    fn layout(&self, surface: Option<&str>) -> Result<Layout, String> {
        let r = self.tree(target(surface)?.address(json!({})))?;
        let t = r.get("tree").ok_or("no tree")?;
        Ok(convert_layout(t))
    }

    fn resize(&self, width: f32, height: f32, surface: Option<&str>) -> Result<(f32, f32), String> {
        let of = target(surface)?;
        let Target::Window(slot) = of else { return Err("resize: a shell surface has the size its element says".into()) };
        // Held to the window's minimum here, as the renderer does on Linux only.
        let held = crate::min_size::at_least(slot, (width, height));
        let r = self.call("window.resize", of.address(json!({"width": held.0, "height": held.1})), Duration::from_secs(10))?;
        let side = |k: &str, asked: f32| r.get(k).and_then(Value::as_f64).map_or(asked, |v| v as f32);
        let given = (side("width", held.0), side("height", held.1));
        // Said once in the app's log, so that a caller waiting for the size it asked sees why.
        if (given.0 - width).abs() >= 0.5 || (given.1 - height).abs() >= 0.5 {
            let min = crate::min_size::current(slot);
            eprintln!("kit: the window was asked to be {width}x{height} points and was given {}x{}, its minimum size {}x{} (kit/docs/shell-surfaces.md, minSize)", given.0, given.1, min.0, min.1);
        }
        Ok(given)
    }

    fn root(&self, surface: Option<&str>) -> Result<NodeId, String> {
        in_window(slot_for(surface)?, |h| h.root)
    }

    fn menu_item(&self, number: u32, surface: Option<&str>) -> Result<(), String> {
        in_window(slot_for(surface)?, move |h| crate::emit(Event::MenuItem { number, root: h.node() }))
    }

    fn read_core(&self, f: ReadFn) -> Result<Value, String> {
        let h = crate::HANDLE.get().ok_or("not running")?;
        let (tx_r, rx) = std::sync::mpsc::channel();
        h.update_if(move |s: &mut crate::view::Host, _tx: &mut rune::Tx| {
            let env = s.program.last_env.get().unwrap_or(Env { dark: false, inactive: false, translucent: false, material_filled: false, width: 0.0, height: 0.0 });
            let _ = tx_r.send(f(CoreView { tree: &s.tree(), overrides: &s.overrides(), env }));
            false
        });
        rx.recv_timeout(Duration::from_secs(10)).map_err(|_| "the drawing thread did not answer".to_string())?
    }

    fn write_core(&self, f: EditFn) -> Result<Value, String> {
        let h = crate::HANDLE.get().ok_or("not running")?;
        let (tx_r, rx) = std::sync::mpsc::channel();
        h.update_if(move |s: &mut crate::view::Host, _tx: &mut rune::Tx| {
            let env = s.program.last_env.get().unwrap_or(Env { dark: false, inactive: false, translucent: false, material_filled: false, width: 0.0, height: 0.0 });
            let r = f(CoreEdit { tree: &mut s.tree_mut(), overrides: &mut s.overrides_mut(), env });
            let _ = tx_r.send(r);
            true
        });
        rx.recv_timeout(Duration::from_secs(10)).map_err(|_| "the drawing thread did not answer".to_string())?
    }
}

/// Rune's element dump (`tree.elements`) as the core's [`Layout`]: keyed elements only.
fn convert_layout(t: &Value) -> Layout {
    let f = |v: Option<&Value>| v.and_then(Value::as_f64).map(|x| x as f32);
    let arr = |v: Option<&Value>| -> Option<Vec<f32>> { v.and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_f64).map(|x| x as f32).collect()) };
    let viewport = arr(t.get("viewport")).unwrap_or_default();
    let elements = t
        .get("elements")
        .and_then(Value::as_array)
        .map(|els| {
            els.iter()
                .filter_map(|e| {
                    let id = e.get("key").and_then(Value::as_str)?.to_string();
                    let r = arr(e.get("rect"))?;
                    let font = e.get("textStyle").map(|ts| DrawnFont {
                        size: f(ts.get("size")).unwrap_or(0.0),
                        weight: f(ts.get("weight")).unwrap_or(0.0),
                        line_height: f(ts.get("lineHeight")).unwrap_or(0.0),
                        letter_spacing: f(ts.get("tracking")).unwrap_or(0.0),
                        family: ts.get("family").and_then(Value::as_str).map(str::to_string),
                    });
                    Some(Placed {
                        id,
                        rect: [r.first().copied()?, r.get(1).copied()?, r.get(2).copied()?, r.get(3).copied()?],
                        baseline: f(e.get("baseline")),
                        text_size: arr(e.get("textSize")).filter(|v| v.len() == 2).map(|v| [v[0], v[1]]),
                        font,
                        scale: f(e.get("scale")).unwrap_or(1.0),
                        clips: e.get("clips").and_then(Value::as_bool).unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Layout { scale: f(t.get("scale")).unwrap_or(1.0), window: [viewport.first().copied().unwrap_or(0.0), viewport.get(1).copied().unwrap_or(0.0)], elements }
}

/// One element of Rune's tree dump as our [`Drawn`].
fn drawn_of(e: &Value) -> Drawn {
    let rect = |k: &str| {
        e.get(k).and_then(Value::as_array).map(|a| {
            let at = |i: usize| a.get(i).and_then(Value::as_f64).unwrap_or(0.0) as f32;
            [at(0), at(1), at(2), at(3)]
        })
    };
    let num = |k: &str, d: f64| e.get(k).and_then(Value::as_f64).unwrap_or(d) as f32;
    let flag = |k: &str| e.get(k).and_then(Value::as_bool).unwrap_or(false);
    let bounds = rect("rect").unwrap_or_default();
    // A fill Rune reports as fully transparent black is no fill.
    let fill = e.get("fill").and_then(Value::as_str).filter(|f| !f.trim_start_matches('#').chars().all(|c| c == '0')).map(|f| {
        let f = f.trim_start_matches('#').to_ascii_lowercase();
        if f.len() == 6 { format!("#{f}ff") } else { format!("#{f}") }
    });
    Drawn {
        bounds,
        target: rect("target").unwrap_or(bounds),
        // The element's own opacity times the opacity of its layer (an entrance's fade).
        opacity: num("opacity", 1.0) * num("layerOpacity", 1.0),
        scale: num("scale", 1.0),
        fill,
        // Rune lists a target only while the drawn rectangle differs from it.
        moving: flag("moving") || rect("target").is_some(),
        exiting: flag("exiting"),
        dragging: None,
    }
}

/// glibc's allocator: the bytes in use (its arenas' and its own mappings') against those it holds
/// free, so a growth of private memory can be told from memory still in use (T541).
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn malloc(trim: bool) -> Value {
    let t = Instant::now();
    if trim {
        // SAFETY: malloc_trim gives free pages back to the system; it frees nothing in use.
        unsafe { libc::malloc_trim(0) };
    }
    let trim_ms = trim.then(|| t.elapsed().as_secs_f64() * 1000.0);
    // SAFETY: mallinfo2 reads the allocator's counters; it takes no argument and has no effect.
    let m = unsafe { libc::mallinfo2() };
    json!({ "in_use": m.uordblks + m.hblkhd, "free_held": m.fordblks, "arena": m.arena, "mmapped": m.hblkhd, "releasable": m.keepcost, "trim_ms": trim_ms,
            "last_release_ms": *crate::closing::LAST_RELEASE_MS.lock().unwrap() })
}

#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
fn malloc(_trim: bool) -> Value {
    Value::Null
}
