// SPDX-License-Identifier: MIT
//! The two things that the program does. Whatever it has begun when it ends is either nothing,
//! an empty folder, or a view that is on the kernel's list.

use std::io::{self, ErrorKind};
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use crate::ask::{Answer, Ask, No};
use crate::look::{Mounted, Open, Owners, Places};
use crate::people::{People, Person};
use crate::sys;

/// What has just been done. The tests change the world there, or end the process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Looked,
    Cloned,
    Folder,
    LookedAgain,
    Put,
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

/// Is this the name of a view's folder, of whichever volume? What udisks makes has none such.
fn is_view(name: &str) -> bool {
    let is_number = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    name.rsplit_once("-v").is_some_and(|(volume, number)| is_number(number) && volume.contains("-p"))
}

/// The person's own folder, root's as udisks makes it. What calls that ended early have left
/// in it goes: the kernel takes no folder away that has something in it or a mount on it.
fn home(places: &Places, media: BorrowedFd<'_>, person: &Person) -> io::Result<OwnedFd> {
    match sys::make(media, &person.name, 0o700) {
        Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(e),
        _ => {}
    }
    let home = sys::folder(media, &person.name, true)?;
    sys::let_in(home.as_fd(), person.uid)?;
    for entry in std::fs::read_dir(places.media.join(&person.name))? {
        if let Some(name) = entry?.file_name().to_str().filter(|n| is_view(n)) {
            let _ = sys::remove(home.as_fd(), name);
        }
    }
    Ok(home)
}

/// The mount that is on the list, and no other one that is in its folder by now.
fn top(media: BorrowedFd<'_>, open: &Open) -> Result<OwnedFd, End> {
    let folder = sys::folder(media, &format!("{}/{}", open.person, open.folder), false).map_err(|_| No::Changed)?;
    match sys::mount_of(folder.as_fd()) {
        Ok(id) if id == open.id => Ok(folder),
        Ok(_) => Err(No::Changed.into()),
        Err(e) => Err(at("which mount it is")(e)),
    }
}

pub fn make(places: &Places, people: &impl People, ask: &Ask, step: &mut dyn FnMut(Step)) -> Answer {
    answer(try_make(places, people, ask, step))
}

fn try_make(places: &Places, people: &impl People, ask: &Ask, step: &mut dyn FnMut(Step)) -> Result<Answer, End> {
    let _lock = sys::lock(&places.lock).map_err(at("the lock"))?;
    let (all, person) = places.look(people, ask)?;
    let open = all.first().ok_or(No::Closed)?;
    step(Step::Looked);
    let media = sys::top(&places.media).map_err(at("the folder for media"))?;
    let first = top(media.as_fd(), open)?;
    let owners = match open.owners {
        // (Ann again, from Bob's: as it was for Ann at first.)
        Owners::One { uid, gid } if (uid, gid) == (person.uid, person.gid) => None,
        Owners::One { uid, gid } => Some(sys::owners((uid, person.uid), (gid, person.gid)).map_err(at("whose the files are"))?),
        Owners::Disk => None,
    };
    let view = sys::second(first.as_fd(), owners.as_ref()).map_err(at("a second mount"))?;
    drop((first, owners));
    step(Step::Cloned);
    let home = home(places, media.as_fd(), &person).map_err(at("the person's folder"))?;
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
    let (all, still) = places.look(people, ask)?;
    if !all.contains(open) || still != *person {
        return Err(No::Changed.into());
    }
    step(Step::LookedAgain);
    sys::put(view.as_fd(), folder.as_fd()).map_err(at("putting it into the folder"))?;
    step(Step::Put);
    Ok(Answer::Done)
}

pub fn take_away(places: &Places, people: &impl People, ask: &Ask, step: &mut dyn FnMut(Step)) -> Answer {
    answer(try_take_away(places, people, ask, step))
}

fn try_take_away(places: &Places, people: &impl People, ask: &Ask, step: &mut dyn FnMut(Step)) -> Result<Answer, End> {
    let person = people.person(ask.person).ok_or(No::Person)?;
    // One that is being made is there first: whoever asked may have given that call up. Not while
    // it is taken away, which can take long.
    drop(sys::lock(&places.lock).map_err(at("the lock"))?);
    let name = ask.folder(&places.boot);
    let path = format!("{}/{}/{name}", places.media.display(), person.name);
    let find = || -> Result<Option<Mounted>, End> {
        let all = places.mounts().map_err(at("the list of mounts"))?;
        Ok(all.into_iter().find(|m| m.folder == path))
    };
    if let Some(view) = find()? {
        match sys::take_away(&path, false) {
            Err(e) if e.raw_os_error() == Some(libc::EBUSY) => {
                if !places.is_gone(ask.disk, &view) {
                    return Ok(Answer::Busy);
                }
                sys::take_away(&path, true).map_err(at("taking it off the list"))?;
            }
            // Somebody else was faster, if it is not on the list any more.
            _ => {}
        }
        if find()?.is_some() {
            return Err(at("taking it away")(ErrorKind::Other.into()));
        }
    }
    step(Step::TakenAway);
    let media = sys::top(&places.media).map_err(at("the folder for media"))?;
    if let Ok(home) = sys::folder(media.as_fd(), &person.name, false) {
        let _ = sys::remove(home.as_fd(), &name);
    }
    Ok(Answer::Done)
}
