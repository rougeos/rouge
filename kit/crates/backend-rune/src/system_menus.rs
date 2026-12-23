//! Menus the system shows on macOS (docs/protocol.md, "A menu shown by the system";
//! docs/proposals/system-menus.md, T624): the only file that names the renderer's native menu.
//!
//! A trial, behind `KIT_SYSTEM_MENUS=1`, read once. Everywhere else `enabled` is false, the
//! interface draws its menus, and the renderer's own menus are dismissed as before (platform.rs).
//! With it on, the renderer's own menus are the system's too (a text field's): it has one setting
//! for every menu of the window.
//!
//! The renderer opens the menu once its anchor is laid out, from the main thread's run loop, and
//! ends the press that asked for it; the menu then has the pointer and the keys until it closes.
//! There is no call to close it from here: an app that removes the menu while it is open leaves it
//! up until the person closes it, and the interface drops its answer.

use std::sync::OnceLock;

use kit_core::protocol::Event;
use kit_core::system_menu::{MenuEntry, MenuPlace, SystemMenu};
use rune::{PopupAnchor, PopupItem, PopupMenu, Shortcut};

use crate::view::Host;

pub(crate) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| cfg!(target_os = "macos") && std::env::var("KIT_SYSTEM_MENUS").is_ok_and(|v| v == "1"))
}

/// Opens `menu`, numbered `id` by the interface, which is told once when it is gone.
pub(crate) fn open(id: u64, menu: SystemMenu) -> Result<(), String> {
    if !enabled() {
        return Err("the system shows no menus here".into());
    }
    crate::HANDLE.get().ok_or("not running")?.update_if(move |_: &mut Host, tx| {
        let (shown, values) = build(&menu);
        let anchor = match menu.place {
            MenuPlace::Element(key) => PopupAnchor::Key(key),
            MenuPlace::Point(x, y) => PopupAnchor::Point(x, y),
        };
        tx.popup_menu(shown, anchor, move |_: &mut Host, picked, _| {
            let value = picked.and_then(|n| values.get(n.parse::<usize>().ok()?).cloned());
            crate::emit(Event::SystemMenuClosed { id, value });
        });
        false
    });
    Ok(())
}

/// The renderer's menu, and the value of each of its items. An item's id there is its place in
/// that list: the renderer refuses a menu where two are the same, which two of our values may be.
fn build(menu: &SystemMenu) -> (PopupMenu, Vec<String>) {
    let mut values = Vec::new();
    let mut shown = level(&menu.entries, &mut values);
    // A select's, whose list has no submenus.
    if let Some(at) = menu.selected.as_ref().and_then(|s| values.iter().position(|v| v == s)) {
        shown = shown.selected(at.to_string());
    }
    (shown, values)
}

fn level(entries: &[MenuEntry], values: &mut Vec<String>) -> PopupMenu {
    entries.iter().fold(PopupMenu::new(), |menu, e| match e {
        MenuEntry::Separator => menu.separator(),
        MenuEntry::Submenu { label, is_disabled, entries } => {
            let inner = level(entries, values);
            menu.submenu_enabled(label, inner, !is_disabled)
        }
        MenuEntry::Group(label) => menu.item(item(label, "", values).enabled(false)),
        MenuEntry::Item(i) => {
            let shown = item(&i.label, &i.value, values).enabled(!i.is_disabled).checked(i.is_checked);
            // One the renderer cannot write (two strokes) is left out: it is only a hint.
            menu.item(match i.shortcut.as_deref().and_then(|s| s.parse::<Shortcut>().ok()) {
                Some(s) => shown.key_equivalent(s),
                None => shown,
            })
        }
    })
}

fn item(label: &str, value: &str, values: &mut Vec<String>) -> PopupItem {
    values.push(value.to_string());
    PopupItem::new((values.len() - 1).to_string(), label)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit_core::system_menu::MenuItem;
    use rune::PopupEntry;

    fn entry(value: &str) -> MenuItem {
        MenuItem { value: value.into(), label: value.to_uppercase(), shortcut: None, is_disabled: false, is_checked: false }
    }

    fn items(m: &PopupMenu) -> Vec<&PopupItem> {
        m.entries().iter().filter_map(|e| if let PopupEntry::Item(i) = e { Some(i) } else { None }).collect()
    }

    #[test]
    fn every_item_has_an_id_of_its_own_and_its_value_back() {
        // "copy" twice: in the menu, and in its submenu, before it.
        let menu = SystemMenu {
            place: MenuPlace::Element("edit".into()),
            selected: Some("paste".into()),
            entries: vec![
                MenuEntry::Submenu { label: "More".into(), is_disabled: true, entries: vec![MenuEntry::Item(entry("copy"))] },
                MenuEntry::Separator,
                MenuEntry::Group("Edit".into()),
                MenuEntry::Item(entry("copy")),
                MenuEntry::Item(MenuItem { is_checked: true, is_disabled: true, ..entry("paste") }),
            ],
        };
        let (shown, values) = build(&menu);
        assert_eq!(values, ["copy", "", "copy", "paste"]);
        let own = items(&shown);
        assert_eq!(own.iter().map(|i| (i.id(), i.title(), i.is_enabled(), i.is_checked())).collect::<Vec<_>>(), [
            ("1", "Edit", false, false),
            ("2", "COPY", true, false),
            ("3", "PASTE", false, true),
        ]);
        assert_eq!(shown.selected_id(), Some("3"));
        assert!(matches!(&shown.entries()[0], PopupEntry::Submenu { title, menu, enabled: false } if title == "More" && items(menu)[0].id() == "0"));
        assert!(matches!(shown.entries()[1], PopupEntry::Separator));
    }

    #[test]
    fn a_shortcut_is_written_where_it_can_be() {
        let of = |s: &str| {
            let e = MenuEntry::Item(MenuItem { shortcut: Some(s.into()), ..entry("a") });
            let (m, _) = build(&SystemMenu { place: MenuPlace::Point(0.0, 0.0), selected: None, entries: vec![e] });
            items(&m)[0].key_equivalent_shortcut().map(|s| s.to_string())
        };
        assert_eq!(of("Shift+Mod+N"), Some(if cfg!(target_os = "macos") { "shift+super+n" } else { "ctrl+shift+n" }.into()));
        for named in ["Up", "Down", "Left", "Right", "Enter", "Return", "Escape", "Tab", "Backspace", "Delete", "Home", "End", "PageUp", "PageDown", "Insert", "Space", "F5"] {
            assert!(of(named).is_some(), "{named}");
        }
        assert_eq!(of("Mod+K Mod+S"), None);
    }
}
