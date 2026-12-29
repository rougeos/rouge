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
    /// The declared top menus, while the app's own of before are still shown: told if the new reading has no menu.
    untold: Option<Json>,
}

/// Why the rows of a shortcut are gray just now, as the compositor says of the window in front.
#[derive(Default)]
pub struct Gray {
    /// It is a dialog of its app.
    is_dialog: bool,
    /// The keys that none of the person's layouts gives.
    no_keys: Vec<Json>,
}

impl Gray {
    pub fn read(front: &Json) -> Gray {
        Gray { is_dialog: front["isDialog"] == true, no_keys: front["noKeys"].as_array().cloned().unwrap_or_default() }
    }

    /// `rows`, and what is in them, as they are shown now.
    fn over(&self, rows: &Json) -> Json {
        let mut rows = rows.clone();
        for row in rows.as_array_mut().into_iter().flatten() {
            if let Some(items) = row.get("items") {
                row["items"] = self.over(items);
            } else if row["isChord"] == true && (self.is_dialog || row["shortcut"].as_array().and_then(|keys| keys.last()).is_some_and(|key| self.no_keys.contains(key))) {
                row["isDisabled"] = true.into();
            }
        }
        rows
    }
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

    /// The bar still has the app's own menus: these have taken over, or took their place again and are not told yet.
    pub fn is_own_shown(&self) -> bool {
        let gate = lock(&self.gate);
        gate.is_over || gate.untold.is_some()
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
                    if let Some(top) = gate.untold.take() {
                        lines::send(&top);
                    }
                    return;
                }
                if !gate.open.is_empty() {
                    gate.waiting = Some(line.clone());
                    return;
                }
                (gate.is_over, gate.untold) = (true, None);
            }
            lines::send(line);
        })
    }

    fn line_of(&self, more: Json) -> Json {
        let mut line = json!({ "window": self.window, "binding": self.binding, "state": "ready" });
        for (name, value) in more.as_object().into_iter().flatten() {
            line[name] = value.clone();
        }
        line
    }

    fn tell(&self, more: Json) {
        lines::send(&self.line_of(more));
    }

    /// The top menus, without their items, as an app's are told. `is_later`: once the app's own are known to have none.
    pub fn tell_top(&self, is_later: bool) {
        let mut items = self.rows.clone();
        items.iter_mut().filter_map(Json::as_object_mut).for_each(|item| {
            item.remove("items");
        });
        let line = self.line_of(json!({ "items": items }));
        if is_later {
            lock(&self.gate).untold = Some(line);
        } else {
            lines::send(&line);
        }
    }

    /// The top menus that waited are told now, if they did.
    pub fn tell_untold(&self) {
        if let Some(line) = lock(&self.gate).untold.take() {
            lines::send(&line);
        }
    }

    /// What the person asked of these menus. A press is refused: there is no app to send it to. (The bar hands a
    /// row's shortcut to the compositor instead.)
    pub fn line(&self, asked: &Json, gray: &Gray) {
        if asked["press"].is_i64() {
            lines::send(&json!({ "window": self.window, "binding": self.binding, "press": asked["press"], "state": "refused" }));
        } else if let Some(id) = asked["open"].as_i64() {
            if let Some(items) = items_of(&self.rows, id) {
                lock(&self.gate).open.insert(id);
                self.tell(json!({ "menu": id, "items": gray.over(items) }));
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
            self.tell(json!({ "all": n, "items": gray.over(&json!(self.rows)) }));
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
