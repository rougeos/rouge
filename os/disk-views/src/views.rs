// SPDX-License-Identifier: GPL-3.0-only
//! The two things that the program does. Whatever it has begun when it ends is either nothing,
//! an empty folder, or a view that is on the kernel's list.

use std::io::{self, ErrorKind};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use crate::ask::{Answer, Ask, No};
use crate::look::{Mounted, Open, Owners, Places};
use crate::people::{People, Person, is_name};
use crate::sys;

/// What has just been done. The tests change the world there, or end the process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Looked,
    /// Nobody else does anything with this volume from here on.
    Locked,
    Cloned,
    Folder,
    LookedAgain,
    Put,
    /// The view was what is on top in its folder, a moment ago.
    OnTop,
    TakenAway,
}

/// Why it goes no further.
enum End {
    No(No),
    Error(&'static str, io::Error),
}

impl From<No> for End {
    fn from(no: No) -> End {
        End::No(no)
    }
}

/// Says at what it went wrong.
fn at(what: &'static str) -> impl FnOnce(io::Error) -> End {
    move |e| End::Error(what, e)
}

fn answer(end: Result<Answer, End>) -> Answer {
    match end {
        Ok(answer) => answer,
        Err(End::No(no)) => Answer::Refused(no),
        Err(End::Error(what, e)) => {
            rouge_peer::log!("rouge-disk-views: {what}: {e}");
            Answer::Failed
        }
    }
}

/// The person's own folder, root's as udisks makes it. What calls for this volume that ended early
/// have left in it goes: the kernel takes no folder away that has something in it or a mount on it.
fn home(places: &Places, media: BorrowedFd<'_>, person: &Person, ask: &Ask) -> io::Result<OwnedFd> {
    match sys::make(media, &person.name, 0o700) {
        Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(e),
        _ => {}
    }
    let home = sys::folder(media, &person.name, true)?;
    sys::let_in(home.as_fd(), person.uid)?;
    let begins = ask.volume(&places.boot) + "v";
    for entry in std::fs::read_dir(places.media.join(&person.name))? {
        if let Some(name) = entry?.file_name().to_str().filter(|n| n.starts_with(&begins)) {
            let _ = sys::remove(home.as_fd(), name);
        }
    }
    Ok(home)
}

/// The mount that has this number, if it is what its folder leads to. A person's own program can
/// have put another one over it, whose file system answers when it wants to, or never.
fn top(media: BorrowedFd<'_>, folder: &str, id: u64) -> Option<OwnedFd> {
    sys::folder(media, folder, false).ok().filter(|f| sys::mount_of(f.as_fd()).is_ok_and(|of| of == id))
}

pub fn make(places: &Places, people: &impl People, ask: (&Ask, u32), step: &mut dyn FnMut(Step)) -> Answer {
    answer(try_make(places, people, ask, step))
}

fn try_make(places: &Places, people: &impl People, (ask, person): (&Ask, u32), step: &mut dyn FnMut(Step)) -> Result<Answer, End> {
    // What this says no to does not wait for anybody.
    places.look(people, (ask, person))?;
    step(Step::Looked);
    let _lock = sys::lock(&places.lock(ask)).map_err(at("the lock"))?;
    // That can have taken long, and all goes by how things are now. (`put` looks once more.)
    let (all, person) = places.look(people, (ask, person))?;
    step(Step::Locked);
    let media = sys::top(&places.media).map_err(at("the folder for media"))?;
    // Whichever can be reached: they are all of the same volume.
    let (open, first) = all.iter().find_map(|o| Some((o, top(media.as_fd(), &format!("{}/{}", o.person, o.folder), o.id)?))).ok_or(No::Changed)?;
    let owners = match open.owners {
        // (Ann again, from Bob's: as it was for Ann at first.)
        Owners::One { uid, gid } if (uid, gid) == (person.uid, person.gid) => None,
        Owners::One { uid, gid } => Some(sys::owners((uid, person.uid), (gid, person.gid)).map_err(at("whose the files are"))?),
        Owners::Disk => None,
    };
    let view = sys::second(first.as_fd(), owners.as_ref()).map_err(at("a second mount"))?;
    drop((first, owners));
    step(Step::Cloned);
    let home = home(places, media.as_fd(), &person, ask).map_err(at("the person's folder"))?;
    let name = ask.folder(&places.boot);
    match sys::make(home.as_fd(), &name, 0o700) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => return Err(No::Folder.into()),
        end => end.map_err(at("the new folder"))?,
    }
    step(Step::Folder);
    let end = put(places, people, ask, (open, &person), (view, home.as_fd(), &name), step);
    if end.is_err() {
        let _ = sys::remove(home.as_fd(), &name);
    }
    end
}

/// Into its folder, if everything still is as it was at the first look.
fn put(
    places: &Places,
    people: &impl People,
    ask: &Ask,
    (open, person): (&Open, &Person),
    (view, home, name): (OwnedFd, BorrowedFd<'_>, &str),
    step: &mut dyn FnMut(Step),
) -> Result<Answer, End> {
    let folder = sys::folder(home, name, false).map_err(at("the new folder"))?;
    let (all, still) = places.look(people, (ask, person.uid))?;
    if !all.contains(open) || still != *person {
        return Err(No::Changed.into());
    }
    step(Step::LookedAgain);
    sys::put(view.as_fd(), folder.as_fd()).map_err(at("putting it into the folder"))?;
    step(Step::Put);
    Ok(Answer::Done)
}

/// The caller of a writing out, round by round.
pub trait Rounds {
    /// A round is about to begin: whether the caller has taken note of that. False: it has said
    /// everything, and nothing more is written out.
    fn begin(&mut self) -> bool;
    /// The round has ended well. Then the wait for the next one: whether the caller has had
    /// enough by the end of it.
    fn ended(&mut self) -> bool;
}

/// Writes out what is written to the volume, round after round, the first at once. The volume is
/// held only while a round is under way, so nothing else is kept from closing it in between; and
/// each time it is looked at anew. With nothing written, nothing is written. Each round is told
/// to the caller before it begins: a writing that failed is said by the kernel once, so whoever
/// asked has to know that it may have been said.
pub fn write_out(places: &Places, people: &impl People, ask: &Ask, rounds: &mut dyn Rounds) -> Answer {
    // The top folder of the volume in the first mount through which it can be reached.
    let reach = || -> Result<OwnedFd, End> {
        let all = places.kept_written(ask)?;
        let media = sys::top(&places.media).map_err(at("the folder for media"))?;
        let mut why = No::Changed;
        let folder = all.iter().find_map(|o| {
            let top = top(media.as_fd(), &format!("{}/{}", o.person, o.folder), o.id)?;
            let Some(uid) = people.number(&o.person) else {
                why = No::Person;
                return None;
            };
            // Not an error of the volume, if it cannot be opened: then nothing was asked of it.
            sys::folder_as(top.as_fd(), uid)
                .inspect_err(|e| {
                    rouge_peer::log!("rouge-disk-views: opening the volume: {e}");
                    why = No::NotKnown;
                })
                .ok()
        });
        folder.ok_or(why.into())
    };
    loop {
        let folder = match reach() {
            Ok(folder) => folder,
            Err(end) => return answer(Err(end)),
        };
        if !rounds.begin() {
            return Answer::Done;
        }
        if let Err(e) = sys::write_out(folder.as_fd()) {
            return answer(Err(at("writing it out")(e)));
        }
        drop(folder);
        if rounds.ended() {
            return Answer::Done;
        }
    }
}

pub fn take_away(places: &Places, ask: &Ask, step: &mut dyn FnMut(Step)) -> Answer {
    answer(try_take_away(places, ask, step))
}

fn try_take_away(places: &Places, ask: &Ask, step: &mut dyn FnMut(Step)) -> Result<Answer, End> {
    // One that is being made is there first: whoever asked may have given that call up. And one that
    // is being taken away is written out first.
    let _lock = sys::lock(&places.lock(ask)).map_err(at("the lock"))?;
    step(Step::Locked);
    let media = sys::top(&places.media).map_err(at("the folder for media"))?;
    let (name, all) = (ask.folder(&places.boot), format!("{}/", places.media.display()));
    // `bob/0123abcd-41-p1-v7`, whoever it is that is Bob.
    let below = |m: &Mounted| m.folder.strip_prefix(&all).filter(|f| f.split_once('/').is_some_and(|(person, n)| is_name(person) && n == name)).map(str::to_owned);
    // The first one: whatever else is there is over it, and that can be a thousand.
    let find = || -> io::Result<Option<(Mounted, String)>> {
        for mount in places.mounts()? {
            let mount = mount?;
            if let Some(folder) = below(&mount) {
                return Ok(Some((mount, folder)));
            }
        }
        Ok(None)
    };
    if let Some((view, folder)) = find().map_err(|_| No::NotKnown)? {
        // The kernel takes what is on top, so that has to be the view.
        let mut take_away = |is_at_once| {
            // (Closed again here: whatever has it open holds it.)
            if top(media.as_fd(), &folder, view.id).is_none() {
                return Err(io::Error::from_raw_os_error(libc::EBUSY));
            }
            step(Step::OnTop);
            sys::take_away(&view.folder, is_at_once)
        };
        let is_busy = |e: &io::Error| e.raw_os_error() == Some(libc::EBUSY);
        let end = match take_away(false) {
            Err(e) if is_busy(&e) && places.is_gone(ask.disk, &view) => take_away(true),
            end => end,
        };
        // If it is not on the list any more, somebody else was faster.
        if find().map_err(|_| No::NotKnown)?.is_some() {
            return match end {
                Err(e) if !is_busy(&e) => Err(at("taking it away")(e)),
                Err(_) => Ok(Answer::Busy),
                // The kernel has no `umount` of a certain mount. Nobody but the person gets into the
                // folder, so it was put there by a program of their own.
                Ok(()) => {
                    rouge_peer::log!("rouge-disk-views: something was put over the view at that moment, and went in its place");
                    Ok(Answer::Busy)
                }
            };
        }
    }
    step(Step::TakenAway);
    for person in std::fs::read_dir(&places.media).map_err(at("the folder for media"))?.filter_map(|e| e.ok()?.file_name().into_string().ok()) {
        if let Ok(home) = sys::folder(media.as_fd(), &person, false) {
            let _ = sys::remove(home.as_fd(), &name);
        }
    }
    Ok(Answer::Done)
}
