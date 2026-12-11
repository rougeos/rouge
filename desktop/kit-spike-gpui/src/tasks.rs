//! The data-driven screen: a task list stored in SQLite, the view a function of live queries.
use std::cell::Cell;
use std::time::Duration;

use gpui::{
    AnyView, App, Context, ElementId, Global, Render, Role, SharedString, Window, div, prelude::*, px, rgb, uniform_list,
};
use rusqlite::types::Value;

use crate::kit::{self, TextField};
use crate::livedb::{self, Query, Record, use_query};

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS tasks (
  id INTEGER PRIMARY KEY,
  title TEXT NOT NULL,
  notes TEXT NOT NULL DEFAULT '',
  done INTEGER NOT NULL DEFAULT 0,
  position REAL NOT NULL
);
CREATE TABLE IF NOT EXISTS ui_state (key TEXT PRIMARY KEY, value TEXT NOT NULL);
";
pub const TABLES: &[&str] = &["tasks", "ui_state"];

#[derive(Clone, PartialEq, Debug)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub notes: String,
    pub done: bool,
    pub position: f64,
}

impl Record for Task {
    const TABLE: &'static str = "tasks";
    const COLUMNS: &'static str = "id, title, notes, done, position";
    fn pk(&self) -> Value {
        Value::Integer(self.id)
    }
    fn from_row(r: &rusqlite::Row) -> rusqlite::Result<Self> {
        Ok(Task { id: r.get(0)?, title: r.get(1)?, notes: r.get(2)?, done: r.get(3)?, position: r.get(4)? })
    }
}

/// UI state lives in a table too ("derive, don't store").
#[derive(Clone, PartialEq, Debug)]
pub struct UiState {
    pub key: String,
    pub value: String,
}

impl Record for UiState {
    const TABLE: &'static str = "ui_state";
    const COLUMNS: &'static str = "key, value";
    fn pk(&self) -> Value {
        Value::Text(self.key.clone())
    }
    fn from_row(r: &rusqlite::Row) -> rusqlite::Result<Self> {
        Ok(UiState { key: r.get(0)?, value: r.get(1)? })
    }
}

pub fn ui_state(key: &str) -> Query<UiState> {
    Query::all().filter("key = ?", [Value::Text(key.into())])
}

// ---- Domain writes: plain functions over the write wrapper. ----

pub fn add_task(cx: &mut App, title: &str) -> i64 {
    livedb::write(cx, |tx| {
        let pos: f64 = tx_query_max_pos(tx)?;
        let id = tx.insert("tasks", &[("title", Value::Text(title.into())), ("position", Value::Real(pos + 1.0))])?;
        tx.upsert("ui_state", "key", &[("key", Value::Text("selected_task".into())), ("value", Value::Text(id.to_string()))])?;
        Ok(id)
    })
    .expect("add task")
}

fn tx_query_max_pos(tx: &mut livedb::Tx) -> rusqlite::Result<f64> {
    // Reads inside a write go through the same transaction.
    let _ = tx;
    Ok(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64())
}

pub fn set_done(cx: &mut App, id: i64, done: bool) {
    livedb::write(cx, |tx| tx.update("tasks", "id", Value::Integer(id), &[("done", Value::Integer(done as i64))])).expect("set done");
}

pub fn rename(cx: &mut App, id: i64, title: &str) {
    livedb::write(cx, |tx| tx.update("tasks", "id", Value::Integer(id), &[("title", Value::Text(title.into()))])).expect("rename");
}

pub fn set_notes(cx: &mut App, id: i64, notes: &str) {
    livedb::write(cx, |tx| tx.update("tasks", "id", Value::Integer(id), &[("notes", Value::Text(notes.into()))])).expect("notes");
}

pub fn delete_task(cx: &mut App, id: i64) {
    livedb::write(cx, |tx| {
        tx.delete("tasks", "id", Value::Integer(id))?;
        tx.execute("DELETE FROM ui_state WHERE key = 'selected_task' AND value = ?", &[Value::Text(id.to_string())], &["ui_state"])?;
        Ok(())
    })
    .expect("delete");
}

pub fn select(cx: &mut App, id: i64) {
    livedb::write(cx, |tx| tx.upsert("ui_state", "key", &[("key", Value::Text("selected_task".into())), ("value", Value::Text(id.to_string()))]))
        .expect("select");
}

pub fn seed(cx: &mut App, n: usize) {
    livedb::write(cx, |tx| {
        for i in 0..n {
            tx.insert("tasks", &[("title", Value::Text(format!("Task number {i}"))), ("position", Value::Real(i as f64))])?;
        }
        Ok(())
    })
    .expect("seed");
}

// ---- Render counters, shown on screen as evidence of what re-rendered. ----

#[derive(Default)]
pub struct RenderCounts {
    pub screen: Cell<u64>,
    pub rows: Cell<u64>,
}
impl Global for RenderCounts {}

// ---- Views ----

/// The whole screen. Its render is a function of three live queries.
pub struct TasksScreen;

impl Render for TasksScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let counts = cx.default_global::<RenderCounts>();
        counts.screen.set(counts.screen.get() + 1);
        let tasks = use_query(window, cx, "tasks", Some(Query::<Task>::all().order_by("position, id")));
        let selected = use_query(window, cx, "selected", Some(ui_state("selected_task")));
        let selected_id: Option<i64> = selected.first().and_then(|s| s.value.parse().ok());
        // A query that depends on the selection: `None` when nothing is selected (no subscription).
        let detail = use_query(window, cx, "detail", selected_id.map(|id| Query::<Task>::all().filter("id = ?", [Value::Integer(id)])));
        let open = tasks.iter().filter(|t| !t.done).count();

        let new_field = window.use_keyed_state("new-task-field", cx, |_, cx| {
            let me = cx.entity().downgrade();
            TextField::new(cx, "tasks.new_title", "New task title", false).with_placeholder("New task…").on_submit(move |text, window, cx| {
                if !text.trim().is_empty() {
                    add_task(cx, text.trim());
                    if let Some(me) = me.upgrade() {
                        me.update(cx, |f, cx| f.set_text("", window, cx));
                    }
                }
            })
        });
        let new_field_for_button = new_field.clone();
        let stats = livedb::stats(cx);
        let counts = cx.default_global::<RenderCounts>();
        let (screen_renders, row_renders) = (counts.screen.get(), counts.rows.get());

        let list_tasks = tasks.clone();
        div()
            .id("tasks-screen")
            .flex()
            .flex_col()
            .size_full()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().id("tasks.heading").role(Role::Heading).aria_label("Tasks").text_xl().font_weight(gpui::FontWeight::SEMIBOLD).child("Tasks"))
                    .child(div().id("tasks.summary").text_color(rgb(0x71717a)).child(format!("{} tasks, {} open", tasks.len(), open))),
            )
            .child(
                div().flex().gap_2().items_center().child(div().flex_1().child(new_field)).child(kit::button(window, cx, "tasks.add", "Add", move |window, cx| {
                    let text = new_field_for_button.read(cx).text().trim().to_string();
                    if !text.is_empty() {
                        add_task(cx, &text);
                        new_field_for_button.update(cx, |f, cx| f.set_text("", window, cx));
                    }
                })),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .gap_3()
                    .min_h_0()
                    .child(
                        div().flex_1().min_h_0().rounded_lg().border_1().border_color(rgb(0xe4e4e7)).bg(rgb(0xffffff)).child(
                            uniform_list("tasks.list", list_tasks.len(), move |range, window, cx| {
                                range
                                    .map(|ix| {
                                        let id = list_tasks[ix].id;
                                        // A keyed, cached child view per row: it re-renders only when its own
                                        // live queries change, not when the list does.
                                        let row = window.use_keyed_state(ElementId::from(("task-row", id as usize)), cx, |_, _| TaskRow { id });
                                        AnyView::from(row).cached(gpui::StyleRefinement::default().h(px(36.)).w_full())
                                    })
                                    .collect()
                            })
                            .id("tasks.list")
                            .size_full(),
                        ),
                    )
                    .child(div().w(px(320.)).child(match detail.first() {
                        Some(task) => detail_pane(task, window, cx).into_any_element(),
                        None => div().text_color(rgb(0x71717a)).child("Select a task").into_any_element(),
                    })),
            )
            .child(div().text_xs().text_color(rgb(0x71717a)).child(format!(
                "screen renders {screen_renders} · row renders {row_renders} · writes {} · query runs {} · notifies {} · skipped (same rows) {} · external refreshes {}",
                stats.writes, stats.query_runs, stats.notifies, stats.skipped_same_identity, stats.external_refreshes
            )))
    }
}

fn detail_pane(task: &Task, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let id = task.id;
    // Text being typed is local state, seeded from the row once (keyed by the task id),
    // saved back after a short delay.
    let title = window.use_keyed_state(ElementId::from(("title-editor", id as usize)), cx, |_, cx| {
        TextField::new(cx, "tasks.detail.title", "Title", false)
            .with_text(task.title.clone())
            .debounced(Duration::from_millis(300), move |text, _, cx| rename(cx, id, text))
    });
    let notes = window.use_keyed_state(ElementId::from(("notes-editor", id as usize)), cx, |_, cx| {
        TextField::new(cx, "tasks.detail.notes", "Notes", true)
            .with_text(task.notes.clone())
            .with_placeholder("Notes…")
            .debounced(Duration::from_millis(300), move |text, _, cx| set_notes(cx, id, text))
    });
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().text_sm().text_color(rgb(0x71717a)).child(format!("Task #{id}")))
        .child(title)
        .child(notes)
        .child(kit::quiet_button(window, cx, "tasks.detail.delete", "Delete task", move |_, cx| delete_task(cx, id)))
}

/// One row. Reads its own row and its own "am I selected" flag through live queries.
pub struct TaskRow {
    pub id: i64,
}

impl Render for TaskRow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let counts = cx.default_global::<RenderCounts>();
        counts.rows.set(counts.rows.get() + 1);
        let id = self.id;
        let row = use_query(window, cx, "row", Some(Query::<Task>::all().filter("id = ?", [Value::Integer(id)])));
        // Derived per row: changes only for the rows that gain or lose the selection.
        let sel = use_query(window, cx, "sel", Some(ui_state("selected_task").filter("value = ?", [Value::Text(id.to_string())])));
        let Some(task) = row.first().cloned() else { return div().id(("row", id as usize)) };
        let selected = !sel.is_empty();
        let rid: SharedString = format!("tasks.row.{id}").into();
        let check_id: SharedString = format!("tasks.row.{id}.done").into();
        let done = task.done;
        crate::agent::register_click(window, cx, rid.clone(), std::rc::Rc::new(move |_, cx| select(cx, id)));
        crate::agent::register_click(window, cx, check_id.clone(), std::rc::Rc::new(move |_, cx| set_done(cx, id, !done)));
        div()
            .id(("row", id as usize))
            .accessibility_id(rid)
            .role(Role::ListItem)
            .aria_label(SharedString::from(task.title.clone()))
            .aria_selected(selected)
            .h(px(36.))
            .w_full()
            .px_3()
            .flex()
            .items_center()
            .gap_2()
            .border_b_1()
            .border_color(rgb(0xf4f4f5))
            .when(selected, |d| d.bg(rgb(0xdbeafe)))
            .cursor_pointer()
            .on_click(move |_, _, cx| select(cx, id))
            .child(
                div()
                    .id(("check", id as usize))
                    .accessibility_id(check_id)
                    .role(Role::CheckBox)
                    .aria_label(SharedString::from(format!("Done: {}", task.title)))
                    .aria_toggled(if done { gpui::Toggled::True } else { gpui::Toggled::False })
                    .size(px(18.))
                    .rounded(px(5.))
                    .border_1()
                    .border_color(rgb(0xa1a1aa))
                    .when(done, |d| d.bg(rgb(0x22c55e)).border_color(rgb(0x16a34a)))
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        set_done(cx, id, !done)
                    }),
            )
            .child(div().flex_1().truncate().when(done, |d| d.line_through().text_color(rgb(0xa1a1aa))).child(task.title.clone()))
    }
}

/// Open the database and start watching for writes from other processes.
pub fn open_db(cx: &mut App, path: &std::path::Path) -> anyhow::Result<()> {
    livedb::open(cx, path, SCHEMA, TABLES, &[])?;
    livedb::watch_external_writes(cx);
    Ok(())
}

