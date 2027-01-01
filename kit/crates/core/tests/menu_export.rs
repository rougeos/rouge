//! A window's menus in the desktop's form (menu_export.rs).
use kit_core::menu_export::{BAR, Item, Said, Says};
use serde_json::{Value, json};

fn doc(platform: &str, menus: Value) -> Value {
    json!({ "platform": platform, "commands": [], "menus": menus, "errors": [] })
}

fn command(number: u32, title: &str, more: Value) -> Value {
    let mut item = json!({ "number": number, "kind": "command", "value": "a.b", "id": "a.b", "title": title, "isEnabled": true, "isRole": false });
    item.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    item
}

fn text(said: &str) -> Said {
    Said::Text(said.into())
}

fn says<const N: usize>(all: [(&'static str, Said); N]) -> Says {
    Says::from(all)
}

/// File: New, a line, Recent: One. View: Large.
fn menus(file: &str, new: Value, large: Value) -> Value {
    doc("mac", json!([
        { "number": 7, "title": file, "items": [
            command(8, "New", new),
            { "number": 9, "kind": "separator" },
            { "number": 10, "kind": "submenu", "value": "menu:recent", "title": "Recent", "items": [command(11, "One", json!({}))] },
        ] },
        { "number": 12, "title": "View", "items": [command(13, "Large", large)] },
    ]))
}

#[test]
fn each_item_has_its_number_and_says_what_is_not_usual() {
    let read = Item::read(&menus("File", json!({ "shortcut": "Mod+N" }), json!({ "isChecked": true, "isEnabled": false })));
    assert_eq!((read.id, read.items.iter().map(|i| i.id).collect::<Vec<_>>()), (BAR, vec![7, 12]));
    let menu = |title: &str| says([("children-display", text("submenu")), ("label", text(title))]);
    assert_eq!(read.says, says([("children-display", text("submenu"))]));
    let of = |id| read.find(id).unwrap();
    assert_eq!((&of(7).says, &of(10).says), (&menu("File"), &menu("Recent")));
    assert_eq!(of(8).says, says([("label", text("New")), ("shortcut", Said::Strokes(vec![vec!["Super".into(), "N".into()]]))]));
    assert_eq!(of(9).says, says([("type", text("separator"))]));
    assert_eq!(of(11).says, says([("label", text("One"))]));
    let large = [("enabled", Said::Is(false)), ("label", text("Large")), ("toggle-state", Said::Number(1)), ("toggle-type", text("checkmark"))];
    assert_eq!(of(13).says, says(large));
    assert!(read.find(14).is_none());
    let off = Item::read(&menus("File", json!({}), json!({ "isChecked": false })));
    assert_eq!(off.find(13).unwrap().says["toggle-state"], Said::Number(0));
}

#[test]
fn a_title_s_underline_is_shown() {
    let read = Item::read(&doc("mac", json!([{ "number": 1, "title": "my_file__v2", "items": [] }])));
    assert_eq!(read.items[0].says["label"], text("my__file____v2"));
}

#[test]
fn a_shortcut_is_in_the_interface_s_words() {
    let of = |platform: &str, shortcut: &str| {
        let read = Item::read(&doc(platform, json!([{ "number": 1, "title": "A", "items": [command(2, "B", json!({ "shortcut": shortcut }))] }])));
        let Said::Strokes(strokes) = read.find(2).unwrap().says["shortcut"].clone() else { panic!() };
        strokes.iter().map(|keys| keys.join(" ")).collect::<Vec<_>>()
    };
    for (shortcut, ours, others) in [
        ("Mod+N", vec!["Super N"], vec!["Control N"]),
        ("Ctrl+Alt+Shift+Up", vec!["Control Alt Shift Up"], vec!["Control Alt Shift Up"]),
        ("Ctrl+Mod+F", vec!["Control Super F"], vec!["Control F"]),
        ("Mod+Shift+Ctrl+F", vec!["Super Shift Control F"], vec!["Control Shift F"]),
        ("Mod+K Mod+S", vec!["Super K", "Super S"], vec!["Control K", "Control S"]),
        ("Mod++", vec!["Super plus"], vec!["Control plus"]),
        ("Mod+-", vec!["Super minus"], vec!["Control minus"]),
        ("+", vec!["plus"], vec!["plus"]),
        ("F5", vec!["F5"], vec!["F5"]),
        ("Meta+Space", vec!["Super Space"], vec!["Super Space"]),
    ] {
        assert_eq!(of("mac", shortcut), ours, "{shortcut}");
        assert_eq!(of("other", shortcut), others, "{shortcut}");
    }
}

#[test]
fn what_is_no_item_is_left_out() {
    assert_eq!(Item::read(&Value::Null).items, []);
    assert_eq!(Item::read(&json!({ "menus": "none" })).items, []);
    let odd = doc("mac", json!([null, { "title": "no number", "items": [] }, { "number": 0, "title": "the bar's" }, { "number": -4 }, { "number": 1u64 << 40 }, { "number": 3, "title": "A" }]));
    assert_eq!(Item::read(&odd).items.iter().map(|i| i.id).collect::<Vec<_>>(), [3]);
}

#[test]
fn a_menu_is_read_otherwise_where_its_own_items_say_something_else() {
    let old = Item::read(&menus("File", json!({}), json!({ "isChecked": true })));
    let new = Item::read(&menus("Fichier", json!({ "isEnabled": false }), json!({ "shortcut": "Mod+L" })));
    let is = |menu: i32| old.find(menu).unwrap().is_read_otherwise(new.find(menu).unwrap());
    // (10 has only menus in it whose own words are the same.)
    assert_eq!([BAR, 7, 10, 12].map(is), [true, true, false, true]);
}

#[test]
fn a_menu_with_other_items_is_read_otherwise() {
    let list = |items: Value| Item::read(&doc("mac", json!([{ "number": 1, "title": "A", "items": items }])));
    let old = list(json!([command(2, "Two", json!({})), command(3, "Three", json!({}))]));
    for items in [
        json!([command(2, "Two", json!({}))]),
        json!([command(3, "Three", json!({})), command(2, "Two", json!({}))]),
        json!([command(2, "Two", json!({})), command(3, "Three", json!({})), command(4, "Four", json!({}))]),
    ] {
        let new = list(items);
        assert!(old.find(1).unwrap().is_read_otherwise(new.find(1).unwrap()));
        assert!(!old.is_read_otherwise(&new));
    }
}

#[test]
fn a_menu_that_holds_only_quit_is_no_menu_of_the_bar() {
    let quit = |number| command(number, "Quit", json!({ "id": "app.quit" }));
    let line = |number: u32| json!({ "number": number, "kind": "separator" });
    let other = command(9, "New", json!({}));
    let menu = |number: u32, items: Vec<Value>| json!({ "number": number, "title": "Notes", "items": items });
    let titles = |menus: Vec<Value>| Item::read(&doc("mac", Value::Array(menus))).items.iter().map(|menu| menu.id).collect::<Vec<_>>();
    assert_eq!(titles(vec![menu(1, vec![quit(2)]), menu(3, vec![line(4), quit(5), line(6)])]), Vec::<i32>::new());
    // With an item more it is one, whole; and so is a menu of lines alone, or an empty one.
    assert_eq!(titles(vec![menu(1, vec![other.clone(), line(4), quit(2)]), menu(3, vec![line(4)]), menu(5, vec![])]), vec![1, 3, 5]);
    assert_eq!(Item::read(&doc("mac", json!([menu(1, vec![other, quit(2)])]))).items[0].items.len(), 2);
}
