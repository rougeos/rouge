//! Schema, row types and domain writes. Every write goes through livedb, which publishes the
//! tables it touched.

use gtk::glib;
use livedb::rusqlite::{self, params};
use livedb::{Db, Query, Row};

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS tasks (
  id INTEGER PRIMARY KEY,
  title TEXT NOT NULL,
  done INTEGER NOT NULL DEFAULT 0,
  position INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS ui_state (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS items (id INTEGER PRIMARY KEY, label TEXT NOT NULL, value INTEGER NOT NULL);
";

pub fn open(path: &str) -> Db {
    let db = Db::open(path).expect("open database");
    db.conn().execute_batch(SCHEMA).expect("schema");
    let n: i64 = db.conn().query_row("SELECT count(*) FROM ui_state", [], |r| r.get(0)).unwrap();
    if n == 0 {
        // First start: seed a few tasks and the 10,000-row list.
        let c = db.conn();
        c.execute_batch("BEGIN").unwrap();
        for (i, t) in ["Read the GTK 4 docs", "Write the theme", "Try Relm4", "Measure memory", "Check the AT-SPI tree"].iter().enumerate() {
            c.execute("INSERT INTO tasks (title, done, position) VALUES (?1, ?2, ?3)", params![t, (i == 0) as i64, i as i64 + 1]).unwrap();
        }
        for i in 1..=10_000i64 {
            c.execute("INSERT INTO items (id, label, value) VALUES (?1, ?2, ?3)", params![i, format!("Item {i}"), (i * 7919) % 1000]).unwrap();
        }
        c.execute("INSERT INTO ui_state (key, value) VALUES ('tab', 'basics'), ('tasks.filter', 'all')", []).unwrap();
        c.execute_batch("COMMIT").unwrap();
    }
    db.watch_external();
    db
}

// ---------------------------------------------------------------------------------------------

#[derive(Debug, PartialEq)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub done: bool,
}

impl Row for Task {
    const TABLE: &'static str = "tasks";
    fn key(&self) -> i64 {
        self.id
    }
    fn from_row(r: &rusqlite::Row) -> rusqlite::Result<Self> {
        Ok(Task { id: r.get("id")?, title: r.get("title")?, done: r.get::<_, i64>("done")? != 0 })
    }
}

#[derive(Debug, PartialEq)]
pub struct UiState {
    pub key: String,
    pub value: String,
}

impl Row for UiState {
    const TABLE: &'static str = "ui_state";
    fn key(&self) -> i64 {
        // ui_state is keyed by text; hash it for the row map.
        let mut h: i64 = 1469598103934665603u64 as i64;
        for b in self.key.bytes() {
            h = (h ^ b as i64).wrapping_mul(1099511628211);
        }
        h
    }
    fn from_row(r: &rusqlite::Row) -> rusqlite::Result<Self> {
        Ok(UiState { key: r.get("key")?, value: r.get("value")? })
    }
}

#[derive(Debug, PartialEq)]
pub struct Item {
    pub id: i64,
    pub label: String,
    pub value: i64,
}

impl Row for Item {
    const TABLE: &'static str = "items";
    fn key(&self) -> i64 {
        self.id
    }
    fn from_row(r: &rusqlite::Row) -> rusqlite::Result<Self> {
        Ok(Item { id: r.get("id")?, label: r.get("label")?, value: r.get("value")? })
    }
}

pub fn ui_state_query(key: &str) -> Query<UiState> {
    Query::select("WHERE key = ?1", vec![key.to_string().into()])
}

pub fn tasks_query(filter: &str) -> Query<Task> {
    let tail = match filter {
        "open" => "WHERE done = 0 ORDER BY position, id",
        "done" => "WHERE done = 1 ORDER BY position, id",
        _ => "ORDER BY position, id",
    };
    Query::select(tail, vec![])
}

// Domain writes: plain functions over the wrapper.

pub fn set_ui(db: &Db, key: &str, value: &str) {
    db.exec(&["ui_state"], "INSERT INTO ui_state (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value WHERE value <> excluded.value", &[&key, &value]).unwrap();
}

pub fn add_task(db: &Db, title: &str) {
    db.exec(&["tasks"], "INSERT INTO tasks (title, position) VALUES (?1, (SELECT coalesce(max(position), 0) + 1 FROM tasks))", &[&title]).unwrap();
}

pub fn set_done(db: &Db, id: i64, done: bool) {
    db.exec(&["tasks"], "UPDATE tasks SET done = ?2 WHERE id = ?1 AND done <> ?2", &[&id, &(done as i64)]).unwrap();
}

pub fn delete_task(db: &Db, id: i64) {
    db.exec(&["tasks"], "DELETE FROM tasks WHERE id = ?1", &[&id]).unwrap();
}

pub fn clear_done(db: &Db) {
    db.transaction(|db| db.exec(&["tasks"], "DELETE FROM tasks WHERE done = 1", &[])).unwrap();
}

pub fn bump_item(db: &Db, id: i64) {
    db.exec(&["items"], "UPDATE items SET value = value + 1 WHERE id = ?1", &[&id]).unwrap();
}

// ---------------------------------------------------------------------------------------------
// Row objects for GTK list views: GObjects with notifying properties. A changed row sets its
// properties; only the widgets bound to that object update.

mod imp {
    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use std::cell::{Cell, RefCell};

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::RowObject)]
    pub struct RowObject {
        #[property(get, set)]
        id: Cell<i64>,
        #[property(get, set)]
        title: RefCell<String>,
        #[property(get, set)]
        done: Cell<bool>,
        #[property(get, set)]
        value: Cell<i64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for RowObject {
        const NAME: &'static str = "DemoRowObject";
        type Type = super::RowObject;
    }

    #[glib::derived_properties]
    impl ObjectImpl for RowObject {}
}

glib::wrapper! {
    pub struct RowObject(ObjectSubclass<imp::RowObject>);
}

impl RowObject {
    pub fn from_task(t: &Task) -> Self {
        glib::Object::builder().property("id", t.id).property("title", &t.title).property("done", t.done).build()
    }
    pub fn update_task(&self, t: &Task) {
        if self.title() != t.title {
            self.set_title(t.title.as_str());
        }
        if self.done() != t.done {
            self.set_done(t.done);
        }
    }
    pub fn from_item(i: &Item) -> Self {
        glib::Object::builder().property("id", i.id).property("title", &i.label).property("value", i.value).build()
    }
    pub fn update_item(&self, i: &Item) {
        if self.title() != i.label {
            self.set_title(i.label.as_str());
        }
        if self.value() != i.value {
            self.set_value(i.value);
        }
    }
}
