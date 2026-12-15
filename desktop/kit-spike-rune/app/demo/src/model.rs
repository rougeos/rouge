//! Schema, row types and domain writes. Same schema as the Dioxus spike's task list, so the
//! benchmark's template databases are prepared the same way.

use livedb::rusqlite::{self, params};
use livedb::{LiveDb, LiveQuery, Row};

#[derive(Clone, Debug, PartialEq)]
pub struct Task { pub id: i64, pub title: String, pub done: bool, pub position: f64, pub notes: String }

impl Row for Task {
    fn id(&self) -> i64 { self.id }
    fn from_row(r: &rusqlite::Row) -> rusqlite::Result<Self> {
        Ok(Task { id: r.get(0)?, title: r.get(1)?, done: r.get(2)?, position: r.get(3)?, notes: r.get(4)? })
    }
}

/// UI state is a row too: the open tab, the selected task, the filter.
#[derive(Clone, Debug, PartialEq)]
pub struct UiState { pub id: i64, pub tab: String, pub selected_task: Option<i64>, pub filter: String }

impl Row for UiState {
    fn id(&self) -> i64 { self.id }
    fn from_row(r: &rusqlite::Row) -> rusqlite::Result<Self> {
        Ok(UiState { id: r.get(0)?, tab: r.get(1)?, selected_task: r.get(2)?, filter: r.get(3)? })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item { pub id: i64, pub label: String, pub value: i64 }

impl Row for Item {
    fn id(&self) -> i64 { self.id }
    fn from_row(r: &rusqlite::Row) -> rusqlite::Result<Self> {
        Ok(Item { id: r.get(0)?, label: r.get(1)?, value: r.get(2)? })
    }
}

pub const BIG_TABLE_ROWS: i64 = 10_000;

pub fn open(path: &str) -> LiveDb {
    let db = LiveDb::open(path).expect("open database");
    db.conn().execute_batch(
        "CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0,
             position REAL NOT NULL DEFAULT 0, notes TEXT NOT NULL DEFAULT '');
         CREATE TABLE IF NOT EXISTS ui_state (id INTEGER PRIMARY KEY, tab TEXT NOT NULL,
             selected_task INTEGER REFERENCES tasks(id) ON DELETE SET NULL, filter TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS items (id INTEGER PRIMARY KEY, label TEXT NOT NULL, value INTEGER NOT NULL);
         PRAGMA foreign_keys = ON;",
    ).expect("schema");
    db.transaction(|db| {
        db.write("INSERT OR IGNORE INTO ui_state (id, tab, filter) VALUES (1, 'basics', 'all')", &[], &["ui_state"])?;
        let tasks: i64 = db.conn().query_row("SELECT count(*) FROM tasks", [], |r| r.get(0))?;
        if tasks == 0 {
            for (i, t) in ["Write the Rune spike report", "Measure the CPU painter", "Check AT-SPI with the dump tool",
                "Try fcitx5 pinyin input", "مراجعة النص العربي", "日本語のテキストを確認する"].iter().enumerate() {
                db.write("INSERT INTO tasks (title, position) VALUES (?, ?)", params![t, i as f64], &["tasks"])?;
            }
        }
        let items: i64 = db.conn().query_row("SELECT count(*) FROM items", [], |r| r.get(0))?;
        if items == 0 {
            for i in 0..BIG_TABLE_ROWS {
                db.write("INSERT INTO items (label, value) VALUES (?, ?)", params![format!("Row {i:05}"), i * 7 % 1000], &["items"])?;
            }
        }
        Ok(())
    }).expect("seed");
    db
}

pub fn ui_query() -> LiveQuery<UiState> {
    LiveQuery::new("SELECT id, tab, selected_task, filter FROM ui_state WHERE id = 1", vec![], &["ui_state", "tasks"])
}

pub fn tasks_query(filter: &str) -> LiveQuery<Task> {
    let mut q = LiveQuery::new("", vec![], &["tasks"]);
    set_tasks_filter(&mut q, filter);
    q
}

pub fn set_tasks_filter(q: &mut LiveQuery<Task>, filter: &str) {
    let base = "SELECT id, title, done, position, notes FROM tasks";
    let sql = match filter {
        "open" => format!("{base} WHERE done = 0 ORDER BY position, id"),
        "done" => format!("{base} WHERE done = 1 ORDER BY position, id"),
        _ => format!("{base} ORDER BY position, id"),
    };
    q.set(sql, vec![]);
}

pub fn items_query() -> LiveQuery<Item> {
    LiveQuery::new("SELECT id, label, value FROM items ORDER BY id", vec![], &["items"])
}

pub fn set_tab(db: &LiveDb, tab: &str) {
    db.write("UPDATE ui_state SET tab = ? WHERE id = 1", params![tab], &["ui_state"]).unwrap();
}
pub fn set_filter(db: &LiveDb, filter: &str) {
    db.write("UPDATE ui_state SET filter = ? WHERE id = 1", params![filter], &["ui_state"]).unwrap();
}
pub fn select_task(db: &LiveDb, id: Option<i64>) {
    db.write("UPDATE ui_state SET selected_task = ? WHERE id = 1", params![id], &["ui_state"]).unwrap();
}
pub fn add_task(db: &LiveDb, title: &str) -> i64 {
    db.transaction(|db| {
        let pos: f64 = db.conn().query_row("SELECT coalesce(max(position), 0) + 1 FROM tasks", [], |r| r.get(0))?;
        db.write("INSERT INTO tasks (title, position) VALUES (?, ?)", params![title, pos], &["tasks"])?;
        let id = db.conn().last_insert_rowid();
        db.write("UPDATE ui_state SET selected_task = ? WHERE id = 1", params![id], &["ui_state"])?;
        Ok(id)
    }).unwrap()
}
pub fn set_done(db: &LiveDb, id: i64, done: bool) {
    db.write("UPDATE tasks SET done = ? WHERE id = ?", params![done, id], &["tasks"]).unwrap();
}
pub fn save_task_text(db: &LiveDb, id: i64, title: &str, notes: &str) {
    db.write("UPDATE tasks SET title = ?, notes = ? WHERE id = ?", params![title, notes, id], &["tasks"]).unwrap();
}
pub fn delete_task(db: &LiveDb, id: i64) {
    // ui_state.selected_task is cleared by the foreign key, so the delete names both tables.
    db.write("DELETE FROM tasks WHERE id = ?", params![id], &["tasks", "ui_state"]).unwrap();
}
pub fn bump_item(db: &LiveDb, id: i64) {
    db.write("UPDATE items SET value = value + 1 WHERE id = ?", params![id], &["items"]).unwrap();
}
