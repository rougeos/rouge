//! Who may call, what they may ask for, and how much of it at once
//! (os/docs/apps-service.md).

use crate::reserved;
use crate::wire::Call;
use rouge_peer::{Kind, Sandbox};
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

/// Where the image names Software's id.
const SOFTWARE: &str = "/usr/share/rouge/flatpak/software";
const HEADER: &str = "rouge-software 1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// Any program of the person's outside a sandbox (D183).
    Person,
    /// The image's own app of that name, in its sandbox.
    Software,
}

impl Who {
    /// Software gets what it needs to show, install, update and remove apps
    /// (D410), and nothing else: not `Read`, `About` or `Links`, which it does
    /// not use, and not the setting for updates, which one taken over could
    /// turn off.
    pub fn may(self, call: &Call) -> bool {
        self == Who::Person
            || matches!(call, Call::List | Call::Watch { .. } | Call::Text(_) | Call::Art { .. } | Call::Look { .. } | Call::Access { .. } | Call::Refresh { .. } | Call::Change(_) | Call::Cancel { .. })
    }
}

/// The places for one thing: whoever takes one has it until they let go of it.
pub struct Seats {
    most: usize,
    taken: Mutex<usize>,
}

pub struct Seat<'a>(&'a Seats);

impl Seats {
    fn new(most: usize) -> Seats {
        Seats { most, taken: Mutex::new(0) }
    }

    pub fn take(&self) -> Option<Seat<'_>> {
        let mut taken = self.taken();
        (*taken < self.most).then(|| {
            *taken += 1;
            Seat(self)
        })
    }

    fn taken(&self) -> std::sync::MutexGuard<'_, usize> {
        self.taken.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Seat<'_> {
    fn drop(&mut self) {
        *self.0.taken() -= 1;
    }
}

/// What one kind of caller may have open at once.
pub struct Room {
    pub calls: Seats,
    pub watches: Seats,
    pub texts: Seats,
    arts: Seats,
    /// Kept for a call for one picture: the page of an open app does not wait
    /// behind the lists.
    single: Seats,
}

impl Room {
    fn new(calls: usize, watches: usize) -> Room {
        Room { calls: Seats::new(calls), watches: Seats::new(watches), texts: Seats::new(1), arts: Seats::new(3), single: Seats::new(1) }
    }

    pub fn art(&self, pictures: usize) -> Option<Seat<'_>> {
        let single = if pictures == 1 { self.single.take() } else { None };
        single.or_else(|| self.arts.take())
    }
}

pub struct Callers {
    software: PathBuf,
    /// The list of the ids kept for the system.
    reserved: PathBuf,
    /// The image's own app installation.
    core: PathBuf,
    rooms: [Room; 2],
}

impl Callers {
    pub fn of_image() -> Callers {
        Callers::by(SOFTWARE.into(), reserved::LIST.into(), rouge_peer::IMAGE_APPS.into())
    }

    /// Software has half of the sixteen connections and two of the ten `Watch`,
    /// so that it never shuts out the person's own programs.
    pub fn by(software: PathBuf, reserved: PathBuf, core: PathBuf) -> Callers {
        Callers { software, reserved, core, rooms: [Room::new(crate::CONNECTIONS, 8), Room::new(8, 2)] }
    }

    pub fn room(&self, who: Who) -> &Room {
        &self.rooms[who as usize]
    }

    /// Asked once, when a caller connects, and it holds for that connection.
    /// `mounts`: the caller's mount list and our own.
    ///
    /// Which sandboxed app is Software: `rouge_peer::is_image_app`.
    pub fn who(&self, kind: &Kind, mounts: &dyn Fn() -> Option<(String, String)>) -> Option<Who> {
        if matches!(kind, Kind::User { sandbox: Sandbox::None }) {
            return Some(Who::Person);
        }
        rouge_peer::is_image_app(kind, &self.software, HEADER, &self.reserved, &self.core, mounts).then_some(Who::Software)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_may_call() {
        let dir = std::env::temp_dir().join(format!("rouge-apps-callers-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (software, reserved) = (dir.join("software"), dir.join("reserved-ids"));
        let callers = Callers::by(software.clone(), reserved.clone(), "/usr/share/core".into());
        let none = || None;
        let app = |id: &str| {
            let mounts = format!("50 1 0:40 /usr/share/core/app/{id}/a/b/c/files /app ro - x o ro\n51 1 0:40 /usr/share/core/runtime/r/a/1/c/files /usr ro - x o ro\n");
            let ours = "20 1 0:40 / / rw - x d rw\n".to_owned();
            callers.who(&Kind::User { sandbox: Sandbox::Flatpak { app_id: id.into() } }, &|| Some((mounts.clone(), ours.clone())))
        };
        const STORE: &str = "com.rougeos.Store";
        let named = |text: &str| std::fs::write(&software, text).unwrap();
        let kept = |text: &str| std::fs::write(&reserved, text).unwrap();

        assert_eq!((callers.who(&Kind::User { sandbox: Sandbox::None }, &none), app(STORE)), (Some(Who::Person), None), "an image without the two files");
        named("rouge-software 1\n# x\ncom.rougeos.Store\n");
        assert_eq!(app(STORE), None, "without the list");
        kept("rouge-reserved-ids 1\ncom.rougeos\n");
        assert_eq!(app(STORE), Some(Who::Software));
        for id in ["com.rougeos.Files", "com.rougeos.Store.Extra", "com.rougeos.store", "org.example.Editor", ""] {
            assert_eq!(app(id), None, "{id}");
        }
        for text in ["rouge-reserved-ids 1\norg.example\n", "rouge-reserved-ids 1\ncom.rougeos\nx y\n", ""] {
            kept(text);
            assert_eq!(app(STORE), None, "{text:?}");
        }
        kept("rouge-reserved-ids 1\ncom.rougeos\n");
        for text in ["", "com.rougeos.Store\n", "rouge-software 2\ncom.rougeos.Store\n", "rouge-software 1\n", "rouge-software 1\ncom.rougeos.Store\ncom.rougeos.Files\n"] {
            named(text);
            assert_eq!(app(STORE), None, "{text:?}");
        }
        for kind in [Kind::Root, Kind::System { unit: "x.service".into() }] {
            assert_eq!(callers.who(&kind, &none), None);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    // Which apps declare a kind of link is not Software's to ask: it shows what
    // is installed, and judges no link.
    #[test]
    fn who_declares_a_link_is_asked_by_the_persons_programs_alone() {
        let call = Call::Links { scheme: "example".into() };
        assert!(Who::Person.may(&call) && !Who::Software.may(&call));
    }

    // Nor is Software told which kinds of file the apps bring.
    #[test]
    fn the_kinds_of_file_are_asked_by_the_persons_programs_alone() {
        let call = Call::FileKinds { languages: vec![] };
        assert!(Who::Person.may(&call) && !Who::Software.may(&call));
    }

    #[test]
    fn each_has_places_of_its_own() {
        let callers = Callers::by(PathBuf::new(), PathBuf::new(), PathBuf::new());
        let (person, software) = (callers.room(Who::Person), callers.room(Who::Software));
        let all = |seats: &Seats| std::iter::from_fn(|| seats.take()).map(std::mem::forget).count();
        assert_eq!((all(&software.calls), all(&software.watches), all(&software.texts)), (8, 2, 1));
        assert_eq!((all(&person.calls), all(&person.watches), all(&person.texts)), (crate::CONNECTIONS, 8, 1));
        // Three lists, and one picture beside them.
        let lists: Vec<_> = std::iter::from_fn(|| software.art(24)).collect();
        assert_eq!(lists.len(), 3);
        let one = software.art(1);
        assert!(one.is_some() && software.art(1).is_none());
        drop((lists, one));
        // Without lists, four of one picture.
        assert_eq!(std::iter::from_fn(|| software.art(1)).collect::<Vec<_>>().len(), 4);
        assert!(software.art(24).is_some(), "each is given back");
    }
}
