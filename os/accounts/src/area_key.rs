//! The administrators' keys to the machine area (task T2362; D110, spec 04
//! section 3.6.2). An administrator's folder holds 32 random bytes in
//! `rouge/area.key`, beside the record's copy and out of their programs' reach,
//! and the area's header has a key slot for them, named by the account's ID in a
//! token. It opens the area when the keeper gives no key.
//!
//! The slots 8 to 31 of the area are these keys'. Slots 0 and 1 are the keeper's
//! (os/files/machine-area), and this service writes in no other.
//!
//! `rouge/area.mark` says which area the key was made for, and is written before
//! anything in the area is. A key that does not open an area with another mark is
//! a finding, and nothing is changed: whoever plants an area cannot have our key
//! put into it.
//!
//! Every look at a header is at a private copy of it: libcryptsetup repairs a
//! header as it loads it. The image itself is opened for writing only to change
//! it.

use crate::folder;
use crate::luks::{self, Device};
use crate::record::{mac, Record};
use crate::steps::{Kdf, Keys, Res, VolumeKey, IMAGE_MISMATCH, NOT_LUKS};
use crate::store::random;
use rouge_peer::SecretMemory;
use serde_json::{json, Value};
use std::ffi::OsString;
use std::io::{Read, Write};
use std::ops::Range;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::{FileExt, MetadataExt};
use std::os::unix::process::CommandExt;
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
/// How many of them an area with the 16 KiB header of earlier releases takes:
/// its text holds no more beside the slots of other uses.
const SLOTS_IN_A_SMALL_HEADER: usize = 12;
const KEEPER_SLOT: u32 = 1;
const TOKEN: &str = "rouge-area-key";
/// The area is 128 MiB, 16 of them its header.
const IMAGE_SIZE: Range<u64> = (16 << 20)..(1 << 30);
const HEADER_SIZE: u64 = 16 << 20;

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
    /// The header takes no more administrators.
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

/// The area's image as an open file: no link on the way to it, a regular file
/// with one name, of a size that an area of ours can have. What is there is
/// looked at before it is opened, so that no device is.
fn image(path: &Path, write: bool) -> Result<Option<std::fs::File>, &'static str> {
    let at = match crate::sys::open_no_links(path) {
        Ok(at) => std::fs::File::from(at),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("the area's image cannot be opened"),
    };
    let m = at.metadata().map_err(|_| "the area's image cannot be looked at")?;
    if !m.is_file() || m.nlink() != 1 || !IMAGE_SIZE.contains(&m.len()) {
        return Err("the area's image is not a file as we make it");
    }
    let again = format!("/proc/self/fd/{}", at.as_raw_fd());
    std::fs::OpenOptions::new().read(true).write(write).open(again).map(Some).map_err(|_| "the area's image cannot be opened")
}

/// The header of `image` in memory of our own, as long as the image: what is
/// done to it, a repair by libcryptsetup too, stays there.
fn copy_of_header(image: &std::fs::File) -> Res<std::fs::File> {
    let failed = |e: std::io::Error| format!("a copy of the area's header: {e}");
    // SAFETY: a NUL-terminated name and a flag.
    let fd = unsafe { libc::memfd_create(c"rouge-area-header".as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return Err(failed(std::io::Error::last_os_error()));
    }
    // SAFETY: a new descriptor.
    let copy = unsafe { std::fs::File::from_raw_fd(fd) };
    let len = image.metadata().map_err(failed)?.len();
    copy.set_len(len).map_err(failed)?;
    let mut buf = vec![0u8; 1 << 20];
    let mut at = 0;
    while at < len.min(HEADER_SIZE) {
        image.read_exact_at(&mut buf, at).map_err(failed)?;
        copy.write_all_at(&buf, at).map_err(failed)?;
        at += buf.len() as u64;
    }
    Ok(copy)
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

fn folder_mark(top: &Path) -> Res<Option<Vec<u8>>> {
    let mut seen = [0u8; LEN + 1];
    Ok(folder::read_own(top, MARK, &mut seen)?.map(|n| seen[..n].to_vec()))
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

/// One token of ours on `slot`, naming `account`: any other of ours there goes.
fn name_slot(dev: &Device, account: &str, slot: u32) -> Res<()> {
    let mut named = false;
    for (id, of, _) in tokens(&dev.header()?).into_iter().filter(|(_, _, s)| *s == Some(slot)) {
        if of == account && !named {
            named = true;
        } else {
            dev.set_token(Some(id), None)?;
        }
    }
    if !named {
        dev.set_token(None, Some(&json!({"type": TOKEN, "keyslots": [slot.to_string()], "account": account}).to_string()))?;
    }
    Ok(())
}

/// The slots named for `account` go, but for `keep`. One that somebody else is
/// named on as well only loses this account's token.
fn drop_theirs(dev: &Device, account: &str, keep: Option<u32>) -> Res<()> {
    for (id, of, slot) in tokens(&dev.header()?) {
        if of != account || (slot.is_some() && slot == keep) {
            continue;
        }
        let shared = tokens(&dev.header()?).iter().any(|(_, o, s)| *s == slot && o != account);
        match slot {
            Some(s) if SLOTS.contains(&s) && !shared => destroy(dev, s)?,
            _ => dev.set_token(Some(id), None)?,
        }
    }
    Ok(())
}

/// The first of `slots` that `opens`. A slot that cannot be tried does not end
/// the search; where none opens, it is the answer: it may have been the one.
fn first_opening(slots: impl Iterator<Item = u32>, mut opens: impl FnMut(u32) -> Res<bool>) -> Res<Option<u32>> {
    let mut failed = None;
    for slot in slots {
        match opens(slot) {
            Ok(true) => return Ok(Some(slot)),
            Ok(false) => {}
            Err(e) => {
                failed.get_or_insert(e);
            }
        }
    }
    failed.map_or(Ok(None), Err)
}

/// The slot that `key` opens, among those that are ours to try and are made as
/// we make them: a slot of any other shape is never tried.
fn slot_of(dev: &Device, key: &[u8]) -> Res<Option<u32>> {
    let hdr = dev.header()?;
    let ours = dev.active_slots()?.into_iter().filter(|s| SLOTS.contains(s) && luks::is_random_key_slot(&hdr, *s));
    first_opening(ours, |slot| Ok(dev.opens(Some(slot), key)?.is_some()))
}

/// A free slot that the header has room for.
fn free_slot(dev: &Device) -> Res<Option<u32>> {
    let small = dev.header()?["config"]["json_size"].as_str().and_then(|s| s.parse::<u64>().ok()).is_none_or(|n| n < 32 << 10);
    let taken = dev.active_slots()?;
    if small && taken.iter().filter(|s| SLOTS.contains(s)).count() >= SLOTS_IN_A_SMALL_HEADER {
        return Ok(None);
    }
    Ok(SLOTS.into_iter().find(|s| !taken.contains(s)))
}

/// A slot for `key`, added, tried, named and synced; or nothing of it is left.
fn add(dev: &Device, account: &str, slot: u32, key: &[u8], keeper: &[u8]) -> Res<()> {
    let vk = dev.volume_key(KEEPER_SLOT, keeper)?;
    let added = (|| {
        dev.add_slot(slot, vk.bytes(), key, Kdf::Recovery)?;
        if !luks::is_random_key_slot(&dev.header()?, slot) || dev.opens(Some(slot), key)?.is_none() {
            return Err("the new key slot does not open as it must".into());
        }
        name_slot(dev, account, slot)?;
        dev.sync()
    })();
    if added.is_err() {
        if let Err(e) = destroy(dev, slot).and_then(|()| dev.sync()) {
            rouge_peer::log!("the machine area's header: what was added could not be taken back: {e}");
        }
    }
    added
}

impl Way<'_> {
    /// The header to look at; None without an area.
    fn look(&self) -> Res<Option<Device>> {
        let Some(file) = image(self.image, false)? else { return Ok(None) };
        Device::open_area(copy_of_header(&file)?).map(Some)
    }

    /// The header to change.
    fn change(&self) -> Res<Device> {
        Device::open_area(image(self.image, true)?.ok_or("the machine area is gone")?)
    }

    /// The upkeep of the key of `rec`, their folder's top level mounted at `top`
    /// after their password opened it. `area_key`: the machine area's own key,
    /// from inside the area, by which its mark is made.
    pub fn upkeep(&self, top: &Path, rec: &Record, area_key: &[u8]) -> Res<Found> {
        let account = rec.luks_uuid.as_str();
        if !holds_a_key(rec) {
            // Whoever has nothing of this waits for nobody.
            if folder_key(top)?.is_none() && folder_mark(top)?.is_none() {
                return Ok(Found::Nothing);
            }
            return self.remove(top, account);
        }
        // The keeper is asked without the header's lock, and only when a slot is
        // to be added; then the header is looked at afresh.
        let mut keeper = None;
        loop {
            if let Some(found) = self.keep(top, account, area_key, keeper.as_deref())? {
                return Ok(found);
            }
            keeper = Some((self.keeper)()?);
        }
    }

    /// An administrator's key kept up. None: a slot is to be added, and the
    /// keeper's key is needed for it.
    fn keep(&self, top: &Path, account: &str, area_key: &[u8], keeper: Option<&[u8]>) -> Res<Option<Found>> {
        let _l = lock();
        let look = match self.look() {
            Ok(Some(look)) => look,
            Ok(None) => return Ok(Some(Found::NoArea)),
            Err(e) if e.starts_with(NOT_LUKS) || e.starts_with(IMAGE_MISMATCH) => {
                rouge_peer::log!("the machine area's header: {e}");
                return Ok(Some(Found::DoesNotOpen));
            }
            Err(e) => return Err(e),
        };
        let found = folder_key(top)?;
        let mark = mac(area_key, &[b"rouge area key v1\0", account.as_bytes()].concat())?;
        let seen = folder_mark(top)?;
        let opens = match &found {
            Some(key) => slot_of(&look, key)?,
            None => None,
        };
        // Made for another area: whoever made this one has no part of us.
        if opens.is_none() && found.is_some() && seen.as_ref().is_some_and(|s| *s != mark) {
            return Ok(Some(Found::DoesNotOpen));
        }
        // The mark before anything of the area is written: without it, nothing
        // is.
        if seen.as_ref() != Some(&mark) {
            folder::write_own(top, MARK, &mark)?;
        }
        // The key before its slot: a cut between the two leaves a key that the
        // next sign-in gives a slot.
        let key = match found {
            Some(key) => key,
            None => {
                let mut key = memory(LEN)?;
                let mut fresh = VolumeKey::new(random(LEN)?);
                key.copy_from_slice(fresh.bytes_mut());
                folder::write_own(top, KEY, &key)?;
                key
            }
        };
        if let Some(slot) = opens {
            let all = tokens(&look.header()?);
            let on = all.iter().filter(|(_, _, s)| *s == Some(slot)).count();
            let theirs: Vec<_> = all.iter().filter(|(_, of, _)| of == account).collect();
            if on != 1 || theirs.len() != 1 || theirs[0].2 != Some(slot) {
                let dev = self.change()?;
                name_slot(&dev, account, slot)?;
                dev.sync()?;
                drop_theirs(&dev, account, Some(slot))?;
                dev.sync()?;
            }
            return Ok(Some(Found::Opens));
        }
        let Some(slot) = free_slot(&look)? else { return Ok(Some(Found::NoRoom)) };
        if !luks::is_random_key_slot(&look.header()?, KEEPER_SLOT) {
            return Err("the machine area's slot for the keeper is not as we make it; no key is added".into());
        }
        let Some(keeper) = keeper else { return Ok(None) };
        let dev = self.change()?;
        match add(&dev, account, slot, &key, keeper) {
            Ok(()) => {}
            // ENOSPC: the header's text is full.
            Err(e) if e.contains("(os error 28)") => return Ok(Some(Found::NoRoom)),
            Err(e) => return Err(e),
        }
        // Only now, with the new slot there, the earlier ones.
        drop_theirs(&dev, account, Some(slot))?;
        dev.sync()?;
        Ok(Some(Found::Added))
    }

    /// The key and slot of somebody who holds none any more.
    fn remove(&self, top: &Path, account: &str) -> Res<Found> {
        let _l = lock();
        let Some(look) = self.look()? else { return Ok(Found::NoArea) };
        let opens = match folder_key(top)? {
            Some(key) => slot_of(&look, &key)?,
            None => None,
        };
        if opens.is_some() || tokens(&look.header()?).iter().any(|(_, of, _)| of == account) {
            let dev = self.change()?;
            if let Some(slot) = opens {
                destroy(&dev, slot)?;
            }
            drop_theirs(&dev, account, None)?;
            dev.sync()?;
        }
        folder::remove_own(top, KEY)?;
        folder::remove_own(top, MARK)?;
        Ok(Found::Removed)
    }

    /// The slot of an account that was demoted or erased, at that change: by
    /// its name alone, whatever else cannot be read.
    pub fn drop_account(&self, account: &str) -> Res<()> {
        let _l = lock();
        let Some(look) = self.look()? else { return Ok(()) };
        if tokens(&look.header()?).iter().any(|(_, of, _)| of == account) {
            let dev = self.change()?;
            drop_theirs(&dev, account, None)?;
            dev.sync()?;
        }
        Ok(())
    }

    /// Every slot named for accounts that are gone or no administrator goes. One
    /// with no name stays: a cut can leave an administrator's working key so,
    /// and their next sign-in names it. `holders` is read under the header's
    /// lock. Returns how many went.
    pub fn sweep(&self, holders: impl FnOnce() -> Res<Vec<String>>) -> Res<usize> {
        let _l = lock();
        let Some(look) = self.look()? else { return Ok(0) };
        let holders = holders()?;
        let all = tokens(&look.header()?);
        let gone: Vec<u32> = look
            .active_slots()?
            .into_iter()
            .filter(|slot| SLOTS.contains(slot))
            .filter(|slot| {
                let mut on = all.iter().filter(|(_, _, s)| *s == Some(*slot)).peekable();
                on.peek().is_some() && on.all(|(_, of, _)| !holders.contains(of))
            })
            .collect();
        let stale = |(_, of, slot): &(u32, String, Option<u32>)| slot.is_none() || !holders.contains(of);
        if gone.is_empty() && !all.iter().any(stale) {
            return Ok(0);
        }
        let dev = self.change()?;
        for &slot in &gone {
            destroy(&dev, slot)?;
        }
        for token in tokens(&dev.header()?).iter().filter(|t| stale(t)) {
            dev.set_token(Some(token.0), None)?;
        }
        dev.sync()?;
        Ok(gone.len())
    }
}

/// The keeper's key to the area, from machine-secret through a pipe, into memory
/// that is not swapped and is wiped.
pub fn keeper_key() -> Res<SecretMemory> {
    key_from(Command::new(KEEPER).args(["key", "machine-area"]), KEEPER_WAIT)
}

/// The 32 bytes that `command` writes, it and its answer within `wait`.
fn key_from(command: &mut Command, wait: Duration) -> Res<SecretMemory> {
    let failed = |what: &str| format!("the machine's keeper: {what}");
    let end = Instant::now() + wait;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .process_group(0)
        .spawn()
        .map_err(|e| failed(&e.to_string()))?;
    let read = (|| -> Res<SecretMemory> {
        let out = child.stdout.take().ok_or_else(|| failed("no pipe"))?;
        let mut out = std::fs::File::from(OwnedFd::from(out));
        // SAFETY: a flag of an open descriptor.
        if unsafe { libc::fcntl(out.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK) } < 0 {
            return Err(failed("its pipe"));
        }
        let mut buf = memory(LEN + 1)?;
        let mut n = 0;
        while n <= LEN {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(failed("no answer in time"));
            }
            let mut p = libc::pollfd { fd: out.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            // SAFETY: one pollfd of an open descriptor.
            if unsafe { libc::poll(&mut p, 1, left.as_millis() as libc::c_int) } < 0 {
                let e = std::io::Error::last_os_error();
                if e.kind() != std::io::ErrorKind::Interrupted {
                    return Err(failed(&e.to_string()));
                }
                continue;
            }
            match out.read(&mut buf[n..]) {
                Ok(0) => break,
                Ok(more) => n += more,
                Err(e) if matches!(e.kind(), std::io::ErrorKind::Interrupted | std::io::ErrorKind::WouldBlock) => {}
                Err(e) => return Err(failed(&e.to_string())),
            }
        }
        if n != LEN {
            return Err(failed("no key"));
        }
        let mut key = memory(LEN)?;
        key.copy_from_slice(&buf[..LEN]);
        loop {
            match child.try_wait().map_err(|e| failed(&e.to_string()))? {
                Some(status) if status.success() => return Ok(key),
                Some(_) => return Err(failed("it failed")),
                None if Instant::now() < end => std::thread::sleep(Duration::from_millis(10)),
                None => return Err(failed("it did not end in time")),
            }
        }
    })();
    if read.is_err() && !matches!(child.try_wait(), Ok(Some(_))) {
        // It and what it started.
        // SAFETY: the group made at its spawn, its leader not yet waited for.
        unsafe { libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL) };
        let _ = child.wait();
    }
    read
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
    const SHAPE: &str = "the area's header is not one that we make";
    const NOT_THIS: &str = "the key in this folder does not open this area";
    let key = folder_key(top).map_err(|_| "the folder's key cannot be read")?.ok_or("this folder has no key to the area")?;
    let file = image(image_path, false)?.ok_or("there is no machine area on this disk")?;
    let look = copy_of_header(&file).and_then(Device::open_area).map_err(|_| SHAPE)?;
    let slot = slot_of(&look, &key).map_err(|_| "the area's header cannot be tried")?.ok_or(NOT_THIS)?;
    let Some(name) = name else { return Ok(()) };
    if crate::dm::names().map_err(|_| "the kernel's mappings cannot be listed")?.iter().any(|n| n == name) {
        return Err("the area is open already");
    }
    let file = image(image_path, true)?.ok_or("there is no machine area on this disk")?;
    let dev = Device::open_area(file).map_err(|_| SHAPE)?;
    if !dev.header().is_ok_and(|h| luks::is_random_key_slot(&h, slot)) {
        return Err(SHAPE);
    }
    let vk = dev.volume_key(slot, &key).map_err(|_| NOT_THIS)?;
    dev.activate_with_key(name, &vk).map_err(|_| "the kernel would not open the area")
}

pub fn main(args: &[OsString]) -> i32 {
    let check = args.iter().any(|a| a == "--check");
    let rest: Vec<&OsString> = args.iter().filter(|a| *a != "--check").collect();
    let (Some(top), true) = (rest.first(), rest.len() <= 2) else {
        rouge_peer::log!("{USAGE}");
        return 2;
    };
    let image = rest.get(1).map_or(Path::new(IMAGE), Path::new);
    // SAFETY: plain calls with values of our own: no core dump of a process that
    // holds a key, and an end to what a header from a disk can cost.
    let kept = unsafe {
        libc::alarm(TOOL_SECONDS);
        libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) == 0
            && libc::setrlimit(libc::RLIMIT_AS, &libc::rlimit { rlim_cur: TOOL_MEMORY, rlim_max: TOOL_MEMORY }) == 0
    };
    if !kept {
        rouge_peer::log!("the limits of this process cannot be set");
        return 1;
    }
    // libcryptsetup says nothing of its own: it could name what it read.
    luks::quiet();
    match open_with(Path::new(top), image, (!check).then_some(MAPPING)) {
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
pub(crate) mod tests {
    use super::*;
    use crate::record::sample;
    use std::path::PathBuf;

    const KEEPERS: [u8; LEN] = [9; LEN];
    const AREA_KEY: [u8; LEN] = [5; LEN];

    pub(crate) struct Bed {
        dir: PathBuf,
        pub(crate) image: PathBuf,
    }

    pub(crate) fn keeper() -> Res<SecretMemory> {
        let mut k = memory(LEN)?;
        k.copy_from_slice(&KEEPERS);
        Ok(k)
    }

    /// An area as the unit's script makes it, or None without cryptsetup.
    pub(crate) fn bed(tag: &str) -> Option<Bed> {
        bed_with(tag, "64k")
    }

    /// The same with `header` of metadata: 16k is what earlier releases made.
    fn bed_with(tag: &str, header: &str) -> Option<Bed> {
        let dir = crate::store::temp_dir(tag);
        let image = dir.join("machine.area");
        std::fs::File::create(&image).unwrap().set_len(128 << 20).unwrap();
        let made = Command::new("cryptsetup")
            .args(["luksFormat", "--type", "luks2", "-q", "--batch-mode", "--key-file", "-", "--keyfile-size", "32", "--key-slot", "1",
                   "--pbkdf", "pbkdf2", "--pbkdf-force-iterations", "1000", "--luks2-metadata-size", header, "--label", "rouge-machine"])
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
        pub(crate) fn folder(&self, name: &str) -> PathBuf {
            let top = self.dir.join(name);
            std::fs::create_dir_all(&top).unwrap();
            top
        }

        pub(crate) fn upkeep(&self, top: &Path, rec: &Record) -> Found {
            Way { image: &self.image, keeper: &keeper }.upkeep(top, rec, &AREA_KEY).unwrap()
        }

        fn sweep(&self, holders: &[&Record]) -> usize {
            Way { image: &self.image, keeper: &keeper }.sweep(|| Ok(holders.iter().map(|r| r.luks_uuid.clone()).collect())).unwrap()
        }

        fn dev(&self) -> Device {
            Device::open_area(image(&self.image, true).unwrap().unwrap()).unwrap()
        }

        /// Our slots in use and whose each is.
        pub(crate) fn slots(&self) -> Vec<(u32, String)> {
            let dev = self.dev();
            let all = tokens(&dev.header().unwrap());
            dev.active_slots().unwrap().into_iter().filter(|s| SLOTS.contains(s))
                .map(|s| (s, all.iter().find(|t| t.2 == Some(s)).map_or(String::new(), |t| t.1.clone()))).collect()
        }

        fn opens(&self, top: &Path) -> Result<(), &'static str> {
            open_with(top, &self.image, None)
        }

        /// The upkeep with a keeper that gives nothing.
        fn upkeep_no_keeper(&self, top: &Path, rec: &Record) -> Res<Found> {
            let broken = || Err("no keeper".to_string());
            Way { image: &self.image, keeper: &broken }.upkeep(top, rec, &AREA_KEY)
        }
    }

    /// An ID as long as a real one.
    fn id(name: &str) -> String {
        format!("00000000-0000-4000-8000-{name:0>12}")
    }

    fn admin(name: &str) -> Record {
        Record { admin: true, luks_uuid: id(name), ..sample(name) }
    }

    fn file(top: &Path, name: &str) -> Option<Vec<u8>> {
        std::fs::read(top.join("rouge").join(name)).ok()
    }

    #[test]
    fn an_administrator_gets_a_key_and_a_slot_that_says_whose_and_loses_both() {
        let Some(b) = bed("way-add") else { return };
        let (ann, top) = (admin("ann"), b.folder("ann"));
        assert_eq!(b.upkeep(&top, &ann), Found::Added);
        assert_eq!(b.slots(), [(8, id("ann"))]);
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
        // The service starts before they sign in again: the slot stays.
        assert_eq!(b.sweep(&[&ann]), 0);
        assert_eq!(b.upkeep_no_keeper(&top, &ann), Ok(Found::Opens));
        assert_eq!(b.slots(), [(8, id("ann"))]);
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
    fn the_sweep_takes_the_slots_of_others_and_no_unnamed_one() {
        let Some(b) = bed("way-sweep") else { return };
        let (ann, ben) = (admin("ann"), admin("ben"));
        assert_eq!(b.upkeep(&b.folder("ann"), &ann), Found::Added);
        assert_eq!(b.upkeep(&b.folder("ben"), &ben), Found::Added);
        // A slot of another use, below ours.
        let dev = b.dev();
        let vk = dev.volume_key(1, &KEEPERS).unwrap();
        dev.add_slot(3, vk.bytes(), b"a later use", Kdf::Recovery).unwrap();
        // One of ours with no token, as a cut leaves it: it stays.
        dev.add_slot(20, vk.bytes(), b"cut", Kdf::Recovery).unwrap();
        drop(dev);
        assert_eq!(b.sweep(&[&ann, &ben]), 0);
        assert_eq!(b.slots().len(), 3);
        assert_eq!(b.sweep(&[&ann]), 1);
        assert_eq!(b.slots(), [(8, id("ann")), (20, String::new())]);
        assert_eq!(b.dev().active_slots().unwrap(), [1, 3, 8, 20]);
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

    /// The chip's states of the second piece: slots 2 to 7 with a token of
    /// half a kilobyte each.
    fn chip_states(b: &Bed) {
        let dev = b.dev();
        let vk = dev.volume_key(1, &KEEPERS).unwrap();
        for slot in 2..8u32 {
            dev.add_slot(slot, vk.bytes(), b"a chip's state", Kdf::Recovery).unwrap();
            let t = json!({"type": "rouge-chip", "keyslots": [slot.to_string()], "state": "x".repeat(512)});
            dev.set_token(None, Some(&t.to_string())).unwrap();
        }
    }

    fn everyone(b: &Bed, many: usize) -> Vec<(Record, PathBuf)> {
        SLOTS.take(many).map(|n| (admin(&format!("a{n}")), b.folder(&format!("a{n}")))).collect()
    }

    #[test]
    fn every_slot_used_up_is_said_and_the_chip_still_fits() {
        for (tag, header, many) in [("way-full", "64k", SLOTS.len()), ("way-full-old", "16k", SLOTS_IN_A_SMALL_HEADER)] {
            let Some(b) = bed_with(tag, header) else { return };
            let people = everyone(&b, many);
            for (rec, top) in &people {
                assert_eq!(b.upkeep(top, rec), Found::Added, "{header}: {}", rec.user_name);
            }
            let (one_more, top) = (admin("late"), b.folder("late"));
            assert_eq!(b.upkeep(&top, &one_more), Found::NoRoom, "{header}");
            assert_eq!(b.slots().len(), many, "{header}");
            assert_eq!(b.opens(&people[0].1), Ok(()));
            assert_eq!(b.opens(&people[many - 1].1), Ok(()));
            chip_states(&b);
        }
    }

    #[test]
    fn a_header_with_no_room_left_takes_the_new_slot_back() {
        let Some(b) = bed_with("way-nospace", "16k") else { return };
        // Text of another use, up to where a slot still fits and its name does
        // not, and then some less.
        let filler = |n: usize| json!({"type": "rouge-other", "keyslots": [], "x": "x".repeat(n)}).to_string();
        let mut seen = 0;
        for size in (10_900..12_000).step_by(100) {
            let dev = b.dev();
            if dev.set_token(Some(20), Some(&filler(size))).is_err() {
                break;
            }
            drop(dev);
            let top = b.folder(&format!("ann{size}"));
            let found = b.upkeep(&top, &admin("ann"));
            if found == Found::NoRoom {
                seen += 1;
                assert_eq!(b.slots(), [], "{size}");
            } else {
                assert_eq!(b.upkeep(&top, &Record { admin: false, ..admin("ann") }), Found::Removed, "{size}");
            }
        }
        assert!(seen > 0, "the header was never full");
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

    #[test]
    fn a_slot_goes_only_once_its_replacement_is_there() {
        let Some(b) = bed("way-replace") else { return };
        let (ann, top) = (admin("ann"), b.folder("ann"));
        assert_eq!(b.upkeep(&top, &ann), Found::Added);
        let old = file(&top, KEY).unwrap();
        folder::remove_own(&top, KEY).unwrap();
        assert!(b.upkeep_no_keeper(&top, &ann).is_err());
        assert_eq!(b.slots(), [(8, id("ann"))]);
        assert_eq!(b.dev().opens(Some(8), &old).unwrap(), Some(8));
        assert_eq!(b.upkeep(&top, &ann), Found::Added);
        assert_eq!(b.slots(), [(9, id("ann"))]);
    }

    #[test]
    fn without_the_mark_nothing_in_the_area_is_changed() {
        let Some(b) = bed("way-mark") else { return };
        let (ann, top) = (admin("ann"), b.folder("ann"));
        std::fs::create_dir_all(top.join("rouge/.area.mark.tmp")).unwrap();
        let before = std::fs::read(&b.image).unwrap();
        assert!(Way { image: &b.image, keeper: &keeper }.upkeep(&top, &ann, &AREA_KEY).is_err());
        assert!(std::fs::read(&b.image).unwrap() == before, "the area was written");
    }

    #[test]
    fn a_failed_write_leaves_no_copy_of_a_key() {
        let Some(b) = bed("way-tmp") else { return };
        let top = b.folder("ann");
        std::fs::create_dir_all(top.join("rouge/area.key/in-the-way")).unwrap();
        assert!(folder::write_own(&top, KEY, &[1; LEN]).is_err());
        assert!(!top.join("rouge/.area.key.tmp").exists());
    }

    #[test]
    fn looking_writes_nothing_even_where_the_library_would_repair() {
        let (Some(b), Some(other)) = (bed("way-look"), bed("way-look-other")) else { return };
        let (ann, top) = (admin("ann"), b.folder("ann"));
        assert_eq!(b.upkeep(&top, &ann), Found::Added);
        // The second copy of the header damaged, which a load puts right.
        for image in [&b.image, &other.image] {
            let f = std::fs::OpenOptions::new().write(true).open(image).unwrap();
            f.write_all_at(&[0x5a; 64], (64 << 10) + 4096).unwrap();
        }
        let (mine, theirs) = (std::fs::read(&b.image).unwrap(), std::fs::read(&other.image).unwrap());
        assert_eq!(b.opens(&top), Ok(()));
        assert!(std::fs::read(&b.image).unwrap() == mine, "--check wrote");
        let way = Way { image: &other.image, keeper: &keeper };
        assert_eq!(way.upkeep(&top, &ann, &[6; LEN]), Ok(Found::DoesNotOpen));
        assert_eq!(other.opens(&top), Err("the key in this folder does not open this area"));
        assert!(std::fs::read(&other.image).unwrap() == theirs, "another area was written");
    }

    #[test]
    fn a_demotion_takes_the_slot_by_its_name_alone() {
        let Some(b) = bed("way-drop") else { return };
        let (ann, ben) = (admin("ann"), admin("ben"));
        assert_eq!(b.upkeep(&b.folder("ann"), &ann), Found::Added);
        assert_eq!(b.upkeep(&b.folder("ben"), &ben), Found::Added);
        Way { image: &b.image, keeper: &keeper }.drop_account(&ann.luks_uuid).unwrap();
        assert_eq!(b.slots(), [(9, id("ben"))]);
        assert_eq!(tokens(&b.dev().header().unwrap()).len(), 1);
    }

    #[test]
    fn a_name_of_somebody_else_on_a_slot_goes() {
        let Some(b) = bed("way-foreign") else { return };
        let (ann, top) = (admin("ann"), b.folder("ann"));
        assert_eq!(b.upkeep(&top, &ann), Found::Added);
        let t = json!({"type": TOKEN, "keyslots": ["8"], "account": id("ben")});
        b.dev().set_token(None, Some(&t.to_string())).unwrap();
        // Shared names lose no slot.
        assert_eq!(b.sweep(&[&ann]), 0);
        b.dev().set_token(None, Some(&t.to_string())).unwrap();
        assert_eq!(b.upkeep(&top, &ann), Found::Opens);
        let named: Vec<String> = tokens(&b.dev().header().unwrap()).into_iter().map(|t| t.1).collect();
        assert_eq!(named, [id("ann")]);
    }

    #[test]
    fn a_slot_that_cannot_be_tried_does_not_end_the_search() {
        let broken = |s: u32| if s == 8 { Err("I/O".to_string()) } else { Ok(s == 9) };
        assert_eq!(first_opening(8..12, broken), Ok(Some(9)));
        // Nothing else opens: not known, never "none".
        assert_eq!(first_opening(8..9, broken), Err("I/O".to_string()));
        assert_eq!(first_opening(10..12, broken), Ok(None));
    }

    /// Those with nothing to do with the area wait for nobody, and nobody
    /// waits while the keeper is asked.
    #[test]
    fn the_header_is_not_held_while_waiting() {
        let Some(b) = bed("way-wait") else { return };
        let (ben, ben_top) = (admin("ben"), b.folder("ben"));
        assert_eq!(b.upkeep(&ben_top, &ben), Found::Added);
        let soon = |top: &Path, rec: &Record| {
            let (tell, told) = std::sync::mpsc::channel();
            let (image, top, rec) = (b.image.clone(), top.to_path_buf(), rec.clone());
            std::thread::spawn(move || tell.send(Way { image: &image, keeper: &keeper }.upkeep(&top, &rec, &AREA_KEY)));
            told.recv_timeout(Duration::from_secs(20))
        };
        let asked = || {
            assert_eq!(soon(&ben_top, &ben), Ok(Ok(Found::Opens)), "waited for the keeper's caller");
            keeper()
        };
        let (ann, top) = (admin("ann"), b.folder("ann"));
        assert_eq!(Way { image: &b.image, keeper: &asked }.upkeep(&top, &ann, &AREA_KEY), Ok(Found::Added));
        let held = lock();
        let nobody = Record { admin: false, ..admin("cat") };
        assert_eq!(soon(&b.folder("cat"), &nobody), Ok(Ok(Found::Nothing)));
        drop(held);
    }

    #[test]
    fn the_keeper_has_one_deadline_for_all_of_it() {
        let run = |script: &str, wait: u64| {
            let from = Instant::now();
            let r = key_from(Command::new("sh").args(["-c", script]), Duration::from_secs(wait));
            (r.map(|k| k.len()), from.elapsed())
        };
        assert_eq!(run("head -c 32 /dev/zero", 10).0, Ok(LEN));
        // The key given, and then it does not end.
        let (r, took) = run("head -c 32 /dev/zero; exec >&-; exec sleep 30", 1);
        assert!(r.is_err() && took < Duration::from_secs(10), "{r:?} {took:?}");
        // Something it started holds the pipe.
        let (r, took) = run("sleep 30 & wait", 1);
        assert!(r.is_err() && took < Duration::from_secs(10), "{r:?} {took:?}");
        // A signal in the middle of the wait.
        extern "C" fn nothing(_: libc::c_int) {}
        // SAFETY: a handler that does nothing, without SA_RESTART.
        unsafe {
            let mut a: libc::sigaction = std::mem::zeroed();
            a.sa_sigaction = nothing as extern "C" fn(libc::c_int) as usize;
            assert_eq!(libc::sigaction(libc::SIGUSR2, &a, std::ptr::null_mut()), 0);
        }
        // SAFETY: the calling thread, which outlives the one that signals it.
        let me = unsafe { libc::pthread_self() };
        let signal = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            unsafe { libc::pthread_kill(me, libc::SIGUSR2) }
        });
        let (r, took) = run("exec sleep 30", 1);
        signal.join().unwrap();
        assert!(r.is_err() && took < Duration::from_secs(10), "{r:?} {took:?}");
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
        // A digest that the library would read as a shorter one.
        let mut short = hdr.clone();
        *short.pointer_mut("/digests/0/digest").unwrap() = json!(format!("{}{}=", "A".repeat(27), "\n".repeat(16)));
        assert!(!luks::is_random_key_slot(&short, 8));
        // Flags stored in the header, which an opening would apply.
        assert_eq!(luks::check_area_header(&hdr), Ok(()));
        let mut flagged = hdr.clone();
        flagged["config"]["flags"] = json!(["allow-discards"]);
        assert!(luks::check_area_header(&flagged).is_err());
        // A link on the way to the image.
        let through = b.dir.join("through");
        std::os::unix::fs::symlink(&b.dir, &through).unwrap();
        assert_eq!(open_with(&top, &through.join("machine.area"), None), Err("the area's image cannot be opened"));
        // Not a header of ours at all, and a link in the image's place.
        let other = b.dir.join("zeros");
        std::fs::File::create(&other).unwrap().set_len(32 << 20).unwrap();
        assert_eq!(Way { image: &other, keeper: &keeper }.upkeep(&top, &ann, &AREA_KEY).unwrap(), Found::DoesNotOpen);
        assert_eq!(open_with(&top, &other, None), Err("the area's header is not one that we make"));
        assert_eq!(open_with(&top, &b.dir.join("none"), None), Err("there is no machine area on this disk"));
        let link = b.dir.join("link");
        std::os::unix::fs::symlink(&b.image, &link).unwrap();
        assert_eq!(open_with(&top, &link, None), Err("the area's image is not a file as we make it"));
    }
}
