//! What an app gets on this computer, and what it asks for and is refused,
//! one by one and typed (os/docs/apps-service.md, "Permissions").
//!
//! Flatpak's library decides; nothing here knows a rule. Why an app has
//! something, and which part of a refused wish it gets, are asked of it too:
//! what it gives an app that asks for nothing, and one that asks for that
//! alone. So the answers follow the image's ceiling when it changes
//! (os/docs/flatpak-ceiling.md).

use crate::flatpak::{Error, KeyFile};
use crate::wire::{From, Given, Or, Permission, PermissionKind as Kind, Permissions, Refused};
use std::collections::BTreeMap;

/// The most read of what a stranger's app says of itself. Of Flathub's 4,224
/// apps (December 2026) the largest has 25 KiB and the most demanding asks
/// for 43 things. Past these the answer is `too-many`, never a shorter list.
pub const METADATA_MAX: usize = 64 << 10;
pub const ASKED_MAX: usize = 500;
/// The most given on, as text: half of an answer (wire::ANSWER_MAX).
const SAID_MAX: usize = 512 << 10;

/// What the library says of an app with these wishes: what it gets, and what
/// it is refused.
pub type Here<'a> = &'a dyn Fn(&KeyFile) -> Result<(KeyFile, KeyFile), Error>;

/// A permission, and where and how it stands in a key file.
struct Entry {
    what: Permission,
    group: String,
    key: String,
    /// Its own parts of the key's list; None where the key is all its own.
    items: Option<Vec<String>>,
}

/// What an app gets here, from its own file of what it asks for and the
/// image's file of what every app is given.
pub fn of(metadata: &[u8], every: &[u8], here: Here) -> Or<Permissions> {
    let rules = |e: Error| -> &'static str {
        rouge_peer::log!("rouge-apps: this computer's rules for apps cannot be read: {}", plain(&e));
        "rules-not-readable"
    };
    let app = |e: Error| -> &'static str {
        rouge_peer::log!("rouge-apps: what an app asks for cannot be read: {}", plain(&e));
        "not-readable"
    };
    if metadata.len() > METADATA_MAX {
        return Err("too-many");
    }
    let metadata = KeyFile::read(metadata).map_err(app)?;
    let mut asked = read(&metadata).map_err(app)?;
    // The rest of the file says what the app is, and asks for nothing.
    asked.retain(|a| a.what.kind != Kind::Unknown);
    if asked.len() > ASKED_MAX {
        return Err("too-many");
    }
    let every = KeyFile::read(every).and_then(|f| read(&f)).map_err(rules)?;

    // First an app that asks for nothing: a failure cannot be its fault.
    let always = here(&KeyFile::new()).and_then(|(gets, _)| read(&gets)).map_err(rules)?;
    let (gets, refused) = here(&metadata).map_err(app)?;
    let (gets, refused) = (read(&gets).map_err(app)?, read(&refused).map_err(app)?);
    // The library is asked again for each that is refused.
    if refused.len() > ASKED_MAX || gets.len() > ASKED_MAX + always.len() {
        return Err("too-many");
    }

    let mut gets: Vec<Given> = gets
        .into_iter()
        .map(|e| {
            let is_in = |all: &[Entry]| all.iter().any(|a| covers(&a.what, &e.what));
            let from = match (is_in(&always), is_in(&every)) {
                (false, _) => From::App,
                (true, true) => From::Image,
                (true, false) => From::Account,
            };
            let asked = from == From::App || asked.iter().any(|a| is_same(&a.what, &e.what));
            Given { what: e.what, from, asked }
        })
        .collect();
    let has_own = gets.iter().any(|g| g.from == From::App);
    let mut refused = refused
        .into_iter()
        .map(|e| {
            let mut part = Vec::new();
            if has_own {
                let (alone, _) = here(&e.alone()).map_err(app)?;
                part = read(&alone).map_err(app)?.into_iter().map(|p| p.what).collect();
                // What every app has is no part of this wish.
                part.retain(|p| gets.iter().any(|g| g.from == From::App && is_same(&g.what, p)) && !always.iter().any(|a| covers(&a.what, p)));
            }
            Ok(Refused { what: e.what, part })
        })
        .collect::<Result<Vec<_>, &'static str>>()?;
    // The library's order changes from one call to the next.
    gets.sort_by(|a, b| order(&a.what).cmp(&order(&b.what)));
    refused.sort_by(|a, b| order(&a.what).cmp(&order(&b.what)));
    let all = Permissions { gets, refused };
    match serde_json::to_vec(&all) {
        Ok(text) if text.len() <= SAID_MAX => Ok(all),
        _ => Err("too-many"),
    }
}

/// An error's words on one line: a stranger may have chosen some of them.
fn plain(e: &Error) -> String {
    e.to_string().trim().escape_debug().take(500).collect()
}

fn order(p: &Permission) -> (Kind, &str, Option<&str>) {
    (p.kind, &p.name, p.level.as_deref())
}

/// Whether two are about the same thing, whatever the level. A policy's
/// values are each a thing of their own.
fn is_same(a: &Permission, b: &Permission) -> bool {
    a.kind == b.kind && a.name == b.name && (!levels(a.kind).is_empty() || a.level == b.level)
}

/// Whether who has `a` has all of `b`.
fn covers(a: &Permission, b: &Permission) -> bool {
    let rank = |p: &Permission| levels(p.kind).iter().position(|l| p.level.as_deref() == Some(l));
    let has_level = match (rank(a), rank(b)) {
        (Some(a), Some(b)) => a >= b,
        // One we do not know is neither more nor less than another.
        _ => a.level == b.level,
    };
    is_same(a, b) && has_level && (a.only_if.is_empty() || a.only_if == b.only_if)
}

/// The levels of a folder and of a bus's name, each with those before it.
fn levels(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Folder => &["read", "write", "create"],
        Kind::SessionName | Kind::SystemName | Kind::AccessibilityName => &["see", "talk", "own"],
        _ => &[],
    }
}

/// The permissions in a key file of Flatpak's: an app's metadata, an
/// override, or what the library made. What takes something away (`!name`) is
/// no permission. A group or key that is not known is passed on as such.
fn read(file: &KeyFile) -> Result<Vec<Entry>, Error> {
    let mut all = Vec::new();
    for (group, key) in file.keys()? {
        let kind = match (group.as_str(), key.as_str()) {
            ("Context", "shared") => Kind::Share,
            ("Context", "sockets") => Kind::Socket,
            ("Context", "devices") => Kind::Device,
            ("Context", "features") => Kind::Feature,
            ("Context", "filesystems") => Kind::Folder,
            ("Session Bus Policy", _) => Kind::SessionName,
            ("System Bus Policy", _) => Kind::SystemName,
            ("Accessibility Bus Policy", _) => Kind::AccessibilityName,
            ("USB Devices", "enumerable-devices") => Kind::Usb,
            (g, _) if g.starts_with("Policy ") => Kind::Policy,
            // None of these lets an app do more.
            ("Context", "persistent" | "unset-environment") | ("Environment", _) | ("USB Devices", "hidden-devices") => continue,
            _ => Kind::Unknown,
        };
        let mut add = |name: String, level: Option<String>, only_if: Vec<String>, items: Option<Vec<String>>| {
            let what = Permission { kind, name, level, only_if };
            all.push(Entry { what, group: group.clone(), key: key.clone(), items });
        };
        match kind {
            Kind::Share | Kind::Socket | Kind::Device | Kind::Feature => {
                for (name, (only_if, items)) in named(file.list(&group, &key)?) {
                    add(name, None, only_if, Some(items));
                }
            }
            Kind::Folder => {
                for item in file.list(&group, &key)?.into_iter().filter(|i| !i.starts_with('!')) {
                    let (name, level) = folder(&item);
                    add(name, Some(level), vec![], Some(vec![item]));
                }
            }
            Kind::Usb => {
                for item in file.list(&group, &key)? {
                    add(item.clone(), None, vec![], Some(vec![item]));
                }
            }
            Kind::Policy => {
                let name = format!("{}.{key}", &group["Policy ".len()..]);
                for item in file.list(&group, &key)?.into_iter().filter(|i| !i.starts_with('!')) {
                    add(name.clone(), Some(item.clone()), vec![], Some(vec![item]));
                }
            }
            Kind::SessionName | Kind::SystemName | Kind::AccessibilityName => {
                let level = file.value(&group, &key)?;
                if level != "none" {
                    add(key.clone(), Some(level), vec![], None);
                }
            }
            Kind::Unknown => add(format!("{group}/{key}"), Some(file.value(&group, &key)?), vec![], None),
        }
    }
    Ok(all)
}

impl Entry {
    /// A file that asks for this and nothing else.
    fn alone(&self) -> KeyFile {
        let file = KeyFile::new();
        match (&self.items, &self.what.level) {
            (Some(items), _) => file.set_list(&self.group, &self.key, items),
            (None, level) => file.set_value(&self.group, &self.key, level.as_deref().unwrap_or("")),
        }
        file
    }
}

/// The names in a list of Flatpak's, each with its conditions and its own
/// items. A name on conditions is written `all;if:all:has-wayland;`.
fn named(items: Vec<String>) -> BTreeMap<String, (Vec<String>, Vec<String>)> {
    let mut all: BTreeMap<String, (Vec<String>, Vec<String>)> = BTreeMap::new();
    for item in items {
        if let Some(name) = item.strip_prefix('!') {
            all.remove(name);
        } else if let Some((name, condition)) = item.strip_prefix("if:").and_then(|i| i.split_once(':')) {
            let (conditions, own) = all.entry(name.into()).or_default();
            conditions.push(condition.into());
            own.push(item.clone());
        } else {
            all.entry(item.clone()).or_default().1.push(item);
        }
    }
    all
}

/// A folder's name and level: `~/Music:ro`, where a backslash keeps the
/// next letter (`a\:b`). The name is in the form the library gives it, so
/// that an app's own words can be compared with the library's.
fn folder(item: &str) -> (String, String) {
    let (mut name, mut rest) = (String::new(), item.chars());
    while let Some(c) = rest.next() {
        match c {
            ':' => break,
            '\\' => name.extend(rest.next()),
            c => name.push(c),
        }
    }
    let level = match rest.as_str() {
        "" | "rw" => "write",
        "ro" => "read",
        other => other,
    };
    let root = if name.starts_with('/') { "/" } else { "" };
    let name = root.to_string() + &name.split('/').filter(|p| !matches!(*p, "" | ".")).collect::<Vec<_>>().join("/");
    let name = match name.strip_prefix("home/") {
        Some(inside) => format!("~/{inside}"),
        None if name == "~" => "home".into(),
        None => name,
    };
    (name, level.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use std::cell::Cell;

    /// The image's override: a reset, and the person's folder for every app.
    const EVERY: &[u8] = b"[Context]\nfilesystems=!host:reset;!host;~/files;\n";

    /// Stands in for the library, with rules of its own: names an app may
    /// have (`KIND NAME`, a bus's name with the most it may do), `dri` for an
    /// app that asks for all devices, and what every app is given.
    fn here<'a>(rules: &'a [&'a str], always: &'a str) -> impl Fn(&KeyFile) -> Result<(KeyFile, KeyFile), Error> + 'a {
        move |asked| {
            let (gets, refused) = (KeyFile::read(always.as_bytes())?, KeyFile::new());
            let has = |rule: &str| rules.contains(&rule);
            for (group, key) in asked.keys()?.into_iter().filter(|(group, _)| group != "Application") {
                if group.ends_with("Bus Policy") {
                    let level = asked.value(&group, &key)?;
                    let given = ["own", "talk", "see"].into_iter().find(|l| has(&format!("{key} {l}")));
                    if let Some(l) = given {
                        gets.set_value(&group, &key, l);
                    }
                    if given != Some(level.as_str()) {
                        refused.set_value(&group, &key, &level);
                    }
                    continue;
                }
                let is_mine = |i: &String| has(&format!("{key} {}", i.strip_prefix("if:").and_then(|i| i.split(':').next()).unwrap_or(i)));
                let (mut yes, no): (Vec<_>, Vec<_>) = asked.list(&group, &key)?.into_iter().partition(is_mine);
                if key == "devices" && no.iter().any(|i| i == "all") && !yes.iter().any(|i| i == "dri") {
                    yes.push("dri".into());
                }
                let mut both = gets.list(&group, &key).unwrap_or_default();
                both.extend(yes);
                for (file, list) in [(&gets, both), (&refused, no)] {
                    if !list.is_empty() {
                        file.set_list(&group, &key, &list);
                    }
                }
            }
            Ok((gets, refused))
        }
    }

    const RULES: &[&str] = &["shared network", "sockets wayland", "sockets pulseaudio", "devices dri", "org.example.Talk talk"];
    const ALWAYS: &str = "[Context]\nfilesystems=~/files;\n";

    fn said(asks: &str, rules: &[&str], always: &str) -> Value {
        serde_json::to_value(of(asks.as_bytes(), EVERY, &here(rules, always)).unwrap()).unwrap()
    }

    // The examples of os/tests/flatpak-would-get, as the page and the App
    // Store have them; F14 holds the image to the same.
    #[test]
    fn the_four_examples() {
        let all = said("[Application]\nname=x\nruntime=r/x/1\n[Context]\nshared=network;\nsockets=wayland;pulseaudio;\ndevices=dri;\n", RULES, ALWAYS);
        let from_app = |kind: &str, name: &str| json!({"what": {"kind": kind, "name": name}, "from": "app", "asked": true});
        let user = |asked: bool| json!({"what": {"kind": "folder", "name": "~/files", "level": "write"}, "from": "image", "asked": asked});
        let (network, wayland, dri) = (from_app("share", "network"), from_app("socket", "wayland"), from_app("device", "dri"));
        assert_eq!(all, json!({"gets": [network, from_app("socket", "pulseaudio"), wayland, dri, user(false)], "refused": []}));

        let asks = "[Context]\nshared=network;\nsockets=wayland;\ndevices=all;\n";
        assert_eq!(
            said(asks, RULES, ALWAYS),
            json!({"gets": [network, wayland, dri, user(false)], "refused": [{"what": {"kind": "device", "name": "all"}, "part": [{"kind": "device", "name": "dri"}]}]})
        );
        assert_eq!(
            said(asks, &[RULES, &["devices all"]].concat(), ALWAYS),
            json!({"gets": [network, wayland, from_app("device", "all"), user(false)], "refused": []})
        );
        assert_eq!(
            said("[Context]\nsockets=session-bus;\nfilesystems=host;\n[Session Bus Policy]\norg.freedesktop.Flatpak=talk\n", RULES, ALWAYS),
            json!({"gets": [user(false)], "refused": [
                {"what": {"kind": "socket", "name": "session-bus"}, "part": []},
                {"what": {"kind": "folder", "name": "host", "level": "write"}, "part": []},
                {"what": {"kind": "session_name", "name": "org.freedesktop.Flatpak", "level": "talk"}, "part": []}]})
        );
        // It asks for what every app has, for less of it, or for nothing.
        for (asks, asked) in [("[Context]\nfilesystems=~/files;\n", true), ("[Context]\nfilesystems=home//files/:ro;\n", true), ("", false), ("[Context]\nfilesystems=~/files;!~/none;\n", true)] {
            let refuses_none = |asked: &KeyFile| here(&["filesystems ~/files", "filesystems home//files/:ro", "filesystems !~/none"], ALWAYS)(asked).map(|_| (KeyFile::read(ALWAYS.as_bytes()).unwrap(), KeyFile::new()));
            let all = of(asks.as_bytes(), EVERY, &refuses_none).unwrap();
            assert_eq!(serde_json::to_value(all).unwrap(), json!({"gets": [user(asked)], "refused": []}), "{asks}");
        }
    }

    // Less than it asked for, conditions, what an override of the account
    // gives, and what this service does not know: all said, none skipped.
    #[test]
    fn everything_is_passed_on() {
        let always = "[Context]\nfilesystems=~/files;\nshared=ipc;\nnewer=a;b;\n[Newer Policy]\nx.y=z\n[Environment]\nA=1\n";
        let asks = "[Context]\nshared=ipc;\nsockets=wayland;if:wayland:has-wayland;x11;if:x11:!has-wayland;if:x11:true;\npersistent=.x;\nnewer=c;\n\
                    [Session Bus Policy]\norg.example.Talk=own\norg.example.None=none\n[USB Devices]\nenumerable-devices=vnd:1+dev:2;\nhidden-devices=vnd:3;\n";
        let all = of(asks.as_bytes(), EVERY, &here(RULES, always)).unwrap();
        let is = |p: &Permission| format!("{:?} {} {} {}", p.kind, p.name, p.level.as_deref().unwrap_or("-"), p.only_if.join("|"));
        let gets: Vec<String> = all.gets.iter().map(|g| format!("{:?} {} {}", g.from, g.asked, is(&g.what))).collect();
        assert_eq!(
            gets,
            [
                "Account true Share ipc - ",
                "App true Socket wayland - has-wayland",
                "Image false Folder ~/files write ",
                "App true SessionName org.example.Talk talk ",
                "Account false Unknown Context/newer a;b; ",
                "Account false Unknown Newer Policy/x.y z ",
            ]
        );
        let refused: Vec<String> = all.refused.iter().map(|r| format!("{} <- {}", is(&r.what), r.part.iter().map(is).collect::<Vec<_>>().join(","))).collect();
        assert_eq!(
            refused,
            [
                "Share ipc -  <- ",
                "Socket x11 - !has-wayland|true <- ",
                "SessionName org.example.Talk own  <- SessionName org.example.Talk talk ",
                "Usb vnd:1+dev:2 -  <- ",
                "Unknown Context/newer c;  <- ",
            ]
        );
    }

    // Every app may see org.example.Seen. That is no part of a wish to own
    // it, for an app that gets more of it by another wish.
    #[test]
    fn what_every_app_has_is_no_part_of_a_wish() {
        let policy = |level: &str| format!("[Session Bus Policy]\norg.example.Seen={level}\n");
        let gets = |level: &str| Ok((KeyFile::read(policy(level).as_bytes())?, KeyFile::new()));
        let wish = |level: &str| Ok((KeyFile::read(policy("talk").as_bytes())?, KeyFile::read(policy(level).as_bytes())?));
        let calls = Cell::new(0);
        // The library's answers in turn: for no wish, for the app, and for
        // its refused wish alone.
        let part = |alone: &str| {
            calls.set(0);
            let here = |_: &KeyFile| match calls.replace(calls.get() + 1) {
                0 => gets("see"),
                1 => wish("own"),
                _ => gets(alone),
            };
            let all = of(policy("own").as_bytes(), EVERY, &here).unwrap();
            assert_eq!((all.gets.len(), all.gets[0].from, all.refused.len()), (1, From::App, 1));
            all.refused[0].part.iter().map(|p| p.level.clone().unwrap()).collect::<Vec<_>>()
        };
        assert_eq!(part("see"), [""; 0]);
        assert_eq!(part("talk"), ["talk"]);
    }

    #[test]
    fn a_level_we_do_not_know_is_no_other() {
        let folder = |level: &str| Permission { kind: Kind::Folder, name: "~/x".into(), level: Some(level.into()), only_if: vec![] };
        for (a, b, does) in [("write", "read", true), ("read", "write", false), ("create", "later", false), ("later", "read", false), ("later", "later", true)] {
            assert_eq!(covers(&folder(a), &folder(b)), does, "{a} {b}");
        }
        // So the image is not said to give it; and the app did ask for the
        // folder that the image gives.
        let asks = "[Context]\nfilesystems=~/files:later;\n";
        let here = |asked: &KeyFile| {
            let gets = if asked.keys()?.is_empty() { ALWAYS } else { "[Context]\nfilesystems=~/files;~/files:later;\n" };
            Ok((KeyFile::read(gets.as_bytes())?, KeyFile::new()))
        };
        let all = of(asks.as_bytes(), EVERY, &here).unwrap();
        let gets: Vec<_> = all.gets.iter().map(|g| (g.what.level.as_deref().unwrap(), g.from, g.asked)).collect();
        assert_eq!(gets, [("later", From::App, true), ("write", From::Image, true)]);
    }

    #[test]
    fn a_folder_has_a_name_and_a_level() {
        for (item, name, level) in [
            ("~/Music:ro", "~/Music", "read"),
            ("~/Music", "~/Music", "write"),
            ("/a//b/./c/.:rw", "/a/b/c", "write"),
            ("xdg-run/x:create", "xdg-run/x", "create"),
            (r"~/a\:b\\c:ro", r"~/a:b\c", "read"),
            ("~", "home", "write"),
            ("home/x/", "~/x", "write"),
            ("host:later", "host", "later"),
        ] {
            assert_eq!(folder(item), (name.to_string(), level.to_string()), "{item}");
        }
    }

    #[test]
    fn too_much_is_not_answered_in_part() {
        let folders = |n: usize| format!("[Context]\nfilesystems={}\n", (0..n).map(|i| format!("~/{i};")).collect::<String>());
        let calls = Cell::new(0);
        let counted = |asked: &KeyFile| {
            calls.set(calls.get() + 1);
            here(&["filesystems ~/1"], ALWAYS)(asked)
        };
        let most = of(folders(ASKED_MAX).as_bytes(), EVERY, &counted).unwrap();
        assert_eq!((most.gets.len(), most.refused.len(), calls.get()), (2, ASKED_MAX - 1, ASKED_MAX + 1));
        assert_eq!(of(folders(ASKED_MAX + 1).as_bytes(), EVERY, &counted).err(), Some("too-many"));
        // A library that makes more of one wish than anyone may ask for is
        // asked no further. All that may be asked, given, is no such thing,
        // even with what every app has.
        let made = |gets: String, refused: String| {
            calls.set(0);
            let of_wish = |asked: &KeyFile| {
                calls.set(calls.get() + 1);
                let (gets, refused) = if asked.keys()?.is_empty() { (ALWAYS, "") } else { (gets.as_str(), refused.as_str()) };
                Ok((KeyFile::read(gets.as_bytes())?, KeyFile::read(refused.as_bytes())?))
            };
            (of(b"[Context]\nfilesystems=~/1;\n", EVERY, &of_wish).map(|p| p.gets.len()), calls.get())
        };
        assert_eq!(made(folders(ASKED_MAX + 1), String::new()), (Ok(ASKED_MAX + 1), 2));
        assert_eq!(made(folders(ASKED_MAX + 2), String::new()), (Err("too-many"), 2));
        assert_eq!(made(folders(1), folders(ASKED_MAX + 1)), (Err("too-many"), 2));
        let long = |n: usize| format!("[Context]\nfilesystems=~/{};\n", "x".repeat(n));
        let frame = long(0).len();
        assert_eq!(of(long(METADATA_MAX - frame).as_bytes(), EVERY, &counted).unwrap().refused.len(), 1);
        assert_eq!(of(long(METADATA_MAX - frame + 1).as_bytes(), EVERY, &counted).err(), Some("too-many"));
        // What is asked is bounded, what an override of the account gives is
        // not: the answer is.
        let given = format!("[Context]\nfilesystems=~/{};\n", "x".repeat(SAID_MAX));
        assert_eq!(of(b"", EVERY, &here(RULES, &given)).err(), Some("too-many"));
    }

    // Whose fault it is decides the word.
    #[test]
    fn what_cannot_be_read() {
        let broken = |_: &KeyFile| Err(Error { domain: String::new(), code: 0, message: "Nothing is granted".into() });
        assert_eq!(of(b"[Context]\nshared=network;\n", EVERY, &broken).err(), Some("rules-not-readable"));
        assert_eq!(of(b"", b"no key file", &here(RULES, ALWAYS)).err(), Some("rules-not-readable"));
        assert_eq!(of(b"no key file", EVERY, &here(RULES, ALWAYS)).err(), Some("not-readable"));
        assert_eq!(of(b"[Context]\nshared=\xff;\n", EVERY, &here(RULES, ALWAYS)).err(), Some("not-readable"));
        // A group whose name is no text: said, not left out.
        assert_eq!(of(b"[Context]\nshared=network;\n[Policy \xff]\nx=y;\n", EVERY, &here(RULES, ALWAYS)).err(), Some("not-readable"));
        let of_the_app = |asked: &KeyFile| if asked.keys().unwrap().is_empty() { here(RULES, ALWAYS)(asked) } else { broken(asked) };
        assert_eq!(of(b"[Session Bus Policy]\nno name=talk\n", EVERY, &of_the_app).err(), Some("not-readable"));
    }
}
