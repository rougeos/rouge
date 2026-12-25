//! Which apps are open, for `List`, and the mark of it that `List` and
//! `Watch` both carry (os/docs/apps-service.md). The mark is of what is open,
//! not of when: a reader whose `List` has another one than its `Watch` has not
//! seen what is there, also when that was there for a moment only.

use crate::flatpak::{self, Running};
use crate::wire::Or;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::ErrorKind;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How often the watchers look, together.
const EVERY: Duration = Duration::from_secs(1);

/// The apps that are open. `not-known` when Flatpak's folder of the session is
/// there and cannot be listed: the library says "none" then. Without the
/// folder no app was ever started.
pub fn now() -> Or<Vec<Running>> {
    match std::fs::read_dir(flatpak::runtime_dir().join(".flatpak")) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err("not-known"),
        _ => Ok(flatpak::running()),
    }
}

/// Equal for the same builds, each as often, whatever their order.
pub fn mark(open: &[Running]) -> String {
    let mut all: Vec<&Running> = open.iter().collect();
    all.sort();
    // Its keys are fixed: a call's process and the service give the same.
    let mut hasher = DefaultHasher::new();
    all.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

type Read = Box<dyn Fn() -> Or<String> + Send + Sync>;

/// The mark as last read, for all who watch: one reading in `every`, however
/// many they are.
pub struct Marks {
    read: Read,
    every: Duration,
    last: Mutex<Option<(Instant, Or<String>)>>,
}

impl Marks {
    pub fn new(read: Read, every: Duration) -> Marks {
        Marks { read, every, last: Mutex::new(None) }
    }

    pub fn of_session() -> Marks {
        Marks::new(Box::new(|| now().map(|open| mark(&open))), EVERY)
    }

    pub fn get(&self) -> Or<String> {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, mark)) = last.as_ref().filter(|(at, _)| at.elapsed() < self.every) {
            return mark.clone();
        }
        let mark = (self.read)();
        *last = Some((Instant::now(), mark.clone()));
        mark
    }
}
