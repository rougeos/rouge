//! What is kept: one file a person in the machine area, `<user number>.json`,
//! replaced whole at each change, so that a power cut leaves the old or the
//! new. Nothing of it stays in memory: every call reads it.

use crate::changed;
use crate::folder::{is_uuid, Account, Folders};
use crate::messages::{is_app_id, Answer, App, Asked, Error, Kept, Origin, State, FOLDERS_MAX, REVISION_MAX};
use rouge_peer::folder;
use rouge_peer::state::{self, SaveError};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// A person's file holds at most this. The folder's limit is 1 MiB
/// (area.conf), and a replacement needs the old and the new for a moment.
pub const FILE_MAX: usize = 128 << 10;
pub const APPS_MAX: usize = 1000;
const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
enum Said {
    Yes,
    /// And the question alone is used up.
    YesAsked,
    No,
    NoAsked,
}

impl Said {
    fn new(yes: bool, asked: bool) -> Said {
        match (yes, asked) {
            (true, false) => Said::Yes,
            (true, true) => Said::YesAsked,
            (false, false) => Said::No,
            (false, true) => Said::NoAsked,
        }
    }
    fn yes(self) -> bool {
        matches!(self, Said::Yes | Said::YesAsked)
    }
    fn asked(self) -> bool {
        matches!(self, Said::YesAsked | Said::NoAsked)
    }
}

/// One app's answers. A word that this image does not list stays as it is: a
/// newer image wrote it, and may come back.
type Words = BTreeMap<String, Said>;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Person {
    version: u32,
    /// The UUID of the person's folder (folder.rs).
    folder: String,
    revision: u64,
    apps: BTreeMap<String, Words>,
    /// What the dialog at a start was last about, for apps that are in `apps`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    asked: BTreeMap<String, Asked>,
}

impl Person {
    fn parse(b: &[u8]) -> Result<Person, String> {
        let p: Person = serde_json::from_slice(b).map_err(|e| e.to_string())?;
        if p.version != VERSION {
            return Err(format!("version {}", p.version));
        }
        if !is_uuid(&p.folder) || p.revision > REVISION_MAX || !p.apps.keys().all(|id| is_app_id(id)) {
            return Err("a folder, a revision or an app's id that is none".into());
        }
        if !p.asked.iter().all(|(id, a)| p.apps.contains_key(id) && a.is_one()) {
            return Err("an install or a build that is none".into());
        }
        Ok(p)
    }

    fn bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("strings and numbers")
    }

    /// The length with every answer and the revision at their longest: neither
    /// a change of an answer nor a higher revision changes it, so nobody is
    /// kept from taking a yes back.
    fn full_length(&self) -> usize {
        let mut p = Person { revision: REVISION_MAX, ..self.clone() };
        p.apps.values_mut().flat_map(|w| w.values_mut()).for_each(|s| *s = Said::YesAsked);
        p.bytes().len()
    }
}

/// Whether it is not known that the last save is on the disk. Its lock is held
/// for a whole call of that person.
pub(crate) type Unsure = bool;

pub struct Store {
    pub dir: PathBuf,
    pub words: Vec<String>,
    pub folders: Folders,
    pub changed: changed::Files,
    pub(crate) people: Mutex<HashMap<u32, Arc<Mutex<Unsure>>>>,
    swept: AtomicBool,
}

/// Why, for the journal: the first twenty, then one in a thousand, so that no
/// caller can fill it.
pub(crate) fn failed(what: &str, e: impl std::fmt::Display) -> Error {
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed) + 1;
    if n <= 20 || n % 1000 == 0 {
        rouge_peer::log!("rouge-answers: {what}: {e} ({n} failed so far)");
    }
    Error::Failed
}

pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Store {
    pub fn new(dir: PathBuf, words: Vec<String>, folders: Folders, changed: changed::Files) -> Store {
        Store { dir, words, folders, changed, people: Mutex::default(), swept: AtomicBool::new(false) }
    }

    pub fn read(&self, uid: u32, app: Option<&str>) -> Result<(Vec<App>, u64), Error> {
        let person = lock(&self.people).entry(uid).or_default().clone();
        let mut unsure = lock(&person);
        let p = self.load(uid, &mut unsure)?;
        self.changed.say(uid, p.revision);
        let apps = match app {
            Some(id) => vec![self.app(&p, id)],
            None => p.apps.keys().map(|id| self.app(&p, id)).collect(),
        };
        Ok((apps, p.revision))
    }

    /// What the person says now about one word of one app.
    pub fn said(&self, uid: u32, app: &str, word: &str) -> Result<State, Error> {
        if !self.words.iter().any(|w| w == word) {
            return Err(Error::UnknownWord);
        }
        let (apps, _) = self.read(uid, Some(app))?;
        apps.iter().flat_map(|a| &a.words).find(|k| k.word == word).map(|k| k.state).ok_or(Error::Failed)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn save(
        &self,
        uid: u32,
        app: &str,
        origin: Origin,
        answers: &[Answer],
        revision: Option<u64>,
        asked: Option<Asked>,
        is_there: &dyn Fn() -> bool,
    ) -> Result<(App, u64), Error> {
        if !answers.iter().all(|a| self.words.contains(&a.word) || folder::parse(&a.word).is_some()) {
            return Err(Error::UnknownWord);
        }
        let p = self.change(uid, is_there, |p| {
            if revision.is_some_and(|r| r != p.revision) {
                return Err(Error::Changed);
            }
            // Only what was said about this install says something of it.
            if asked.as_ref().is_some_and(|new| p.asked.get(app).is_none_or(|old| new.installation != old.installation)) {
                p.apps.remove(app);
            }
            let words = p.apps.entry(app.into()).or_default();
            for a in answers {
                let asked = words.get(&a.word).is_some_and(|s| s.asked());
                if origin == Origin::Alone && asked {
                    return Err(Error::AlreadyAsked);
                }
                words.insert(a.word.clone(), Said::new(a.yes, asked || origin != Origin::First));
            }
            // Folders that earlier builds named add up. Past the most, some
            // that this call says nothing of are dropped: they are asked
            // about again, and nothing is given meanwhile. First a no to a
            // question, then a no set by hand, a yes last.
            let over = words.keys().filter(|w| folder::parse(w).is_some()).count().saturating_sub(FOLDERS_MAX);
            let mut old: Vec<(u8, String)> = words
                .iter()
                .filter(|(w, _)| folder::parse(w).is_some() && !answers.iter().any(|a| &a.word == *w))
                .map(|(w, said)| (if said.yes() { 2 } else { u8::from(said.asked()) }, w.clone()))
                .collect();
            old.sort();
            for (_, word) in old.iter().take(over) {
                words.remove(word);
            }
            if over > old.len() {
                return Err(Error::Full);
            }
            if let Some(asked) = asked {
                p.asked.insert(app.into(), asked);
            }
            if p.apps.len() > APPS_MAX || p.full_length() > FILE_MAX {
                return Err(Error::Full);
            }
            Ok(())
        })?;
        Ok((self.app(&p, app), p.revision))
    }

    /// Everything that was kept for one app: its answers, and the kinds of
    /// link that lead to it. A fault in one file does not keep the other.
    pub fn forget(&self, uid: u32, app: &str, is_there: &dyn Fn() -> bool) -> Result<(), Error> {
        let links = self.forget_links_to(uid, app, is_there);
        self.change(uid, is_there, |p| {
            p.apps.remove(app);
            p.asked.remove(app);
            Ok(())
        })?;
        links
    }

    /// A change of the person's answers, which is on the disk when this returns,
    /// and told to whoever shows them.
    fn change(&self, uid: u32, is_there: &dyn Fn() -> bool, change: impl FnOnce(&mut Person) -> Result<(), Error>) -> Result<Person, Error> {
        let person = lock(&self.people).entry(uid).or_default().clone();
        let mut unsure = lock(&person);
        let mut p = self.load(uid, &mut unsure)?;
        change(&mut p)?;
        if p.revision == REVISION_MAX {
            return Err(failed("the revision", "no higher number"));
        }
        p.revision += 1;
        // Asked last: a call before this one may have taken long.
        if !is_there() {
            return Err(Error::Failed);
        }
        state::save(&self.dir, &format!("{uid}.json"), &p.bytes(), FILE_MAX).map_err(|e| {
            *unsure = matches!(e, SaveError::Unsure(_));
            if *unsure {
                self.changed.take_away(uid);
            }
            failed("the answers", e)
        })?;
        self.changed.say(uid, p.revision);
        Ok(p)
    }

    /// The person's answers as they are on the disk, for the folder they have
    /// now. Those of an earlier account with this number are nobody's; its
    /// revision goes on, so that it never goes back.
    fn load(&self, uid: u32, unsure: &mut Unsure) -> Result<Person, Error> {
        let folder = self.open(uid, unsure)?;
        let kept = state::load(&self.dir, &format!("{uid}.json"), FILE_MAX)
            .map_err(|e| e.to_string())
            .and_then(|b| b.map(|b| Person::parse(&b)).transpose())
            .map_err(|e| failed(&format!("uid {uid}: the answers"), e))?;
        Ok(match kept {
            Some(p) if p.folder == folder => p,
            other => Person { version: VERSION, folder, revision: other.map_or(0, |p| p.revision), apps: BTreeMap::new(), asked: BTreeMap::new() },
        })
    }

    /// Before a file of the person's is read: the UUID of the folder that they
    /// have now.
    pub(crate) fn open(&self, uid: u32, unsure: &mut Unsure) -> Result<String, Error> {
        // Nothing is said of a save that a power cut could still take back.
        if *unsure {
            std::fs::File::open(&self.dir).and_then(|d| d.sync_all()).map_err(|e| failed("the state folder", e))?;
            *unsure = false;
        }
        let folder = self.folders.uuid(uid).map_err(|e| failed(&format!("uid {uid}: the folder"), e))?;
        self.sweep();
        Ok(folder)
    }

    fn app(&self, p: &Person, id: &str) -> App {
        let said = p.apps.get(id);
        // The image's list, then the folders that have an answer.
        let folders = said.into_iter().flat_map(|s| s.keys()).filter(|w| folder::parse(w).is_some());
        let words = self.words.iter().chain(folders).map(|w| {
            let s = said.and_then(|s| s.get(w)).copied();
            let state = s.map_or(State::Unanswered, |s| if s.yes() { State::Yes } else { State::No });
            Kept { word: w.clone(), state, may_ask: !s.is_some_and(|s| s.asked()) }
        });
        App { id: id.into(), words: words.collect(), asked: p.asked.get(id).cloned() }
    }

    /// Once, after the account service has named a caller: the files of
    /// accounts that it says are gone, and what an interrupted save left. Not
    /// before: with no record read, it would say so of everyone.
    fn sweep(&self) {
        if self.swept.swap(true, Ordering::Relaxed) {
            return;
        }
        let entries = match std::fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(e) => return rouge_peer::log!("rouge-answers: the state folder: {e}"),
        };
        for name in entries.flatten().filter_map(|e| e.file_name().into_string().ok()) {
            let gone = match name.strip_suffix(".json").map(|n| n.strip_suffix(".links").unwrap_or(n)).and_then(|n| n.parse().ok()) {
                Some(uid) => match self.folders.account(uid) {
                    Ok(a) => a == Account::Gone,
                    Err(e) => return rouge_peer::log!("rouge-answers: uid {uid}: whether the account is there: {e}"),
                },
                None => false,
            };
            if gone {
                match std::fs::remove_file(self.dir.join(&name)) {
                    Ok(()) => rouge_peer::log!("rouge-answers: {name}: the account is gone, and its answers with it"),
                    Err(e) => rouge_peer::log!("rouge-answers: {name}: {e}"),
                }
            }
        }
    }

    /// What an interrupted save left, before anything is served.
    pub fn clean(&self) -> io::Result<()> {
        for e in std::fs::read_dir(&self.dir)? {
            let e = e?;
            if e.file_name().as_encoded_bytes().starts_with(b".") {
                std::fs::remove_file(e.path())?;
            }
        }
        self.changed.clean();
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::changed::tests::nobody_else;
    use crate::folder::tests::{accounts, sys, ONE, TWO};
    use crate::messages::{read_reply, REPLY_MAX, WORDS_MAX};
    use crate::words;

    pub(crate) const ANN: u32 = 1000;
    pub(crate) const BOB: u32 = 1001;
    pub(crate) const MAPS: &str = "org.gnome.Maps";

    /// A store of its own, with Ann and Bob signed in.
    pub(crate) fn store(name: &str) -> Store {
        let d = std::env::temp_dir().join(format!("rouge-answers-{}-store-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("state")).unwrap();
        std::fs::create_dir(d.join("changed")).unwrap();
        let folders = Folders { accounts: d.join("accounts"), sys: d.join("sys") };
        accounts(&folders.accounts, &[(ANN, "ann"), (BOB, "bob")]);
        sys(&folders.sys, &[(ONE, ONE, "dm-1", Some("home-ann")), (TWO, TWO, "dm-2", Some("home-bob"))]);
        Store::new(d.join("state"), words::of_the_image(), folders, changed::Files::new(d.join("changed"), nobody_else))
    }

    pub(crate) fn again(s: &Store) -> Store {
        let folders = Folders { accounts: s.folders.accounts.clone(), sys: s.folders.sys.clone() };
        Store::new(s.dir.clone(), s.words.clone(), folders, changed::Files::new(s.changed.dir.clone(), nobody_else))
    }

    /// What a program that shows the person's answers finds.
    fn told(s: &Store, uid: u32) -> Option<String> {
        std::fs::read_to_string(s.changed.dir.join(format!("{uid}.json"))).ok()
    }

    fn number(revision: u64) -> Option<String> {
        Some(format!("{{\"version\":1,\"revision\":{revision}}}\n"))
    }

    /// A caller that waits for its answer.
    pub(crate) fn there() -> bool {
        true
    }

    fn answer(word: &str, yes: bool) -> Vec<Answer> {
        vec![Answer { word: word.into(), yes }]
    }

    /// The state, whether it may be asked, and the revision, of one app.
    fn now(s: &Store, uid: u32, app: &str) -> (State, bool, u64) {
        let (apps, revision) = s.read(uid, Some(app)).unwrap();
        assert_eq!((apps.len(), apps[0].id.as_str(), apps[0].words.len()), (1, app, s.words.len()));
        (apps[0].words[0].state, apps[0].words[0].may_ask, revision)
    }

    fn save(s: &Store, uid: u32, app: &str, origin: Origin, yes: bool, revision: Option<u64>) -> Result<u64, Error> {
        let (app, revision) = s.save(uid, app, origin, &answer("notifications", yes), revision, None, &there)?;
        assert_eq!(app.words[0].state, if yes { State::Yes } else { State::No });
        Ok(revision)
    }

    #[test]
    fn the_question_alone_comes_once() {
        let s = store("once");
        assert_eq!(now(&s, ANN, MAPS), (State::Unanswered, true, 0));
        assert_eq!(save(&s, ANN, MAPS, Origin::Alone, false, None), Ok(1));
        assert_eq!(now(&s, ANN, MAPS), (State::No, false, 1));
        // A second dialog, later than the first.
        assert_eq!(save(&s, ANN, MAPS, Origin::Alone, true, None), Err(Error::AlreadyAsked));
        assert_eq!(now(&again(&s), ANN, MAPS), (State::No, false, 1));
        // Settings may, and a question from before does not undo it.
        assert_eq!(save(&s, ANN, MAPS, Origin::Settings, true, Some(1)), Ok(2));
        assert_eq!(save(&s, ANN, MAPS, Origin::Alone, false, None), Err(Error::AlreadyAsked));
        assert_eq!(now(&s, ANN, MAPS), (State::Yes, false, 2));
    }

    #[test]
    fn a_no_in_the_first_dialog_leaves_the_question_alone() {
        let s = store("first");
        save(&s, ANN, MAPS, Origin::First, false, None).unwrap();
        assert_eq!(now(&s, ANN, MAPS), (State::No, true, 1));
        save(&s, ANN, MAPS, Origin::Alone, false, None).unwrap();
        save(&s, ANN, MAPS, Origin::First, true, None).unwrap();
        assert_eq!(now(&s, ANN, MAPS), (State::Yes, false, 3));
        // A no from Settings is the last word too.
        save(&s, ANN, "org.x.Y", Origin::Settings, false, None).unwrap();
        assert_eq!(save(&s, ANN, "org.x.Y", Origin::Alone, true, None), Err(Error::AlreadyAsked));
    }

    /// What the account service asks at each question of a running app: the
    /// answer as it is now.
    #[test]
    fn what_is_said_is_what_is_kept_now() {
        let s = store("said");
        let said = |uid| s.said(uid, MAPS, "reauthentication");
        let save = |yes, origin, revision| s.save(ANN, MAPS, origin, &answer("reauthentication", yes), revision, None, &there).unwrap();
        assert_eq!(said(ANN), Ok(State::Unanswered));
        save(true, Origin::First, None);
        assert_eq!((said(ANN), said(BOB)), (Ok(State::Yes), Ok(State::Unanswered)));
        save(false, Origin::Settings, Some(1));
        assert_eq!(said(ANN), Ok(State::No));
        assert_eq!(s.said(ANN, MAPS, "camera"), Err(Error::UnknownWord));
        // Nobody signed in has that number.
        assert_eq!(said(7), Err(Error::Failed));
    }

    #[test]
    fn a_stale_switch_changes_nothing() {
        let s = store("stale");
        let drawn = save(&s, ANN, MAPS, Origin::Settings, true, None).unwrap();
        s.forget(ANN, MAPS, &there).unwrap();
        assert_eq!(save(&s, ANN, MAPS, Origin::Settings, true, Some(drawn)), Err(Error::Changed));
        assert_eq!(now(&s, ANN, MAPS), (State::Unanswered, true, 2));
        // Forgetting what is not there counts too: the switch was drawn before.
        s.forget(ANN, MAPS, &there).unwrap();
        assert_eq!(save(&s, ANN, MAPS, Origin::Settings, true, Some(2)), Err(Error::Changed));
        assert_eq!(save(&s, ANN, MAPS, Origin::Settings, true, Some(3)), Ok(4));
        assert_eq!(save(&s, ANN, MAPS, Origin::Settings, true, Some(9)), Err(Error::Changed));
    }

    fn asked(installation: &str, digit: char) -> Asked {
        Asked { installation: installation.into(), commit: digit.to_string().repeat(64) }
    }

    /// The dialog at a start: what it was about is kept with the answers, also
    /// when there was nothing to answer.
    #[test]
    fn what_was_asked_about_is_kept() {
        let s = store("asked");
        let of = |id: &str| s.read(ANN, Some(id)).unwrap().0.remove(0);
        let start = |id: &str, answers: &[Answer], about: Asked| s.save(ANN, id, Origin::First, answers, None, Some(about), &there).map(|(app, _)| app);
        assert_eq!(start("org.x.Risk", &[], asked("1-1", 'a')).unwrap().asked, Some(asked("1-1", 'a')));
        assert_eq!(s.read(ANN, None).unwrap().0, [of("org.x.Risk")]);
        assert!(of("org.x.Risk").words.iter().all(|w| w.state == State::Unanswered && w.may_ask));
        start(MAPS, &answer("files", true), asked("2-1", 'a')).unwrap();
        // An update: the answers stay, and so they do through every other save.
        start(MAPS, &answer("notifications", true), asked("2-1", 'b')).unwrap();
        save(&s, ANN, MAPS, Origin::Alone, true, None).unwrap();
        let app = of(MAPS);
        assert_eq!((app.words[0].state, app.words[1].state, app.asked), (State::Yes, State::Yes, Some(asked("2-1", 'b'))));
        s.forget(ANN, MAPS, &there).unwrap();
        assert_eq!((of(MAPS).words[1].state, of(MAPS).asked), (State::Unanswered, None));
    }

    /// An app that was removed and installed again, by whatever program.
    #[test]
    fn another_install_has_no_old_answer() {
        let s = store("install");
        let start = |answers: &[Answer], about: Asked| s.save(ANN, MAPS, Origin::First, answers, None, Some(about), &there).unwrap().0;
        // What was said about no install is not about this one.
        save(&s, ANN, MAPS, Origin::Settings, true, None).unwrap();
        let app = start(&answer("files", true), asked("1-1", 'a'));
        assert_eq!((app.words[0].state, app.words[1].state), (State::Unanswered, State::Yes));
        let app = start(&[], asked("1-2", 'a'));
        assert!(app.words.iter().all(|w| w.state == State::Unanswered && w.may_ask), "{app:?}");
        assert_eq!(start(&answer("files", false), asked("1-3", 'a')).words[1].state, State::No);
        // One that is refused changes nothing of the old.
        assert_eq!(s.save(ANN, MAPS, Origin::First, &answer("network", true), None, Some(asked("1-4", 'a')), &there), Err(Error::UnknownWord));
        assert_eq!(s.save(ANN, MAPS, Origin::First, &[], None, Some(asked("1-4", 'a')), &|| false), Err(Error::Failed));
        assert_eq!(s.read(ANN, Some(MAPS)).unwrap().0[0].asked, Some(asked("1-3", 'a')));
    }

    /// A yes to all does not stand beside a no that the next install's first
    /// start got to one folder.
    #[test]
    fn a_yes_to_all_ends_with_the_install() {
        let s = store("install-all");
        let start = |answers: &[Answer], about: Asked| s.save(ANN, MAPS, Origin::First, answers, None, Some(about), &there).unwrap();
        start(&answer("files", true), asked("2-1", 'a'));
        start(&answer("folder:rw:xdg-download", false), asked("2-2", 'a'));
        assert_eq!(states(&s, MAPS), [("folder:rw:xdg-download".to_string(), State::No)]);
    }

    #[test]
    fn each_person_has_their_own() {
        let s = store("two");
        save(&s, ANN, MAPS, Origin::Alone, true, None).unwrap();
        assert_eq!(now(&s, BOB, MAPS), (State::Unanswered, true, 0));
        assert_eq!(s.read(BOB, None), Ok((vec![], 0)));
        s.forget(BOB, MAPS, &there).unwrap();
        save(&s, BOB, "org.x.Y", Origin::Alone, false, None).unwrap();
        assert_eq!(now(&s, ANN, MAPS), (State::Yes, false, 1));
        assert_eq!(s.read(ANN, None).unwrap().0.len(), 1);
    }

    #[test]
    fn a_word_that_is_not_the_images_keeps_nothing() {
        let s = store("word");
        let mut both = answer("notifications", true);
        both.extend(answer("network", true));
        assert_eq!(s.save(ANN, MAPS, Origin::Alone, &both, None, None, &there), Err(Error::UnknownWord));
        assert_eq!(now(&s, ANN, MAPS), (State::Unanswered, true, 0));
        // One that a newer image kept stays, unseen, through a change.
        let file = s.dir.join("1000.json");
        std::fs::write(&file, format!(r#"{{"version":1,"folder":"{ONE}","revision":7,"apps":{{"{MAPS}":{{"camera":"no"}}}}}}"#)).unwrap();
        assert_eq!(save(&s, ANN, MAPS, Origin::Alone, true, None), Ok(8));
        assert!(std::fs::read_to_string(&file).unwrap().contains(r#"{"camera":"no","notifications":"yes-asked"}"#));
    }

    /// The states of one app's words, those without an answer left out.
    fn states(s: &Store, app: &str) -> Vec<(String, State)> {
        let (apps, _) = s.read(ANN, Some(app)).unwrap();
        apps[0].words.iter().filter(|k| k.state != State::Unanswered).map(|k| (k.word.clone(), k.state)).collect()
    }

    fn all(words: &[(&str, bool)]) -> Vec<Answer> {
        words.iter().map(|(word, yes)| Answer { word: (*word).into(), yes: *yes }).collect()
    }

    /// Narrowing in Settings is one Save: no to all, yes to a folder. A later
    /// build's folder stands beside them, and all come back after the image's
    /// list.
    #[test]
    fn folders_are_kept_one_by_one() {
        let s = store("folders");
        save(&s, ANN, MAPS, Origin::Settings, true, None).unwrap();
        let narrowed = all(&[("files", false), ("folder:rw:xdg-download", true)]);
        s.save(ANN, MAPS, Origin::Settings, &narrowed, Some(1), None, &there).unwrap();
        s.save(ANN, MAPS, Origin::First, &all(&[("folder:ro:xdg-documents/a:row", false)]), None, None, &there).unwrap();
        let (yes, no) = (State::Yes, State::No);
        let kept = [("notifications", yes), ("files", no), ("folder:ro:xdg-documents/a:row", no), ("folder:rw:xdg-download", yes)];
        assert_eq!(states(&again(&s), MAPS), kept.map(|(w, s)| (w.to_string(), s)));
        // Not one that has no answer.
        assert_eq!(s.read(ANN, Some("org.x.Y")).unwrap().0[0].words.len(), s.words.len());
        assert_eq!(s.save(ANN, MAPS, Origin::Settings, &all(&[("folder:rw:xdg-download/..", true)]), Some(3), None, &there), Err(Error::UnknownWord));
    }

    /// What an image from before folder words finds in the file: its `Person`
    /// has no other field, and they are words as any other.
    #[test]
    fn a_folder_word_is_a_word_as_any_other_in_the_file() {
        let s = store("folder-file");
        s.save(ANN, MAPS, Origin::First, &all(&[("folder:rw:xdg-download", true)]), None, None, &there).unwrap();
        let file = std::fs::read_to_string(s.dir.join("1000.json")).unwrap();
        assert!(file.contains(&format!(r#""apps":{{"{MAPS}":{{"folder:rw:xdg-download":"yes"}}}}"#)), "{file}");
    }

    /// The folders of earlier builds add up, to a most: then older ones go,
    /// and a no to all of them still fits in one call.
    #[test]
    fn the_folders_of_one_app_have_a_most() {
        let s = store("most");
        let folder = |n: usize| format!("folder:rw:xdg-download/{n:02}");
        let eight = |from: usize| (from..from + 8).map(|n| Answer { word: folder(n), yes: true }).collect::<Vec<_>>();
        for from in [0, 8, 16, 24] {
            s.save(ANN, MAPS, Origin::First, &eight(from), None, None, &there).unwrap();
        }
        let kept = states(&s, MAPS);
        assert_eq!(kept.len(), FOLDERS_MAX);
        assert!(eight(24).iter().all(|a| kept.iter().any(|(w, _)| w == &a.word)));
        let off: Vec<Answer> = kept.iter().map(|(w, _)| Answer { word: w.clone(), yes: false }).chain(answer("files", false)).collect();
        assert!(off.len() <= WORDS_MAX);
        s.save(ANN, MAPS, Origin::Settings, &off, Some(4), None, &there).unwrap();
        // As many others as are kept, all named at once: none of the old stays.
        let others: Vec<Answer> = (100..100 + FOLDERS_MAX).map(|n| Answer { word: folder(n), yes: n % 2 == 0 }).collect();
        s.save(ANN, MAPS, Origin::First, &others, None, None, &there).unwrap();
        let now = states(&s, MAPS);
        let named: Vec<(String, State)> = others.iter().map(|a| (a.word.clone(), if a.yes { State::Yes } else { State::No })).collect();
        assert_eq!(now.iter().filter(|(w, _)| w != "files").cloned().collect::<Vec<_>>(), named);
        // One call with more than are kept of an app.
        let many: Vec<Answer> = (0..=FOLDERS_MAX).map(|n| Answer { word: folder(n), yes: true }).collect();
        assert_eq!(s.save(ANN, "org.x.Y", Origin::First, &many, None, None, &there), Err(Error::Full));
    }

    /// Which of the older ones go: by what was said, not by the alphabet.
    #[test]
    fn what_was_set_by_hand_goes_after_what_a_question_got() {
        let s = store("most-order");
        let folder = |name: &str| format!("folder:rw:xdg-download/{name}");
        let one = |name: &str, yes: bool| vec![Answer { word: folder(name), yes }];
        // By the alphabet they stand the other way round.
        s.save(ANN, MAPS, Origin::First, &one("a", true), None, None, &there).unwrap();
        s.save(ANN, MAPS, Origin::Settings, &one("b", false), Some(1), None, &there).unwrap();
        s.save(ANN, MAPS, Origin::First, &one("c", false), None, None, &there).unwrap();
        for n in 0..FOLDERS_MAX - 3 {
            s.save(ANN, MAPS, Origin::First, &one(&format!("d{n:02}"), true), None, None, &there).unwrap();
        }
        let has = |name: &str| states(&s, MAPS).iter().any(|(w, _)| w == &folder(name));
        assert!(has("a") && has("b") && has("c"));
        s.save(ANN, MAPS, Origin::First, &one("e", true), None, None, &there).unwrap();
        assert!(has("a") && has("b") && !has("c"), "a no to a question");
        s.save(ANN, MAPS, Origin::First, &one("f", true), None, None, &there).unwrap();
        assert!(has("a") && !has("b"), "a no set by hand");
    }

    #[test]
    fn a_new_account_with_an_old_number_starts_with_none() {
        let s = store("number");
        save(&s, ANN, MAPS, Origin::Alone, true, None).unwrap();
        sys(&s.folders.sys, &[(TWO, TWO, "dm-1", Some("home-ann"))]);
        assert_eq!(now(&s, ANN, MAPS), (State::Unanswered, true, 1));
        assert_eq!(s.read(ANN, None), Ok((vec![], 1)));
        assert_eq!(save(&s, ANN, "org.x.Y", Origin::Alone, true, None), Ok(2));
        assert_eq!(s.read(ANN, None).unwrap().0.len(), 1);
        // Nothing for a person whose folder is closed.
        sys(&s.folders.sys, &[]);
        assert_eq!(s.read(ANN, None), Err(Error::Failed));
        assert_eq!(save(&s, ANN, MAPS, Origin::Alone, true, None), Err(Error::Failed));
        assert_eq!(s.forget(ANN, MAPS, &there), Err(Error::Failed));
    }

    #[test]
    fn a_file_that_cannot_be_read_is_left_and_costs_one_person() {
        let s = store("damaged");
        save(&s, BOB, MAPS, Origin::Alone, true, None).unwrap();
        let file = s.dir.join("1000.json");
        let whole = |version: u32, app: &str, said: &str| format!(r#"{{"version":{version},"folder":"{ONE}","revision":1,"apps":{{"{app}":{{"notifications":"{said}"}}}}}}"#);
        let with_asked = |app: &str, installation: &str| {
            let asked = serde_json::to_string(&BTreeMap::from([(app, asked(installation, 'a'))])).unwrap();
            whole(1, MAPS, "yes").replace(r#""apps""#, &format!(r#""asked":{asked},"apps""#))
        };
        for bad in ["", "{", &whole(2, MAPS, "yes"), &whole(1, "../x.y", "yes"), &whole(1, MAPS, "maybe"), &whole(1, MAPS, "yes").replace(ONE, "x"), &with_asked("org.x.Y", "1-1"), &with_asked(MAPS, "1"), &" ".repeat(FILE_MAX + 1)] {
            std::fs::write(&file, bad).unwrap();
            assert_eq!(s.read(ANN, None), Err(Error::Failed), "{bad:.80}");
            assert_eq!(save(&s, ANN, MAPS, Origin::Settings, true, None), Err(Error::Failed));
            assert_eq!(s.forget(ANN, MAPS, &there), Err(Error::Failed));
            assert_eq!(std::fs::read_to_string(&file).unwrap(), bad);
        }
        assert_eq!(now(&s, BOB, MAPS).0, State::Yes);
        for good in [whole(1, MAPS, "yes"), with_asked(MAPS, "1-1")] {
            std::fs::write(&file, good).unwrap();
            assert_eq!(now(&s, ANN, MAPS), (State::Yes, true, 1));
        }
    }

    #[test]
    fn the_answers_of_accounts_that_are_gone_go() {
        let s = store("gone");
        for uid in [ANN, BOB, 1002] {
            std::fs::write(s.dir.join(format!("{uid}.json")), "x").unwrap();
        }
        std::fs::write(s.dir.join(".1000.json.7.1.tmp"), "half").unwrap();
        let here = |uid: u32| s.dir.join(format!("{uid}.json")).exists();
        s.clean().unwrap();
        assert!(!s.dir.join(".1000.json.7.1.tmp").exists() && here(ANN) && here(1002));
        // With no caller named yet, nobody is taken for gone.
        assert_eq!(s.read(1002, None), Err(Error::Failed));
        assert!(here(1002));
        std::fs::remove_file(s.dir.join("1000.json")).unwrap();
        s.read(ANN, None).unwrap();
        assert!(!here(1002) && here(BOB));
    }

    fn longest() -> Asked {
        Asked { installation: ["f".repeat(16), "f".repeat(16)].join("-"), commit: "f".repeat(64) }
    }

    /// Ann's file with as many apps as it takes, each with every word. All ids
    /// have one length.
    fn filled(s: &Store, id: impl Fn(usize) -> String) -> usize {
        let all: Words = s.words.iter().map(|w| (w.clone(), Said::No)).collect();
        let with = |n| Person {
            version: VERSION,
            folder: ONE.into(),
            revision: REVISION_MAX - 9,
            apps: (0..n).map(|i| (id(i), all.clone())).collect(),
            asked: (0..n).map(|i| (id(i), longest())).collect(),
        };
        let (none, two, three) = (with(0).full_length(), with(2).full_length(), with(3).full_length());
        // The second list is there from the first app on, and two apps have a
        // comma between them in each.
        let n = APPS_MAX.min((FILE_MAX - none - r#","asked":{}"#.len() + 2) / (three - two));
        std::fs::write(s.dir.join("1000.json"), with(n).bytes()).unwrap();
        n
    }

    #[test]
    fn a_full_store_refuses_a_new_app_and_nothing_else() {
        for (name, id, most) in [
            ("many", (|n| format!("org.example.App{n:03}")) as fn(usize) -> String, 438),
            ("long", |n| format!("a.{n:0253}"), 169),
        ] {
            let s = store(name);
            assert_eq!(filled(&s, id), most, "{name}");
            // One more, as the dialog at its first start keeps it.
            let all: Vec<Answer> = s.words.iter().flat_map(|w| answer(w, true)).collect();
            assert_eq!(s.save(ANN, &id(most), Origin::First, &all, None, Some(longest()), &there), Err(Error::Full));
            // Every answer can still be changed to its longest, and forgotten.
            save(&s, ANN, &id(0), Origin::Settings, true, None).unwrap();
            save(&s, ANN, &id(0), Origin::Settings, false, None).unwrap();
            s.forget(ANN, &id(0), &there).unwrap();
            save(&s, ANN, &id(0), Origin::Alone, true, None).unwrap();
            assert_eq!(s.read(ANN, None).unwrap().0.len(), most);
        }
    }

    /// The longest reply there can be, for the words of the image and for a
    /// list as long as the page foresees.
    #[test]
    fn the_largest_answer_fits() {
        for more in [0, 11] {
            let mut s = store("largest");
            s.words.extend((0..more).map(|n| format!("microphone{}", (b'a' + n) as char)));
            for len in [60, 250] {
                let apps = filled(&s, |n| format!("a.{n:0len$}"));
                let (all, revision) = s.read(ANN, None).unwrap();
                assert_eq!(all.len(), apps);
                let reply = read_reply(all, revision).len();
                assert!(reply < REPLY_MAX, "{more} more words, {apps} apps: {reply}");
            }
        }
    }

    /// From one digit of the revision to the most, with a file that has no byte
    /// to spare: every answer can still be changed and forgotten.
    #[test]
    fn a_higher_revision_takes_no_room() {
        let s = store("digits");
        let file = s.dir.join("1000.json");
        let none: Words = [("notifications".to_string(), Said::No)].into();
        let mut p = Person { version: VERSION, folder: ONE.into(), revision: 9, apps: (0..715).map(|n| (format!("a.{n:0148}"), none.clone())).collect(), asked: BTreeMap::new() };
        let last = |length: usize| format!("b.{}", "x".repeat(length - 2));
        // The longest id that is still taken makes the file exactly full.
        let longest = (3..=255).rev().find(|length| {
            std::fs::write(&file, p.bytes()).unwrap();
            save(&s, ANN, &last(*length), Origin::Alone, false, None).is_ok()
        });
        let id = last(longest.unwrap());
        p.apps.insert(id.clone(), none);
        assert_eq!((p.full_length(), longest < Some(255)), (FILE_MAX, true));
        for revision in [9, 99, REVISION_MAX - 5] {
            std::fs::write(&file, Person { revision, ..p.clone() }.bytes()).unwrap();
            assert_eq!(save(&s, ANN, &id, Origin::Alone, true, None), Ok(revision + 1));
            assert_eq!(save(&s, ANN, &id, Origin::Settings, false, Some(revision + 1)), Ok(revision + 2));
            assert_eq!(s.forget(ANN, &id, &there), Ok(()));
            assert_eq!(save(&s, ANN, &id, Origin::Alone, true, None), Ok(revision + 4));
            assert_eq!(save(&s, ANN, "c.x", Origin::Alone, false, None), Err(Error::Full));
        }
    }

    #[test]
    fn nothing_changes_for_a_caller_that_has_gone() {
        let s = store("left");
        save(&s, ANN, MAPS, Origin::First, true, None).unwrap();
        assert_eq!(s.save(ANN, MAPS, Origin::Settings, &answer("notifications", false), Some(1), None, &|| false), Err(Error::Failed));
        assert_eq!(s.forget(ANN, MAPS, &|| false), Err(Error::Failed));
        assert_eq!(now(&s, ANN, MAPS), (State::Yes, true, 1));
    }

    /// Two programs of one person at the same moment: one change after the
    /// other, none lost, and one switch of two that were drawn alike.
    #[test]
    fn two_calls_at_once() {
        let s = store("at-once");
        let both = |call: &(dyn Fn(usize) -> Result<u64, Error> + Sync)| {
            let gate = std::sync::Barrier::new(2);
            std::thread::scope(|t| {
                let all = [0, 1].map(|n| {
                    let gate = &gate;
                    t.spawn(move || {
                        gate.wait();
                        call(n)
                    })
                });
                all.map(|c| c.join().unwrap())
            })
        };
        for round in 0..40 {
            let revision = s.read(ANN, None).unwrap().1;
            let mut said = both(&|n| save(&s, ANN, &format!("org.x.Y{round}-{n}"), Origin::Alone, true, None)).map(Result::unwrap);
            said.sort();
            assert_eq!(said, [revision + 1, revision + 2]);
            let said = both(&|n| save(&s, ANN, MAPS, Origin::Settings, n == 0, Some(revision + 2)));
            assert!(said.contains(&Ok(revision + 3)) && said.contains(&Err(Error::Changed)), "{said:?}");
            assert_eq!(now(&s, ANN, MAPS).0, if said[0].is_ok() { State::Yes } else { State::No });
        }
        assert_eq!(s.read(ANN, None).unwrap().0.len(), 81);
    }

    #[test]
    fn a_change_is_told_before_the_reply() {
        use std::os::unix::fs::MetadataExt;
        let s = store("told");
        assert_eq!(told(&s, ANN), None);
        s.read(ANN, None).unwrap();
        assert_eq!((told(&s, ANN), told(&s, BOB)), (number(0), None));
        save(&s, ANN, MAPS, Origin::Alone, true, None).unwrap();
        assert_eq!(told(&s, ANN), number(1));
        s.forget(ANN, MAPS, &there).unwrap();
        assert_eq!(told(&s, ANN), number(2));
        save(&s, ANN, MAPS, Origin::Alone, true, None).unwrap();
        // Nothing has changed, and nobody is woken: the file is the same one.
        let file = || std::fs::metadata(s.changed.dir.join("1000.json")).unwrap().ino();
        let was = file();
        s.read(ANN, None).unwrap();
        assert_eq!(save(&s, ANN, MAPS, Origin::Alone, false, None), Err(Error::AlreadyAsked));
        assert_eq!(save(&s, ANN, MAPS, Origin::Settings, false, Some(1)), Err(Error::Changed));
        assert_eq!(s.save(ANN, MAPS, Origin::Alone, &answer("network", true), None, None, &there), Err(Error::UnknownWord));
        assert_eq!(s.forget(ANN, MAPS, &|| false), Err(Error::Failed));
        save(&s, BOB, MAPS, Origin::Alone, true, None).unwrap();
        assert_eq!((file(), told(&s, ANN), told(&s, BOB)), (was, number(3), number(1)));
        // The service starts again: not known until the next answer.
        let s = again(&s);
        s.clean().unwrap();
        assert_eq!((told(&s, ANN), told(&s, BOB)), (None, None));
        s.read(ANN, None).unwrap();
        assert_eq!(told(&s, ANN), number(3));
    }

    /// What is on the disk is kept, whether it can be told or not.
    #[test]
    fn a_change_that_cannot_be_told_is_kept() {
        let s = store("not-told");
        save(&s, ANN, MAPS, Origin::Alone, true, None).unwrap();
        // Something in the way of the next file.
        let in_the_way = s.changed.dir.join("1000.new");
        std::fs::create_dir(&in_the_way).unwrap();
        assert_eq!(save(&s, ANN, MAPS, Origin::Settings, false, Some(1)), Ok(2));
        // Not the old number, which would say that nothing has changed.
        assert_eq!(told(&s, ANN), None);
        assert_eq!(now(&s, ANN, MAPS), (State::No, false, 2));
        std::fs::remove_dir(&in_the_way).unwrap();
        s.read(ANN, None).unwrap();
        assert_eq!(told(&s, ANN), number(2));
        // No folder at all.
        std::fs::remove_dir_all(&s.changed.dir).unwrap();
        assert_eq!(save(&s, ANN, MAPS, Origin::Settings, true, Some(2)), Ok(3));
        again(&s).clean().unwrap();
        assert_eq!(now(&s, ANN, MAPS), (State::Yes, false, 3));
    }

    /// A folder that can be written and not opened: the save is in place, and
    /// cannot be made sure of.
    #[test]
    fn a_save_that_is_not_sure_is_not_told() {
        use std::os::unix::fs::PermissionsExt;
        let s = store("unsure");
        let mode = |mode| std::fs::set_permissions(&s.dir, std::fs::Permissions::from_mode(mode)).unwrap();
        s.read(ANN, None).unwrap();
        mode(0o300);
        if std::fs::File::open(&s.dir).is_ok() {
            return rouge_peer::log!("not tested: this user opens every folder");
        }
        assert_eq!(save(&s, ANN, MAPS, Origin::Alone, true, None), Err(Error::Failed));
        assert!(std::fs::read_to_string(s.dir.join("1000.json")).unwrap().contains("yes-asked"));
        assert_eq!(told(&s, ANN), None);
        assert_eq!(s.read(ANN, None), Err(Error::Failed));
        assert_eq!(s.forget(ANN, MAPS, &there), Err(Error::Failed));
        assert_eq!(s.read(BOB, None), Ok((vec![], 0)));
        mode(0o700);
        assert_eq!(now(&s, ANN, MAPS), (State::Yes, false, 1));
        assert_eq!(told(&s, ANN), number(1));
        assert!(!*lock(&lock(&s.people)[&ANN]));
    }
}
