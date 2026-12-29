//! The administrators' keys to the machine area (task T2362; D110, spec 04
//! section 3.6.2). An administrator's folder holds 32 random bytes in
//! `rouge/area.key`, beside the record's copy and out of their programs' reach,
//! and the area's header has a key slot for them, named by the account's ID in a
//! token. It opens the area when the keeper gives no key.
//!
//! The slots 8 to 31 of the area are these keys'. Slots 0 and 1 are the keeper's
//! (os/files/machine-area), and this service writes in no other.
//!
//! `rouge/area.mark` says which area the key was last seen to open. A key that
//! does not open an area with another mark is a finding, and nothing is changed:
//! whoever plants an area cannot have our key put into it.

use crate::folder;
use crate::luks::{self, Device};
use crate::record::{mac, Record};
use crate::steps::{Kdf, Keys, Res, VolumeKey};
use crate::store::random;
use rouge_peer::SecretMemory;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::ops::Range;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub const IMAGE: &str = "/var/lib/rouge/machine/machine.area";
/// The mapping that os/files/machine-area opens the area as.
const MAPPING: &str = "rouge-machine-area";
const KEEPER: &str = "/usr/libexec/rouge/machine-secret";
/// machine-secret gives a keeper 30 s, and its probe 15.
const KEEPER_WAIT: Duration = Duration::from_secs(50);
const KEY: &str = "area.key";
const MARK: &str = "area.mark";
const LEN: usize = 32;
const SLOTS: Range<u32> = 8..32;
const KEEPER_SLOT: u32 = 1;
const TOKEN: &str = "rouge-area-key";
/// The area is 128 MiB, 16 of them its header.
const IMAGE_SIZE: Range<u64> = (16 << 20)..(1 << 30);

/// Who has a key to the area: the one place that says so.
pub fn holds_a_key(rec: &Record) -> bool {
    rec.admin
}

/// What the upkeep of one account's key found.
#[derive(Debug, PartialEq, Eq)]
pub enum Found {
    /// The key opens the area.
    Opens,
    /// It was given a slot, and opens the area now.
    Added,
    /// Not an administrator: their key and slot are gone.
    Removed,
    /// Nothing to do.
    Nothing,
    /// The folder's key was made for another area than this one, or this one is
    /// not as we make it (D110). Nothing was changed.
    DoesNotOpen,
    /// Every slot for administrators is taken.
    NoRoom,
    NoArea,
}

/// The header of an area, one user of it at a time in this process.
pub struct Way<'a> {
    pub image: &'a Path,
    /// The keeper's key, which authorises a new slot.
    pub keeper: &'a dyn Fn() -> Res<SecretMemory>,
}

fn lock() -> MutexGuard<'static, ()> {
    static L: Mutex<()> = Mutex::new(());
    L.lock().unwrap_or_else(|e| e.into_inner())
}

fn memory(n: usize) -> Res<SecretMemory> {
    crate::pair::memory(n)
}

/// The area's image as an open file: not a link, a regular file with one name,
/// of a size that an area of ours can have.
fn image(path: &Path, write: bool) -> Result<Option<std::fs::File>, &'static str> {
    let f = std::fs::OpenOptions::new().read(true).write(write).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path);
    let f = match f {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("the area's image cannot be opened"),
    };
    let m = f.metadata().map_err(|_| "the area's image cannot be looked at")?;
    if !m.is_file() || m.nlink() != 1 || !IMAGE_SIZE.contains(&m.len()) {
        return Err("the area's image is not a file as we make it");
    }
    Ok(Some(f))
}

/// The key in the folder whose top level is `top`: None where there is none, or
/// where what is there is not 32 bytes in a file.
fn folder_key(top: &Path) -> Res<Option<SecretMemory>> {
    let mut buf = memory(LEN + 1)?;
    let n = folder::read_own(top, KEY, &mut buf)?;
    if n != Some(LEN) {
        return Ok(None);
    }
    let mut key = memory(LEN)?;
    key.copy_from_slice(&buf[..LEN]);
    Ok(Some(key))
}

/// Our tokens, each with its number, its account and its slot (None once the slot
/// is gone).
fn tokens(hdr: &Value) -> Vec<(u32, String, Option<u32>)> {
    let Some(all) = hdr["tokens"].as_object() else { return Vec::new() };
    all.iter()
        .filter(|(_, t)| t["type"] == TOKEN)
        .filter_map(|(id, t)| {
            let slot = t["keyslots"][0].as_str().and_then(|s| s.parse().ok());
            Some((id.parse().ok()?, t["account"].as_str().unwrap_or_default().to_string(), slot))
        })
        .collect()
}

/// `slot` gone, and the tokens that name it.
fn destroy(dev: &Device, slot: u32) -> Res<()> {
    let named: Vec<u32> = tokens(&dev.header()?).into_iter().filter(|(_, _, s)| *s == Some(slot)).map(|(id, _, _)| id).collect();
    if dev.active_slots()?.contains(&slot) {
        dev.destroy_slot(slot)?;
    }
    named.into_iter().try_for_each(|id| dev.set_token(Some(id), None))
}

/// The slot that `key` opens, among those that are ours to try and are made as
/// we make them: a slot of any other shape is never tried.
fn slot_of(dev: &Device, key: &[u8]) -> Res<Option<u32>> {
    let hdr = dev.header()?;
    for slot in dev.active_slots()?.into_iter().filter(|s| SLOTS.contains(s)) {
        if luks::is_random_key_slot(&hdr, slot) && dev.opens(Some(slot), key)?.is_some() {
            return Ok(Some(slot));
        }
    }
    Ok(None)
}

impl Way<'_> {
    /// The upkeep of the key of `rec`, their folder's top level mounted at `top`
    /// after their password opened it. `area_key`: the machine area's own key,
    /// from inside the area, by which its mark is made.
    pub fn upkeep(&self, top: &Path, rec: &Record, area_key: &[u8]) -> Res<Found> {
        let _l = lock();
        let account = rec.luks_uuid.as_str();
        let found = folder_key(top)?;
        if !holds_a_key(rec) && found.is_none() {
            return Ok(Found::Nothing);
        }
        let Some(file) = image(self.image, true)? else { return Ok(Found::NoArea) };
        let dev = match Device::open_area(file) {
            Ok(dev) => dev,
            Err(e) => {
                rouge_peer::log!("the machine area's header: {e}");
                return if holds_a_key(rec) { Ok(Found::DoesNotOpen) } else { Err(e) };
            }
        };
        // Theirs, but for the one that `key` opens.
        let drop_others = |keep: Option<u32>| -> Res<()> {
            for (id, of, slot) in tokens(&dev.header()?) {
                match slot {
                    Some(s) if of == account && Some(s) != keep && SLOTS.contains(&s) => destroy(&dev, s)?,
                    None if of == account => dev.set_token(Some(id), None)?,
                    _ => {}
                }
            }
            Ok(())
        };
        if !holds_a_key(rec) {
            if let Some(slot) = slot_of(&dev, found.as_deref().unwrap_or_default())? {
                destroy(&dev, slot)?;
            }
            drop_others(None)?;
            dev.sync()?;
            folder::remove_own(top, KEY)?;
            folder::remove_own(top, MARK)?;
            return Ok(Found::Removed);
        }
        let key = match found {
            Some(key) => key,
            None => {
                let mut key = memory(LEN)?;
                let mut fresh = VolumeKey::new(random(LEN)?);
                key.copy_from_slice(fresh.bytes_mut());
                // The key before its slot: a cut between the two leaves a key
                // that the next sign-in gives a slot.
                folder::remove_own(top, MARK)?;
                folder::write_own(top, KEY, &key)?;
                key
            }
        };
        let mark = mac(area_key, &[b"rouge area key v1\0", account.as_bytes()].concat())?;
        let mut seen = [0u8; LEN + 1];
        let seen = folder::read_own(top, MARK, &mut seen)?.map(|n| seen[..n].to_vec());
        let (slot, done) = match slot_of(&dev, &key)? {
            Some(slot) => (slot, Found::Opens),
            // Made for another area: whoever made this one has no part of us.
            None if seen.as_ref().is_some_and(|s| *s != mark) => return Ok(Found::DoesNotOpen),
            None => {
                drop_others(None)?;
                let taken = dev.active_slots()?;
                let Some(slot) = SLOTS.into_iter().find(|s| !taken.contains(s)) else { return Ok(Found::NoRoom) };
                if !luks::is_random_key_slot(&dev.header()?, KEEPER_SLOT) {
                    return Err("the machine area's slot for the keeper is not as we make it; no key is added".into());
                }
                let vk = dev.volume_key(KEEPER_SLOT, &(self.keeper)()?)?;
                dev.add_slot(slot, vk.bytes(), &key, Kdf::Recovery)?;
                (slot, Found::Added)
            }
        };
        let named = tokens(&dev.header()?).iter().any(|(_, of, s)| of == account && *s == Some(slot));
        if !named {
            // A token of somebody else on this slot is from an earlier use of it.
            for (id, _, _) in tokens(&dev.header()?).into_iter().filter(|(_, _, s)| *s == Some(slot)) {
                dev.set_token(Some(id), None)?;
            }
            dev.set_token(None, Some(&json!({"type": TOKEN, "keyslots": [slot.to_string()], "account": account}).to_string()))?;
        }
        drop_others(Some(slot))?;
        dev.sync()?;
        if seen.as_ref() != Some(&mark) {
            folder::write_own(top, MARK, &mark)?;
        }
        Ok(done)
    }

    /// Every slot of ours that is nobody's now goes: of an account that is gone or
    /// no administrator any more, or left without its token by a cut. `holders`
    /// is read under the header's lock. Returns how many went.
    pub fn sweep(&self, holders: impl FnOnce() -> Res<Vec<String>>) -> Res<usize> {
        let _l = lock();
        let Some(file) = image(self.image, true)? else { return Ok(0) };
        let dev = Device::open_area(file)?;
        let holders = holders()?;
        let all = tokens(&dev.header()?);
        let mut gone = 0;
        for slot in dev.active_slots()?.into_iter().filter(|s| SLOTS.contains(s)) {
            if !all.iter().any(|(_, of, s)| *s == Some(slot) && holders.contains(of)) {
                destroy(&dev, slot)?;
                gone += 1;
            }
        }
        for (id, _, slot) in tokens(&dev.header()?) {
            if slot.is_none() {
                dev.set_token(Some(id), None)?;
            }
        }
        if gone > 0 {
            dev.sync()?;
        }
        Ok(gone)
    }
}

/// The keeper's key to the area, from machine-secret through a pipe, into memory
/// that is not swapped and is wiped.
pub fn keeper_key() -> Res<SecretMemory> {
    let failed = |what: &str| format!("the machine's keeper: {what}");
    let mut child = Command::new(KEEPER)
        .args(["key", "machine-area"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| failed(&e.to_string()))?;
    let read = (|| -> Res<SecretMemory> {
        let out = child.stdout.take().ok_or_else(|| failed("no pipe"))?;
        let mut out = std::fs::File::from(OwnedFd::from(out));
        let end = Instant::now() + KEEPER_WAIT;
        let mut buf = memory(LEN + 1)?;
        let mut n = 0;
        while n <= LEN {
            let left = end.saturating_duration_since(Instant::now()).as_millis() as libc::c_int;
            let mut p = libc::pollfd { fd: out.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            // SAFETY: one pollfd of an open descriptor.
            if left == 0 || unsafe { libc::poll(&mut p, 1, left) } == 0 {
                return Err(failed("no answer in time"));
            }
            match out.read(&mut buf[n..]) {
                Ok(0) => break,
                Ok(more) => n += more,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(failed(&e.to_string())),
            }
        }
        if n != LEN {
            return Err(failed("no key"));
        }
        let mut key = memory(LEN)?;
        key.copy_from_slice(&buf[..LEN]);
        Ok(key)
    })();
    if read.is_err() {
        let _ = child.kill();
    }
    let status = child.wait().map_err(|e| failed(&e.to_string()))?;
    read.and_then(|k| if status.success() { Ok(k) } else { Err(failed("it failed")) })
}

// --- the tool: `rouge-accounts area-open` ------------------------------------

const USAGE: &str = "usage: rouge-accounts area-open [--check] FOLDER [IMAGE]
Opens the machine area with the key in an administrator's folder, whose top level
is mounted at FOLDER. --check: only says whether the key opens it.";
const TOOL_SECONDS: u32 = 60;
const TOOL_MEMORY: libc::rlim_t = 1 << 30;

/// The area of `image_path` opened as `name` (None: only tried) with the key in
/// the folder at `top`. Why not is one of a few fixed texts: nothing that was
/// read from a disk is printed.
pub fn open_with(top: &Path, image_path: &Path, name: Option<&str>) -> Result<(), &'static str> {
    let key = folder_key(top).map_err(|_| "the folder's key cannot be read")?.ok_or("this folder has no key to the area")?;
    let file = image(image_path, name.is_some())?.ok_or("there is no machine area on this disk")?;
    let dev = Device::open_area(file).map_err(|_| "the area's header is not one that we make")?;
    let slot = slot_of(&dev, &key).map_err(|_| "the area's header cannot be tried")?.ok_or("the key in this folder does not open this area")?;
    let Some(name) = name else { return Ok(()) };
    if crate::dm::names().map_err(|_| "the kernel's mappings cannot be listed")?.iter().any(|n| n == name) {
        return Err("the area is open already");
    }
    let vk = dev.volume_key(slot, &key).map_err(|_| "the key in this folder does not open this area")?;
    dev.activate_with_key(name, &vk).map_err(|_| "the kernel would not open the area")
}

pub fn main(args: &[String]) -> i32 {
    let check = args.iter().any(|a| a == "--check");
    let rest: Vec<&String> = args.iter().filter(|a| *a != "--check").collect();
    let (Some(top), true) = (rest.first(), rest.len() <= 2) else {
        rouge_peer::log!("{USAGE}");
        return 2;
    };
    let image = rest.get(1).map_or(IMAGE, |s| s.as_str());
    // SAFETY: plain calls with values of our own: no core dump of a process that
    // holds a key, and an end to what a header from a disk can cost.
    unsafe {
        libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0);
        libc::setrlimit(libc::RLIMIT_AS, &libc::rlimit { rlim_cur: TOOL_MEMORY, rlim_max: TOOL_MEMORY });
        libc::alarm(TOOL_SECONDS);
    }
    // libcryptsetup says nothing of its own: it could name what it read.
    luks::quiet();
    match open_with(Path::new(top), Path::new(image), (!check).then_some(MAPPING)) {
        Ok(()) => {
            _ = writeln!(std::io::stdout(), "{}", if check { "the key opens the area" } else { "the area is open" });
            0
        }
        Err(why) => {
            rouge_peer::log!("{why}");
            1
        }
    }
}

/// On a real LUKS2 header, made as os/files/machine-area makes the area's. No
/// privileges; skipped where there is no cryptsetup unless ROUGE_NEED_CRYPTSETUP.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::sample;
    use std::path::PathBuf;

    const KEEPERS: [u8; LEN] = [9; LEN];
    const AREA_KEY: [u8; LEN] = [5; LEN];

    struct Bed {
        dir: PathBuf,
        image: PathBuf,
    }

    fn keeper() -> Res<SecretMemory> {
        let mut k = memory(LEN)?;
        k.copy_from_slice(&KEEPERS);
        Ok(k)
    }

    /// An area as the unit's script makes it, or None without cryptsetup.
    fn bed(tag: &str) -> Option<Bed> {
        let dir = crate::store::temp_dir(tag);
        let image = dir.join("machine.area");
        std::fs::File::create(&image).unwrap().set_len(128 << 20).unwrap();
        let made = Command::new("cryptsetup")
            .args(["luksFormat", "--type", "luks2", "-q", "--batch-mode", "--key-file", "-", "--keyfile-size", "32", "--key-slot", "1",
                   "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000", "--label", "rouge-machine"])
            .arg(&image)
            .stdin(Stdio::piped())
            .spawn()
            .and_then(|mut c| {
                c.stdin.take().unwrap().write_all(&KEEPERS)?;
                c.wait()
            });
        if std::env::var_os("ROUGE_NEED_CRYPTSETUP").is_none() && !made.as_ref().is_ok_and(|s| s.success()) {
            return None;
        }
        assert!(made.unwrap().success());
        Some(Bed { dir, image })
    }

    impl Bed {
        /// The top level of a person's folder.
        fn folder(&self, name: &str) -> PathBuf {
            let top = self.dir.join(name);
            std::fs::create_dir_all(&top).unwrap();
            top
        }

        fn upkeep(&self, top: &Path, rec: &Record) -> Found {
            Way { image: &self.image, keeper: &keeper }.upkeep(top, rec, &AREA_KEY).unwrap()
        }

        fn sweep(&self, holders: &[&Record]) -> usize {
            Way { image: &self.image, keeper: &keeper }.sweep(|| Ok(holders.iter().map(|r| r.luks_uuid.clone()).collect())).unwrap()
        }

        fn dev(&self) -> Device {
            Device::open_area(image(&self.image, true).unwrap().unwrap()).unwrap()
        }

        /// Our slots in use and whose each is.
        fn slots(&self) -> Vec<(u32, String)> {
            let dev = self.dev();
            let all = tokens(&dev.header().unwrap());
            dev.active_slots().unwrap().into_iter().filter(|s| SLOTS.contains(s))
                .map(|s| (s, all.iter().find(|t| t.2 == Some(s)).map_or(String::new(), |t| t.1.clone()))).collect()
        }

        fn opens(&self, top: &Path) -> Result<(), &'static str> {
            open_with(top, &self.image, None)
        }
    }

    fn admin(name: &str) -> Record {
        Record { admin: true, luks_uuid: format!("uuid-{name}"), ..sample(name) }
    }

    fn file(top: &Path, name: &str) -> Option<Vec<u8>> {
        std::fs::read(top.join("rouge").join(name)).ok()
    }

    #[test]
    fn an_administrator_gets_a_key_and_a_slot_that_says_whose_and_loses_both() {
        let Some(b) = bed("way-add") else { return };
        let (ann, top) = (admin("ann"), b.folder("ann"));
        assert_eq!(b.upkeep(&top, &ann), Found::Added);
        assert_eq!(b.slots(), [(8, "uuid-ann".to_string())]);
        assert_eq!(file(&top, KEY).unwrap().len(), LEN);
        assert_eq!(b.opens(&top), Ok(()));
        // The keeper's slot is as it was.
        assert_eq!(b.dev().opens(Some(1), &KEEPERS).unwrap(), Some(1));
        let key = file(&top, KEY);
        assert_eq!(b.upkeep(&top, &ann), Found::Opens);
        assert_eq!((b.slots().len(), file(&top, KEY)), (1, key));
        let no_more = Record { admin: false, ..ann };
        assert_eq!(b.upkeep(&top, &no_more), Found::Removed);
        assert_eq!((b.slots(), file(&top, KEY), file(&top, MARK)), (vec![], None, None));
        assert_eq!(b.upkeep(&top, &no_more), Found::Nothing);
        assert_eq!(b.opens(&top), Err("this folder has no key to the area"));
    }

    #[test]
    fn a_cut_between_the_two_writes_is_made_good_either_way_round() {
        let Some(b) = bed("way-cut") else { return };
        let (ann, top) = (admin("ann"), b.folder("ann"));
        // The key written, no slot.
        folder::write_own(&top, KEY, &[3; LEN]).unwrap();
        assert_eq!(b.upkeep(&top, &ann), Found::Added);
        assert_eq!(file(&top, KEY).unwrap(), [3; LEN]);
        // The slot written, its token not (and no mark yet).
        let dev = b.dev();
        for (id, _, _) in tokens(&dev.header().unwrap()) {
            dev.set_token(Some(id), None).unwrap();
        }
        drop(dev);
        folder::remove_own(&top, MARK).unwrap();
        assert_eq!(b.upkeep(&top, &ann), Found::Opens);
        assert_eq!(b.slots(), [(8, "uuid-ann".to_string())]);
        // The slot written, the key lost: a new one, and the old slot goes.
        folder::remove_own(&top, KEY).unwrap();
        assert_eq!(b.upkeep(&top, &ann), Found::Added);
        assert_eq!(b.slots().len(), 1);
        assert_eq!(b.opens(&top), Ok(()));
        // Short, as a cut write of another program could leave it.
        folder::write_own(&top, KEY, &[1; 7]).unwrap();
        assert_eq!(b.opens(&top), Err("this folder has no key to the area"));
        assert_eq!(b.upkeep(&top, &ann), Found::Added);
        assert_eq!(b.slots().len(), 1);
    }

    #[test]
    fn a_slot_that_is_gone_is_given_again_and_nothing_is_added_to_another_area() {
        let (Some(b), Some(other)) = (bed("way-own"), bed("way-other")) else { return };
        let (ann, top) = (admin("ann"), b.folder("ann"));
        assert_eq!(b.upkeep(&top, &ann), Found::Added);
        // Taken away and made an administrator again while the folder was shut.
        assert_eq!(b.sweep(&[]), 1);
        assert_eq!(b.upkeep(&top, &ann), Found::Added);
        // Another area, with its own key inside: the mark does not fit.
        let before = std::fs::read(&other.image).unwrap();
        let way = Way { image: &other.image, keeper: &keeper };
        assert_eq!(way.upkeep(&top, &ann, &[6; LEN]).unwrap(), Found::DoesNotOpen);
        assert!(std::fs::read(&other.image).unwrap() == before, "the other area was written");
        assert_eq!(other.opens(&top), Err("the key in this folder does not open this area"));
    }

    #[test]
    fn the_sweep_takes_the_slots_of_nobody_and_no_others() {
        let Some(b) = bed("way-sweep") else { return };
        let (ann, ben) = (admin("ann"), admin("ben"));
        assert_eq!(b.upkeep(&b.folder("ann"), &ann), Found::Added);
        assert_eq!(b.upkeep(&b.folder("ben"), &ben), Found::Added);
        // A slot of another use, below ours.
        let dev = b.dev();
        let vk = dev.volume_key(1, &KEEPERS).unwrap();
        dev.add_slot(3, vk.bytes(), b"a later use", Kdf::Recovery).unwrap();
        // One of ours with no token, as a cut leaves it.
        dev.add_slot(20, vk.bytes(), b"cut", Kdf::Recovery).unwrap();
        drop(dev);
        assert_eq!(b.sweep(&[&ann, &ben]), 1);
        assert_eq!(b.slots().len(), 2);
        assert_eq!(b.sweep(&[&ann]), 1);
        assert_eq!(b.slots(), [(8, "uuid-ann".to_string())]);
        assert_eq!(b.dev().active_slots().unwrap(), [1, 3, 8]);
        assert_eq!(tokens(&b.dev().header().unwrap()).len(), 1);
    }

    #[test]
    fn two_administrators_at_once_each_get_a_slot() {
        let Some(b) = bed("way-two") else { return };
        let people: Vec<(Record, PathBuf)> = ["ann", "ben", "cat", "dan"].map(|n| (admin(n), b.folder(n))).into();
        std::thread::scope(|s| {
            for (rec, top) in &people {
                s.spawn(|| assert_eq!(b.upkeep(top, rec), Found::Added));
            }
        });
        assert_eq!(b.slots().len(), 4);
        for (rec, top) in &people {
            assert_eq!(b.opens(top), Ok(()), "{}", rec.user_name);
        }
    }

    #[test]
    fn every_slot_used_up_is_said_and_those_given_still_open() {
        let Some(b) = bed("way-full") else { return };
        let people: Vec<(Record, PathBuf)> = SLOTS.map(|n| (admin(&format!("a{n}")), b.folder(&format!("a{n}")))).collect();
        for (rec, top) in &people {
            assert_eq!(b.upkeep(top, rec), Found::Added, "{}", rec.user_name);
        }
        let (one_more, top) = (admin("late"), b.folder("late"));
        assert_eq!(b.upkeep(&top, &one_more), Found::NoRoom);
        assert_eq!(b.slots().len(), SLOTS.len());
        assert_eq!(b.opens(&people[0].1), Ok(()));
        assert_eq!(b.opens(&people[SLOTS.len() - 1].1), Ok(()));
        // The header still has room for slots of other uses, below ours.
        let dev = b.dev();
        let vk = dev.volume_key(1, &KEEPERS).unwrap();
        for slot in 2..5 {
            dev.add_slot(slot, vk.bytes(), b"another state", Kdf::Recovery).unwrap();
        }
    }

    #[test]
    fn a_folder_that_cannot_be_written_changes_nothing_in_the_area() {
        let Some(b) = bed("way-disk") else { return };
        let top = b.folder("ann");
        // The key's temporary file cannot be made, as on a full disk; what is
        // there can still be read.
        std::fs::create_dir_all(top.join("rouge/.area.key.tmp")).unwrap();
        let way = Way { image: &b.image, keeper: &keeper };
        assert!(way.upkeep(&top, &admin("ann"), &AREA_KEY).is_err());
        assert_eq!(b.slots(), []);
    }

    #[test]
    fn a_keeper_that_fails_leaves_the_key_for_the_next_time() {
        let Some(b) = bed("way-keeper") else { return };
        let (ann, top) = (admin("ann"), b.folder("ann"));
        let broken = || Err("no keeper".to_string());
        assert!(Way { image: &b.image, keeper: &broken }.upkeep(&top, &ann, &AREA_KEY).is_err());
        let key = file(&top, KEY).unwrap();
        assert_eq!(b.upkeep(&top, &ann), Found::Added);
        assert_eq!(file(&top, KEY).unwrap(), key);
    }

    /// The tool never tries a slot that costs what a header asks, takes any
    /// key, or opens data that the key does not protect.
    #[test]
    fn a_header_of_another_shape_is_not_tried() {
        let Some(b) = bed("way-shape") else { return };
        let (ann, top) = (admin("ann"), b.folder("ann"));
        assert_eq!(b.upkeep(&top, &ann), Found::Added);
        let hdr = b.dev().header().unwrap();
        assert!(luks::is_random_key_slot(&hdr, 8) && luks::is_random_key_slot(&hdr, 1), "{hdr}");
        for (at, to) in [
            ("/keyslots/8/area/encryption", json!("cipher_null-ecb")),
            ("/keyslots/8/kdf/type", json!("argon2id")),
            ("/keyslots/8/kdf/iterations", json!(4_000_000_000u64)),
            ("/keyslots/8/af/stripes", json!(1)),
            ("/digests/0/iterations", json!(4_000_000_000u64)),
            ("/digests/0/digest", json!("")),
        ] {
            let mut changed = hdr.clone();
            *changed.pointer_mut(at).unwrap() = to;
            assert!(!luks::is_random_key_slot(&changed, 8), "{at}");
        }
        // Not a header of ours at all, and a link in the image's place.
        let other = b.dir.join("zeros");
        std::fs::File::create(&other).unwrap().set_len(32 << 20).unwrap();
        assert_eq!(Way { image: &other, keeper: &keeper }.upkeep(&top, &ann, &AREA_KEY).unwrap(), Found::DoesNotOpen);
        assert_eq!(open_with(&top, &other, None), Err("the area's header is not one that we make"));
        assert_eq!(open_with(&top, &b.dir.join("none"), None), Err("there is no machine area on this disk"));
        let link = b.dir.join("link");
        std::os::unix::fs::symlink(&b.image, &link).unwrap();
        assert_eq!(open_with(&top, &link, None), Err("the area's image cannot be opened"));
    }
}
