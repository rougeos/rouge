//! Chromium sends a canvas as soon as it knows the view's size. Before we let one through, wait for
//! the main document to draw. The same rule covers shared textures, software, transparent pages and
//! pages that really are all black or all white.

use std::cell::RefCell;
use std::collections::HashMap;

use cef::*;
use serde_json::{Value, json};

thread_local! {
    // Only on Chromium's UI thread. Never hold a borrow across a call into Chromium.
    static WAITING: RefCell<HashMap<u32, Waiting>> = RefCell::default();
}

/// The most of a frame tree to read. A page can give itself as many frames as it likes.
const MESSAGE: usize = 64 * 1024;

struct Waiting {
    _observer: Option<Registration>,
    host: BrowserHost,
    document: u32,
    sent: i32,
    step: Step,
}

#[derive(Clone, Copy)]
enum Step {
    Frame,
    World,
    Paint,
}

pub fn opened(page: u32, browser: &Browser) {
    let Some(host) = browser.host() else { return };
    let observer = host.add_dev_tools_message_observer(Some(&mut Observer::new(page)));
    WAITING.with_borrow_mut(|w| w.insert(page, Waiting { _observer: observer, host, document: 0, sent: 0, step: Step::Frame }));
}

/// A new main document supersedes any previous request, even one made for the same address.
pub fn document(page: u32, browser: Option<&Browser>) {
    if !waiting(page) {
        return;
    }
    request(page, Step::Frame, "Page.getFrameTree", json!({}));
    // When the document comes after the end of loading, renew that document's recovery too.
    if browser.is_some_and(|b| b.is_loading() == 0) {
        loaded(page);
    }
}

pub fn closed(page: u32) {
    let was = WAITING.with_borrow_mut(|w| w.remove(&page));
    drop(was);
}

pub fn waiting(page: u32) -> bool {
    WAITING.with_borrow(|w| w.contains_key(&page))
}

/// A still page may have painted already. Ask for another picture, even if nothing has changed.
fn show(page: u32) {
    let was = WAITING.with_borrow_mut(|w| w.remove(&page));
    if let Some(w) = was {
        w.host.invalidate(PaintElementType::VIEW);
    }
}

/// An absent document callback, a tree too large to read or a lost reply must not leave the view
/// empty. Only as a recovery, after loading has finished. Never release a newer document.
pub fn loaded(page: u32) {
    if let Some(document) = WAITING.with_borrow(|w| w.get(&page).map(|w| w.document)) {
        post_delayed_task(ThreadId::UI, Some(&mut Recover::new(page, document)), 1000);
    }
}

wrap_task! {
    struct Recover { page: u32, document: u32 }
    impl Task {
        fn execute(&self) {
            let current = WAITING.with_borrow(|w| w.get(&self.page).filter(|w| w.document == self.document).map(|w| w.host.clone()));
            if current.and_then(|h| h.browser()).is_some_and(|b| b.is_loading() == 0) {
                show(self.page);
            }
        }
    }
}

fn request(page: u32, step: Step, method: &str, params: Value) {
    let Some((host, id)) = WAITING.with_borrow_mut(|w| {
        let waiting = w.get_mut(&page)?;
        if matches!(step, Step::Frame) {
            waiting.document = waiting.document.wrapping_add(1);
        }
        // The stroke observer uses positive numbers on this same line.
        waiting.sent = waiting.sent.wrapping_sub(1).min(-1);
        waiting.step = step;
        Some((waiting.host.clone(), waiting.sent))
    }) else { return };
    let message = json!({ "id": id, "method": method, "params": params });
    host.send_dev_tools_message(Some(message.to_string().as_bytes()));
}

fn heard(page: u32, message: &[u8]) {
    if !message.starts_with(br#"{"id":-"#) || message.len() > MESSAGE {
        return;
    }
    let Ok(m) = serde_json::from_slice::<Value>(message) else { return };
    let Some(step) = WAITING.with_borrow(|w| w.get(&page).filter(|s| m["id"] == s.sent).map(|s| s.step)) else { return };
    let result = &m["result"];
    match step {
        Step::Frame => {
            if let Some(id) = result["frameTree"]["frame"]["id"].as_str() {
                request(page, Step::World, "Page.createIsolatedWorld", json!({ "frameId": id, "worldName": "kit-first-paint" }));
            }
        }
        Step::World => {
            // In a world the page cannot affect. The first callback precedes paint. The next one says
            // there has been a rendering opportunity, also on a page that never finishes loading.
            if let Some(context) = result["executionContextId"].as_i64() {
                let expression = "new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))";
                let params = json!({ "expression": expression, "contextId": context, "awaitPromise": true, "returnByValue": true });
                request(page, Step::Paint, "Runtime.evaluate", params);
            }
        }
        Step::Paint => {
            if result["result"]["value"] == true {
                show(page);
            }
        }
    }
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
