//! Step 2: a counter, a text field, derived state, an async load and a list.

use std::time::Duration;

use rune::tok::{Theme, type_};
use rune::{El, ScrollSpec, Tx, col, row, text, text_input};

use crate::{State, button};

const FRUITS: [&str; 12] = ["apple", "apricot", "banana", "cherry", "grape", "kiwi", "lemon", "mango",
    "orange", "peach", "pear", "plum"];

pub fn screen(s: &State, t: Theme) -> El {
    let counter = row().gap(8.0).center_y()
        .child(button("dec", "−", t).on_press(|s: &mut State| s.count -= 1))
        .child(text(format!("Count: {}", s.count)).key("count").role("status").font(type_::TITLE).color(t.text))
        .child(button("inc", "+", t).on_press(|s: &mut State| s.count += 1));

    // Derived state: computed in the view from the field and the counter, never stored.
    let name = s.name.text.trim();
    let greeting = if name.is_empty() { "Type a name".to_string() }
        else { format!("Hello, {name}! ({} characters, count × length = {})", name.chars().count(), s.count * name.chars().count() as i32) };
    let field = text_input(&s.name, type_::BODY).color(t.text).key("name").label("Name")
        .placeholder("Your name", t.text_secondary)
        .w(320.0).px(10.0).py(6.0).radius(8.0).fill(t.card).border(1.0, t.separator)
        .on_edit(|s: &mut State| &mut s.name);

    // Async load: off the UI thread with Latest; poll() lands the result.
    let load_label = if s.loading { "Loading…" } else { "Load list" };
    let load = button("load", load_label, t).on_press(|s: &mut State, _tx: &mut Tx| {
        s.loading = true;
        s.loaded = None;
        s.loader.request((), |_| {
            std::thread::sleep(Duration::from_millis(600));
            FRUITS.iter().map(|f| f.to_string()).collect()
        });
    });
    let needle = name.to_lowercase();
    let list = match &s.loaded {
        None => col().child(text(if s.loading { "Loading…" } else { "Not loaded" }).color(t.text_secondary)),
        Some(items) => items.iter().filter(|f| needle.is_empty() || f.contains(&needle)).fold(
            col().key("fruits").role("list").gap(2.0),
            |c, f| c.child(text(f.clone()).key(format!("fruit-{f}")).role("listitem").font(type_::BODY).color(t.text)),
        ),
    };
    col().gap(14.0)
        .child(counter)
        .child(field)
        .child(text(greeting).key("greeting").font(type_::BODY).color(t.text))
        .child(row().gap(8.0).center_y().child(load).child(text("(the list is filtered by the name field)").font(type_::LABEL).color(t.text_secondary)))
        .child(list.scroll(ScrollSpec::default()).h(220.0).w(320.0).padding(8.0).radius(8.0).fill(t.card))
}
