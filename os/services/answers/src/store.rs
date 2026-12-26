//! What is kept: one file a person in the machine area, `<user number>.json`,
//! replaced whole at each change, so that a power cut leaves the old or the
//! new. Nothing of it stays in memory: every call reads it.

use crate::folder::{is_uuid, Account, Folders};
use crate::grants::Grants;
use crate::messages::{is_app_id, Answer, App, Error, Kept, Origin, State, REVISION_MAX};
use crate::words::Word;
use rouge_peer::state;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// A person's file holds at most this. The folder's limit is 1 MiB
/// (area.conf), and a replacement needs the old and the new for a moment.
pub const FILE_MAX: usize = 128 << 10;
/// For the revision's digits: a Forget and a no are never refused for room.
const SLACK: usize = 64;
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
        Ok(p)
    }

    fn bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("strings and numbers")
    }

    /// The length with every answer at its longest: changing an answer never
    /// changes it, so nobody is kept from taking a yes back.
    fn full_length(&self) -> usize {
        let mut p = self.clone();
        p.apps.values_mut().flat_map(|w| w.values_mut()).for_each(|s| *s = Said::YesAsked);
        p.bytes().len()
    }
}

/// Which folder the person's grants were last written for, if they are in step
/// with what is kept. Its lock is held for a whole call of that person.
type Written = Option<String>;

pub struct Store {
    pub dir: PathBuf,
    pub words: Vec<Word>,
    pub folders: Folders,
    pub grants: Grants,
    people: Mutex<HashMap<u32, Arc<Mutex<Written>>>>,
    swept: AtomicBool,
}

/// Why, for the journal: the first twenty, then one in a thousand, so that no
/// caller can fill it.
fn failed(what: &str, e: impl std::fmt::Display) -> Error {
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed) + 1;
    if n <= 20 || n % 1000 == 0 {
        eprintln!("rouge-answers: {what}: {e} ({n} failed so far)");
    }
    Error::Failed
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Store {
    pub fn new(dir: PathBuf, words: Vec<Word>, folders: Folders, grants: Grants) -> Store {
        Store { dir, words, folders, grants, people: Mutex::default(), swept: AtomicBool::new(false) }
    }

    pub fn read(&self, uid: u32, app: Option<&str>) -> Result<(Vec<App>, u64), Error> {
        let person = lock(&self.people).entry(uid).or_default().clone();
        let mut written = lock(&person);
        let p = self.load(uid)?;
        self.write_grants(uid, &p, &mut written)?;
        let apps = match app {
            Some(id) => vec![self.app(&p, id)],
            None => p.apps.keys().map(|id| self.app(&p, id)).collect(),
        };
        Ok((apps, p.revision))
    }

    pub fn save(&self, uid: u32, app: &str, origin: Origin, answers: &[Answer], revision: Option<u64>) -> Result<(App, u64), Error> {
        if !answers.iter().all(|a| self.words.iter().any(|w| w.word == a.word)) {
            return Err(Error::UnknownWord);
        }
        let p = self.change(uid, app, |p| {
            if revision.is_some_and(|r| r != p.revision) {
                return Err(Error::Changed);
            }
            let words = p.apps.entry(app.into()).or_default();
            for a in answers {
                let asked = words.get(&a.word).is_some_and(|s| s.asked());
                if origin == Origin::Alone && asked {
                    return Err(Error::AlreadyAsked);
                }
                words.insert(a.word.clone(), Said::new(a.yes, asked || origin != Origin::First));
            }
            if p.apps.len() > APPS_MAX || p.full_length() > FILE_MAX {
                return Err(Error::Full);
            }
            Ok(())
        })?;
        Ok((self.app(&p, app), p.revision))
    }

    pub fn forget(&self, uid: u32, app: &str) -> Result<(), Error> {
        self.change(uid, app, |p| {
            p.apps.remove(app);
            Ok(())
        })
        .map(|_| ())
    }

    /// A change of one app: on the disk first, then in the grants. When either
    /// does not succeed, the grants are written anew at the next call.
    fn change(&self, uid: u32, app: &str, change: impl FnOnce(&mut Person) -> Result<(), Error>) -> Result<Person, Error> {
        let person = lock(&self.people).entry(uid).or_default().clone();
        let mut written = lock(&person);
        let mut p = self.load(uid)?;
        self.write_grants(uid, &p, &mut written)?;
        change(&mut p)?;
        if p.revision == REVISION_MAX {
            return Err(failed("the revision", "no higher number"));
        }
        p.revision += 1;
        let folder = written.take();
        state::save(&self.dir, &format!("{uid}.json"), &p.bytes(), FILE_MAX + SLACK).map_err(|e| failed("the answers", e))?;
        self.grants.put(uid, app, &self.lines(&p, app)).map_err(|e| failed("the grants", e))?;
        *written = folder;
        Ok(p)
    }

    /// The person's answers as they are on the disk, for the folder they have
    /// now. Those of an earlier account with this number are nobody's; its
    /// revision goes on, so that it never goes back.
    fn load(&self, uid: u32) -> Result<Person, Error> {
        let folder = self.folders.uuid(uid).map_err(|e| failed(&format!("uid {uid}: the folder"), e))?;
        self.sweep();
        let kept = state::load(&self.dir, &format!("{uid}.json"), FILE_MAX + SLACK)
            .map_err(|e| e.to_string())
            .and_then(|b| b.map(|b| Person::parse(&b)).transpose())
            .map_err(|e| failed(&format!("uid {uid}: the answers"), e))?;
        Ok(match kept {
            Some(p) if p.folder == folder => p,
            other => Person { version: VERSION, folder, revision: other.map_or(0, |p| p.revision), apps: BTreeMap::new() },
        })
    }

    fn write_grants(&self, uid: u32, p: &Person, written: &mut Written) -> Result<(), Error> {
        if written.as_ref() == Some(&p.folder) {
            return Ok(());
        }
        let all = || {
            self.grants.begin(uid)?;
            p.apps.keys().try_for_each(|id| match self.lines(p, id) {
                lines if lines.is_empty() => Ok(()),
                lines => self.grants.put(uid, id, &lines),
            })
        };
        *written = None;
        all().map_err(|e: io::Error| failed("the grants", e))?;
        *written = Some(p.folder.clone());
        Ok(())
    }

    fn lines(&self, p: &Person, app: &str) -> Vec<&str> {
        let said = p.apps.get(app);
        let yes = |w: &&Word| said.and_then(|s| s.get(&w.word)).is_some_and(|s| s.yes());
        self.words.iter().filter(yes).filter_map(|w| w.line.as_deref()).collect()
    }

    fn app(&self, p: &Person, id: &str) -> App {
        let said = p.apps.get(id);
        let words = self.words.iter().map(|w| {
            let s = said.and_then(|s| s.get(&w.word)).copied();
            let state = s.map_or(State::Unanswered, |s| if s.yes() { State::Yes } else { State::No });
            Kept { word: w.word.clone(), state, may_ask: !s.is_some_and(|s| s.asked()) }
        });
        App { id: id.into(), words: words.collect() }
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
            Err(e) => return eprintln!("rouge-answers: the state folder: {e}"),
        };
        for name in entries.flatten().filter_map(|e| e.file_name().into_string().ok()) {
            let gone = match name.strip_suffix(".json").and_then(|n| n.parse().ok()) {
                Some(uid) => match self.folders.account(uid) {
                    Ok(a) => a == Account::Gone,
                    Err(e) => return eprintln!("rouge-answers: uid {uid}: whether the account is there: {e}"),
                },
                None => false,
            };
            if gone {
                match std::fs::remove_file(self.dir.join(&name)) {
                    Ok(()) => eprintln!("rouge-answers: {name}: the account is gone, and its answers with it"),
                    Err(e) => eprintln!("rouge-answers: {name}: {e}"),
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
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folder::tests::{accounts, sys, ONE, TWO};
    use crate::messages::{read_reply, REPLY_MAX};
    use crate::{grants, words};

    const ANN: u32 = 1000;
    const BOB: u32 = 1001;
    const MAPS: &str = "org.gnome.Maps";

    /// A store of its own, with Ann and Bob signed in.
    fn store(name: &str) -> Store {
        let d = std::env::temp_dir().join(format!("rouge-answers-{}-store-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("state")).unwrap();
        let folders = Folders { accounts: d.join("accounts"), sys: d.join("sys") };
        accounts(&folders.accounts, &[(ANN, "ann"), (BOB, "bob")]);
        sys(&folders.sys, &[(ONE, ONE, "dm-1", Some("home-ann")), (TWO, TWO, "dm-2", Some("home-bob"))]);
        Store::new(d.join("state"), words::of_the_image(), folders, grants::tests::new(d.join("grants")))
    }

    fn again(s: &Store) -> Store {
        Store::new(
            s.dir.clone(),
            s.words.clone(),
            Folders { accounts: s.folders.accounts.clone(), sys: s.folders.sys.clone() },
            grants::tests::new(s.grants.dir.clone()),
        )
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
        let (app, revision) = s.save(uid, app, origin, &answer("notifications", yes), revision)?;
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

    #[test]
    fn a_stale_switch_changes_nothing() {
        let s = store("stale");
        let drawn = save(&s, ANN, MAPS, Origin::Settings, true, None).unwrap();
        s.forget(ANN, MAPS).unwrap();
        assert_eq!(save(&s, ANN, MAPS, Origin::Settings, true, Some(drawn)), Err(Error::Changed));
        assert_eq!(now(&s, ANN, MAPS), (State::Unanswered, true, 2));
        // Forgetting what is not there counts too: the switch was drawn before.
        s.forget(ANN, MAPS).unwrap();
        assert_eq!(save(&s, ANN, MAPS, Origin::Settings, true, Some(2)), Err(Error::Changed));
        assert_eq!(save(&s, ANN, MAPS, Origin::Settings, true, Some(3)), Ok(4));
        assert_eq!(save(&s, ANN, MAPS, Origin::Settings, true, Some(9)), Err(Error::Changed));
    }

    #[test]
    fn each_person_has_their_own() {
        let s = store("two");
        save(&s, ANN, MAPS, Origin::Alone, true, None).unwrap();
        assert_eq!(now(&s, BOB, MAPS), (State::Unanswered, true, 0));
        assert_eq!(s.read(BOB, None), Ok((vec![], 0)));
        s.forget(BOB, MAPS).unwrap();
        save(&s, BOB, "org.x.Y", Origin::Alone, false, None).unwrap();
        assert_eq!(now(&s, ANN, MAPS), (State::Yes, false, 1));
        assert_eq!(s.read(ANN, None).unwrap().0.len(), 1);
    }

    #[test]
    fn a_word_that_is_not_the_images_keeps_nothing() {
        let s = store("word");
        let mut both = answer("notifications", true);
        both.extend(answer("network", true));
        assert_eq!(s.save(ANN, MAPS, Origin::Alone, &both, None), Err(Error::UnknownWord));
        assert_eq!(now(&s, ANN, MAPS), (State::Unanswered, true, 0));
        // One that a newer image kept stays, unseen, through a change.
        let file = s.dir.join("1000.json");
        std::fs::write(&file, format!(r#"{{"version":1,"folder":"{ONE}","revision":7,"apps":{{"{MAPS}":{{"camera":"no"}}}}}}"#)).unwrap();
        assert_eq!(save(&s, ANN, MAPS, Origin::Alone, true, None), Ok(8));
        assert!(std::fs::read_to_string(&file).unwrap().contains(r#"{"camera":"no","notifications":"yes-asked"}"#));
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
        assert_eq!(s.forget(ANN, MAPS), Err(Error::Failed));
    }

    #[test]
    fn a_file_that_cannot_be_read_is_left_and_costs_one_person() {
        let s = store("damaged");
        save(&s, BOB, MAPS, Origin::Alone, true, None).unwrap();
        let file = s.dir.join("1000.json");
        let whole = |version: u32, app: &str, said: &str| format!(r#"{{"version":{version},"folder":"{ONE}","revision":1,"apps":{{"{app}":{{"notifications":"{said}"}}}}}}"#);
        for bad in ["", "{", &whole(2, MAPS, "yes"), &whole(1, "../x.y", "yes"), &whole(1, MAPS, "maybe"), &whole(1, MAPS, "yes").replace(ONE, "x"), &" ".repeat(FILE_MAX + SLACK + 1)] {
            std::fs::write(&file, bad).unwrap();
            assert_eq!(s.read(ANN, None), Err(Error::Failed), "{bad:.80}");
            assert_eq!(save(&s, ANN, MAPS, Origin::Settings, true, None), Err(Error::Failed));
            assert_eq!(s.forget(ANN, MAPS), Err(Error::Failed));
            assert_eq!(std::fs::read_to_string(&file).unwrap(), bad);
        }
        assert_eq!(now(&s, BOB, MAPS).0, State::Yes);
        std::fs::write(&file, whole(1, MAPS, "yes")).unwrap();
        assert_eq!(now(&s, ANN, MAPS), (State::Yes, true, 1));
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

    /// Ann's file with as many apps as it takes, each with every word. All ids
    /// have one length.
    fn filled(s: &Store, id: impl Fn(usize) -> String) -> usize {
        let all: Words = s.words.iter().map(|w| (w.word.clone(), Said::No)).collect();
        let with = |n| Person { version: VERSION, folder: ONE.into(), revision: REVISION_MAX - 9, apps: (0..n).map(|i| (id(i), all.clone())).collect() };
        let (none, two, three) = (with(0).full_length(), with(2).full_length(), with(3).full_length());
        // Two apps have one comma between them.
        let n = APPS_MAX.min((FILE_MAX - none + 1) / (three - two));
        std::fs::write(s.dir.join("1000.json"), with(n).bytes()).unwrap();
        n
    }

    #[test]
    fn a_full_store_refuses_a_new_app_and_nothing_else() {
        for (name, id, most) in [
            ("many", (|n| format!("org.example.App{n:03}")) as fn(usize) -> String, APPS_MAX),
            ("long", |n| format!("a.{n:0253}"), 454),
        ] {
            let s = store(name);
            assert_eq!(filled(&s, id), most, "{name}");
            assert_eq!(save(&s, ANN, &id(most), Origin::Alone, true, None), Err(Error::Full));
            // Every answer can still be changed to its longest, and forgotten.
            save(&s, ANN, &id(0), Origin::Settings, true, None).unwrap();
            save(&s, ANN, &id(0), Origin::Settings, false, None).unwrap();
            s.forget(ANN, &id(0)).unwrap();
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
            s.words.extend((0..more).map(|n| Word { word: format!("{}{}", "microphone", (b'a' + n) as char), line: None }));
            for len in [60, 250] {
                let apps = filled(&s, |n| format!("a.{n:0len$}"));
                let (all, revision) = s.read(ANN, None).unwrap();
                assert_eq!(all.len(), apps);
                let reply = read_reply(all, revision).len();
                assert!(reply < REPLY_MAX, "{more} more words, {apps} apps: {reply}");
            }
        }
    }

    #[test]
    fn the_grants_follow_the_answers() {
        let mut s = store("grants");
        s.words = words::parse("rouge-answers-words 1\nfiles filesystem ~/user\nnotifications\n").unwrap();
        let file = |uid: u32| std::fs::read_to_string(s.grants.dir.join(format!("{uid}/{MAPS}"))).ok();
        let grant = Some("rouge-flatpak-grant 1\nfilesystem ~/user\n".to_string());
        save_word(&s, "files", true);
        assert_eq!((file(ANN), file(BOB)), (grant.clone(), None));
        save_word(&s, "notifications", true);
        assert_eq!(file(ANN), grant);
        save_word(&s, "files", false);
        assert_eq!(file(ANN), None);
        save_word(&s, "files", true);
        s.forget(ANN, MAPS).unwrap();
        assert_eq!(file(ANN), None);
        // Written again by the first call after a start, and not for a new
        // account with the same number.
        save_word(&s, "files", true);
        std::fs::remove_dir_all(s.grants.dir.join("1000")).unwrap();
        let next = again(&s);
        next.read(ANN, Some("org.x.Y")).unwrap();
        assert_eq!(file(ANN), grant);
        sys(&s.folders.sys, &[(TWO, TWO, "dm-1", Some("home-ann"))]);
        next.read(ANN, None).unwrap();
        assert_eq!(file(ANN), None);
        // A grant that cannot be written is an error, and mended by the next
        // call that can.
        save_word(&next, "files", true);
        std::fs::remove_dir_all(&s.grants.dir).unwrap();
        assert_eq!(next.save(ANN, "org.x.Y", Origin::Settings, &answer("files", true), None), Err(Error::Failed));
        std::fs::create_dir_all(&s.grants.dir).unwrap();
        next.read(ANN, None).unwrap();
        assert_eq!(file(ANN), grant);
    }

    fn save_word(s: &Store, word: &str, yes: bool) {
        s.save(ANN, MAPS, Origin::Settings, &answer(word, yes), None).unwrap();
    }
}
