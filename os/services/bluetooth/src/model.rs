// SPDX-License-Identifier: GPL-3.0-only
//! From what BlueZ and the kernel say to what a caller is told. Nothing here
//! waits or speaks to anybody, so the tests run it as it is.

use std::collections::HashMap;

use crate::messages::{DEVICES_MAX, Device, FOUND_MAX, Found, Link, Name, PairedBy, Power, Watched};
pub use crate::messages::Kind;

/// BlueZ's list, read whole.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picture {
    pub adapter: Option<Adapter>,
    pub devices: Vec<Dev>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Adapter {
    pub path: String,
    pub address: String,
    pub is_powered: bool,
    pub is_pairable: bool,
}

/// One device of the adapter's, paired or only near by.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dev {
    pub path: String,
    pub name: Option<String>,
    /// BlueZ's word for what it is (an icon's name); empty: none.
    pub icon: String,
    pub is_paired: bool,
    pub is_trusted: bool,
    /// Who paired it, seen from the person at the screen (people.rs).
    pub paired_by: PairedBy,
    pub is_connected: bool,
    /// Heard during the search that runs: it may be listed.
    pub is_heard: bool,
    pub battery: Option<u8>,
}

/// What else the computer has to type and to point with, and whether a switch
/// holds Bluetooth off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Besides {
    pub has_keyboard: bool,
    pub has_pointer: bool,
    pub is_held_off: bool,
}

pub fn kind_of(icon: &str) -> Kind {
    match icon {
        "input-keyboard" => Kind::Keyboard,
        "input-mouse" | "input-tablet" => Kind::Mouse,
        "audio-headset" | "audio-headphones" => Kind::Headphones,
        "audio-card" | "audio-speakers" | "multimedia-player" => Kind::Speaker,
        "input-gaming" => Kind::Gamepad,
        "phone" | "modem" => Kind::Phone,
        "computer" => Kind::Computer,
        _ => Kind::Other,
    }
}

/// The names that the service gives to things, and their numbers among those
/// with the same name. A thing keeps both until it is gone.
#[derive(Default)]
pub struct Names {
    known: HashMap<String, Given>,
    next: u64,
    /// So that another start gives others.
    salt: u32,
}

#[derive(Clone)]
struct Given {
    id: String,
    number: u32,
    like: (Option<String>, Kind),
}

impl Names {
    pub fn with_salt(salt: u32) -> Names {
        Names { salt, ..Names::default() }
    }

    /// For the thing at `path`, as it is now.
    pub fn of(&mut self, path: &str, name: Option<&Name>, kind: Kind) -> (String, u32) {
        let like = (name.map(|n| n.text.clone()), if name.is_some() { Kind::Other } else { kind });
        if let Some(g) = self.known.get(path)
            && g.like == like
        {
            return (g.id.clone(), g.number);
        }
        let number = self.known.iter().filter(|(p, g)| *p != path && g.like == like).map(|(_, g)| g.number).max().unwrap_or(0) + 1;
        let id = match self.known.get(path) {
            Some(g) => g.id.clone(),
            None => {
                self.next += 1;
                format!("{:08x}{:x}", self.salt, self.next)
            }
        };
        self.known.insert(path.to_owned(), Given { id: id.clone(), number, like });
        (id, number)
    }

    /// The id of a thing that has one.
    pub fn of_path(&self, path: &str) -> String {
        self.known.get(path).map(|g| g.id.clone()).unwrap_or_default()
    }

    pub fn path_of(&self, id: &str) -> Option<&str> {
        self.known.iter().find(|(_, g)| g.id == id).map(|(p, _)| p.as_str())
    }

    /// This one is another thing from now on: the next look names it anew.
    pub fn forget(&mut self, path: &str) {
        self.known.remove(path);
    }

    /// Forgets those that are gone.
    pub fn keep(&mut self, is_there: impl Fn(&str) -> bool) {
        self.known.retain(|path, _| is_there(path));
    }
}

/// Who a list is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum For {
    Person,
    /// The setup of a new computer: keyboards and pointers only.
    Setup,
}

impl For {
    pub fn sees(self, kind: Kind) -> bool {
        self == For::Person || matches!(kind, Kind::Keyboard | Kind::Mouse)
    }
}

fn name_of(dev: &Dev) -> Option<Name> {
    dev.name.as_deref().and_then(Name::of)
}

/// The paired devices, in the order that no change of state alters.
pub fn devices(picture: &Picture, names: &mut Names, connecting: &[String], failed: &[String], besides: Besides, who: For) -> Vec<Device> {
    let paired: Vec<&Dev> = picture.devices.iter().filter(|d| d.is_paired).collect();
    let is_on = picture.adapter.as_ref().is_some_and(|a| a.is_powered);
    let connected = |kind: Kind| paired.iter().filter(|d| is_on && d.is_connected && kind_of(&d.icon) == kind).count();
    let (keyboards, pointers) = (connected(Kind::Keyboard), connected(Kind::Mouse));
    let mut list: Vec<Device> = paired
        .iter()
        .map(|d| {
            let (kind, name) = (kind_of(&d.icon), name_of(d));
            let (id, number) = names.of(&d.path, name.as_ref(), kind);
            let link = match (is_on && d.is_connected, connecting.contains(&d.path)) {
                (true, _) => Link::Connected,
                (false, true) => Link::Connecting,
                _ => Link::NotConnected,
            };
            let is_connected = link == Link::Connected;
            Device {
                device: id,
                name,
                number,
                kind,
                link,
                has_failed: !is_connected && failed.contains(&d.path),
                is_last_keyboard: is_connected && kind == Kind::Keyboard && keyboards == 1 && !besides.has_keyboard,
                is_last_pointer: is_connected && kind == Kind::Mouse && pointers == 1 && !besides.has_pointer,
                paired_by: d.paired_by,
                may: match who {
                    For::Person if d.paired_by == PairedBy::Me => ["connect", "disconnect", "forget"].map(String::from).to_vec(),
                    For::Person => ["connect", "disconnect"].map(String::from).to_vec(),
                    For::Setup => Vec::new(),
                },
                battery: d.battery.filter(|_| is_connected),
            }
        })
        .filter(|d| who.sees(d.kind))
        .collect();
    list.sort_by(|a, b| (a.kind, a.name.is_none(), a.name.as_ref().map(|n| &n.text), a.number).cmp(&(b.kind, b.name.is_none(), b.name.as_ref().map(|n| &n.text), b.number)));
    list.truncate(DEVICES_MAX);
    list
}

pub fn watched(picture: &Picture, names: &mut Names, connecting: &[String], failed: &[String], besides: Besides, who: For, was_switched_on_for_keyboard: bool) -> Watched {
    let power = power(picture, besides, was_switched_on_for_keyboard);
    let has = |kind: Kind| picture.devices.iter().any(|d| d.is_paired && d.is_connected && kind_of(&d.icon) == kind);
    Watched {
        power,
        off_leaves_no_keyboard: power.is_on() && !besides.has_keyboard && has(Kind::Keyboard),
        off_leaves_no_pointer: power.is_on() && !besides.has_pointer && has(Kind::Mouse),
        devices: devices(picture, names, connecting, failed, besides, who),
    }
}

pub fn power(picture: &Picture, besides: Besides, was_switched_on_for_keyboard: bool) -> Power {
    match &picture.adapter {
        None => Power::NoAdapter,
        Some(a) if a.is_powered => {
            if was_switched_on_for_keyboard {
                Power::OnForKeyboard
            } else {
                Power::On
            }
        }
        Some(_) if besides.is_held_off => Power::OffBySwitch,
        Some(_) => Power::Off,
    }
}

/// The rows of one Add, in the order in which they were found.
#[derive(Default)]
pub struct Rows {
    rows: Vec<Row>,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub path: String,
    pub name: Option<Name>,
    pub kind: Kind,
    /// Of a pairing that did not succeed: it stays until the Add ends.
    pub is_kept: bool,
}

/// Which stay when there are too many: those that a person pairs to type,
/// point, hear and play.
fn is_first(kind: Kind) -> bool {
    !matches!(kind, Kind::Phone | Kind::Computer | Kind::Other)
}

impl Rows {
    pub fn update(&mut self, picture: &Picture, who: For) {
        for d in &picture.devices {
            if d.is_paired {
                continue;
            }
            let (kind, name) = (kind_of(&d.icon), name_of(d));
            let is_listed = d.is_heard && who.sees(kind) && (name.is_some() || matches!(kind, Kind::Keyboard | Kind::Mouse));
            match self.rows.iter_mut().find(|r| r.path == d.path) {
                Some(row) => (row.name, row.kind) = (name, kind),
                None if is_listed => self.rows.push(Row { path: d.path.clone(), name, kind, is_kept: false }),
                None => {}
            }
        }
        // What would not be listed now goes: a device may say another kind.
        let is_wrong = |r: &Row| !who.sees(r.kind) || (r.name.is_none() && !matches!(r.kind, Kind::Keyboard | Kind::Mouse));
        self.rows.retain(|r| r.is_kept || !is_wrong(r));
        // A pairing takes a row out; another goes when BlueZ forgets its
        // device, which it does some 30 s after it was heard last.
        self.rows.retain(|r| match picture.devices.iter().find(|d| d.path == r.path) {
            Some(d) => !d.is_paired,
            None => r.is_kept,
        });
        while self.rows.len() > FOUND_MAX {
            let last = |first: bool| self.rows.iter().rposition(|r| is_first(r.kind) == first && !r.is_kept);
            let Some(at) = last(false).or_else(|| last(true)) else { break };
            self.rows.remove(at);
        }
    }

    pub fn keep(&mut self, path: &str) {
        if let Some(r) = self.rows.iter_mut().find(|r| r.path == path) {
            r.is_kept = true;
        }
    }

    pub fn get(&self, path: &str) -> Option<&Row> {
        self.rows.iter().find(|r| r.path == path)
    }

    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.rows.iter().map(|r| r.path.as_str())
    }

    pub fn shown(&self, names: &mut Names) -> Vec<Found> {
        self.rows
            .iter()
            .map(|r| {
                let (found, number) = names.of(&r.path, r.name.as_ref(), r.kind);
                Found { found, name: r.name.clone(), number, kind: r.kind }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(path: &str, name: &str, icon: &str, is_paired: bool, is_connected: bool) -> Dev {
        Dev { path: path.into(), name: (!name.is_empty()).then(|| name.into()), icon: icon.into(), is_paired, is_connected, is_heard: true, ..Dev::default() }
    }

    fn on(devices: Vec<Dev>) -> Picture {
        Picture { adapter: Some(Adapter { path: "/a".into(), is_powered: true, ..Adapter::default() }), devices }
    }

    #[test]
    fn two_keyboards_and_no_other() {
        let p = on(vec![dev("/1", "Desk keyboard", "input-keyboard", true, true), dev("/2", "Desk keyboard", "input-keyboard", true, true)]);
        let w = watched(&p, &mut Names::default(), &[], &[], Besides::default(), For::Person, false);
        assert!(w.off_leaves_no_keyboard && !w.off_leaves_no_pointer);
        assert!(w.devices.iter().all(|d| !d.is_last_keyboard), "neither alone is the last");
        assert_eq!(w.devices.iter().map(|d| d.number).collect::<Vec<_>>(), [1, 2]);
        let one = on(vec![p.devices[0].clone()]);
        assert!(watched(&one, &mut Names::default(), &[], &[], Besides::default(), For::Person, false).devices[0].is_last_keyboard);
        let other = Besides { has_keyboard: true, ..Besides::default() };
        assert!(!watched(&p, &mut Names::default(), &[], &[], other, For::Person, false).off_leaves_no_keyboard);
    }

    #[test]
    fn the_order_and_the_numbers_stay_with_a_change_of_state() {
        let mut names = Names::default();
        let mut p = on(vec![
            dev("/3", "B", "audio-headset", true, false),
            dev("/1", "", "input-mouse", true, false),
            dev("/2", "A", "audio-headset", true, true),
        ]);
        let ids = |v: &[Device]| v.iter().map(|d| d.device.clone()).collect::<Vec<_>>();
        let before = devices(&p, &mut names, &[], &[], Besides::default(), For::Person);
        assert_eq!(before.iter().map(|d| d.kind).collect::<Vec<_>>(), [Kind::Mouse, Kind::Headphones, Kind::Headphones]);
        p.devices.iter_mut().for_each(|d| d.is_connected = !d.is_connected);
        let after = devices(&p, &mut names, &["/2".into()], &["/3".into()], Besides::default(), For::Person);
        assert_eq!(ids(&before), ids(&after));
        assert!(devices(&p, &mut names, &[], &[], Besides::default(), For::Setup).iter().all(|d| d.kind == Kind::Mouse && d.may.is_empty()));
    }

    #[test]
    fn a_row_stays_after_a_pairing_that_failed_and_goes_when_paired() {
        let mut rows = Rows::default();
        let mut p = on(vec![dev("/1", "Headphones", "audio-headset", false, false), dev("/2", "", "input-mouse", false, false), dev("/3", "", "phone", false, false)]);
        rows.update(&p, For::Person);
        assert_eq!(rows.paths().collect::<Vec<_>>(), ["/1", "/2"], "a phone without a name is not listed");
        rows.keep("/1");
        p.devices.remove(1);
        p.devices.remove(0);
        rows.update(&p, For::Person);
        assert_eq!(rows.paths().collect::<Vec<_>>(), ["/1"]);
        p.devices.push(dev("/1", "Headphones", "audio-headset", true, false));
        rows.update(&p, For::Person);
        assert_eq!(rows.paths().count(), 0);
    }

    #[test]
    fn of_too_many_the_keyboards_stay() {
        let mut rows = Rows::default();
        let mut list: Vec<Dev> = (0..FOUND_MAX).map(|i| dev(&format!("/p{i}"), "Phone", "phone", false, false)).collect();
        rows.update(&on(list.clone()), For::Person);
        list.push(dev("/k", "Keys", "input-keyboard", false, false));
        list.push(dev("/late", "Phone", "phone", false, false));
        rows.update(&on(list), For::Person);
        let paths: Vec<_> = rows.paths().collect();
        assert_eq!(paths.len(), FOUND_MAX);
        assert!(paths.contains(&"/k") && !paths.contains(&"/late") && paths.contains(&"/p0"));
    }
}
