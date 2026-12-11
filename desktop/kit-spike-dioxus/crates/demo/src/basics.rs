//! Step 2: the basic demo, written idiomatically.

use std::time::Duration;

use dioxus_native::prelude::*;

#[component]
pub fn Basics() -> Element {
    // Local state.
    let mut count = use_signal(|| 0);
    let mut name = use_signal(String::new);
    let mut notes = use_signal(|| "First line\nSecond line".to_string());
    // Derived state: recomputed only when `name` changes.
    let greeting = use_memo(move || {
        let n = name.read();
        if n.trim().is_empty() { "Hello, stranger".to_string() } else { format!("Hello, {}", n.trim()) }
    });
    let lines = use_memo(move || notes.read().lines().count());
    // Async work: a fake load that completes after a delay.
    let mut loaded = use_signal(|| None::<String>);
    let mut loading = use_signal(|| false);

    rsx! {
        h1 { "Basics" }
        section { class: "card row",
            p { id: "greeting", class: "label", "{greeting}" }
            button {
                id: "counter-button",
                class: "primary",
                onclick: move |_| count += 1,
                "Clicked {count} times"
            }
            button {
                id: "reset-button",
                disabled: count() == 0,
                onclick: move |_| count.set(0),
                "Reset"
            }
        }
        section { class: "card",
            label { r#for: "name-input", "Your name" }
            input {
                id: "name-input",
                r#type: "text",
                placeholder: "Type a name",
                value: "{name}",
                oninput: move |e| name.set(e.value()),
            }
            label { r#for: "notes-input", "Notes ({lines} lines)" }
            textarea {
                id: "notes-input",
                rows: 4,
                value: "{notes}",
                oninput: move |e| notes.set(e.value()),
                // Workaround (Blitz bug): a textarea takes its first value from its
                // text content and ignores `value` until the next update.
                "{notes.peek()}"
            }
        }
        section { class: "card row",
            button {
                id: "load-button",
                disabled: loading(),
                onclick: move |_| {
                    loading.set(true);
                    spawn(async move {
                        livedb::sleep(Duration::from_millis(600)).await;
                        loaded.set(Some(format!("Loaded at click {}", count())));
                        loading.set(false);
                    });
                },
                if loading() { "Loading…" } else { "Load (async)" }
            }
            span { id: "load-result", {loaded().unwrap_or_else(|| "Nothing loaded yet".into())} }
        }
        section { class: "card",
            h2 { "A scrolling list" }
            ul { id: "scroll-list", class: "scroll-list",
                for i in 0..200 {
                    li { key: "{i}", class: if i % 2 == 0 { "even" } else { "odd" }, "List item {i}" }
                }
            }
        }
    }
}
