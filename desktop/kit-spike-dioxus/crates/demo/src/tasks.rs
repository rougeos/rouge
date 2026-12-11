//! Step 3: the data-driven screens. The view is a function of query results;
//! there is no state synchronisation code anywhere in this file.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dioxus_native::prelude::*;
use livedb::{Query, RowRef, use_count, use_livedb, use_query, use_query_one};

use crate::model::{self, Item, Task};

fn trace_render(what: &str, id: i64) {
    if std::env::var_os("DX_TRACE_RENDERS").is_some() {
        eprintln!("render {what} {id}");
    }
}

#[component]
pub fn TasksScreen() -> Element {
    let db = use_livedb();
    let ui = use_query_one(Some(model::ui_query())).expect("ui_state row");
    let base = Query::<Task>::all().order_by("position, id");
    let query = match ui.filter.as_str() {
        "open" => base.filter("done = ?", [false.into()]),
        "done" => base.filter("done = ?", [true.into()]),
        _ => base,
    };
    let tasks = use_query(Some(query));
    let open = use_count(Some(Query::<Task>::all().filter("done = 0", [])));
    let total = use_count(Some(Query::<Task>::all()));
    // The selected task, read live. No query (and no subscription) when nothing is selected.
    let selected = use_query_one(ui.selected_task.map(|id| Query::<Task>::all().filter("id = ?", [id.into()])));

    rsx! {
        h1 { id: "tasks-heading", style: "margin-left: 0px", "Tasks" }
        p { class: "muted", id: "task-summary", "{open} open of {total} · stored in {db.path().display()}" }
        div { class: "tasks",
            section { class: "card task-list",
                NewTask {}
                div { class: "filters", role: "radiogroup", aria_label: "Filter",
                    for f in ["all", "open", "done"] {
                        button {
                            key: "{f}",
                            id: "filter-{f}",
                            role: "radio",
                            aria_checked: "{ui.filter == f}",
                            class: if ui.filter == f { "chip active" } else { "chip" },
                            onclick: {
                                let db = db.clone();
                                move |_| model::set_filter(&db, f)
                            },
                            "{f}"
                        }
                    }
                }
                ul { id: "task-list", class: "rows",
                    for task in tasks.iter() {
                        TaskRow {
                            key: "{task.id}",
                            task: task.clone(),
                            selected: ui.selected_task == Some(task.id),
                        }
                    }
                }
            }
            section { class: "card detail",
                match selected {
                    // Keyed by id: selecting another task remounts the editor, which
                    // seeds its drafts from the new row.
                    Some(task) => rsx! { TaskDetail { key: "{task.id}", task } },
                    None => rsx! { p { class: "muted", "Select a task" } },
                }
            }
        }
    }
}

#[component]
fn NewTask() -> Element {
    let db = use_livedb();
    let mut draft = use_signal(String::new);
    // A plain `move ||` closure is not Copy (it captures `db`), so it could not be
    // used from two handlers. `use_callback` gives a Copy handle, like React's useCallback.
    let submit = use_callback(move |_: ()| {
        let title = draft.read().trim().to_string();
        if !title.is_empty() {
            model::add_task(&db, &title);
            draft.set(String::new());
        }
    });
    rsx! {
        div { class: "row",
            input {
                id: "new-task-input",
                r#type: "text",
                placeholder: "New task",
                aria_label: "New task title",
                value: "{draft}",
                oninput: move |e| draft.set(e.value()),
                onkeydown: move |e| if e.key() == Key::Named(NamedKey::Enter) { submit(()) },
            }
            button { id: "add-task-button", class: "primary", onclick: move |_| submit(()), "Add" }
        }
    }
}

/// One row. Props compare by identity, so this re-renders only when this row's
/// data changed or its selection flipped.
#[component]
fn TaskRow(task: RowRef<Task>, selected: bool) -> Element {
    trace_render("TaskRow", task.id);
    let db = use_livedb();
    let id = task.id;
    let done = task.done;
    rsx! {
        li {
            class: if selected { "task selected" } else { "task" },
            input {
                id: "task-{id}-done",
                r#type: "checkbox",
                aria_label: "Done",
                checked: done,
                onchange: {
                    let db = db.clone();
                    move |_| model::set_done(&db, id, !done)
                },
            }
            button {
                id: "task-{id}-select",
                class: if done { "title done" } else { "title" },
                onclick: {
                    let db = db.clone();
                    move |_| model::select_task(&db, Some(id))
                },
                "{task.title}"
            }
            button {
                id: "task-{id}-delete",
                class: "icon",
                aria_label: "Delete {task.title}",
                onclick: move |_| model::delete_task(&db, id),
                "✕"
            }
        }
    }
}

/// The editor. Text being typed is held locally, seeded from the row once, and
/// saved back after 400 ms without typing (and when the editor goes away).
#[component]
fn TaskDetail(task: RowRef<Task>) -> Element {
    trace_render("TaskDetail", task.id);
    let db = use_livedb();
    let id = task.id;
    let mut title = use_signal(|| task.title.clone());
    let mut notes = use_signal(|| task.notes.clone());
    let save = use_debounced(Duration::from_millis(400), move |(t, n): (String, String)| {
        model::save_task_text(&db, id, &t, &n);
    });
    let save_notes = save.clone();
    rsx! {
        label { r#for: "detail-title", "Title" }
        input {
            id: "detail-title",
            r#type: "text",
            value: "{title}",
            oninput: move |e| {
                title.set(e.value());
                save((e.value(), notes()));
            },
        }
        label { r#for: "detail-notes", "Notes" }
        textarea {
            id: "detail-notes",
            rows: 6,
            value: "{notes}",
            oninput: move |e| {
                notes.set(e.value());
                save_notes((title(), e.value()));
            },
            // Workaround (Blitz bug): see basics.rs.
            "{notes.peek()}"
        }
        p { class: "muted", if task.done { "Done" } else { "Open" } " · saved title: {task.title}" }
    }
}

/// Debounce a callback: run `f` with the latest value once `delay` has passed
/// with no newer call. A pending value is flushed when the component unmounts.
/// The sleeping task belongs to the component, so it is cancelled with it.
fn use_debounced<V: Clone + 'static>(delay: Duration, f: impl FnMut(V) + 'static) -> impl Fn(V) + Clone {
    let f = use_hook(|| Rc::new(RefCell::new(f)));
    let pending: Rc<RefCell<(u64, Option<V>)>> = use_hook(|| Rc::new(RefCell::new((0, None))));
    {
        let pending = pending.clone();
        let f = f.clone();
        use_drop(move || {
            if let Some(v) = pending.borrow_mut().1.take() {
                (f.borrow_mut())(v);
            }
        });
    }
    move |v: V| {
        let generation = {
            let mut p = pending.borrow_mut();
            p.0 += 1;
            p.1 = Some(v);
            p.0
        };
        let pending = pending.clone();
        let f = f.clone();
        spawn(async move {
            livedb::sleep(delay).await;
            let value = {
                let mut p = pending.borrow_mut();
                if p.0 != generation { None } else { p.1.take() }
            };
            if let Some(v) = value {
                (f.borrow_mut())(v);
            }
        });
    }
}

const ROW_HEIGHT: f64 = 32.0;
const VIEW_HEIGHT: f64 = 560.0;
const OVERSCAN: i64 = 6;

/// A virtualised list over a 10,000-row table: only the visible window is
/// queried and rendered. The window query is live like any other.
#[component]
pub fn BigList() -> Element {
    let db = use_livedb();
    let mut scroll_top = use_signal(|| 0.0f64);
    let total = use_count(Some(Query::<Item>::all()));
    let first = ((scroll_top() / ROW_HEIGHT) as i64 - OVERSCAN).max(0);
    let visible = (VIEW_HEIGHT / ROW_HEIGHT) as i64 + 2 * OVERSCAN;
    let rows = use_query(Some(Query::<Item>::all().order_by("id").window(first, visible)));
    let stats = db.stats();
    let mut tick = use_signal(|| 0u32);
    let _ = tick();
    let last = first + rows.len() as i64;
    let inner_height = total as f64 * ROW_HEIGHT;
    let window_top = first as f64 * ROW_HEIGHT;

    rsx! {
        h1 { "10,000 rows" }
        p { class: "muted", id: "big-summary",
            "{total} rows · showing {first}..{last} · "
            "publishes {stats.publishes.get()}, queries re-run {stats.queries_rerun.get()}, "
            "results changed {stats.results_changed.get()}, rows reused {stats.rows_reused.get()}, "
            "last refresh {stats.last_refresh_us.get()} µs, live queries {db.live_query_count()}"
        }
        div { class: "row",
            button {
                id: "bump-first-visible",
                onclick: {
                    let db = db.clone();
                    // Ids start at 1; the top visible row has id top + 1.
                    move |_| model::bump_item(&db, (scroll_top() / ROW_HEIGHT) as i64 + 1)
                },
                "Bump a visible row"
            }
            button {
                id: "bump-offscreen",
                onclick: {
                    let db = db.clone();
                    move |_| model::bump_item(&db, if first > 5000 { 1 } else { 9999 })
                },
                "Bump an off-screen row"
            }
            button { id: "refresh-stats", onclick: move |_| tick += 1, "Refresh stats" }
        }
        div {
            id: "big-list",
            class: "virtual",
            style: "height: {VIEW_HEIGHT}px",
            onscroll: move |e| scroll_top.set(e.data().scroll_top()),
            div { style: "height: {inner_height}px; position: relative;",
                div { style: "position: absolute; top: {window_top}px; left: 0; right: 0;",
                    for item in rows.iter() {
                        ItemRow { key: "{item.id}", item: item.clone() }
                    }
                }
            }
        }
    }
}

#[component]
fn ItemRow(item: RowRef<Item>) -> Element {
    trace_render("ItemRow", item.id);
    rsx! {
        div { class: "item", style: "height: {ROW_HEIGHT}px",
            span { class: "item-label", "{item.label}" }
            span { class: "item-value", "{item.value}" }
        }
    }
}
