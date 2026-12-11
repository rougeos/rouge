use crate::{BlitzShellEvent, event::BlitzShellProxy};
use accesskit::Rect;
use accesskit_xplat::{Adapter, EventHandler, WindowEvent as AccessKitEvent};
use blitz_dom::BaseDocument;
use raw_window_handle::HasWindowHandle;
use std::sync::Arc;
use winit_core::{
    event::WindowEvent,
    window::{Window, WindowId},
};

/// State of the accessibility node tree and platform adapter.
pub struct AccessibilityState {
    // /// Adapter to connect to the [`EventLoop`](`winit::event_loop::EventLoop`).
    adapter: Adapter,
}

struct Handler {
    window_id: WindowId,
    proxy: BlitzShellProxy,
}
impl EventHandler for Handler {
    fn handle_accesskit_event(&self, event: AccessKitEvent) {
        self.proxy.send_event(BlitzShellEvent::Accessibility {
            window_id: self.window_id,
            data: Arc::new(event),
        });
    }
}

impl AccessibilityState {
    pub fn new(window: &dyn Window, proxy: BlitzShellProxy) -> Self {
        let window_id = window.id();
        Self {
            adapter: Adapter::with_combined_handler(
                #[cfg(target_os = "android")]
                &crate::current_android_app(),
                #[cfg(not(target_os = "android"))]
                window.window_handle().unwrap().as_raw(),
                Arc::new(Handler { window_id, proxy }),
            ),
        }
    }
    pub fn update_tree(&mut self, doc: &BaseDocument) {
        // SPIKE: enrich upstream's tree before handing it to AT-SPI.
        self.adapter.update_if_active(|| enriched_tree(doc));
    }

    /// Allows reacting to window events.
    ///
    /// This must be called whenever a new window event is received
    /// and before it is handled by the application.
    pub fn process_window_event(&mut self, window: &dyn Window, event: &WindowEvent) {
        match event {
            WindowEvent::Focused(is_focused) => {
                self.adapter.set_focus(*is_focused);
            }
            WindowEvent::Moved(_) | WindowEvent::SurfaceResized(_) => {
                let outer_position: (_, _) = window
                    .outer_position()
                    .unwrap_or_default()
                    .cast::<f64>()
                    .into();
                let outer_size: (_, _) = window.outer_size().cast::<f64>().into();
                let inner_position: (_, _) = window.surface_position().cast::<f64>().into();
                let inner_size: (_, _) = window.surface_size().cast::<f64>().into();

                self.adapter.set_window_bounds(
                    Rect::from_origin_size(outer_position, outer_size),
                    Rect::from_origin_size(inner_position, inner_size),
                )
            }
            _ => (),
        }
    }
}

// ---------------------------------------------------------------------------
// SPIKE: a richer tree, and actions performed on nodes directly.
// ---------------------------------------------------------------------------

use accesskit::{Action, Node as AkNode, NodeId as AkNodeId, Role, Toggled, TreeUpdate};
use blitz_dom::{NodeId, local_name};
use blitz_traits::events::{
    BlitzInputEvent, BlitzPointerEvent, BlitzPointerId, DomEvent, DomEventData, EventDispatchSource,
    MouseEventButton, MouseEventButtons, PointerCoords, PointerDetails,
};

/// Upstream's tree plus what screen readers and agents need: the author id (the
/// element's `id` attribute), bounds in CSS pixels relative to the window, the
/// value of text fields, checked state, `<label for>` names, and the actions
/// each node supports. Action requests are handled by [`perform_action`].
pub fn enriched_tree(doc: &BaseDocument) -> TreeUpdate {
    let mut update = doc.build_accessibility_tree();
    for (id, node) in update.nodes.iter_mut() {
        if id.0 == u64::MAX {
            continue;
        }
        let Some(dom) = doc.get_node(NodeId::from_u64(id.0)) else {
            continue;
        };
        let Some(el) = dom.element_data() else { continue };
        let author_id = el.attr(local_name!("id")).map(str::to_string);
        if let Some(author_id) = &author_id {
            node.set_author_id(author_id.as_str());
        }
        let size = dom.final_layout().size;
        let pos = dom.absolute_position(0.0, 0.0);
        node.set_bounds(Rect {
            x0: pos.x as f64,
            y0: pos.y as f64,
            x1: (pos.x + size.width) as f64,
            y1: (pos.y + size.height) as f64,
        });
        if el.attr(local_name!("disabled")).is_some() {
            node.set_disabled();
        }
        if dom.is_focussable() {
            node.add_action(Action::Focus);
        }
        if let Some(input) = el.text_input_data() {
            node.set_value(input.editor.text().to_string());
            node.add_action(Action::SetValue);
            node.add_action(Action::Focus);
            if let Some(placeholder) = el.attr(local_name!("placeholder")) {
                node.set_placeholder(placeholder);
            }
        }
        if let Some(checked) = el.checkbox_input_checked() {
            node.set_toggled(if checked { Toggled::True } else { Toggled::False });
        }
        if let Some(checked) = el.attr(local_name!("aria-checked")) {
            node.set_toggled(if checked == "true" { Toggled::True } else { Toggled::False });
        }
        if matches!(
            node.role(),
            Role::Button | Role::Link | Role::CheckBox | Role::RadioButton | Role::Tab | Role::MenuItem
        ) {
            node.add_action(Action::Click);
        }
        // `<label for=id>` gives a form control its name (upstream only handles
        // aria-label and aria-labelledby).
        if node.label().is_none()
            && let Some(author_id) = &author_id
            && let Ok(Some(label)) = doc.query_selector(&format!("label[for=\"{author_id}\"]"))
        {
            let text = doc.get_node(label).map(|l| l.text_content()).unwrap_or_default();
            if !text.trim().is_empty() {
                node.set_label(text.trim());
            }
        }
    }
    // Upstream names buttons and paragraphs through `labelled_by` pointing at
    // text-run children. Copy that text into the label so consumers that only
    // read the name (and our JSON) get it without resolving relations.
    // Upstream emits TextRun nodes with a value but no character lengths;
    // AccessKit's text interface then panics ("index out of range") on the
    // adapter thread as soon as a screen reader asks for text. Supply them
    // (one entry per Unicode scalar; grapheme clusters would be better).
    for (_, node) in update.nodes.iter_mut() {
        if node.role() == Role::TextRun {
            let value = node.value().unwrap_or_default().to_string();
            let lengths: Vec<u8> = value.chars().map(|c| c.len_utf8() as u8).collect();
            // Word starts are indices into the character list (u8 in AccessKit,
            // so only the first 255 characters can carry word boundaries).
            let mut starts = Vec::new();
            let mut prev_space = true;
            for (i, c) in value.chars().enumerate().take(255) {
                if prev_space && !c.is_whitespace() {
                    starts.push(i as u8);
                }
                prev_space = c.is_whitespace();
            }
            node.set_character_lengths(lengths);
            node.set_word_starts(starts);
        }
    }
    let text: std::collections::HashMap<u64, String> = update
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::TextRun)
        .map(|(id, n)| (id.0, n.value().unwrap_or_default().to_string()))
        .collect();
    for (_, node) in update.nodes.iter_mut() {
        if node.label().is_none() && node.role() != Role::TextRun {
            let name: Vec<&str> = node
                .labelled_by()
                .iter()
                .filter_map(|id: &AkNodeId| text.get(&id.0).map(String::as_str))
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            if !name.is_empty() {
                node.set_label(name.join(" "));
            }
        }
    }
    update
}

/// Perform an action on a node directly: no hit testing and no pointer
/// coordinates from outside. `Click` dispatches a DOM click targeted at the node
/// (its default action toggles checkboxes); `SetValue` replaces a text field's
/// contents and fires `input`; `Focus` moves focus.
pub fn perform_action(
    doc: &mut BaseDocument,
    target: NodeId,
    action: Action,
    value: Option<&str>,
) -> Result<(), String> {
    let node = doc.get_node(target).ok_or("no such node")?;
    let size = node.final_layout().size;
    let pos = node.absolute_position(0.0, 0.0);
    let now = doc.frame_time();
    match action {
        Action::Focus => {
            doc.set_focus_to(target);
        }
        Action::Click => {
            let (x, y) = (pos.x + size.width / 2.0, pos.y + size.height / 2.0);
            let event = BlitzPointerEvent {
                id: BlitzPointerId::MOUSE,
                is_primary: true,
                coords: PointerCoords { page_x: x, page_y: y, screen_x: x, screen_y: y, client_x: x, client_y: y },
                button: MouseEventButton::Main,
                buttons: MouseEventButtons::empty(),
                mods: Default::default(),
                details: PointerDetails::default(),
                element: blitz_traits::events::Point { x: size.width / 2.0, y: size.height / 2.0 },
                active_pointers: Default::default(),
            };
            doc.queue_event(DomEvent::new(target, DomEventData::Click(event), EventDispatchSource::UserAgent, now));
        }
        Action::SetValue => {
            let value = value.ok_or("set_value needs a value")?.to_string();
            let node = doc.get_node_mut(target).ok_or("no such node")?;
            let input = node
                .element_data_mut()
                .and_then(|el| el.text_input_data_mut())
                .ok_or("not a text field")?;
            input.editor.set_text(&value);
            node.mark_ancestors_dirty();
            doc.queue_event(DomEvent::new(
                target,
                DomEventData::Input(BlitzInputEvent { value }),
                EventDispatchSource::UserAgent,
                now,
            ));
        }
        other => return Err(format!("unsupported action {other:?}")),
    }
    Ok(())
}

/// Find a node by author id (the `id` attribute).
pub fn node_by_author_id(doc: &BaseDocument, author_id: &str) -> Option<NodeId> {
    doc.get_element_by_id(author_id)
}

#[allow(unused)]
fn _assert_types(_: &AkNode) {}
