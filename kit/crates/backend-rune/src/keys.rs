//! Window-level keys: the keys no focused element used, sent to the client (view.rs).

use kit_core::NodeId;
use kit_core::protocol::Event;
use rune::Tx;

use crate::emit;
use crate::host::Host;

/// Keys no focused element used go to the client as window-level shortcuts (`Event::Key`).
/// The key is not consumed, so the renderer's own default (scrolling on Page Down) still runs.
pub fn on_key(h: &mut Host, k: &rune::KeyEvent, tx: &mut Tx) -> bool {
    if crate::password::has_keyboard(h) && !crate::password::may_tell(k) {
        return false;
    }
    let Some(key) = key_name(k) else { return false };
    let early = crate::signals::early(h, tx, 0);
    emit(Event::Key { key, shift: k.mods.shift, cmd: k.mods.cmd, alt: k.mods.alt, ctrl: k.mods.ctrl, repeat: tx.key_repeat(), root: h.node(), early, popup: None });
    tx.live_only();
    false
}

/// A Return that nothing took in a popup's surface, which has no window-level keys: told for the
/// element inside popup `id` that has the keyboard alone (T3071).
pub(crate) fn on_popup_return(h: &mut Host, id: NodeId, k: &rune::KeyEvent, tx: &mut Tx) {
    let early = crate::signals::early(h, tx, 0);
    emit(Event::Key { key: "Enter".into(), shift: k.mods.shift, cmd: k.mods.cmd, alt: k.mods.alt, ctrl: k.mods.ctrl, repeat: tx.key_repeat(), root: h.node(), early, popup: Some(id) });
    tx.live_only();
}

/// Our name for a key (docs/protocol.md, `key`), or `None` for keys we do not name.
pub(crate) fn key_name(k: &rune::KeyEvent) -> Option<String> {
    use rune::Key;
    Some(match &k.key {
        Key::Text(t) => t.clone(),
        Key::Command(c) => c.to_string(),
        Key::Up => "ArrowUp".into(),
        Key::Down => "ArrowDown".into(),
        Key::Left => "ArrowLeft".into(),
        Key::Right => "ArrowRight".into(),
        Key::Enter => "Enter".into(),
        Key::Escape => "Escape".into(),
        Key::Tab => "Tab".into(),
        Key::Backspace => "Backspace".into(),
        Key::Delete => "Delete".into(),
        Key::Home => "Home".into(),
        Key::End => "End".into(),
        Key::PageUp => "PageUp".into(),
        Key::PageDown => "PageDown".into(),
        // The keyboard's two ways to ask for a menu, by one name. Where nothing claims it, the
        // renderer opens the focused element's (`context`).
        Key::ContextMenu => "ContextMenu".into(),
        Key::Function(10) if k.mods.shift => "ContextMenu".into(),
        _ => return None,
    })
}
