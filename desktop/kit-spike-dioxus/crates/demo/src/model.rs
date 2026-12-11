//! Schema and domain writes. Tables are code; row types come from them.
//! Domain writes are plain functions over the write wrapper.

use livedb::rusqlite::types::Value;
use livedb::{LiveDb, Query, Tx};

livedb::table! {
    /// A task in the task list.
    pub struct Task in "tasks" cascades_to ["ui_state"] {
        id: i64,
        title: String,
        done: bool,
        position: f64,
        notes: String,
    }
}

livedb::table! {
    /// UI state is a row too: the open tab, the selected task, the filter.
    pub struct UiState in "ui_state" {
        id: i64,
        tab: String,
        selected_task: Option<i64> => "REFERENCES tasks(id) ON DELETE SET NULL",
        filter: String,
    }
}

livedb::table! {
    /// A large table for the virtualised list.
    pub struct Item in "items" {
        id: i64,
        label: String,
        value: i64,
    }
}

pub const BIG_TABLE_ROWS: i64 = 10_000;

pub fn open(path: &str) -> LiveDb {
    let db = LiveDb::open(path).expect("open database");
    db.migrate::<Task>().unwrap();
    db.migrate::<UiState>().unwrap();
    db.migrate::<Item>().unwrap();
    db.transaction(|tx| {
        tx.execute(
            "INSERT OR IGNORE INTO ui_state (id, tab, filter) VALUES (1, 'basics', 'all')",
            &[],
            &["ui_state"],
        )?;
        let tasks: i64 = db.read(|c| c.query_row("SELECT count(*) FROM tasks", [], |r| r.get(0)))?;
        if tasks == 0 {
            for (i, t) in [
                "Write the Dioxus spike report",
                "Measure frame times on vello_cpu",
                "Check AT-SPI with accerciser",
                "Try fcitx5 pinyin input",
                "مراجعة النص العربي",
                "日本語のテキストを確認する",
            ]
            .iter()
            .enumerate()
            {
                tx.insert::<Task>(&[("title", Value::Text((*t).to_string())), ("position", Value::Real(i as f64))])?;
            }
        }
        let items: i64 = db.read(|c| c.query_row("SELECT count(*) FROM items", [], |r| r.get(0)))?;
        if items == 0 {
            for i in 0..BIG_TABLE_ROWS {
                tx.insert::<Item>(&[("label", format!("Row {i:05}").into()), ("value", (i * 7 % 1000).into())])?;
            }
        }
        Ok(())
    })
    .expect("seed database");
    db
}

pub fn ui_query() -> Query<UiState> {
    Query::all().filter("id = 1", [])
}

pub fn set_tab(db: &LiveDb, tab: &str) {
    db.update::<UiState>(1, &[("tab", Value::Text(tab.into()))]).unwrap();
}

pub fn set_filter(db: &LiveDb, filter: &str) {
    db.update::<UiState>(1, &[("filter", Value::Text(filter.into()))]).unwrap();
}

pub fn select_task(db: &LiveDb, id: Option<i64>) {
    db.update::<UiState>(1, &[("selected_task", id.into())]).unwrap();
}

pub fn add_task(db: &LiveDb, title: &str) -> i64 {
    db.transaction(|tx: &Tx| {
        let pos: f64 = db.read(|c| c.query_row("SELECT coalesce(max(position), 0) + 1 FROM tasks", [], |r| r.get(0)))?;
        let id = tx.insert::<Task>(&[("title", Value::Text(title.into())), ("position", pos.into())])?;
        tx.update::<UiState>(1, &[("selected_task", id.into())])?;
        Ok(id)
    })
    .unwrap()
}

pub fn set_done(db: &LiveDb, id: i64, done: bool) {
    db.update::<Task>(id, &[("done", done.into())]).unwrap();
}

pub fn save_task_text(db: &LiveDb, id: i64, title: &str, notes: &str) {
    db.update::<Task>(id, &[("title", Value::Text(title.into())), ("notes", Value::Text(notes.into()))]).unwrap();
}

pub fn delete_task(db: &LiveDb, id: i64) {
    db.delete::<Task>(id).unwrap();
}

pub fn bump_item(db: &LiveDb, id: i64) {
    db.transaction(|tx| tx.execute("UPDATE items SET value = value + 1 WHERE id = ?", &[id.into()], &["items"]))
        .unwrap();
}
