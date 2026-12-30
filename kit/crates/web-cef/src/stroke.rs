//! Whether a page has a use for a sideways stroke. The Embedded Framework does not say which wheel a page used, so
//! a script of ours looks (`stroke.js`), in a world of its own that the page cannot reach, and tells by a binding
//! that only that world has. Both are set through the browser's own developer tools, in the pages that are watched
//! and in their frames of other sites, which are processes of their own.
//!
//! All of it on Chromium's own thread.

use std::cell::RefCell;
use std::collections::HashMap;

use cef::*;
use kit_web::line::message::ToApp;
use serde_json::{Value, json};

use crate::say;

const SCRIPT: &str = include_str!("stroke.js");
/// The script's world, and the binding in it (`window.kitStroke`).
const WORLD: &str = "kit-stroke";
const BINDING: &str = "kitStroke";
/// The most that the script says at once: it is our own words, so more is not ours.
const SAID: usize = 256;
/// The longest message of the browser's that is read. What it says of a page's frames grows with the page.
const MESSAGE: usize = 64 * 1024;
/// After so many words of a frame's console, its process is told to let go of what it keeps for them.
const KEPT: u32 = 1000;
/// The most sessions whose console is counted at once.
const SESSIONS: usize = 256;

thread_local! {
    /// By the number of their page. Never borrowed during a call into Chromium, which may call back.
    static WATCHED: RefCell<HashMap<u32, Watched>> = RefCell::default();
}

struct Watched {
    host: BrowserHost,
    /// Dropped, the observer hears no more.
    _observer: Option<Registration>,
    /// The number of the last message sent.
    sent: i32,
    asked: Option<Asked>,
    /// What each session's console has said since it was last told.
    console: HashMap<Option<String>, u32>,
}

/// A stroke that waits for its answer. A newer one takes its place.
#[derive(Clone, Copy)]
struct Asked {
    stroke: u32,
    /// Where its first movement was, and how far, as the app gave it.
    at: [f32; 2],
    by: [f32; 2],
    /// What the browser is asked meanwhile, for a frame of another site: the message's number.
    step: Option<(i32, Step)>,
}

#[derive(Clone, Copy)]
enum Step {
    Tree,
    World,
    Above,
}

/// Watches the page from now on: its documents that are there and those to come.
pub fn watch(page: u32, host: BrowserHost) {
    if WATCHED.with_borrow(|w| w.contains_key(&page)) {
        return;
    }
    let observer = host.add_dev_tools_message_observer(Some(&mut Observer::new(page)));
    WATCHED.with_borrow_mut(|w| w.insert(page, Watched { host, _observer: observer, sent: 0, asked: None, console: HashMap::new() }));
    prepare(page, None);
}

pub fn closed(page: u32) {
    let was = WATCHED.with_borrow_mut(|w| w.remove(&page));
    drop(was);
}

/// The first movement of a stroke, before the page is given it. `at` in points of the view, `by` as the app says
/// a wheel.
pub fn ask(page: u32, stroke: u32, at: [f32; 2], by: [f32; 2]) {
    WATCHED.with_borrow_mut(|w| {
        if let Some(watched) = w.get_mut(&page) {
            watched.asked = Some(Asked { stroke, at, by, step: None });
        }
    });
}

/// The page's own (`session` is `None`), or a frame of another site.
fn prepare(page: u32, session: Option<&str>) {
    send(page, session, "Page.enable", json!({}));
    // Without it the engine says nothing of a call to the binding.
    send(page, session, "Runtime.enable", json!({}));
    send(page, session, "Runtime.addBinding", json!({ "name": BINDING, "executionContextName": WORLD }));
    send(page, session, "Page.addScriptToEvaluateOnNewDocument", json!({ "source": format!("{SCRIPT}(null)"), "worldName": WORLD, "runImmediately": true }));
    // A frame of another site is a session of its own. It is not held until it is prepared: it never came back.
    // Only those right under the page: one farther down is not asked ([`told`]).
    if session.is_none() {
        send(page, session, "Target.setAutoAttach", json!({ "autoAttach": true, "waitForDebuggerOnStart": false, "flatten": true, "filter": [{ "type": "iframe" }] }));
    }
}

/// The message's number.
fn send(page: u32, session: Option<&str>, method: &str, params: Value) -> i32 {
    let Some((host, id)) = WATCHED.with_borrow_mut(|w| {
        let watched = w.get_mut(&page)?;
        watched.sent = watched.sent.wrapping_add(1).max(1);
        Some((watched.host.clone(), watched.sent))
    }) else {
        return 0;
    };
    let mut message = json!({ "id": id, "method": method, "params": params });
    if let Some(session) = session {
        message["sessionId"] = session.into();
    }
    host.send_dev_tools_message(Some(message.to_string().as_bytes()));
    id
}

fn heard(page: u32, message: &[u8]) {
    let console = [&br#"{"method":"Runtime.consoleAPICalled""#[..], br#"{"method":"Runtime.exceptionThrown""#];
    if console.iter().any(|start| message.starts_with(start)) {
        return counted(page, session_of(message));
    }
    // What the engine says of the page's console and faults comes here too, and as much of it as the page
    // likes: none of that is read.
    let is_ours = [&br#"{"id":"#[..], br#"{"method":"Runtime.bindingCalled""#, br#"{"method":"Target.attachedToTarget""#];
    if !is_ours.iter().any(|start| message.starts_with(start)) {
        return;
    }
    if message.len() > MESSAGE {
        // When it is the answer that a stroke waits for, the stroke is the page's.
        let digits = message.strip_prefix(br#"{"id":"#).map(|rest| rest.iter().take_while(|b| b.is_ascii_digit()).map(|b| *b as char).collect::<String>());
        if let Some(id) = digits.and_then(|d| d.parse::<i32>().ok()) {
            let is_awaited = WATCHED.with_borrow(|w| w.get(&page).and_then(|w| w.asked?.step).is_some_and(|(sent, _)| sent == id));
            if is_awaited {
                answer(page, false);
            }
        }
        return;
    }
    let Ok(message) = serde_json::from_slice::<Value>(message) else { return };
    let params = &message["params"];
    match message["method"].as_str() {
        Some("Target.attachedToTarget") => {
            if let Some(session) = params["sessionId"].as_str().filter(|_| message["sessionId"].is_null()) {
                prepare(page, Some(session));
            }
        }
        Some("Runtime.bindingCalled") if params["name"] == BINDING => {
            if let Some(said) = params["payload"].as_str().filter(|s| s.len() <= SAID) {
                told(page, said);
            }
        }
        Some(_) => {}
        None => {
            if let Some(id) = message["id"].as_i64() {
                answered(page, id as i32, &message["result"]);
            }
        }
    }
}

/// The session that a message of the browser's is of, which it writes last; none for the page's own.
fn session_of(message: &[u8]) -> Option<&str> {
    let rest = message.strip_suffix(br#""}"#)?;
    let (before, id) = rest.split_at_checked(rest.len().checked_sub(32)?)?;
    before.ends_with(br#","sessionId":""#).then(|| std::str::from_utf8(id).ok())?
}

/// The console's words are not read. A frame's process keeps each value that they were said with until then.
fn counted(page: u32, session: Option<&str>) {
    let is_due = WATCHED.with_borrow_mut(|w| {
        let Some(watched) = w.get_mut(&page) else { return false };
        // Sessions of frames that are gone stay counted: let go of all before there are many.
        if watched.console.len() >= SESSIONS {
            watched.console.clear();
        }
        let count = watched.console.entry(session.map(String::from)).or_default();
        *count = (*count + 1) % KEPT;
        *count == 0
    });
    if is_due {
        send(page, session, "Runtime.discardConsoleEntries", json!({}));
    }
}

/// What the script found in a frame that heard a wheel.
fn told(page: u32, said: &str) {
    let Ok(said) = serde_json::from_str::<Value>(said) else { return };
    let number = |name: &str| said[name].as_f64().map(|n| n as f32);
    // The one that was asked about: the wheel's own deltas are ours turned round.
    let is_it = |asked: &Asked| {
        asked.step.is_none() && [("dx", asked.by[0]), ("dy", asked.by[1])].iter().all(|(name, by)| number(name).is_some_and(|d| (d + by).abs() < 0.5))
    };
    let Some(asked) = WATCHED.with_borrow(|w| w.get(&page)?.asked.filter(is_it)) else { return };
    match said["found"].as_str() {
        Some("free") => answer(page, true),
        // Above a frame right under the top, the top frame can look. Farther down nobody does: the page's.
        Some("above") if said["depth"] == 1 => {
            let id = send(page, None, "Page.getFrameTree", json!({}));
            step(page, asked.stroke, id, Step::Tree);
        }
        _ => answer(page, false),
    }
}

fn step(page: u32, stroke: u32, id: i32, step: Step) {
    WATCHED.with_borrow_mut(|w| {
        if let Some(asked) = w.get_mut(&page).and_then(|w| w.asked.as_mut()).filter(|a| a.stroke == stroke) {
            asked.step = Some((id, step));
        }
    });
}

fn answered(page: u32, id: i32, result: &Value) {
    let Some((asked, what)) = WATCHED.with_borrow(|w| {
        let asked = w.get(&page)?.asked?;
        let (sent, what) = asked.step?;
        (sent == id).then_some((asked, what))
    }) else {
        return;
    };
    match what {
        Step::Tree => {
            let Some(frame) = result["frameTree"]["frame"]["id"].as_str() else { return answer(page, false) };
            let id = send(page, None, "Page.createIsolatedWorld", json!({ "frameId": frame, "worldName": WORLD }));
            step(page, asked.stroke, id, Step::World);
        }
        Step::World => {
            let Some(context) = result["executionContextId"].as_i64() else { return answer(page, false) };
            let ([x, y], dx) = (asked.at, -asked.by[0]);
            let id = send(page, None, "Runtime.evaluate", json!({ "expression": format!("{SCRIPT}([{x}, {y}, {dx}])"), "contextId": context, "returnByValue": true }));
            step(page, asked.stroke, id, Step::Above);
        }
        Step::Above => answer(page, result["result"]["value"] == "free"),
    }
}

/// Once a stroke.
fn answer(page: u32, free: bool) {
    let Some(asked) = WATCHED.with_borrow_mut(|w| w.get_mut(&page)?.asked.take()) else { return };
    say(ToApp::Stroke { page, stroke: asked.stroke, free });
}

wrap_dev_tools_message_observer! {
    struct Observer { page: u32 }
    impl DevToolsMessageObserver {
        fn on_dev_tools_message(&self, _browser: Option<&mut Browser>, message: Option<&[u8]>) -> ::std::os::raw::c_int {
            if let Some(message) = message {
                heard(self.page, message);
            }
            1
        }
    }
}
