// SPDX-License-Identifier: MIT
//! What one person's file says: which disks they find in it, and the number
//! beside each name, which tells two of the same name apart.

use crate::base::{Content, People, Person};
use crate::disks::Disk;
use crate::messages::{self, Ejected, Kind, Label, Name, Rest, State, Vanished, VolumeState};

/// The entries that each of the two lists keeps.
const KEPT_MAX: usize = 20;

/// One person's file, as it was written last.
pub struct File {
    pub state: State,
    /// It is there, and says all of this.
    pub is_written: bool,
}

/// By what two entries count as the same.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Key {
    Name(String),
    None(Option<Kind>, u64),
}

impl Key {
    fn of(name: &Option<Name>, kind: Option<Kind>, size: u64) -> Key {
        name.as_ref().map_or(Key::None(kind, size), |n| Key::Name(n.text().to_owned()))
    }
}

/// The numbers that are given.
#[derive(Default)]
struct Numbers(Vec<(String, Key, u32)>);

impl Numbers {
    fn keep(&mut self, id: &str, key: Key, number: u32) {
        self.0.push((id.to_owned(), key, number));
    }

    /// The one it has; else the next after all with the same name.
    fn of(&mut self, id: &str, key: Key) -> u32 {
        if let Some((.., number)) = self.0.iter().find(|(i, k, _)| i == id && *k == key) {
            return *number;
        }
        let number = 1 + self.0.iter().filter(|(_, k, _)| *k == key).map(|(.., n)| *n).max().unwrap_or(0);
        self.keep(id, key, number);
        number
    }
}

fn push<T>(list: &mut Vec<T>, entry: T) {
    if list.len() == KEPT_MAX {
        list.remove(0);
    }
    list.push(entry);
}

impl Default for File {
    fn default() -> File {
        File { state: State { version: 1, written: 0, disks: Vec::new(), ejected: Vec::new(), vanished: Vec::new() }, is_written: false }
    }
}

fn labels(disk: &messages::Disk) -> Vec<Label> {
    let label = |v: &messages::Volume| Label { volume: v.volume.clone(), name: v.name.clone(), number: v.number, size: v.size };
    disk.volumes.iter().map(label).collect()
}

impl File {
    /// The disks as this person finds them now. Whether that is something new.
    pub fn show(&mut self, me: &Person, people: &People, disks: &[Disk]) -> bool {
        let is_at_screen = people.at_screen == Some(me.uid);
        let is_mine = |d: &Disk| d.owner.as_ref() == Some(&me.name);
        let shown: Vec<&Disk> = disks.iter().filter(|d| is_mine(d) || (is_at_screen && d.is_listed())).collect();

        // Every number that is still anywhere in the file, before a new one.
        let (mut of_disks, mut of_volumes) = (Numbers::default(), Numbers::default());
        let mut keep = |id: &str, name: &Option<Name>, kind: Kind, size: u64, number: u32, volumes: &[Label]| {
            of_disks.keep(id, Key::of(name, Some(kind), size), number);
            volumes.iter().for_each(|v| of_volumes.keep(&v.volume, Key::of(&v.name, None, v.size), v.number));
        };
        for d in self.state.disks.iter().filter(|d| shown.iter().any(|s| s.attachment == d.attachment)) {
            keep(&d.attachment, &d.name, d.kind, d.size, d.number, &labels(d));
        }
        for d in &self.state.ejected {
            keep(&d.attachment, &d.name, d.kind, d.size, d.number, &d.volumes);
        }
        for d in &self.state.vanished {
            keep(&d.attachment, &d.name, d.kind, d.size, d.number, &d.volumes);
        }

        let volume = |d: &Disk, v: &crate::base::Volume, numbers: &mut Numbers| {
            let id = d.volume(v.place);
            let open = d.open(v.place);
            let state = match (open, v.content) {
                (Some(_), _) if d.closing(people).is_some() => VolumeState::Closing,
                (Some(_), _) => VolumeState::Open,
                _ if d.opening == Some(v.place) => VolumeState::Opening,
                (_, Content::Encrypted) => VolumeState::Encrypted,
                (_, Content::Unreadable) => VolumeState::NotReadable,
                _ if d.failed.contains(&v.place) => VolumeState::Failed,
                _ => VolumeState::Closed,
            };
            messages::Volume {
                number: numbers.of(&id, Key::of(&v.name, None, v.size)),
                volume: id,
                name: v.name.clone(),
                file_system: v.file_system.clone(),
                size: v.size,
                state,
                opening: open.map(|o| o.number),
                folder: open.map(|o| o.folder.clone()),
                read_only: open.and_then(|o| o.read_only(v, d.is_hibernated)),
                rest: match state {
                    VolumeState::Open => open.filter(|o| o.is_resting_soon()).map(|_| Rest::Soon),
                    VolumeState::Closed => d.rested.get(&v.place).filter(|r| r.person == me.name).map(|_| Rest::Closed),
                    _ => None,
                },
            }
        };
        let disks: Vec<messages::Disk> = shown
            .iter()
            .map(|d| {
                let used_by = d.owner.clone().filter(|_| !is_mine(d));
                messages::Disk {
                    attachment: d.attachment.clone(),
                    name: d.at.name.clone(),
                    number: of_disks.of(&d.attachment, Key::of(&d.at.name, Some(d.at.kind), d.at.size)),
                    kind: d.at.kind,
                    size: d.at.size,
                    volumes: if used_by.is_some() { Vec::new() } else { d.at.volumes.iter().map(|v| volume(d, v, &mut of_volumes)).collect() },
                    used_by,
                    closing: d.closing(people),
                    taking_out: d.taking_out,
                }
            })
            .collect();
        let is_new = !self.is_written || disks != self.state.disks;
        self.state.disks = disks;
        is_new
    }

    /// Of a disk that this person found in the file: it was taken out.
    pub fn vanished(&mut self, attachment: &str, was: impl Fn(&messages::Disk) -> Vanished) {
        if let Some(disk) = self.state.disks.iter().find(|d| d.attachment == attachment) {
            push(&mut self.state.vanished, was(disk));
            self.is_written = false;
        }
    }

    /// Whether this person can read how this eject ended.
    pub fn tells(&self, eject: u64) -> bool {
        self.is_written && self.state.ejected.iter().any(|e| e.eject == eject)
    }

    /// Of a disk that this person found in the file: how its eject ended.
    /// `busy`: the volumes that are held.
    pub fn ejected(&mut self, attachment: &str, end: &End) {
        let of = |name: &Option<Name>, number, kind, size, volumes: Vec<Label>| Ejected {
            attachment: attachment.to_owned(),
            eject: end.eject,
            name: name.clone(),
            number,
            kind,
            size,
            asked_by: end.asked_by,
            end: end.how,
            // Nothing of the volumes that are somebody else's.
            busy: (end.how == messages::Ended::Busy).then(|| end.busy.iter().filter(|b| volumes.iter().any(|v| v.volume == **b)).cloned().collect()),
            after_sleep: end.after_sleep.then_some(true),
            power: end.power,
            volumes,
        };
        let here = self.state.disks.iter().find(|d| d.attachment == attachment).map(|d| of(&d.name, d.number, d.kind, d.size, labels(d)));
        // Or it went in the middle of it.
        let gone = || self.state.vanished.iter().rev().find(|v| v.attachment == attachment).map(|v| of(&v.name, v.number, v.kind, v.size, v.volumes.clone()));
        if let Some(entry) = here.or_else(gone) {
            self.state.ejected.retain(|e| e.attachment != attachment);
            push(&mut self.state.ejected, entry);
            self.is_written = false;
        }
    }
}

/// How an eject ended.
#[derive(Clone, Debug)]
pub struct End {
    pub eject: u64,
    pub asked_by: messages::AskedBy,
    pub how: messages::Ended,
    pub busy: Vec<String>,
    /// It failed for nothing but errors that can have come of a sleep.
    pub after_sleep: bool,
    pub power: Option<messages::Power>,
}

/// What the file says of a disk that was taken out.
pub fn gone(disk: &messages::Disk, number: u64, was_open: bool, was_writing: messages::Writing, during_sleep: bool) -> Vanished {
    Vanished {
        vanished: number,
        attachment: disk.attachment.clone(),
        name: disk.name.clone(),
        number: disk.number,
        kind: disk.kind,
        size: disk.size,
        volumes: labels(disk),
        was_open,
        was_writing,
        during_sleep,
    }
}
