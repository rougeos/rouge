//! In-app agent endpoint.
//!
//! The semantic tree itself is GPUI's AccessKit tree, read over AT-SPI (dev/a11yctl.py).
//! AT-SPI through AccessKit can click and focus a node, but cannot set a text field's
//! value (AccessKit's AT-SPI adapter has no EditableText interface), and GPUI offers no
//! public way to deliver an AccessKit action request from inside the process. So kit
//! controls also register their handlers here, by the same author id they expose to
//! AccessKit, and a Unix socket lets an agent call them:
//!
//!   {"op":"click","id":"demo.counter"}
//!   {"op":"set_value","id":"demo.name","value":"hello"}
//!   {"op":"focus","id":"demo.name"}
//!   {"op":"gpui_tree"}        GPUI's own debug dump of the last AccessKit update
//!   {"op":"list"}             the author ids registered in this window
//!
//! The handlers are the controls' own (the closure given to on_click, the field's
//! set_text): no pointer or key events are synthesised.
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::rc::Rc;

use gpui::{AnyWindowHandle, App, AppContext, EntityId, FocusHandle, Global, SharedString, Window};
use serde_json::{Value, json};

type Handler = Rc<dyn Fn(Option<String>, &mut Window, &mut App)>;

#[derive(Default)]
struct Entry {
    click: Option<Handler>,
    set_value: Option<Handler>,
    focus: Option<FocusHandle>,
}

#[derive(Default)]
pub struct Registry {
    windows: BTreeMap<u64, BTreeMap<SharedString, Entry>>,
}
impl Global for Registry {}

fn entry<'a>(window: &Window, cx: &'a mut App, id: SharedString) -> &'a mut Entry {
    let wid = window.window_handle().window_id().as_u64();
    cx.default_global::<Registry>().windows.entry(wid).or_default().entry(id).or_default()
}

pub fn register_click(window: &Window, cx: &mut App, id: SharedString, f: Rc<dyn Fn(&mut Window, &mut App)>) {
    entry(window, cx, id).click = Some(Rc::new(move |_, w, cx| f(w, cx)));
}

pub fn register_set_value(window: &Window, cx: &mut App, id: SharedString, f: impl Fn(String, &mut Window, &mut App) + 'static) {
    entry(window, cx, id).set_value = Some(Rc::new(move |v, w, cx| f(v.unwrap_or_default(), w, cx)));
}

pub fn register_focus(window: &Window, cx: &mut App, id: SharedString, handle: FocusHandle, _owner: EntityId) {
    entry(window, cx, id).focus = Some(handle);
}

fn handle(req: Value, window: &mut Window, cx: &mut App) -> Value {
    let op = req["op"].as_str().unwrap_or("");
    let id: SharedString = req["id"].as_str().unwrap_or("").to_string().into();
    let wid = window.window_handle().window_id().as_u64();
    let lookup = |cx: &mut App| -> Option<(Option<Handler>, Option<Handler>, Option<FocusHandle>)> {
        let e = cx.default_global::<Registry>().windows.get(&wid)?.get(&id)?;
        Some((e.click.clone(), e.set_value.clone(), e.focus.clone()))
    };
    match op {
        "gpui_tree" => match window.debug_a11y_tree_json() {
            Some(s) => json!({"ok": true, "tree": serde_json::from_str::<Value>(&s).unwrap_or(Value::Null)}),
            None => json!({"ok": false, "error": "no accessibility tree yet (is an AT-SPI bus active?)"}),
        },
        "stats" => {
            let st = crate::livedb::stats(cx);
            let rc = cx.default_global::<crate::tasks::RenderCounts>();
            json!({"ok": true, "screen_renders": rc.screen.get(), "row_renders": rc.rows.get(), "writes": st.writes, "publishes": st.publishes,
                   "query_runs": st.query_runs, "notifies": st.notifies, "skipped_same_identity": st.skipped_same_identity,
                   "external_refreshes": st.external_refreshes, "last_publish_us": st.last_publish_us})
        }
        "list" => {
            let ids: Vec<String> = cx.default_global::<Registry>().windows.get(&wid).map(|m| m.keys().map(|k| k.to_string()).collect()).unwrap_or_default();
            json!({"ok": true, "ids": ids})
        }
        "click" | "set_value" | "focus" => {
            let Some((click, set, focus)) = lookup(cx) else { return json!({"ok": false, "error": format!("no control with id {id}")}) };
            match op {
                "click" => match click {
                    Some(f) => {
                        f(None, window, cx);
                        json!({"ok": true})
                    }
                    None => json!({"ok": false, "error": "control has no click action"}),
                },
                "set_value" => match set {
                    Some(f) => {
                        f(req["value"].as_str().map(str::to_string), window, cx);
                        json!({"ok": true})
                    }
                    None => json!({"ok": false, "error": "control has no set_value action"}),
                },
                _ => match focus {
                    Some(h) => {
                        window.focus(&h, cx);
                        json!({"ok": true})
                    }
                    None => json!({"ok": false, "error": "control is not focusable"}),
                },
            }
        }
        _ => json!({"ok": false, "error": "unknown op"}),
    }
}

pub fn socket_path(app: &str) -> PathBuf {
    let dir = PathBuf::from(std::env::var("XDG_RUNTIME_DIR").unwrap_or("/tmp".into())).join("gpui-spike-agent");
    let _ = std::fs::create_dir_all(&dir);
    dir.join(format!("{app}.sock"))
}

/// Serve the endpoint for one window. Socket I/O runs on a thread; requests hop to the
/// UI thread through a channel and are answered after the action ran.
pub fn serve(cx: &mut App, app: &str, window: AnyWindowHandle) {
    let path = socket_path(app);
    let _ = std::fs::remove_file(&path);
    let listener = match UnixListener::bind(&path) {
        Ok(l) => l,
        Err(e) => {
            log::warn!("agent endpoint disabled: cannot bind {}: {e}", path.display());
            return;
        }
    };
    let (tx, rx) = async_channel::unbounded::<(Value, async_channel::Sender<Value>)>();
    std::thread::Builder::new()
        .name("agent-socket".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let tx = tx.clone();
                std::thread::spawn(move || {
                    let mut reader = BufReader::new(stream.try_clone().unwrap());
                    let mut stream = stream;
                    let mut line = String::new();
                    while reader.read_line(&mut line).map(|n| n > 0).unwrap_or(false) {
                        let req: Value = serde_json::from_str(&line).unwrap_or(json!({}));
                        let (rtx, rrx) = async_channel::bounded(1);
                        if tx.send_blocking((req, rtx)).is_err() {
                            break;
                        }
                        let resp = rrx.recv_blocking().unwrap_or(json!({"ok": false}));
                        let _ = writeln!(stream, "{resp}");
                        line.clear();
                    }
                });
            }
        })
        .unwrap();
    cx.spawn(async move |cx| {
        while let Ok((req, reply)) = rx.recv().await {
            let resp = cx.update_window(window, |_, window, cx| handle(req, window, cx)).unwrap_or(json!({"ok": false, "error": "window gone"}));
            let _ = reply.send(resp).await;
        }
    })
    .detach();
    eprintln!("agent endpoint: {}", path.display());
}
