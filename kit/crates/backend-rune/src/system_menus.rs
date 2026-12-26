//! Menus the system shows on macOS (docs/protocol.md, "A menu shown by the system";
//! docs/proposals/system-menus.md, T624): the only file that names the renderer's native menu.
//!
//! On macOS, unless `KIT_SYSTEM_MENUS=0`, read once. Where `enabled` is false the interface draws
//! its menus, and the renderer's own menus are dismissed (platform.rs). Where it is true those are
//! the system's too (a text field's): the renderer has one setting for every menu of the window.
//!
//! The renderer opens the menu once its anchor is laid out, from the main thread's run loop, and
//! ends the press that asked for it; the menu then has the pointer and the keys until it closes.
//! There is no call to close it from here: an app that removes the menu while it is open leaves it
//! up until the person closes it, and the interface drops its answer.

use std::collections::HashMap;
use std::sync::OnceLock;

use kit_core::protocol::Event;
use kit_core::props::Glyph;
use kit_core::system_menu::{MenuEntry, MenuPlace, SystemMenu};
use rune::{Label, PopupAnchor, PopupItem, PopupMenu, Shortcut};

use crate::icons;
use crate::view::Host;
use crate::windows;

pub(crate) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| cfg!(target_os = "macos") && std::env::var("KIT_SYSTEM_MENUS").map_or(true, |v| v != "0"))
}

/// The app's own words for the menu the renderer opens over a text field, where the system shows
/// menus: without them its items are in English. The menu bar's items of the same name follow.
pub(crate) fn set_words(words: HashMap<String, String>) {
    rune::set_labels(move |label| {
        let name = match label {
            Label::Cut => "cut",
            Label::Copy => "copy",
            Label::Paste => "paste",
            Label::LearnSpelling => "learnSpelling",
            Label::NoGuesses => "noGuesses",
            _ => return None,
        };
        words.get(name).cloned()
    });
}

/// Opens `menu`, numbered `id` by the interface, which is told once when it is gone.
pub(crate) fn open(id: u64, menu: SystemMenu) -> Result<(), String> {
    if !enabled() {
        return Err("the system shows no menus here".into());
    }
    let h = crate::HANDLE.get().ok_or("not running")?;
    let from = match &menu.place {
        MenuPlace::Element(key) => Some(key.clone()),
        MenuPlace::Point(..) => None,
    };
    let named = menu.root.and_then(windows::slot_with).and_then(windows::of_slot);
    let opens = move |_: &mut Host, tx: &mut rune::Tx| {
        let (shown, values) = build(&menu);
        let anchor = match menu.place {
            MenuPlace::Element(key) => PopupAnchor::Key(key),
            MenuPlace::Point(x, y) => PopupAnchor::Point(x, y),
        };
        tx.popup_menu(shown, anchor, move |h: &mut Host, picked, tx: &mut rune::Tx| {
            let value = picked.and_then(|n| values.get(n.parse::<usize>().ok()?).cloned());
            crate::emit(Event::SystemMenuClosed { id, value, early: crate::signals::early(h, tx, 0) });
        });
        false
    };
    // In the window that asked: a press with the secondary button does not make it the active one, and
    // another may have an element of the same key. With none named, in the window of its element, or for
    // a point in the one the person used last.
    match (named, from) {
        (Some(window), _) => window.update_if(opens),
        (None, Some(key)) => h.update_where(move |t| t.find_key(&key), opens),
        (None, None) => windows::used_last().map_or(h.app.clone(), |(_, window)| window).update_if(opens),
    }
    Ok(())
}

/// The renderer's menu, and the value of each of its items. An item's id there is its place in
/// that list: the renderer refuses a menu where two are the same, which two of our values may be.
fn build(menu: &SystemMenu) -> (PopupMenu, Vec<String>) {
    let mut values = Vec::new();
    let mut shown = level(menu, &menu.entries, &mut values).gap(menu.gap);
    // A select's, whose list has no submenus.
    if let Some(at) = menu.selected.as_ref().and_then(|s| values.iter().position(|v| v == s)) {
        shown = shown.selected(at.to_string());
    }
    (shown, values)
}

/// One menu of `of`, itself or a submenu. The system colors an icon as it does its item's title.
fn level(of: &SystemMenu, entries: &[MenuEntry], values: &mut Vec<String>) -> PopupMenu {
    let drawn = |g: &Glyph| icons::drawing(g, of.icon_stroke, false);
    entries.iter().fold(PopupMenu::new().min_width(of.min_width), |menu, e| match e {
        MenuEntry::Separator => menu.separator(),
        MenuEntry::Submenu { label, icon, is_disabled, entries } => {
            let inner = level(of, entries, values);
            let inner = match icon {
                Some(g) => inner.icon(drawn(g), of.icon_size),
                None => inner,
            };
            menu.submenu_enabled(label, inner, !is_disabled)
        }
        MenuEntry::Group(label) => menu.item(item(label, "", values).enabled(false)),
        MenuEntry::Item(i) => {
            let shown = item(&i.label, &i.value, values).enabled(!i.is_disabled).checked(i.is_checked).destructive(i.is_destructive);
            let shown = match &i.icon {
                Some(g) => shown.icon(drawn(g), of.icon_size),
                None => shown,
            };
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
        MenuItem { value: value.into(), label: value.to_uppercase(), icon: None, shortcut: None, is_disabled: false, is_checked: false, is_destructive: false }
    }

    fn below(key: &str, entries: Vec<MenuEntry>) -> SystemMenu {
        SystemMenu { place: MenuPlace::Element(key.into()), root: None, entries, selected: None, min_width: 160.0, gap: 2.0, icon_size: 14.0, icon_stroke: 1.75 }
    }

    fn items(m: &PopupMenu) -> Vec<&PopupItem> {
        m.entries().iter().filter_map(|e| if let PopupEntry::Item(i) = e { Some(i) } else { None }).collect()
    }

    #[test]
    fn every_item_has_an_id_of_its_own_and_its_value_back() {
        // "copy" twice: in the menu, and in its submenu, before it.
        let entries = vec![
            MenuEntry::Submenu { label: "More".into(), icon: None, is_disabled: true, entries: vec![MenuEntry::Item(entry("copy"))] },
            MenuEntry::Separator,
            MenuEntry::Group("Edit".into()),
            MenuEntry::Item(entry("copy")),
            MenuEntry::Item(MenuItem { is_checked: true, is_disabled: true, ..entry("paste") }),
        ];
        let menu = SystemMenu { selected: Some("paste".into()), ..below("edit", entries) };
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
    fn a_fields_menu_has_the_apps_words() {
        set_words([("cut".into(), "Couper".into()), ("noGuesses".into(), "Aucune suggestion".into())].into());
        let shown = [Label::Cut, Label::NoGuesses, Label::Paste].map(rune::labels::label);
        assert_eq!(shown, ["Couper", "Aucune suggestion", "Paste"]);
        set_words(HashMap::new());
        assert_eq!(rune::labels::label(Label::Cut), "Cut");
    }

    #[test]
    fn it_has_our_width_gap_icons_and_red() {
        let line = || Some(Glyph { v: 24, o: "M4 12h16".into(), f: None, faint: None });
        let delete = MenuEntry::Item(MenuItem { icon: line(), is_destructive: true, ..entry("delete") });
        let more = MenuEntry::Submenu { label: "More".into(), icon: line(), is_disabled: false, entries: vec![MenuEntry::Item(entry("copy"))] };
        let (m, _) = build(&below("edit", vec![delete, more]));
        assert_eq!((m.min_width, m.gap), (160.0, Some(2.0)));
        assert!(items(&m)[0].is_destructive());
        assert_eq!(items(&m)[0].icon.as_ref().map(|(_, points)| *points), Some(14.0));
        assert!(matches!(&m.entries()[1], PopupEntry::Submenu { menu, .. } if menu.icon.is_some() && menu.min_width == 160.0));
    }

    #[test]
    fn a_shortcut_is_written_where_it_can_be() {
        let of = |s: &str| {
            let e = MenuEntry::Item(MenuItem { shortcut: Some(s.into()), ..entry("a") });
            let (m, _) = build(&below("edit", vec![e]));
            items(&m)[0].key_equivalent_shortcut().map(|s| s.to_string())
        };
        assert_eq!(of("Shift+Mod+N"), Some(if cfg!(target_os = "macos") { "shift+super+n" } else { "ctrl+shift+n" }.into()));
        for named in ["Up", "Down", "Left", "Right", "Enter", "Return", "Escape", "Tab", "Backspace", "Delete", "Home", "End", "PageUp", "PageDown", "Insert", "Space", "F5"] {
            assert!(of(named).is_some(), "{named}");
        }
        assert_eq!(of("Mod+K Mod+S"), None);
    }
}
