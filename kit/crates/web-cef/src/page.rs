//! What runs in the process of a page, which Chromium starts from this program too: it says which element has the
//! focus there, and answers what the engine asks of it (`kit_web::focus`). It puts no script into a page.
//!
//! The messages, as the framework's lists. To the engine: `takes` and `is` with an [`Element`], `leaves`, and `holds`
//! with the frames of a document. From it: `element` and `frames`. The first value of each is the focus that is meant.

use std::rc::Rc;

use cef::*;
use kit_web::focus::{Element, Held};

use crate::string;

/// The most that is looked through of a document, for the frames in it.
const NODES: usize = 50_000;
/// The most frames of a document that are told.
const FRAMES: usize = 64;
/// The longest address of one, in bytes. A longer one is told as none.
const ADDRESS: usize = 2048;

wrap_app! {
    pub struct PageApp;
    impl App {
        fn render_process_handler(&self) -> Option<RenderProcessHandler> { Some(PageProcess::new()) }
    }
}

wrap_render_process_handler! {
    struct PageProcess;
    impl RenderProcessHandler {
        fn on_focused_node_changed(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, node: Option<&mut Domnode>) {
            let Some(frame) = frame else { return };
            match node {
                Some(node) => send(frame, ProcessId::BROWSER, "takes", 0, |list| write(list, frame, Some(node))),
                None => send(frame, ProcessId::BROWSER, "leaves", 0, |_| {}),
            }
        }

        fn on_process_message_received(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, _source: ProcessId, message: Option<&mut ProcessMessage>) -> ::std::os::raw::c_int {
            let (Some(frame), Some(message)) = (frame, message) else { return 0 };
            let Some(asked) = message.argument_list() else { return 0 };
            let (focus, of, here) = (asked.int(0) as u32, asked.string(1), frame.clone());
            let is_element = string(&message.name()) == "element";
            frame.visit_dom(Some(&mut Visit::new(Rc::new(move |document| {
                if is_element {
                    send(&here, ProcessId::BROWSER, "is", focus, |list| write(list, &here, document.focused_node().as_ref()));
                } else {
                    send(&here, ProcessId::BROWSER, "holds", focus, |list| {
                        list.set_string(1, Some(&CefString::from(&of)));
                        list.set_string(2, Some(&within(&here)));
                        for (n, (address, corner)) in frames(document).iter().enumerate() {
                            list.set_string(3 + n * 3, Some(address));
                            list.set_int(4 + n * 3, corner.x);
                            list.set_int(5 + n * 3, corner.y);
                        }
                    });
                }
            }))));
            1
        }
    }
}

wrap_domvisitor! {
    struct Visit { does: Rc<dyn Fn(&Domdocument)> }
    impl Domvisitor {
        fn visit(&self, document: Option<&mut Domdocument>) {
            if let Some(document) = document {
                (self.does)(document)
            }
        }
    }
}

pub fn send(frame: &Frame, to: ProcessId, name: &str, focus: u32, fill: impl FnOnce(&ListValue)) {
    let Some(mut message) = process_message_create(Some(&name.into())) else { return };
    let Some(list) = message.argument_list() else { return };
    list.set_int(0, focus as i32);
    fill(&list);
    frame.send_process_message(to, Some(&mut message));
}

/// The outermost frame of this process that `frame` is in: places are counted from its corner. Empty for the page.
fn within(frame: &Frame) -> CefString {
    let mut top = frame.clone();
    while let Some(above) = top.parent() {
        top = above;
    }
    if top.is_main() == 1 { CefString::default() } else { CefString::from(&top.identifier()) }
}

fn write(list: &ListValue, frame: &Frame, node: Option<&Domnode>) {
    let Some(node) = node else { return };
    // One that is only read is said to be editable.
    let is_read_only = node.is_form_control_element() == 1 && node.has_element_attribute(Some(&"readonly".into())) == 1;
    let bounds = node.element_bounds();
    list.set_bool(1, 1);
    list.set_bool(2, (node.is_editable() == 1 && !is_read_only) as i32);
    list.set_bool(3, (node.form_control_element_type() == DomFormControlType::INPUT_PASSWORD) as i32);
    list.set_int(4, bounds.x);
    list.set_int(5, bounds.y.saturating_add(bounds.height));
    list.set_string(6, Some(&within(frame)));
}

/// What [`write`] wrote, in the engine.
pub fn element(list: &ListValue) -> Option<Element> {
    let within = Some(string(&list.string(6))).filter(|w| !w.is_empty());
    (list.bool(1) == 1).then(|| Element { takes_text: list.bool(2) == 1, is_password: list.bool(3) == 1, corner: [list.int(4), list.int(5)], within })
}

/// What `holds` brought: the frame that was looked for, the one that places are counted from, and the frames.
pub fn holds(list: &ListValue) -> (String, Option<String>, Vec<Held>) {
    let frames = (3..list.size().min(3 + FRAMES * 3)).step_by(3).map(|n| Held { address: string(&list.string(n)), corner: [list.int(n + 1), list.int(n + 2)] });
    (string(&list.string(1)), Some(string(&list.string(2))).filter(|w| !w.is_empty()), frames.collect())
}

/// The frames in a document and their corners. None of them when some would be missing.
fn frames(document: &Domdocument) -> Vec<(CefString, Rect)> {
    let mut found = Vec::new();
    let mut next: Vec<Domnode> = document.document().into_iter().collect();
    for _ in 0..NODES {
        let Some(node) = next.pop() else { return found };
        if node.is_element() == 1 && matches!(string(&node.element_tag_name()).as_str(), "IFRAME" | "iframe" | "FRAME") {
            if found.len() == FRAMES {
                break;
            }
            let source = CefString::from(&node.element_attribute(Some(&"src".into())));
            let address = Some(string(&document.complete_url(Some(&source)))).filter(|a| a.len() <= ADDRESS).unwrap_or_default();
            found.push((address.as_str().into(), node.element_bounds()));
        }
        next.extend(node.next_sibling());
        next.extend(node.first_child());
    }
    Vec::new()
}
