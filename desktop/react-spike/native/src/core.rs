//! Runtime-agnostic core: the UI thread, the Blitz document that React drives, and the
//! op protocol. Bindings (Node-API in `lib.rs`) only provide an event sink and call
//! `UiHandle::apply` / `UiHandle::request`.

use anyrender_vello_cpu::VelloCpuWindowRenderer;
use blitz_dom::{
    BaseDocument, DocGuard, DocGuardMut, Document, DocumentConfig, DocumentMutator, EventDriver,
    EventHandler, LocalName, NodeId, QualName, local_name, ns,
};
use blitz_shell::{BlitzApplication, BlitzShellEvent, BlitzShellProxy, WindowConfig};
use blitz_traits::events::{DomEvent, DomEventData, EventState, UiEvent};
use serde_json::{Value, json};
use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{WindowAttributes, WindowId};

pub type EventSink = Box<dyn Fn(String) + Send + Sync>;

pub struct WindowOptions {
    pub title: String,
    pub width: u32,
    pub height: u32,
}

/// Messages from the JS thread to the UI thread, carried as `BlitzShellEvent::Embedder`.
enum ToUi {
    /// New batches are waiting in the shared queue.
    Wake,
    /// A synchronous request; the reply goes back on the sender.
    Request(String, Sender<String>),
}

pub struct UiHandle {
    proxy: BlitzShellProxy,
    queue: Arc<Mutex<Vec<String>>>,
}

impl UiHandle {
    pub fn apply(&self, batch: String) {
        let mut q = self.queue.lock().unwrap();
        let was_empty = q.is_empty();
        q.push(batch);
        drop(q);
        if was_empty {
            self.proxy.send_event(BlitzShellEvent::embedder_event(Msg(ToUi::Wake)));
        }
    }

    pub fn request(&self, json: String) -> Result<String, String> {
        let (tx, rx) = channel();
        self.proxy
            .send_event(BlitzShellEvent::embedder_event(Msg(ToUi::Request(json, tx))));
        rx.recv_timeout(Duration::from_secs(5))
            .map_err(|e| format!("UI thread did not answer: {e}"))
    }
}

// Embedder events must be Send + Sync; the reply sender is only used once on the UI thread.
struct Msg(ToUi);
unsafe impl Sync for Msg {}

pub fn start_ui_thread(opts: WindowOptions, sink: EventSink) -> Result<UiHandle, String> {
    let (ready_tx, ready_rx) = channel::<Result<BlitzShellProxy, String>>();
    let queue: Arc<Mutex<Vec<String>>> = Arc::default();
    let queue2 = queue.clone();
    let sink: Arc<EventSink> = Arc::new(sink);
    std::thread::Builder::new()
        .name("ui".into())
        .spawn(move || {
            let mut builder = EventLoop::builder();
            {
                use winit::platform::wayland::EventLoopBuilderExtWayland;
                builder.with_any_thread(true);
            }
            let event_loop = match builder.build() {
                Ok(el) => el,
                Err(e) => {
                    let _ = ready_tx.send(Err(format!("event loop: {e}")));
                    return;
                }
            };
            event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
            let (proxy, rx) = BlitzShellProxy::new(event_loop.create_proxy());
            let _ = ready_tx.send(Ok(proxy.clone()));

            let doc = ReactDocument::new(queue2, sink.clone());
            let attrs = WindowAttributes::default()
                .with_title(opts.title)
                .with_surface_size(LogicalSize::new(opts.width, opts.height));
            let renderer = VelloCpuWindowRenderer::new();
            let mut app = BlitzApplication::new(proxy, rx);
            app.add_window(WindowConfig::with_attributes(Box::new(doc), renderer, attrs));
            let result = event_loop.run_app(Box::new(App {
                inner: app,
                sink: sink.clone(),
                frames: 0,
            }));
            (sink)(json!({ "type": "__closed", "error": result.err().map(|e| e.to_string()) }).to_string());
        })
        .map_err(|e| e.to_string())?;
    let proxy = ready_rx.recv().map_err(|e| e.to_string())??;
    Ok(UiHandle { proxy, queue })
}

fn debug() -> bool {
    static D: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *D.get_or_init(|| std::env::var_os("REACT_BLITZ_DEBUG").is_some())
}

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64() * 1000.0
}

/// Wraps Blitz's application to route our embedder messages and report frames.
struct App {
    inner: BlitzApplication<VelloCpuWindowRenderer>,
    sink: Arc<EventSink>,
    frames: u64,
}

impl App {
    fn handle_msg(&mut self, msg: &ToUi) {
        match msg {
            ToUi::Wake => {
                for view in self.inner.windows.values_mut() {
                    // `poll` drains the queue (see ReactDocument::poll) and requests a redraw.
                    view.poll();
                }
            }
            ToUi::Request(req, reply) => {
                let mut answer = json!({ "error": "no window" }).to_string();
                for view in self.inner.windows.values_mut() {
                    let doc = view.downcast_doc_mut::<ReactDocument>();
                    answer = doc.handle_request(req);
                    view.request_redraw();
                }
                let _ = reply.send(answer);
            }
        }
    }
}

impl ApplicationHandler for App {
    fn can_create_surfaces(&mut self, el: &dyn ActiveEventLoop) {
        self.inner.can_create_surfaces(el);
        // Batches may have arrived before the window existed.
        self.handle_msg(&ToUi::Wake);
    }
    fn destroy_surfaces(&mut self, el: &dyn ActiveEventLoop) {
        self.inner.destroy_surfaces(el);
    }
    fn resumed(&mut self, el: &dyn ActiveEventLoop) {
        self.inner.resumed(el);
    }
    fn suspended(&mut self, el: &dyn ActiveEventLoop) {
        self.inner.suspended(el);
    }
    fn window_event(&mut self, el: &dyn ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if debug() && !matches!(event, WindowEvent::RedrawRequested) {
            eprintln!("[winit] {event:?}");
        }
        let is_redraw = matches!(event, WindowEvent::RedrawRequested);
        let t0 = Instant::now();
        self.inner.window_event(el, id, event);
        if is_redraw {
            self.frames += 1;
            let seq = self
                .inner
                .windows
                .get_mut(&id)
                .map(|v| v.downcast_doc_mut::<ReactDocument>().applied_seq)
                .unwrap_or(0);
            (self.sink)(
                json!({
                    "type": "__frame",
                    "frame": self.frames,
                    "seq": seq,
                    "paintMs": t0.elapsed().as_secs_f64() * 1000.0,
                    "at": now_ms(),
                })
                .to_string(),
            );
        }
    }
    fn proxy_wake_up(&mut self, el: &dyn ActiveEventLoop) {
        while let Ok(event) = self.inner.event_queue.try_recv() {
            match event {
                BlitzShellEvent::Embedder(any) => {
                    if let Some(Msg(msg)) = (any.as_ref() as &dyn Any).downcast_ref::<Msg>() {
                        self.handle_msg(msg);
                    }
                }
                other => self.inner.handle_blitz_shell_event(el, other),
            }
        }
    }
    fn about_to_wait(&mut self, el: &dyn ActiveEventLoop) {
        self.inner.about_to_wait(el);
    }
}

/// The document React renders into. JS refers to nodes by its own u32 ids.
pub struct ReactDocument {
    doc: BaseDocument,
    queue: Arc<Mutex<Vec<String>>>,
    sink: Arc<EventSink>,
    ids: HashMap<u32, NodeId>,
    rev: HashMap<NodeId, u32>,
    listeners: HashMap<NodeId, HashSet<String>>,
    head: NodeId,
    /// Sequence number of the last batch applied (JS numbers its commits).
    applied_seq: u64,
}

impl ReactDocument {
    fn new(queue: Arc<Mutex<Vec<String>>>, sink: Arc<EventSink>) -> Self {
        let mut doc = BaseDocument::new(DocumentConfig::default());
        let doc_root = doc.root_node().id;
        let (head, root) = {
            let mut m = DocumentMutator::new(&mut doc);
            let html = m.create_element(qn("html"), vec![]);
            let head = m.create_element(qn("head"), vec![]);
            let body = m.create_element(qn("body"), vec![]);
            let root = m.create_element(qn("div"), vec![]);
            m.set_attribute(root, qa("id"), "root");
            m.append_children(body, &[root]);
            m.append_children(html, &[head, body]);
            m.append_children(doc_root, &[html]);
            m.flush();
            (head, root)
        };
        let mut ids = HashMap::new();
        let mut rev = HashMap::new();
        ids.insert(0, root);
        rev.insert(root, 0);
        ReactDocument {
            doc,
            queue,
            sink,
            ids,
            rev,
            listeners: HashMap::new(),
            head,
            applied_seq: 0,
        }
    }

    fn drain_queue(&mut self) -> bool {
        let batches = std::mem::take(&mut *self.queue.lock().unwrap());
        if batches.is_empty() {
            return false;
        }
        for batch in batches {
            match serde_json::from_str::<Value>(&batch) {
                Ok(v) => self.apply_batch(&v),
                Err(e) => eprintln!("[react_blitz] bad batch: {e}"),
            }
        }
        true
    }

    fn apply_batch(&mut self, batch: &Value) {
        if let Some(seq) = batch.get("seq").and_then(Value::as_u64) {
            self.applied_seq = seq;
        }
        let Some(ops) = batch.get("ops").and_then(Value::as_array) else { return };
        let mut removed: Vec<NodeId> = Vec::new();
        {
            let ids = &mut self.ids;
            let rev = &mut self.rev;
            let listeners = &mut self.listeners;
            let head = self.head;
            let mut m = DocumentMutator::new(&mut self.doc);
            for op in ops {
                let Some(op) = op.as_array() else { continue };
                let name = op.first().and_then(Value::as_str).unwrap_or("");
                let u = |i: usize| op.get(i).and_then(Value::as_u64).unwrap_or(0) as u32;
                let s = |i: usize| op.get(i).and_then(Value::as_str).unwrap_or("");
                match name {
                    // ["c", id, tag]: create element
                    "c" => {
                        let nid = m.create_element(qn(s(2)), vec![]);
                        ids.insert(u(1), nid);
                        rev.insert(nid, u(1));
                    }
                    // ["t", id, text]: create text node
                    "t" => {
                        let nid = m.create_text_node(s(2));
                        ids.insert(u(1), nid);
                        rev.insert(nid, u(1));
                    }
                    // ["T", id, text]: set text
                    "T" => {
                        if let Some(&nid) = ids.get(&u(1)) {
                            m.set_node_text(nid, s(2));
                        }
                    }
                    // ["a", id, name, value]: set attribute
                    "a" => {
                        if let Some(&nid) = ids.get(&u(1)) {
                            m.set_attribute(nid, qa(s(2)), s(3));
                        }
                    }
                    // ["r", id, name]: remove attribute
                    "r" => {
                        if let Some(&nid) = ids.get(&u(1)) {
                            m.clear_attribute(nid, qa(s(2)));
                        }
                    }
                    // ["s", id, prop, value]: set one style property ("" removes it)
                    "s" => {
                        if let Some(&nid) = ids.get(&u(1)) {
                            if s(3).is_empty() {
                                m.remove_style_property(nid, s(2));
                            } else {
                                m.set_style_property(nid, s(2), s(3));
                            }
                        }
                    }
                    // ["p", parent, child]: append child
                    "p" => {
                        if let (Some(&p), Some(&c)) = (ids.get(&u(1)), ids.get(&u(2))) {
                            m.append_children(p, &[c]);
                        }
                    }
                    // ["i", parent, child, before]: insert before
                    "i" => {
                        if let (Some(&c), Some(&b)) = (ids.get(&u(2)), ids.get(&u(3))) {
                            m.insert_nodes_before(b, &[c]);
                        }
                    }
                    // ["x", parent, child]: remove child (and drop its subtree)
                    "x" => {
                        if let Some(&c) = ids.get(&u(2)) {
                            removed.push(c);
                            m.remove_node(c);
                        }
                    }
                    // ["l", id, event, on]: (un)register interest in an event type
                    "l" => {
                        if let Some(&nid) = ids.get(&u(1)) {
                            let set = listeners.entry(nid).or_default();
                            if op.get(3).and_then(Value::as_bool).unwrap_or(true) {
                                set.insert(s(2).to_string());
                            } else {
                                set.remove(s(2));
                            }
                        }
                    }
                    // ["css", text]: add a global stylesheet in <head>
                    "css" => {
                        let style = m.create_element(qn("style"), vec![]);
                        let text = m.create_text_node(s(1));
                        m.append_children(style, &[text]);
                        m.append_children(head, &[style]);
                    }
                    // ["focus", id]
                    "focus" => {
                        if let Some(&nid) = ids.get(&u(1)) {
                            drop(m);
                            self.doc.set_focus_to(nid);
                            m = DocumentMutator::new(&mut self.doc);
                        }
                    }
                    _ => eprintln!("[react_blitz] unknown op {name}"),
                }
            }
            m.flush();
        }
        // Forget ids of removed subtrees, then free the nodes.
        for root in removed {
            let mut stack = vec![root];
            let mut all = Vec::new();
            while let Some(n) = stack.pop() {
                if let Some(node) = self.doc.get_node(n) {
                    stack.extend(node.children.iter().copied());
                    all.push(n);
                }
            }
            for n in &all {
                if let Some(js) = self.rev.remove(n) {
                    self.ids.remove(&js);
                }
                self.listeners.remove(n);
            }
            let mut m = DocumentMutator::new(&mut self.doc);
            m.remove_and_drop_node(root);
            m.flush();
        }
    }

    fn js_chain(&self, target: NodeId) -> Vec<u32> {
        self.doc
            .node_chain(target)
            .into_iter()
            .filter_map(|n| self.rev.get(&n).copied())
            .collect()
    }

    fn node_by_dom_id(&self, id: &str) -> Option<NodeId> {
        let mut found = None;
        self.doc.visit(|nid, node| {
            if found.is_none() && node.attr(local_name!("id")) == Some(id) {
                found = Some(nid);
            }
        });
        found
    }

    fn handle_request(&mut self, req: &str) -> String {
        let Ok(req) = serde_json::from_str::<Value>(req) else {
            return json!({"error": "bad json"}).to_string();
        };
        match req.get("op").and_then(Value::as_str) {
            Some("tree") => self.a11y_json().to_string(),
            Some("act") => {
                let id = req.get("id").and_then(Value::as_str).unwrap_or("");
                let action = req.get("action").and_then(Value::as_str).unwrap_or("click");
                let Some(nid) = self.node_by_dom_id(id) else {
                    return json!({"ok": false, "error": format!("no node with id {id}")}).to_string();
                };
                match action {
                    "click" => {
                        // The AccessKit "Click" action: deliver a click to the JS listeners
                        // without synthesising pointer input.
                        let chain = self.js_chain(nid);
                        (self.sink)(json!({"type": "click", "chain": chain, "synthetic": true}).to_string());
                    }
                    "focus" => {
                        self.doc.set_focus_to(nid);
                    }
                    "setValue" => {
                        let value = req.get("value").and_then(Value::as_str).unwrap_or("");
                        {
                            let mut m = DocumentMutator::new(&mut self.doc);
                            m.set_attribute(nid, qa("value"), value);
                            m.flush();
                        }
                        let chain = self.js_chain(nid);
                        (self.sink)(json!({"type": "input", "chain": chain, "value": value, "synthetic": true}).to_string());
                    }
                    other => return json!({"ok": false, "error": format!("unknown action {other}")}).to_string(),
                }
                json!({"ok": true}).to_string()
            }
            _ => json!({"error": "unknown op"}).to_string(),
        }
    }

    /// The accessibility tree as JSON: Blitz's AccessKit tree (the same one it pushes to
    /// AT-SPI), enriched with the author id (the element's `id`), bounds and actions.
    fn a11y_json(&self) -> Value {
        let update = self.doc.build_accessibility_tree();
        let nodes: HashMap<u64, &accesskit_node::Node> =
            update.nodes.iter().map(|(id, n)| (id.0, n)).collect();
        let root = update.tree.as_ref().map(|t| t.root.0).unwrap_or(u64::MAX);
        let focus = update.focus.0;
        fn walk(
            me: &ReactDocument,
            nodes: &HashMap<u64, &accesskit_node::Node>,
            id: u64,
            focus: u64,
        ) -> Option<Value> {
            let n = nodes.get(&id)?;
            let children: Vec<Value> = n
                .children()
                .iter()
                .filter_map(|c| walk(me, nodes, c.0, focus))
                .collect();
            let role = format!("{:?}", n.role());
            // Skip structure-only nodes (generic containers and text runs) but keep their children.
            let dom = if id == u64::MAX { None } else { me.doc.get_node(NodeId::from_u64(id)) };
            let author_id = dom.and_then(|d| d.attr(local_name!("id"))).map(str::to_string);
            let tag = dom.and_then(|d| d.element_data()).map(|e| e.name.local.to_string());
            let interactive = matches!(tag.as_deref(), Some("button" | "input" | "textarea" | "select" | "a"))
                || dom.is_some_and(|d| me.listeners.get(&d.id).is_some_and(|l| l.contains("click")));
            let boring = !interactive
                && author_id.is_none()
                && matches!(role.as_str(), "Unknown" | "GenericContainer" | "TextRun" | "Paragraph");
            if boring {
                return match children.len() {
                    0 => None,
                    1 => children.into_iter().next(),
                    _ => Some(json!({ "role": "Group", "children": children })),
                };
            }
            let mut name = n.label().map(str::to_string);
            if name.is_none() {
                if let Some(d) = dom {
                    let t = d.text_content();
                    let t = t.trim();
                    if !t.is_empty() {
                        name = Some(t.chars().take(80).collect());
                    }
                }
            }
            let value = dom
                .and_then(|d| d.element_data())
                .and_then(|e| e.text_input_data().map(|t| t.editor.raw_text().to_string()));
            let bounds = dom.and_then(|d| me.doc.get_client_bounding_rect(d.id)).map(|r| {
                json!([r.x.round(), r.y.round(), r.width.round(), r.height.round()])
            });
            let mut actions = Vec::new();
            if interactive {
                actions.push("click");
                actions.push("focus");
            }
            if value.is_some() {
                actions.push("setValue");
            }
            let mut obj = json!({ "role": if tag.as_deref() == Some("input") { "TextInput".to_string() } else { role } });
            let o = obj.as_object_mut().unwrap();
            if let Some(a) = author_id { o.insert("id".into(), a.into()); } else if interactive {
                o.insert("id".into(), Value::Null);
                o.insert("warning".into(), "interactive control without a stable id".into());
            }
            if let Some(nm) = name { o.insert("name".into(), nm.into()); }
            if let Some(v) = value { o.insert("value".into(), v.into()); }
            if id == focus { o.insert("focused".into(), true.into()); }
            if let Some(b) = bounds { o.insert("bounds".into(), b); }
            if !actions.is_empty() { o.insert("actions".into(), json!(actions)); }
            if !children.is_empty() { o.insert("children".into(), children.into()); }
            Some(obj)
        }
        walk(self, &nodes, root, focus).unwrap_or(Value::Null)
    }
}

mod accesskit_node {
    pub use accesskit::Node;
}

/// Element names live in the HTML namespace.
fn qn(local: &str) -> QualName {
    QualName::new(None, ns!(html), LocalName::from(local))
}
/// Attribute names have no namespace (Blitz only special-cases id/class/style in `ns!()`).
fn qa(local: &str) -> QualName {
    QualName::new(None, ns!(), LocalName::from(local))
}

/// Forwards DOM events to JS when some node on the propagation path listens for them.
struct JsForwarder<'a> {
    rev: &'a HashMap<NodeId, u32>,
    listeners: &'a HashMap<NodeId, HashSet<String>>,
    sink: &'a EventSink,
}

impl EventHandler for JsForwarder<'_> {
    fn handle_event(
        &mut self,
        chain: &[NodeId],
        event: &mut DomEvent,
        _doc: &mut dyn Document,
        _state: &mut EventState,
    ) {
        let name = event.name();
        if !chain
            .iter()
            .any(|n| self.listeners.get(n).is_some_and(|l| l.contains(name)))
        {
            return;
        }
        let js: Vec<u32> = chain.iter().filter_map(|n| self.rev.get(n).copied()).collect();
        let mut payload = json!({ "type": name, "chain": js });
        let o = payload.as_object_mut().unwrap();
        match &event.data {
            DomEventData::Input(i) => {
                o.insert("value".into(), i.value.clone().into());
            }
            DomEventData::KeyDown(k) | DomEventData::KeyUp(k) | DomEventData::KeyPress(k) => {
                o.insert("key".into(), k.key.to_string().into());
            }
            DomEventData::Scroll(s) => {
                o.insert("scrollTop".into(), s.scroll_top.into());
            }
            _ => {}
        }
        (self.sink)(payload.to_string());
    }
}

impl Document for ReactDocument {
    fn inner(&self) -> DocGuard<'_> {
        DocGuard::Ref(&self.doc)
    }
    fn inner_mut(&mut self) -> DocGuardMut<'_> {
        DocGuardMut::Ref(&mut self.doc)
    }
    fn handle_ui_event(&mut self, event: UiEvent) {
        let handler = JsForwarder { rev: &self.rev, listeners: &self.listeners, sink: &self.sink };
        EventDriver::new(&mut self.doc, handler).handle_ui_event(event);
    }
    fn poll(&mut self, _cx: Option<std::task::Context>) -> bool {
        let changed = self.drain_queue();
        let pending = self.doc.has_pending_events();
        if pending {
            let handler = JsForwarder { rev: &self.rev, listeners: &self.listeners, sink: &self.sink };
            EventDriver::new(&mut self.doc, handler).flush_pending_events();
        }
        changed || pending
    }
}
