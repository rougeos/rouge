//! Who may call, what they may ask for, and how much of it at once
//! (os/docs/apps-service.md).

use crate::reserved;
use crate::wire::Call;
use rouge_peer::session::{Peer, Real};
use rouge_peer::{Kind, Sandbox};
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

/// Where the image names Software's id.
const SOFTWARE: &str = "/usr/share/rouge/flatpak/software";
const HEADER: &str = "rouge-software 1";
/// The image's own app installation, which Flatpak starts the image's apps from.
const CORE: &str = "/usr/share/rouge/flatpak/core";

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
        let reads = matches!(call, Call::List | Call::Watch { .. } | Call::Text(_) | Call::Art { .. } | Call::Look { .. } | Call::Access { .. });
        self == Who::Person || reads || matches!(call, Call::Refresh { .. } | Call::Change(_) | Call::Cancel { .. })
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
        Callers::by(SOFTWARE.into(), reserved::LIST.into(), CORE.into())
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
    /// `mounts`: the caller's mount list and our own, asked for a sandboxed
    /// app with Software's id alone.
    ///
    /// Software is an app with that id which runs the image's build of it. The
    /// id says which app: it comes from the caller's scope, and it is kept, so
    /// that Flatpak starts what has it from the image and from nowhere else.
    /// The mounts say the same of this one caller, so that the answer does not
    /// rest on that alone: what is at `/app` and `/usr` in its sandbox is out
    /// of the image's installation, which is signed with the image. This is
    /// not enough any more once our apps are updated from a source of their
    /// own (T2312): which build the caller runs, and who signed it, has to be
    /// read here then.
    pub fn who(&self, kind: &Kind, mounts: &dyn Fn() -> Option<(String, String)>) -> Option<Who> {
        let Kind::User { sandbox } = kind else { return None };
        let Sandbox::Flatpak { app_id } = sandbox else { return Some(Who::Person) };
        let is_software = reserved::read(&self.software, HEADER)? == [app_id.as_str()];
        if !is_software || !reserved::is_under(app_id, &reserved::names(&self.reserved)?) {
            return None;
        }
        let (theirs, ours) = mounts()?;
        runs_the_image(&theirs, &ours, self.core.to_str()?, app_id).then_some(Who::Software)
    }
}

/// The mount list of the process that connected, and our own. None when either
/// cannot be read, or that process is not there any more.
pub fn mounts_of(sock: &UnixStream) -> Option<(String, String)> {
    let read = |path: String| {
        let mut list = String::new();
        std::fs::File::open(path).ok()?.take(rouge_peer::MOUNTS_MAX as u64 + 1).read_to_string(&mut list).ok()?;
        (list.len() <= rouge_peer::MOUNTS_MAX).then_some(list)
    };
    // The process by the kernel's own descriptor of it, and asked for again
    // after the reading, so that the number is not another's by then.
    let peer = Real::of(sock);
    let pid = peer.pid()?;
    let theirs = read(format!("/proc/{pid}/mountinfo"))?;
    let ours = read("/proc/self/mountinfo".into())?;
    (peer.pid() == Some(pid)).then_some((theirs, ours))
}

/// The filesystem and the folder in it that each line mounts, and where. The
/// kernel's escapes are left as they are: both sides have them.
fn mounts(list: &str) -> impl Iterator<Item = (&str, &str, &str)> {
    list.lines().filter_map(|line| {
        let mut fields = line.split(' ').skip(2);
        Some((fields.next()?, fields.next()?, fields.next()?))
    })
}

/// Whether what is mounted at `/app` and `/usr` is the files of this app, and
/// of a runtime, in the installation at `core`.
fn runs_the_image(theirs: &str, ours: &str, core: &str, id: &str) -> bool {
    // Where `core` is, as a filesystem and a folder in it: by the mount of
    // ours that holds it, the deepest, and of those the last.
    let holds = |(_, _, at): &(&str, &str, &str)| *at == "/" || core.strip_prefix(at).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    let Some((device, root, at)) = mounts(ours).filter(holds).max_by_key(|(_, _, at)| at.len()) else { return false };
    let within = core[at.trim_end_matches('/').len()..].trim_start_matches('/');
    let folder = format!("{}/{within}", root.trim_end_matches('/'));
    [("/app", format!("{folder}/app/{id}/")), ("/usr", format!("{folder}/runtime/"))].iter().all(|(at, under)| {
        // The last at a point is the one that is seen there.
        let seen = mounts(theirs).filter(|m| m.2 == *at).last();
        seen.is_some_and(|(its, root, _)| its == device && root.strip_prefix(under.as_str()).is_some_and(|rest| rest.ends_with("/files")))
    })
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
            let mounts = sandbox(&format!("/usr/share/core/app/{id}/a/b/c/files"), "/usr/share/core/runtime/r/a/1/c/files");
            callers.who(&Kind::User { sandbox: Sandbox::Flatpak { app_id: id.into() } }, &|| Some((mounts.clone(), OURS.into())))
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
        named("rouge-software 1\ncom.rougeos.Store\n");
        kept("rouge-reserved-ids 1\ncom.rougeos\n");
        let kind = Kind::User { sandbox: Sandbox::Flatpak { app_id: STORE.into() } };
        assert_eq!(callers.who(&kind, &none), None, "mounts that cannot be read");
        let built = sandbox("/home/u/build/files", "/usr/share/core/runtime/r/a/1/c/files");
        assert_eq!(callers.who(&kind, &|| Some((built.clone(), OURS.into()))), None, "a build of someone's own");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Our own list: /usr is a mount of its own, of the folder /os/usr.
    const OURS: &str = "20 1 0:30 / / rw - btrfs d rw\n21 20 0:40 /os/usr /usr ro shared:1 - overlay o ro\n";

    /// A sandbox's list with these at /app and /usr, of the filesystem of ours.
    fn sandbox(app: &str, usr: &str) -> String {
        format!("50 1 0:50 / / rw - tmpfs t rw\n51 50 0:40 /os{usr} /usr ro - overlay o ro\n52 50 0:40 /os{app} /app ro - overlay o ro\n")
    }

    // Software is the app that runs the image's build: not one that only has its
    // name. Each of these is a sandbox in a scope with that name.
    #[test]
    fn software_runs_the_images_build() {
        const CORE: &str = "/usr/share/core";
        const APP: &str = "/usr/share/core/app/com.rougeos.Store/x86_64/stable/abc/files";
        const USR: &str = "/usr/share/core/runtime/org.a.Platform/x86_64/1/abc/files";
        let is = |theirs: &str| runs_the_image(theirs, OURS, CORE, "com.rougeos.Store");
        assert!(is(&sandbox(APP, USR)));
        // The person's copy, a developer's folder, another app of the image,
        // another runtime folder, and a folder beside the files.
        for (app, usr) in [
            ("/home/u/config/flatpak/app/com.rougeos.Store/x86_64/stable/abc/files", USR),
            ("/home/u/build/files", USR),
            ("/usr/share/core/app/com.rougeos.Files/x86_64/stable/abc/files", USR),
            (APP, "/var/lib/flatpak/runtime/org.a.Platform/x86_64/1/abc/files"),
            ("/usr/share/core/app/com.rougeos.Store/x86_64/stable/abc/export", USR),
        ] {
            assert!(!is(&sandbox(app, usr)), "{app} {usr}");
        }
        // Another filesystem with the same folders.
        assert!(!is(&sandbox(APP, USR).replace("0:40", "0:41")));
        // Something mounted over it, and nothing there at all.
        assert!(!is(&format!("{}53 52 0:60 / /app rw - tmpfs t rw\n", sandbox(APP, USR))));
        assert!(!is("50 1 0:50 / / rw - tmpfs t rw\n"));
        // The root itself holds it.
        let ours = "20 1 0:40 /os / rw - btrfs d rw\n";
        assert!(runs_the_image(&sandbox(APP, USR), ours, CORE, "com.rougeos.Store"));
    }

    // Which apps declare a kind of link is not Software's to ask: it shows what
    // is installed, and judges no link.
    #[test]
    fn who_declares_a_link_is_asked_by_the_persons_programs_alone() {
        let call = Call::Links { scheme: "example".into() };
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
