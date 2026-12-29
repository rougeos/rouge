//! The declared menus while they are shown in the place of an app's own, and the moment they give way (lib.rs).
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use kit_system::lines;
use kit_system::menus::Tell;
use serde_json::{Value as Json, json};

/// What the app's reader and the desk both hear of.
#[derive(Default)]
struct Gate {
    /// The app's own menus are shown now.
    is_over: bool,
    /// The number that the app's own are read under.
    own: u64,
    /// The declared menus that the person has open.
    open: BTreeSet<i64>,
    /// The app's own, which wait until those are closed.
    waiting: Option<Json>,
}

pub struct Instead {
    window: u64,
    pub binding: u64,
    /// With the items of every menu.
    rows: Vec<Json>,
    gate: Arc<Mutex<Gate>>,
}

impl Instead {
    pub fn new(window: u64, binding: u64, rows: Vec<Json>) -> Instead {
        Instead { window, binding, rows, gate: Arc::default() }
    }

    pub fn is_over(&self) -> bool {
        lock(&self.gate).is_over
    }

    /// The app's own menu is looked for anew, under this number.
    pub fn expects(&self, own: u64) {
        let mut gate = lock(&self.gate);
        (gate.own, gate.waiting) = (own, None);
    }

    /// Where the lines of the app's own menu go: nowhere until one has a menu in it, or says that the app does not answer.
    pub fn teller(&self) -> Tell {
        let gate = self.gate.clone();
        Arc::new(move |line: &Json| {
            let mut gate = lock(&gate);
            if !gate.is_over {
                let has_menu = line["items"].as_array().is_some_and(|items| items.iter().any(|item| item["isMenu"] == true));
                // (One of a reading that was ended is nobody's.)
                if line["binding"] != gate.own {
                    return;
                }
                if !has_menu && line["state"] != "silent" {
                    gate.waiting = None;
                    return;
                }
                if !gate.open.is_empty() {
                    gate.waiting = Some(line.clone());
                    return;
                }
                gate.is_over = true;
            }
            lines::send(line);
        })
    }

    fn tell(&self, more: Json) {
        let mut line = json!({ "window": self.window, "binding": self.binding, "state": "ready" });
        for (name, value) in more.as_object().into_iter().flatten() {
            line[name] = value.clone();
        }
        lines::send(&line);
    }

    /// The top menus, without their items, as an app's are told.
    pub fn tell_top(&self) {
        let mut items = self.rows.clone();
        items.iter_mut().filter_map(Json::as_object_mut).for_each(|item| {
            item.remove("items");
        });
        self.tell(json!({ "items": items }));
    }

    /// What the person asked of these menus. A press is refused: nothing presses a declared row yet.
    pub fn line(&self, asked: &Json) {
        if asked["press"].is_i64() {
            lines::send(&json!({ "window": self.window, "binding": self.binding, "press": asked["press"], "state": "refused" }));
        } else if let Some(id) = asked["open"].as_i64() {
            if let Some(items) = items_of(&self.rows, id) {
                lock(&self.gate).open.insert(id);
                self.tell(json!({ "menu": id, "items": items }));
            }
        } else if let Some(id) = asked["close"].as_i64() {
            let mut gate = lock(&self.gate);
            gate.open.remove(&id);
            if gate.open.is_empty()
                && let Some(line) = gate.waiting.take()
            {
                gate.is_over = true;
                lines::send(&line);
            }
        } else if let Some(n) = asked["all"].as_u64() {
            self.tell(json!({ "all": n, "items": self.rows }));
        }
    }
}

fn items_of(rows: &[Json], id: i64) -> Option<&Json> {
    rows.iter().find_map(|row| {
        let items = row.get("items")?;
        if row["id"] == id { Some(items) } else { items_of(items.as_array()?, id) }
    })
}

fn lock(gate: &Mutex<Gate>) -> MutexGuard<'_, Gate> {
    gate.lock().unwrap_or_else(PoisonError::into_inner)
}
