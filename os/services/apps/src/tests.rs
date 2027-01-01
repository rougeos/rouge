//! The service against a source made here: a signed repository, served over
//! HTTP by this process, which can also answer badly or not at all. Needs
//! the `flatpak`, `ostree` and `gpg` commands, and no network.

use crate::apps::Apps;
use crate::bus::Allowed;
use crate::callers::{Callers, Who};
use crate::data::{self, Has};
use crate::changed;
use crate::flatpak::arch;
use crate::flatpak::Half;
use crate::framework::TooOld;
use crate::sources;
use crate::halves::{self, Halves, Part, Task, Word};
use crate::jobs::Jobs;
use crate::records::{self, Record, State};
use crate::open::{self, Marks, Running};
use crate::refresh::{Fetches, Refreshes};
use crate::sources::{Folders, Source};
use crate::wire::{Ask, By, Call, Can, Claimant, Folder, FolderLevel, Job, JobKind, JobStep, KindOf, LinksAnswer, LookAnswer, Maker, Or, Place, Reason, Setting, Step, Updates};
use crate::worker::{Limits, Worker};
use crate::Service;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const SOURCE: &str = "shop";
/// Another one that the image names, in a test of the jobs.
const OTHER: &str = "market";
const EDITOR: &str = "org.example.Editor";

/// Everything the tests make, in one folder that goes when they end.
fn root() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        // In BuildStream's sandbox and in CI alike, /var/tmp may be missing.
        let dir = std::env::temp_dir().join(format!("rouge-apps-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("none")).unwrap();
        // With no language Flatpak fetches every translation. Set before
        // any test calls the library: each starts here.
        // LC_ALL, which BuildStream sets, is stronger than LANG.
        std::env::set_var("LC_ALL", "en_US.UTF-8");
        std::env::remove_var("LANGUAGE");
        // Where Flatpak notes what is open. Without a session (BuildStream's
        // sandbox) there is none, and what is open would not be known.
        if std::env::var_os("XDG_RUNTIME_DIR").is_none() {
            let session = dir.join("session");
            std::os::unix::fs::DirBuilderExt::mode(&mut std::fs::DirBuilder::new(), 0o700).create(&session).unwrap();
            std::env::set_var("XDG_RUNTIME_DIR", session);
        }
        // Gone when the tests end; gpg's agent ends with its folder.
        extern "C" fn clear() {
            let _ = std::fs::remove_dir_all(root());
        }
        // SAFETY: a function that takes and returns nothing.
        unsafe { libc::atexit(clear) };
        dir
    })
}

fn fresh(what: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = root().join(format!("{what}-{}", N.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A command that must work, in a folder; nothing of it reaches the
/// machine's own Flatpak or keys.
fn sh(dir: &Path, script: &str) {
    let out = run(dir, script);
    assert!(out.status.success(), "{script}\n{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
}

fn run(dir: &Path, script: &str) -> std::process::Output {
    Command::new("bash")
        .args(["-euc", script])
        .current_dir(dir)
        .env("HOME", root())
        .env("GNUPGHOME", root().join("gnupg"))
        .env("FLATPAK_SYSTEM_DIR", root().join("none"))
        .env("FLATPAK_USER_DIR", dir)
        .env("ARCH", arch())
        .env("BASE", root().join("base"))
        .output()
        .unwrap()
}

// What a test starts has all the files of this process open for a moment, until
// it is its own program: those of the other tests too, with their locks. The
// next two are for that.

/// Makes a script that a test starts as a program. A process of its own writes
/// it: one that somebody has open for writing cannot be started.
pub fn program(path: &Path, script: &str) {
    let write = r#"printf '#!/bin/bash\n%s\n' "$1" > "$0"; chmod 755 "$0""#;
    assert!(Command::new("bash").args(["-euc", write]).arg(path).arg(script).status().unwrap().success());
}

/// Takes a lock that no test holds.
pub fn lock(path: &Path, is_alone: bool) -> std::fs::File {
    crate::lock::take(path, is_alone, Duration::from_secs(10)).unwrap()
}

/// The source as it is first published: a runtime with three extensions, and
/// apps for it. Copied by each test that changes it.
fn base() -> &'static Path {
    static BASE: OnceLock<PathBuf> = OnceLock::new();
    BASE.get_or_init(|| {
        let dir = root().join("base");
        std::fs::create_dir_all(&dir).unwrap();
        sh(
            &dir,
            r#"
mkdir -m 700 "$GNUPGHOME"
for k in good other spare next; do gpg --batch --quiet --passphrase '' --quick-gen-key "$k" rsa2048 sign never; gpg --batch --export "$k" > "$k.gpg"; done
runtime() { # NAME EXTRA-METADATA
  mkdir -p "$1/files/share"; head -c 200000 /dev/urandom > "$1/files/share/data"
  printf '[Runtime]\nname=%s\n%b' "$1" "$2" > "$1/metadata"
  flatpak build-export --runtime --files=files repo "$1" 1
}
of="\n[ExtensionOf]\nref=runtime/org.example.Platform/$ARCH/1\n"
runtime org.example.Platform "runtime=org.example.Platform/$ARCH/1\nsdk=org.example.Platform/$ARCH/1\n
[Extension org.example.Platform.Extra]\ndirectory=share/extra\nversion=1\n
[Extension org.example.Platform.Later]\ndirectory=share/later\nversion=1\nno-autodownload=true\n
[Extension org.example.Platform.Locale]\ndirectory=share/locale\nversion=1\nlocale-subset=true\n"
for e in Extra Later Locale; do runtime "org.example.Platform.$e" "$of"; done
app() { # ID RUNTIME VERSION [BRANCH]
  rm -rf "$1"; mkdir -p "$1/files/bin" "$1/files/share/app-info/xmls" "$1/files/share/metainfo" "$1/export"
  head -c 100000 /dev/urandom > "$1/files/bin/x"
  printf '[Application]\nname=%s\nruntime=%s/%s/1\ncommand=x\n' "$1" "$2" "$ARCH" > "$1/metadata"
  body="<id>$1</id><name>The ${1##*.}${4:+ $4}</name><summary>x</summary><developer_name>Example &amp; Co</developer_name><releases><release version=\"$3\" date=\"2026-01-0$3\"/></releases>"
  printf '<component type="desktop-application">%s</component>' "$body" > "$1/files/share/metainfo/$1.metainfo.xml"
  printf '<components version="0.8" origin="x"><component type="desktop-application">%s</component></components>' "$body" | gzip > "$1/files/share/app-info/xmls/$1.xml.gz"
  flatpak build-export repo "$1" "${4:-stable}"
}
declare -f app > app.sh
app org.example.Editor org.example.Platform 1
app org.example.Lost org.example.Missing 1
app com.rougeos.Fake org.example.Platform 1
flatpak build-update-repo --gpg-sign="$(gpg --list-keys --with-colons good | sed -n 's/^fpr:*\([^:]*\):$/\1/p')" repo
for r in $(ostree --repo=repo refs); do ostree --repo=repo gpg-sign --gpg-homedir="$GNUPGHOME" "$(ostree --repo=repo rev-parse "$r")" "$(gpg --list-keys --with-colons good | sed -n 's/^fpr:*\([^:]*\):$/\1/p')" >/dev/null; done
flatpak build-update-repo --gpg-sign="$(gpg --list-keys --with-colons good | sed -n 's/^fpr:*\([^:]*\):$/\1/p')" repo
"#,
        );
        dir
    })
}

/// A folder with a copy of the source, to publish more in.
fn copied() -> PathBuf {
    let dir = fresh("source");
    sh(&dir, &format!("cp -a {} .", base().join("repo").display()));
    dir
}

/// Publishes in `repo` whatever `script` exports there, signed as the first
/// builds are.
fn publish(repo: &Path, script: &str) {
    let key = r#"$(gpg --list-keys --with-colons good | sed -n 's/^fpr:*\([^:]*\):$/\1/p')"#;
    let dir = repo.parent().unwrap();
    sh(dir, &format!(r#"source "$BASE/app.sh"
{script}
for r in $(ostree --repo=repo refs); do c=$(ostree --repo=repo rev-parse "$r")
  [ -e "repo/objects/${{c:0:2}}/${{c:2}}.commitmeta" ] || ostree --repo=repo gpg-sign --gpg-homedir="$GNUPGHOME" "$c" "{key}" > /dev/null
done
flatpak build-update-repo --gpg-sign="{key}" repo"#));
}

/// Serves a repository. The first part of the address says how: `ok`; `hang`
/// takes the call and says nothing; `stall` serves the list and is silent
/// about everything else; `broken` (500), `gone` (404); `unsigned` has no
/// signatures.
fn serve(repo: PathBuf) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for s in listener.incoming().flatten() {
            let repo = repo.clone();
            std::thread::spawn(move || drop(answer(s, &repo)));
        }
    });
    address
}

fn answer(mut s: TcpStream, repo: &Path) -> std::io::Result<()> {
    let mut lines = BufReader::new(s.try_clone()?).lines();
    let request = lines.next().unwrap_or(Ok(String::new()))?;
    while lines.next().transpose()?.is_some_and(|l| !l.is_empty()) {}
    let path = request.split(' ').nth(1).unwrap_or("/");
    let (how, file) = path.trim_start_matches('/').split_once('/').unwrap_or(("", ""));
    if how == "hang" {
        // Until the other end gives up.
        let _ = s.read(&mut [0; 1]);
        return Ok(());
    }
    let body = std::fs::read(repo.join(file)).ok().filter(|_| how != "gone" && !(how == "unsigned" && file.ends_with(".sig")));
    let (status, body) = match body {
        _ if how == "broken" => ("500 No", Vec::new()),
        Some(b) => ("200 OK", b),
        None => ("404 No", Vec::new()),
    };
    write!(s, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())?;
    if how == "stall" && file.ends_with(".filez") {
        // Half of a file of the catalogue, noted beside the repository, and nothing more.
        s.write_all(&body[..body.len() / 2])?;
        std::fs::write(repo.with_file_name("half"), file)?;
        let _ = s.read(&mut [0; 1]);
        return Ok(());
    }
    s.write_all(&body)
}

/// An account with the source, at an address of `serve`.
fn account(address: &str) -> Apps {
    let dir = fresh("account");
    let key = base().join("good.gpg");
    sh(
        &dir,
        &format!(
            "ostree --repo=repo init --mode=bare-user-only\nostree --repo=repo remote add --set=gpg-verify=true --set=gpg-verify-summary=true --gpg-import={} {SOURCE} {address}",
            key.display()
        ),
    );
    let folders = Folders::of(&dir.join("image"));
    for folder in [&folders.ours, &folders.others, &folders.keys] {
        std::fs::create_dir_all(folder).unwrap();
    }
    std::fs::write(folders.others.join(format!("{SOURCE}.flatpakrepo")), "[Flatpak Repo]\nTitle=The Shop\n").unwrap();
    order(&folders, "");
    let rules = rules(&dir);
    Apps { state: fresh("state"), reserved: dir.join("reserved-ids"), settings: dir.join("settings"), cards: dir.join("cards"), person: root().join("none"), data: vec![dir.join("exports/share")], account: dir, home: fresh("home"), image: root().join("none"), folders, rules, bus: root().join("none"), place: root().join("none"), helper: built("rouge-apps-names") }
}

/// The image's order of the sources, which has to be there: its lines.
fn order(folders: &Folders, lines: &str) {
    std::fs::write(&folders.order, format!("rouge-sources 1\n{lines}")).unwrap();
}

/// Gives an account another source, by the same key.
fn add_source(apps: &Apps, name: &str, address: &str) {
    sh(
        &apps.account,
        &format!(
            "ostree --repo=repo remote add --set=gpg-verify=true --set=gpg-verify-summary=true --gpg-import={} {name} {address}",
            base().join("good.gpg").display()
        ),
    );
    std::fs::write(apps.folders.others.join(format!("{name}.flatpakrepo")), "[Flatpak Repo]\n").unwrap();
}

/// The other end of the question of what an app gets, as its unit runs it.
fn rules(dir: &Path) -> PathBuf {
    let (socket, every) = (dir.join("rules"), dir.join("every"));
    std::fs::write(&every, "[Context]\nfilesystems=~/files;\n").unwrap();
    let listener = UnixListener::bind(&socket).unwrap();
    std::thread::spawn(move || {
        for mut s in listener.incoming().flatten() {
            crate::rules::answer(&mut s, &every, &[]).unwrap();
        }
    });
    socket
}

/// A program of ours, built beside the tests.
fn built(name: &str) -> PathBuf {
    let mut dir = std::env::current_exe().unwrap();
    while dir.pop() {
        let file = dir.join(name);
        if file.is_file() {
            return file;
        }
    }
    panic!("{name} is not built: cargo build first");
}

fn install(apps: &Apps, id: &str) {
    sh(&apps.account, &format!("flatpak install --user -y --noninteractive {SOURCE} {id}"));
}

fn refresh(apps: &Apps) -> Result<bool, Reason> {
    apps.refresh(SOURCE, &|_| {})
}

/// What an app of these tests exports: for each entry its name after the app's
/// id, and the kinds it declares.
const LINKED: &str = r#"
linked() { # ID [SUFFIX KINDS]...
  local id=$1; shift
  app "$id" org.example.Platform 1
  mkdir -p "$id/export/share/applications"
  while (($#)); do
    printf '[Desktop Entry]\nType=Application\nName=x\nExec=x %%u\nMimeType=%s\n' "$2" > "$id/export/share/applications/$id$1.desktop"
    shift 2
  done
  flatpak build-export repo "$id" stable
}
"#;

/// Of each app that `Links` names: its id and entries.
fn named(apps: &Apps, scheme: &str) -> Vec<(String, Vec<String>)> {
    apps.links(scheme).unwrap().apps.into_iter().map(|a| (a.id, a.entries)).collect()
}

fn entries(id: &str, names: &[&str]) -> (String, Vec<String>) {
    (id.to_string(), names.iter().map(|n| n.to_string()).collect())
}

// Two apps that declare one kind of link are both named, each with where it
// came from, by what their installed builds export (D473).
#[test]
fn the_apps_that_declare_a_kind_of_link() {
    const CHAT: &str = "org.example.Chat";
    let repo = copied().join("repo");
    publish(
        &repo,
        &format!(
            r#"{LINKED}
linked org.example.Editor '' 'x-scheme-handler/example;x-scheme-handler/mailto;x-scheme-handler/rouge-settings;'
linked org.example.Chat .about 'x-scheme-handler/example;' '' 'x-scheme-handler/example;'
"#
        ),
    );
    let apps = account(&format!("{}/ok", serve(repo)));
    let whole = |id: &str, names: &[&str]| {
        let listed = apps.list().unwrap().apps.into_iter().find(|a| a.id == id).unwrap();
        let installation = listed.installation.clone();
        assert!(installation.is_ok());
        Claimant { id: id.into(), name: listed.name, source: SOURCE.into(), place: Place::Account, installation, entries: entries(id, names).1 }
    };
    let answer = |scheme: &str, kind, apps: Vec<Claimant>| LinksAnswer { scheme: scheme.into(), kind, apps };
    assert_eq!(apps.links("example"), Ok(answer("example", KindOf::App, vec![])), "nothing is installed");
    install(&apps, EDITOR);
    assert_eq!(apps.links("example"), Ok(answer("example", KindOf::App, vec![whole(EDITOR, &[EDITOR])])));
    install(&apps, CHAT);
    let both = vec![whole(CHAT, &[CHAT, "org.example.Chat.about"]), whole(EDITOR, &[EDITOR])];
    assert_eq!(apps.links("example"), Ok(answer("example", KindOf::App, both)));
    assert_eq!(apps.links("other"), Ok(answer("other", KindOf::App, vec![])));
    for kept in ["mailto", "rouge-settings"] {
        assert_eq!(apps.links(kept), Ok(answer(kept, KindOf::System, vec![])), "{kept}: declared, and no app's");
    }
    sh(&apps.account, &format!("flatpak uninstall --user -y --noninteractive {CHAT}"));
    assert_eq!(named(&apps, "example"), [entries(EDITOR, &[EDITOR])]);
}

// An app may export an entry under the id of another whose id begins with its
// own, and only one of the two has that name among the exports, which is all
// that the portal starts an entry by. `Links` names who would be started.
#[test]
fn an_app_is_named_only_for_the_entries_that_would_start_it() {
    const CHAT: &str = "org.example.Chat";
    const WALLET: &str = "org.example.Chat.Wallet";
    let repo = copied().join("repo");
    publish(
        &repo,
        &format!(
            r#"{LINKED}
linked {CHAT} '' 'x-scheme-handler/example;' .Wallet 'x-scheme-handler/example;'
linked {WALLET} '' 'x-scheme-handler/example;'
"#
        ),
    );
    let address = format!("{}/ok", serve(repo));
    // Whose build the entry of that name is, among an installation's exports.
    let exported = |apps: &Apps| {
        let to = std::fs::read_link(apps.account.join("exports/share/applications").join(format!("{WALLET}.desktop"))).unwrap();
        let to = to.to_str().unwrap();
        [CHAT, WALLET].into_iter().find(|id| to.contains(&format!("/app/{id}/"))).unwrap()
    };
    let chat = |names: &[&str]| entries(CHAT, names);
    let wallet = entries(WALLET, &[WALLET]);
    // Both in the account: the one installed last has the name.
    let apps = account(&address);
    install(&apps, CHAT);
    install(&apps, WALLET);
    assert_eq!(exported(&apps), WALLET);
    assert_eq!(named(&apps, "example"), [chat(&[CHAT]), wallet.clone()]);
    let apps = account(&address);
    install(&apps, WALLET);
    install(&apps, CHAT);
    assert_eq!(exported(&apps), CHAT);
    assert_eq!(named(&apps, "example"), [chat(&[CHAT, WALLET])]);
    // One of the two comes with the system, whose exports are searched after the account's.
    for (in_image, in_account) in [(WALLET, CHAT), (CHAT, WALLET)] {
        let (image, mine) = (account(&address), account(&address));
        install(&image, in_image);
        install(&mine, in_account);
        let data = [&mine, &image].map(|a| a.account.join("exports/share")).to_vec();
        let apps = Apps { image: image.account.clone(), data, ..mine };
        let due = if in_account == CHAT { vec![chat(&[CHAT, WALLET])] } else { vec![chat(&[CHAT]), wallet.clone()] };
        assert_eq!(named(&apps, "example"), due, "{in_image} comes with the system");
    }
    // The account's copy of an app before the system's.
    let (image, mine) = (account(&address), account(&address));
    install(&image, WALLET);
    install(&mine, WALLET);
    let data = [&mine, &image].map(|a| a.account.join("exports/share")).to_vec();
    let apps = Apps { image: image.account.clone(), data, ..mine };
    let answer = apps.links("example").unwrap();
    assert_eq!(answer.apps.iter().map(|a| (a.place, a.installation.is_ok())).collect::<Vec<_>>(), [(Place::Account, true)]);
    sh(&apps.account, &format!("flatpak uninstall --user -y --noninteractive {WALLET}"));
    let answer = apps.links("example").unwrap();
    assert_eq!(answer.apps.iter().map(|a| (a.place, a.installation.clone())).collect::<Vec<_>>(), [(Place::Image, Err("not-recorded"))]);
}

#[test]
fn a_source_from_the_first_look_to_an_update() {
    let dir = fresh("published");
    sh(&dir, &format!("cp -a {} repo", base().join("repo").display()));
    let apps = account(&format!("{}/ok", serve(dir.join("repo"))));

    // Never asked: the source is there, its catalogue is not.
    let list = apps.list().unwrap();
    assert_eq!((list.apps.len(), &list.shared_disk), (0, &Ok(0)));
    assert_eq!(list.sources.len(), 1);
    assert_eq!((list.sources[0].name.as_str(), list.sources[0].title.as_str(), list.sources[0].is_on), (SOURCE, "The Shop", true));
    assert_eq!(list.sources[0].catalogue, Err("never-fetched"));

    let look = apps.look(EDITOR, SOURCE).unwrap();
    assert_eq!((look.can, look.name, look.developer, look.version), (Ok(Can::Yes), Err("no-catalogue"), Err("no-catalogue"), Err("no-catalogue")));
    // Only the image has rules: anywhere else no app is refused a thing, and
    // the answer says why there is none. F14 reads the real ones.
    let has_rules = Path::new("/usr/share/rouge/flatpak/ceiling").exists();
    assert_eq!(look.permissions.err(), (!has_rules).then_some("rules-not-readable"));
    assert_eq!(look.commit.len(), 64);
    assert!(look.download > 100_000 && look.disk > 100_000, "{} {}", look.download, look.disk);
    // The runtime and what comes with it by itself; translations in part.
    let brings: Vec<_> = look.brings.iter().map(|b| (b.id.as_str(), b.branch.as_str(), b.partial, b.disk > 200_000)).collect();
    assert_eq!(brings[0], ("org.example.Platform", "1", false, true));
    assert!(brings.contains(&("org.example.Platform.Extra", "1", false, true)), "{brings:?}");
    assert!(brings.contains(&("org.example.Platform.Locale", "1", true, true)), "{brings:?}");
    assert_eq!(brings.len(), 3, "{brings:?}");
    assert_eq!(apps.look("org.example.Lost", SOURCE).unwrap().can, Ok(Can::NoRuntime));
    assert_eq!(apps.look("com.rougeos.Fake", SOURCE).unwrap().can, Ok(Can::Reserved));
    assert_eq!(apps.look("org.example.Nothing", SOURCE).err(), Some(Reason::UnknownApp));
    assert_eq!(apps.look("org.example.Platform", SOURCE).err(), Some(Reason::UnknownApp), "a runtime is not an app");

    assert_eq!(refresh(&apps), Ok(true));
    assert_eq!(refresh(&apps), Ok(false));
    let catalogue = apps.list().unwrap().sources.remove(0).catalogue.unwrap();
    assert!(Path::new(&catalogue.path).join("appstream.xml.gz").is_file());
    assert!(catalogue.asked > 1_700_000_000);
    let look = apps.look(EDITOR, SOURCE).unwrap();
    assert_eq!((look.name, look.developer, look.version), (Ok("The Editor".into()), Ok("Example & Co".into()), Ok("1".into())));

    // The image has apps, and they cannot be read: whether this is one of
    // them is not known, and all else is as before.
    let broken = fresh("broken");
    std::fs::create_dir(broken.join("repo")).unwrap();
    let unread = Apps { image: broken.clone(), ..apps.clone() };
    let list = unread.list().unwrap();
    assert_eq!((list.apps.len(), list.image_apps), (0, "not-known"));
    assert_eq!(unread.look(EDITOR, SOURCE).unwrap(), LookAnswer { can: Err("not-known"), ..apps.look(EDITOR, SOURCE).unwrap() });
    assert_eq!(unread.access(EDITOR, false).err(), Some(Reason::Failed));

    install(&apps, EDITOR);
    // Its framework is no app. And a part of the list is no list: what is left
    // out would lose its answers.
    assert_eq!((apps.ids(), unread.ids()), (Ok(ids(&[EDITOR])), Err(Reason::Failed)));
    let list = unread.list().unwrap();
    assert_eq!((list.apps[0].place, list.apps[0].in_image, &list.apps[0].update, list.image_apps), (Place::Account, false, &Ok(false), "not-known"));
    let list = apps.list().unwrap();
    assert_eq!(list.image_apps, "known");
    let app = &list.apps[0];
    assert_eq!((app.id.as_str(), &app.name, &app.version, app.source.as_str()), (EDITOR, &Ok("The Editor".into()), &Ok("1".into()), SOURCE));
    assert_eq!((app.place, app.in_image, app.running, &app.update), (Place::Account, false, false, &Ok(false)));
    assert_eq!(app.commit, look.commit);
    assert!(app.disk > 100_000 && list.shared_disk.unwrap() > 400_000);
    let look = apps.look(EDITOR, SOURCE).unwrap();
    assert_eq!((look.can, look.brings.len()), (Ok(Can::AlreadyInstalled), 0));
    let access = apps.access(EDITOR, false).unwrap();
    assert_eq!((access.place, access.source.as_str(), access.commit, access.access.err()), (Place::Account, SOURCE, look.commit, (!has_rules).then_some("rules-not-readable")));
    // Where the person is asked, what they allowed is a part of it: nobody
    // answers for them here.
    std::fs::write(&apps.folders.ceiling, "flatpak-ceiling 1\n#ask files\nshared ask \n").unwrap();
    assert_eq!(apps.access(EDITOR, false).unwrap().access.err(), (!has_rules).then_some("rules-not-readable"));
    std::fs::write(&apps.folders.ceiling, "flatpak-ceiling 1\nask files\n").unwrap();
    assert_eq!(apps.access(EDITOR, false).unwrap().access.err(), Some("answers-not-readable"));
    std::fs::remove_file(&apps.folders.ceiling).unwrap();
    assert_eq!(apps.access("org.example.Lost", false).err(), Some(Reason::UnknownApp));

    // A new build is seen once the source is asked again.
    publish(&dir.join("repo"), "app org.example.Editor org.example.Platform 2");
    assert_eq!(apps.list().unwrap().apps[0].update, Ok(false));
    assert_eq!(refresh(&apps), Ok(true));
    assert_eq!(apps.list().unwrap().apps[0].update, Ok(true));

    // The image carries it too: another build may be older.
    let with_image = Apps { image: apps.account.clone(), account: account("http://127.0.0.1:1/ok").account, ..apps.clone() };
    assert_eq!(with_image.ids(), Ok(ids(&[EDITOR])), "the image's count too");
    let list = with_image.list().unwrap();
    assert_eq!((list.apps[0].place, list.apps[0].in_image, &list.apps[0].update), (Place::Image, true, &Err("never-asked")));
    assert_eq!(list.shared_disk, Ok(0), "the image's own runtime is not the account's");
    assert_eq!(with_image.look(EDITOR, SOURCE).err(), Some(Reason::InImage));
    assert_eq!(with_image.access(EDITOR, false).map(|a| a.place), Ok(Place::Image));
    let both = Apps { image: apps.account.clone(), ..apps };
    let app = both.list().unwrap().apps.remove(0);
    assert_eq!((app.place, app.in_image, app.update), (Place::Account, true, Err("not-known")));
    assert_eq!(both.look(EDITOR, SOURCE).err(), Some(Reason::InImage));

    // An image without apps, or whose apps cannot be read: the account's own
    // are an answer without them, and nothing is made in their place. Only
    // with apps that cannot be read may another build be an older one.
    let nowhere = ("known", Ok(true), Reason::UnknownApp);
    let cases = [(root().join("nowhere"), nowhere), (fresh("empty"), nowhere), (broken, ("not-known", Err("not-known"), Reason::Failed))];
    for (image, (image_apps, update, other)) in cases {
        let before = image.join("repo").exists();
        let without = Apps { image: image.clone(), ..both.clone() };
        let mut list = without.list().unwrap();
        let app = list.apps.remove(0);
        assert_eq!((app.id.as_str(), app.place, app.in_image, app.update), (EDITOR, Place::Account, false, update), "{}", image.display());
        assert_eq!((list.apps.len(), list.image_apps), (0, image_apps));
        assert_eq!(without.access(EDITOR, false).map(|a| a.place), Ok(Place::Account));
        assert_eq!(without.access("org.example.Lost", false).err(), Some(other));
        assert_eq!(without.look(EDITOR, SOURCE).map(|l| l.can), Ok(Ok(Can::AlreadyInstalled)));
        assert_eq!(refresh(&without), Ok(false));
        assert_eq!(image.join("repo").exists(), before);
        assert!(!image.join("repo/config").exists());
    }

    // Turned off.
    sh(&both.account, &format!("flatpak remote-modify --user --disable {SOURCE}"));
    let list = both.list().unwrap();
    assert_eq!((list.sources[0].is_on, &list.apps[0].update), (false, &Err("source-off")));
    assert_eq!(both.look("org.example.Lost", SOURCE).err(), Some(Reason::SourceOff));
    assert_eq!(refresh(&both), Err(Reason::SourceOff));
    assert_eq!(both.look("org.example.Lost", "elsewhere").err(), Some(Reason::UnknownSource));
}

/// What a source says of itself is bounded, and what is not said is no word.
#[test]
fn a_source_that_says_too_much_or_nothing() {
    let dir = fresh("huge");
    sh(&dir, &format!("cp -a {} repo", base().join("repo").display()));
    publish(
        &dir.join("repo"),
        r#"ostree --repo=repo commit -b "app/org.example.Huge/$ARCH/stable" --tree="ref=app/org.example.Lost/$ARCH/stable" --add-metadata='xa.installed-size=uint64 18446744073709551615' \
  --add-metadata='xa.download-size=uint64 18446744073709551615' --add-metadata-string=xa.metadata="$(cat "$BASE/org.example.Editor/metadata" | sed s/Editor/Huge/)
""#,
    );
    let apps = account(&format!("{}/ok", serve(dir.join("repo"))));
    let huge = apps.look("org.example.Huge", SOURCE).unwrap();
    assert_eq!((huge.can, huge.disk, huge.download), (Ok(Can::Yes), i64::MAX as u64, i64::MAX as u64));

    // Its list is here, and is none.
    install(&apps, EDITOR);
    assert_eq!(apps.list().unwrap().apps[0].update, Ok(false));
    sh(&apps.account, "echo nonsense | tee repo/tmp/cache/summaries/*.idx > /dev/null");
    assert_eq!(apps.list().unwrap().apps[0].update, Err("not-known"));
    sh(&apps.account, "rm repo/tmp/cache/summaries/*");
    assert_eq!(apps.list().unwrap().apps[0].update, Err("never-asked"));

    sh(&apps.account, &format!("ostree --repo=repo config set --group='remote \"{SOURCE}\"' xa.default-branch ''"));
    assert_eq!(apps.list().unwrap().sources[0].branch, Err("not-given"));
}

/// The branch that Look takes, by the rule the interface file promises, and
/// the catalogue's entry of that branch.
#[test]
fn an_app_in_two_branches() {
    let dir = fresh("branches");
    sh(&dir, &format!("cp -a {} repo", base().join("repo").display()));
    // By name it comes before `stable`.
    publish(&dir.join("repo"), "app org.example.Editor org.example.Platform 9 beta");
    let apps = account(&format!("{}/ok", serve(dir.join("repo"))));
    assert_eq!(refresh(&apps), Ok(true));
    let source = |apps: &Apps| apps.list().unwrap().sources.remove(0).branch;
    let look = |apps: &Apps| apps.look(EDITOR, SOURCE).map(|l| (l.branch, l.name.unwrap(), l.version.unwrap(), l.commit)).unwrap();
    let stable = look(&apps);
    assert_eq!((source(&apps), stable.0.as_str(), stable.1.as_str(), stable.2.as_str()), (Err("not-given"), "stable", "The Editor", "1"));

    // Its default, which Flatpak notes at an install or an update.
    sh(&apps.account, &format!("flatpak remote-modify --user --default-branch=beta {SOURCE}"));
    let beta = look(&apps);
    assert_eq!((source(&apps), beta.0.as_str(), beta.1.as_str(), beta.2.as_str()), (Ok("beta".into()), "beta", "The Editor beta", "9"));
    assert_ne!(beta.3, stable.3);

    // What is installed says its own.
    sh(&apps.account, &format!("flatpak install --user -y --noninteractive {SOURCE} {EDITOR}//stable"));
    let access = apps.access(EDITOR, false).unwrap();
    assert_eq!((access.branch, access.commit), ("stable".into(), stable.3));
}

/// An account with the editor, on an image that asks about files. What
/// rouge-answers says of any app is what a test puts there.
struct Asked {
    apps: Apps,
    said: Arc<Mutex<Allowed>>,
}

impl Asked {
    fn new() -> Asked {
        let mut apps = account(&format!("{}/ok", serve(base().join("repo"))));
        install(&apps, EDITOR);
        std::fs::write(&apps.folders.ceiling, "flatpak-ceiling 1\nask files\n").unwrap();
        apps.bus = apps.account.join("bus");
        let (listener, said) = (UnixListener::bind(&apps.bus).unwrap(), Arc::new(Mutex::new(Allowed::default())));
        let of = said.clone();
        std::thread::spawn(move || {
            for mut s in listener.incoming().flatten() {
                rouge_peer::read_message(&mut s, 1 << 10, Duration::from_secs(10)).unwrap();
                let said = serde_json::to_vec(&*of.lock().unwrap()).unwrap();
                rouge_peer::write_message(&mut s, &said, Duration::from_secs(10)).unwrap();
            }
        });
        Asked { apps, said }
    }

    /// The install that is there now, as Flatpak names it to rouge-answers.
    fn install(&self) -> String {
        use std::os::unix::fs::MetadataExt;
        let folder = std::fs::metadata(self.apps.account.join("app").join(EDITOR)).unwrap();
        format!("{:x}-{:x}", folder.ino(), folder.created().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos())
    }

    fn says(&self, words: &[&str], installation: Option<String>) {
        *self.said.lock().unwrap() = Allowed { words: words.iter().map(|w| w.to_string()).collect(), installation };
    }

    fn first_start(&self) -> Or<bool> {
        self.apps.access(EDITOR, false).unwrap().first_start
    }
}

#[test]
fn a_first_start_that_is_still_to_come() {
    let a = Asked::new();
    assert_eq!(a.first_start(), Ok(true));
    // An answer that names no install is not about this one.
    a.says(&["files"], None);
    assert_eq!(a.first_start(), Ok(true));
}

#[test]
fn a_first_start_that_was() {
    let a = Asked::new();
    a.says(&["files"], Some(a.install()));
    assert_eq!(a.first_start(), Ok(false));
}

/// Removed, with its data kept, and installed again.
#[test]
fn a_first_start_of_the_next_install() {
    let a = Asked::new();
    let before = a.install();
    a.says(&["files"], Some(before.clone()));
    let data = root().join("apps").join(EDITOR).join("theirs");
    std::fs::create_dir_all(&data).unwrap();
    sh(&a.apps.account, &format!("flatpak uninstall --user -y --noninteractive {EDITOR}"));
    install(&a.apps, EDITOR);
    assert!(a.install() != before && data.is_dir());
    assert_eq!(a.first_start(), Ok(true));
    a.says(&[], Some(a.install()));
    assert_eq!(a.first_start(), Ok(false));
}

/// It asks for nothing: that is not what this says.
#[test]
fn a_first_start_with_nothing_to_ask() {
    let a = Asked::new();
    let metadata = std::fs::read_to_string(a.apps.account.join("app").join(EDITOR).join("current/active/metadata")).unwrap();
    assert!(!metadata.contains("[Context]"), "{metadata}");
    assert_eq!(a.first_start(), Ok(true));
    a.says(&[], Some(a.install()));
    assert_eq!(a.first_start(), Ok(false));
}

#[test]
fn a_first_start_that_is_not_known() {
    let mut a = Asked::new();
    a.apps.bus = root().join("none");
    let access = a.apps.access(EDITOR, false).unwrap();
    assert_eq!((access.first_start, access.access.err()), (Err("answers-not-readable"), Some("answers-not-readable")));
    // It is there whatever else is missing.
    let mut a = Asked::new();
    a.apps.rules = root().join("none");
    let access = a.apps.access(EDITOR, false).unwrap();
    assert_eq!((access.first_start, access.access.err()), (Ok(true), Some("rules-not-readable")));
    // For Software the answers are not asked, readable or not.
    let mut a = Asked::new();
    a.apps.bus = root().join("none");
    let access = a.apps.access(EDITOR, true).unwrap();
    // Where the image's rules are not, as in its build, they cannot be read.
    let has_rules = Path::new("/usr/share/rouge/flatpak/ceiling").exists();
    assert_eq!((access.first_start, access.access.err()), (Err("not-for-you"), (!has_rules).then_some("rules-not-readable")));
}

#[test]
fn a_first_start_where_nothing_is_asked() {
    let mut a = Asked::new();
    std::fs::write(&a.apps.folders.ceiling, "flatpak-ceiling 1\n").unwrap();
    // Nobody is asked what was said.
    a.apps.bus = root().join("none");
    assert_eq!(a.first_start(), Ok(false));
}

/// The words that an app declares: whatever this image asks about, whatever
/// the person said, and whatever the rules are.
#[test]
fn what_an_app_asks_for() {
    let mut a = Asked::new();
    let file = a.apps.account.join("app").join(EDITOR).join("current/active/metadata");
    let app = std::fs::read_to_string(&file).unwrap();
    let is_now = |text: &str| {
        std::fs::remove_file(&file).unwrap();
        std::fs::write(&file, text).unwrap();
    };
    let files = "[Context]\nfilesystems=xdg-documents:ro;\n";
    let notices = "[Session Bus Policy]\norg.freedesktop.Notifications=talk\n";
    let others = "[Context]\nfilesystems=xdg-config/x;!home;\n[Session Bus Policy]\norg.freedesktop.Notifications=see\n";
    let both = format!("{files}{notices}");
    for (says, words) in [("", &[][..]), (files, &["files"]), (notices, &["notifications"]), (&both, &["notifications", "files"]), (others, &[])] {
        is_now(&format!("{app}{says}"));
        assert_eq!(a.apps.access(EDITOR, false).unwrap().asks, Ok(words.iter().map(|w| w.to_string()).collect()), "{says}");
    }

    is_now(&format!("{app}{both}"));
    let asks = |a: &Asked| {
        let access = a.apps.access(EDITOR, false).unwrap();
        assert_eq!(access.asks, Ok(vec!["notifications".to_string(), "files".to_string()]));
        access.access.err()
    };
    a.says(&["files"], Some(a.install()));
    asks(&a);
    std::fs::remove_file(a.apps.account.join("every")).unwrap();
    assert_eq!(asks(&a), Some("rules-not-readable"));
    a.apps.bus = root().join("none");
    assert_eq!(asks(&a), Some("answers-not-readable"));
    std::fs::write(&a.apps.folders.ceiling, "flatpak-ceiling 1\n").unwrap();
    asks(&a);

    // A build that cannot be read: not one that asks for nothing.
    let none = Err("not-readable");
    is_now(&format!("{app}{both}nonsense\n"));
    assert_eq!(a.apps.access(EDITOR, false).unwrap().asks, none);
    is_now(&format!("{app}{both}#{}\n", "x".repeat(crate::permissions::METADATA_MAX)));
    assert_eq!(a.apps.access(EDITOR, false).unwrap().asks, none);
    std::fs::remove_file(&file).unwrap();
    let access = a.apps.access(EDITOR, false).unwrap();
    assert_eq!((access.asks, access.access.err()), (none.clone(), Some("not-readable")));
    std::fs::write(&file, format!("{app}{both}")).unwrap();
    a.apps.rules = root().join("none");
    assert_eq!(a.apps.access(EDITOR, false).unwrap().asks, none);
}

/// What the first start would ask, before there is an install: of the words
/// that the build declares, those that this image asks about.
#[test]
fn what_an_install_would_ask() {
    let dir = fresh("would-ask");
    sh(&dir, &format!("cp -a {} repo", base().join("repo").display()));
    publish(
        &dir.join("repo"),
        r#"app() {
  ostree --repo=repo commit -b "app/org.example.$1/$ARCH/stable" --tree="ref=app/org.example.Lost/$ARCH/stable" --add-metadata='xa.installed-size=uint64 1' \
    --add-metadata='xa.download-size=uint64 1' --add-metadata-string=xa.metadata="$(sed "s/Editor/$1/" "$BASE/org.example.Editor/metadata"; printf "$2")"
}
app Both '\n[Context]\nfilesystems=home;\nsockets=session-bus;\n\n[Session Bus Policy]\norg.freedesktop.Notifications=talk\n'
app Long "\n[Context]\nfilesystems=home;\n#$(printf '%070000d' 0)\n""#,
    );
    let mut apps = account(&format!("{}/ok", serve(dir.join("repo"))));
    let asks = |apps: &Apps, id: &str| apps.look(id, SOURCE).unwrap().asks;
    assert_eq!(asks(&apps, "org.example.Both"), Ok(vec![]), "no ceiling to read");
    for (ceiling, words) in [("", &[][..]), ("ask files\n", &["files"]), ("ask files\nask notifications\n", &["notifications", "files"])] {
        std::fs::write(&apps.folders.ceiling, format!("flatpak-ceiling 1\n{ceiling}")).unwrap();
        assert_eq!(asks(&apps, "org.example.Both"), Ok(words.iter().map(|w| w.to_string()).collect()), "{ceiling}");
        assert_eq!(asks(&apps, EDITOR), Ok(vec![]), "it declares none: {ceiling}");
        assert_eq!(asks(&apps, "org.example.Long"), Err("not-readable"), "{ceiling}");
    }
    apps.rules = root().join("none");
    assert_eq!(asks(&apps, "org.example.Both"), Err("not-readable"));
}

/// What the question at an app's first start says of who it is from.
#[test]
fn who_an_app_is_from() {
    let dir = copied();
    let value = |name: &str, text: &str| format!(r#"<value key="flathub::verification::{name}">{text}</value>"#);
    let custom = format!("<custom>{}{}</custom>", value("verified", "true"), value("website", "example.org"));
    // Its own files say it, and so does the list that the source makes of them.
    publish(&dir.join("repo"), &format!("eval \"$(declare -f app | sed 's#</releases>\"#</releases>$SAID\"#')\"\nSAID='{custom}' app org.example.Sure org.example.Platform 1"));
    let apps = account(&format!("{}/ok", serve(dir.join("repo"))));
    install(&apps, EDITOR);
    install(&apps, "org.example.Sure");
    let about = |apps: &Apps, id: &str| {
        let a = apps.about(id).unwrap();
        assert!(a.id == id && a.source == SOURCE && !a.running);
        (a.name.unwrap(), a.is_listed, a.title, a.maker, a.publisher)
    };
    let shop = Ok("The Shop".to_string());
    // An app's own files confirm nothing: only the source's list does.
    assert_eq!(about(&apps, "org.example.Sure"), ("The Sure".into(), false, shop.clone(), Maker::NotConfirmed, None));
    refresh(&apps).unwrap();
    assert_eq!(about(&apps, "org.example.Sure"), ("The Sure".into(), true, shop.clone(), Maker::Confirmed, Some("example.org".into())));
    assert_eq!(about(&apps, EDITOR), ("The Editor".into(), true, shop.clone(), Maker::NotConfirmed, None));
    assert_eq!(apps.about("org.example.Lost").err(), Some(Reason::UnknownApp));
    // Why it wants something, of its own files and in the person's language.
    let file = apps.account.join(format!("app/{EDITOR}/current/active/metadata"));
    let said = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, format!("{said}\n[X-Sandbox-Permissions]\nmicrophone=To talk\nmicrophone[fr]=Pour parler\n")).unwrap();
    let person = fresh("person").join("row");
    std::fs::write(&person, r#"{"version":1,"accounts":[{"own":true,"display_name":"Ann","language":"fr_CH.UTF-8"}]}"#).unwrap();
    let hers = Apps { person, ..apps.clone() };
    assert_eq!(hers.about(EDITOR).unwrap().reasons, [crate::reasons::Why { word: "microphone".into(), text: "Pour parler".into() }]);
    assert_eq!(hers.about("org.example.Sure").unwrap().reasons, []);

    // The image confirms all of one source's apps, by the source's name. What
    // the app says of itself adds nothing, not even whose it is.
    for (line, is) in [("other confirmed", Maker::NotConfirmed), (SOURCE, Maker::NotConfirmed), (&format!("{SOURCE} confirmed"), Maker::Confirmed)] {
        order(&apps.folders, &format!("{line}\n"));
        assert_eq!(about(&apps, EDITOR), ("The Editor".into(), true, shop.clone(), is, None), "{line}");
    }
    // Its list's mark is that source's own, and the address goes with it.
    assert_eq!(about(&apps, "org.example.Sure"), ("The Sure".into(), true, shop.clone(), Maker::Confirmed, Some("example.org".into())));
    // Not when it confirms the one app.
    order(&apps.folders, "");
    std::fs::write(&apps.folders.confirmed, format!("{SOURCE} org.example.Sure\n")).unwrap();
    assert_eq!(about(&apps, "org.example.Sure"), ("The Sure".into(), true, shop.clone(), Maker::Confirmed, None));
    std::fs::remove_file(&apps.folders.confirmed).unwrap();
    order(&apps.folders, &format!("{SOURCE} confirmed\n"));
    set_source(&apps, SOURCE, "gpg-verify", "false");
    assert_eq!(about(&apps, EDITOR).3, Maker::NotConfirmed, "a source that is not checked");
    set_source(&apps, SOURCE, "gpg-verify", "true");
    std::fs::write(&apps.folders.order, "nonsense\n").unwrap();
    assert_eq!(about(&apps, EDITOR), ("The Editor".into(), false, Err("unknown-source"), Maker::NotConfirmed, None), "no source of others' with a fault in the order");

    // A source of ours answers for its apps, as long as the account has it as
    // the image does.
    let ours = Folders { ours: fresh("ours"), ..Folders::of(&root().join("none")) };
    let config = std::fs::read_to_string(apps.account.join("repo/config")).unwrap();
    let url = config.lines().find_map(|l| l.strip_prefix("url=")).unwrap().to_string();
    std::fs::write(ours.ours.join(format!("{SOURCE}.source")), format!("url={url}\ntitle=Ours\n")).unwrap();
    let own = Apps { folders: ours, ..apps.clone() };
    set_source(&own, SOURCE, "url-is-set", "true");
    let key = own.account.join(format!("repo/{SOURCE}.trustedkeys.gpg"));
    assert_eq!(about(&own, EDITOR).3, Maker::NotConfirmed, "a key of the account's own");
    std::fs::remove_file(key).unwrap();
    assert_eq!(about(&own, EDITOR), ("The Editor".into(), false, Ok("Ours".into()), Maker::Ours, None));
    set_source(&own, SOURCE, "url", "http://127.0.0.1:1/");
    assert_eq!(about(&own, EDITOR).3, Maker::NotConfirmed);

    // One that the image does not know.
    let confirmed = fresh("confirmed").join("list");
    std::fs::write(&confirmed, format!("{SOURCE} {EDITOR}\n")).unwrap();
    let none = Apps { folders: Folders { confirmed, ..Folders::of(&root().join("none")) }, ..apps };
    assert_eq!(about(&none, "org.example.Sure"), ("The Sure".into(), false, Err("unknown-source"), Maker::NotConfirmed, None));
    // Nor its source, but it confirms this app itself.
    assert_eq!(about(&none, EDITOR), ("The Editor".into(), false, Ok(SOURCE.into()), Maker::Confirmed, None));
    set_source(&none, SOURCE, "gpg-verify", "false");
    assert_eq!(about(&none, EDITOR), ("The Editor".into(), false, Ok(SOURCE.into()), Maker::NotConfirmed, None), "a source that is not checked");

    // One that comes with the image is ours, whatever its build called the
    // source. The account's own copy, which is the one that runs, is not.
    let of_image = |account: &Path| Apps { image: none.account.clone(), account: account.into(), folders: Folders::of(&root().join("none")), ..none.clone() };
    let empty = account("http://127.0.0.1:1/x").account;
    assert_eq!(about(&of_image(&empty), EDITOR), ("The Editor".into(), false, Err("unknown-source"), Maker::Ours, None));
    assert_eq!(about(&of_image(&none.account), EDITOR).3, Maker::NotConfirmed);
}

/// Whether the source made an app's package: said only of a source that the
/// image confirms as a whole, by that source's own list.
#[test]
fn who_packaged_an_app() {
    let dir = copied();
    let value = |name: &str, text: &str| format!(r#"<value key="flathub::verification::{name}">{text}</value>"#);
    let custom = format!("<custom>{}{}</custom>", value("verified", "true"), value("website", "example.org"));
    // One whose maker verified it, and one that no list names.
    publish(&dir.join("repo"), &format!("eval \"$(declare -f app | sed 's#</releases>\"#</releases>$SAID\"#')\"\nSAID='{custom}' app org.example.Sure org.example.Platform 1\n\
eval \"$(declare -f app | sed 's#share/app-info/xmls/#share/#')\"\nSAID= app org.example.Quiet org.example.Platform 1"));
    let apps = account(&format!("{}/ok", serve(dir.join("repo"))));
    for id in [EDITOR, "org.example.Sure", "org.example.Quiet"] {
        install(&apps, id);
    }
    let about = |apps: &Apps, id: &str| {
        let a = apps.about(id).unwrap();
        (a.maker, a.publisher, a.is_packaged_by_source)
    };
    let confirmed = |publisher: Option<&str>, is_packaged| (Maker::Confirmed, publisher.map(String::from), is_packaged);
    order(&apps.folders, &format!("{SOURCE} confirmed\n"));
    assert_eq!(about(&apps, EDITOR), confirmed(None, None), "no list yet");
    refresh(&apps).unwrap();
    assert_eq!(about(&apps, EDITOR), confirmed(None, Some(true)));
    assert_eq!(about(&apps, "org.example.Sure"), confirmed(Some("example.org"), Some(false)));
    assert_eq!(about(&apps, "org.example.Quiet"), confirmed(None, None), "the list does not name it");
    // The image confirms the one app, also where it confirms the source.
    std::fs::write(&apps.folders.confirmed, format!("{SOURCE} {EDITOR}\n{SOURCE} org.example.Sure\n")).unwrap();
    for id in [EDITOR, "org.example.Sure"] {
        assert_eq!(about(&apps, id), confirmed(None, None), "{id}");
    }
    std::fs::remove_file(&apps.folders.confirmed).unwrap();
    // A source that the image does not confirm as a whole.
    order(&apps.folders, "");
    assert_eq!(about(&apps, EDITOR), (Maker::NotConfirmed, None, None));
    assert_eq!(about(&apps, "org.example.Sure"), confirmed(Some("example.org"), None));
    // One of ours.
    let ours = Folders { ours: fresh("ours"), ..Folders::of(&root().join("none")) };
    let config = std::fs::read_to_string(apps.account.join("repo/config")).unwrap();
    let url = config.lines().find_map(|l| l.strip_prefix("url=")).unwrap().to_string();
    std::fs::write(ours.ours.join(format!("{SOURCE}.source")), format!("url={url}\ntitle=Ours\n")).unwrap();
    let own = Apps { folders: ours, ..apps };
    set_source(&own, SOURCE, "url-is-set", "true");
    std::fs::remove_file(own.account.join(format!("repo/{SOURCE}.trustedkeys.gpg"))).unwrap();
    assert_eq!(about(&own, "org.example.Sure"), (Maker::Ours, None, None));
}

/// Makes the account's source one that the image keeps: its address and its
/// keys, by their names here, in the image's folders.
fn keep_source(apps: &Apps, address: &str, keys: &[&str]) {
    std::fs::write(apps.folders.others.join(format!("{SOURCE}.flatpakrepo")), format!("[Flatpak Repo]\nTitle=The Shop\nUrl={address}\n")).unwrap();
    let all: Vec<u8> = keys.iter().flat_map(|k| std::fs::read(base().join(format!("{k}.gpg"))).unwrap()).collect();
    std::fs::write(apps.folders.keys.join(format!("{SOURCE}.gpg")), all).unwrap();
}

/// What the sign-in does for the account's sources: the command that starts its
/// own script.
fn script(apps: &Apps) -> String {
    // Beside this crate in the repository; in a build, the image's.
    let beside = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../files/flatpak/rouge-flatpak-remotes");
    let script = if beside.is_file() { beside } else { "/usr/libexec/rouge/flatpak-remotes".into() };
    let folders = [&apps.folders.others, &apps.folders.ours, &apps.folders.keys, &apps.folders.order].map(|f| f.display().to_string()).join(" ");
    format!("sh {} {folders}", script.display())
}

fn sign_in(apps: &Apps) {
    sh(&apps.account, &script(apps));
}

/// Signs all that is published in `repo`, and its list, with these keys alone.
fn sign(repo: &Path, keys: &[&str]) {
    let of = |k: &&str| format!(r#"$(gpg --list-keys --with-colons {k} | sed -n 's/^fpr:*\([^:]*\):$/\1/p' | head -1)"#);
    let keys: Vec<String> = keys.iter().map(of).collect();
    let (each, list) = (keys.join(" "), keys.iter().map(|k| format!("--gpg-sign={k}")).collect::<Vec<_>>().join(" "));
    sh(repo.parent().unwrap(), &format!(
        r#"rm -f repo/objects/*/*.commitmeta; rm -rf repo/summar*
flatpak build-update-repo repo > /dev/null
for r in $(ostree --repo=repo refs); do ostree --repo=repo gpg-sign --gpg-homedir="$GNUPGHOME" "$(ostree --repo=repo rev-parse "$r")" {each} > /dev/null; done
rm -rf repo/summar*; flatpak build-update-repo --no-update-appstream {list} repo > /dev/null"#
    ));
}

/// A system update replaces both keys of a source at once. What is asked for
/// follows them from the next sign-in on, whether the person had switched the
/// source off or not, and nothing that the old keys sign is taken any more.
#[test]
fn both_keys_of_a_source_that_the_image_keeps_are_replaced_at_once() {
    let source = copied();
    let repo = source.join("repo");
    sign(&repo, &["good", "spare"]);
    let address = format!("{}/ok", serve(repo.clone()));
    for was_off in [false, true] {
        let apps = account(&address);
        order(&apps.folders, &format!("{SOURCE} confirmed\n"));
        keep_source(&apps, &address, &["good", "spare"]);
        sign_in(&apps);
        assert_eq!(refresh(&apps), Ok(true));
        change(&apps, &asked(&apps, EDITOR));
        let (own, list) = (apps.account.join(format!("repo/{SOURCE}.trustedkeys.gpg")), apps.account.join(format!("repo/tmp/cache/summaries/{SOURCE}.idx")));
        let (config, mark) = (std::fs::read(apps.account.join("repo/config")).unwrap(), apps.list().unwrap().sources.remove(0).mark);
        assert!(list.is_file() && mark.is_ok());
        let about = || apps.about(EDITOR).map(|a| (a.maker, a.is_listed)).unwrap();
        assert_eq!(about(), (Maker::Confirmed, true));
        // Nothing to put right: nothing is touched.
        sign_in(&apps);
        assert!(list.is_file() && std::fs::read(apps.account.join("repo/config")).unwrap() == config);

        if was_off {
            sh(&apps.account, &format!("flatpak remote-modify --user --disable {SOURCE}"));
        }
        // The new image is there and nobody has signed in yet: no use is made
        // of the source, and which one it is cannot be told.
        keep_source(&apps, &address, &["other", "next"]);
        let refused = if was_off { Reason::SourceOff } else { Reason::BadSignature };
        assert_eq!(apps.look(EDITOR, SOURCE).err(), Some(refused));
        assert_eq!(apps.list().unwrap().sources.remove(0).mark, Err("not-known"));
        assert_eq!(about(), (Maker::NotConfirmed, false));

        sign_in(&apps);
        assert_eq!(std::fs::read(&own).unwrap(), std::fs::read(apps.folders.keys.join(format!("{SOURCE}.gpg"))).unwrap());
        let now = apps.list().unwrap().sources.remove(0);
        assert_eq!((list.exists(), now.catalogue.err()), (false, Some("never-fetched")), "both are asked for anew");
        assert_eq!((now.mark, now.is_on), (mark, !was_off), "the same source, off if it was");
        assert_eq!(about(), (Maker::Confirmed, false), "no name from the catalogue that went");
        if was_off {
            sh(&apps.account, &format!("flatpak remote-modify --user --enable {SOURCE}"));
        }
        // The source still signs with the old two.
        assert_eq!(apps.look(EDITOR, SOURCE).err(), Some(Reason::BadSignature));
        assert_eq!(refresh(&apps), Err(Reason::BadSignature));
        let update = Ask::Update { id: EDITOR.into(), installations: None };
        assert_eq!(pull(&apps, &update), Err((Reason::BadSignature, None)));

        // And then with the new two alone: first what it had before.
        sign(&repo, &["other", "next"]);
        assert!(refresh(&apps).is_ok() && apps.list().unwrap().sources[0].catalogue.is_ok());
        assert_eq!(about(), (Maker::Confirmed, true));
        assert_eq!(soon(&apps, &update), (Ok(vec![]), vec![]));
        publish(&repo, "app org.example.Editor org.example.Platform 2");
        sign(&repo, &["other", "next"]);
        assert!(refresh(&apps).is_ok());
        change(&apps, &update);
        assert_eq!(apps.look(EDITOR, SOURCE).unwrap().commit, build(&apps, EDITOR));
        sign(&repo, &["good", "spare"]);
    }
}

/// Puts in `repo`'s place a new build of all that the first source has, made
/// for the collection `apps`, with a list that says `list`.
fn republish(repo: &Path, apps: Option<&str>, list: Option<&str>) {
    let option = |c: Option<&str>| c.map(|c| format!("--collection-id={c}")).unwrap_or_default();
    let key = r#"$(gpg --list-keys --with-colons good | sed -n 's/^fpr:*\([^:]*\):$/\1/p')"#;
    let named = list.map_or("config unset core.collection-id".into(), |c| format!("config set core.collection-id {c}"));
    // A build's time is in seconds, and an update takes none that is older.
    sh(repo.parent().unwrap(), &format!(
        r#"sleep 1; rm -rf repo; ostree init --repo=repo --mode=archive-z2 {}
flatpak build-commit-from --no-update-summary --gpg-sign="{key}" --src-repo="$BASE/repo" repo $(ostree --repo="$BASE/repo" refs | grep -E '^(app|runtime)/') > /dev/null
ostree --repo=repo {named}
flatpak build-update-repo --gpg-sign="{key}" repo > /dev/null"#,
        option(apps)
    ));
}

/// A source that the image names a collection for takes only what was published
/// for it, in an account from before too, and still only what is signed.
#[test]
fn a_source_with_a_collection_takes_only_what_was_published_for_it() {
    const OURS: &str = "org.example.Shop";
    let source = copied();
    let repo = source.join("repo");
    let address = format!("{}/ok", serve(repo.clone()));
    let image = |apps: &Apps| {
        keep_source(apps, &address, &["good"]);
        let file = apps.folders.others.join(format!("{SOURCE}.flatpakrepo"));
        let text = std::fs::read_to_string(&file).unwrap();
        std::fs::write(file, format!("{text}CollectionID={OURS}\n")).unwrap();
    };
    let bound = |apps: &Apps| std::fs::read_to_string(apps.account.join("repo/config")).unwrap().contains(&format!("collection-id={OURS}\n"));
    let new_account = || {
        let apps = account(&address);
        order(&apps.folders, &format!("{SOURCE} confirmed\n"));
        apps
    };
    let update = Ask::Update { id: EDITOR.into(), installations: None };

    // From before: installed while neither the image nor the source named it.
    republish(&repo, None, None);
    let before = new_account();
    keep_source(&before, &address, &["good"]);
    sign_in(&before);
    assert_eq!(refresh(&before), Ok(true));
    change(&before, &asked(&before, EDITOR));
    assert!(!bound(&before));

    // The new image: no use is made of the source until the sign-in.
    republish(&repo, Some(OURS), Some(OURS));
    image(&before);
    assert_eq!(before.look(EDITOR, SOURCE).err(), Some(Reason::BadSignature));
    sign_in(&before);
    assert!(bound(&before));
    assert_eq!(refresh(&before), Ok(true));
    change(&before, &update);

    let new = new_account();
    image(&new);
    sign_in(&new);
    assert!(bound(&new));
    assert_eq!(refresh(&new), Ok(true));
    change(&new, &asked(&new, EDITOR));

    let here = build(&before, EDITOR);
    for other in [None, Some("org.example.Other")] {
        republish(&repo, other, Some(OURS));
        let none = new_account();
        image(&none);
        sign_in(&none);
        assert_eq!(refresh(&none), Ok(true), "{other:?}");
        assert_eq!(pull(&none, &asked(&none, EDITOR)), Err((Reason::BadSignature, None)), "{other:?}");
        assert!(installed(&none).is_empty(), "{other:?}");
        assert!(refresh(&before).is_ok(), "{other:?}");
        assert_eq!(pull(&before, &update), Err((Reason::BadSignature, None)), "{other:?}");
        assert_eq!(before.in_account().unwrap().into_iter().find(|i| i.piece.id == EDITOR).unwrap().commit, here, "{other:?}");
    }

    // The list needs its signature as before: none, and one by another key.
    let unsigned = "rm repo/*.sig repo/summaries/*.sig";
    let by_another = r#"rm -rf repo/summar*; flatpak build-update-repo --gpg-sign="$(gpg --list-keys --with-colons other | sed -n 's/^fpr:*\([^:]*\):$/\1/p')" repo > /dev/null"#;
    for spoil in [unsigned, by_another] {
        republish(&repo, Some(OURS), Some(OURS));
        sh(&source, spoil);
        let none = new_account();
        image(&none);
        sign_in(&none);
        assert_eq!(refresh(&none), Err(Reason::BadSignature), "{spoil}");
    }
}

/// Of a source that the image does not keep, as Flathub is, a system update
/// changes the key in an account that has the old one, and nothing else.
#[test]
fn a_new_key_reaches_an_account_of_a_source_that_the_image_does_not_keep() {
    let source = copied();
    let repo = source.join("repo");
    sign(&repo, &["good"]);
    let served = serve(repo.clone());
    let images = |apps: &Apps, keys: &str| {
        let key = format!("$(cat {keys} /dev/null | base64 -w0)");
        sh(base(), &format!("printf '[Flatpak Repo]\\nTitle=The Shop\\nUrl=https://shop.invalid/\\nGPGKey=%s\\n' \"{key}\" > {}/{SOURCE}.flatpakrepo", apps.folders.others.display()));
    };
    let own = |apps: &Apps| apps.account.join(format!("repo/{SOURCE}.trustedkeys.gpg"));
    let config = |apps: &Apps| std::fs::read_to_string(apps.account.join("repo/config")).unwrap();
    for was_off in [false, true] {
        sign(&repo, &["good"]);
        // At an address of the person's own, as a mirror: the image's is another.
        let apps = account(&format!("{served}/ok"));
        images(&apps, "good.gpg");
        assert_eq!(refresh(&apps), Ok(true));
        change(&apps, &asked(&apps, EDITOR));
        let list = apps.account.join(format!("repo/tmp/cache/summaries/{SOURCE}.idx"));
        // The key as ostree wrote it has other bytes than the image's, and is
        // not written anew for that.
        let first = (std::fs::read(own(&apps)).unwrap(), config(&apps));
        assert_ne!(first.0, std::fs::read(base().join("good.gpg")).unwrap());
        sign_in(&apps);
        assert!(list.is_file());
        assert_eq!((std::fs::read(own(&apps)).unwrap(), config(&apps)), first);

        if was_off {
            sh(&apps.account, &format!("flatpak remote-modify --user --disable {SOURCE}"));
        }
        let entry = config(&apps);
        images(&apps, "other.gpg");
        sign_in(&apps);
        assert_eq!(std::fs::read(own(&apps)).unwrap(), std::fs::read(base().join("other.gpg")).unwrap());
        assert_eq!(config(&apps), entry, "the mirror, and the switch");
        assert!(!list.exists(), "asked for anew");
        if was_off {
            assert_eq!(apps.look(EDITOR, SOURCE).err(), Some(Reason::SourceOff));
            sh(&apps.account, &format!("flatpak remote-modify --user --enable {SOURCE}"));
        }
        // What the old key signs is refused, and with the new one the app is
        // updated.
        assert_eq!(refresh(&apps), Err(Reason::BadSignature));
        publish(&repo, &format!("app org.example.Editor org.example.Platform {}", if was_off { 3 } else { 2 }));
        sign(&repo, &["other"]);
        assert!(refresh(&apps).is_ok());
        let update = Ask::Update { id: EDITOR.into(), installations: None };
        change(&apps, &update);
        assert_eq!(apps.look(EDITOR, SOURCE).unwrap().commit, build(&apps, EDITOR));

        // A file that is gone or damaged is written again; an image file that
        // cannot be read changes nothing; an empty line withdraws the key.
        for damage in ["rm", "echo nonsense >", "ln -sfn /dev/null"] {
            sh(&apps.account, &format!("{damage} {}", own(&apps).display()));
            sign_in(&apps);
            assert!(own(&apps).symlink_metadata().unwrap().is_file());
            assert_eq!(std::fs::read(own(&apps)).unwrap(), std::fs::read(base().join("other.gpg")).unwrap(), "{damage}");
        }
        let file = apps.folders.others.join(format!("{SOURCE}.flatpakrepo"));
        // With no such line there is nothing to say of keys.
        std::fs::write(&file, "[Flatpak Repo]\n").unwrap();
        sign_in(&apps);
        assert_eq!(std::fs::read(own(&apps)).unwrap(), std::fs::read(base().join("other.gpg")).unwrap(), "no line");
        for bad in ["[Flatpak Repo]\nGPGKey=!!\n", "[Flatpak Repo]\nGPGKey=bm9uc2Vuc2U=\n"] {
            std::fs::write(&file, bad).unwrap();
            assert!(!run(&apps.account, &script(&apps)).status.success(), "{bad}");
            assert_eq!(std::fs::read(own(&apps)).unwrap(), std::fs::read(base().join("other.gpg")).unwrap(), "{bad}");
        }
        images(&apps, "");
        sign_in(&apps);
        assert_eq!(std::fs::read(own(&apps)).unwrap(), b"");
        assert_eq!(refresh(&apps), Err(Reason::BadSignature));
    }
}

/// Keys that are all withdrawn, with none in their place: it is no source of the
/// image's any more, and what is installed stays.
#[test]
fn a_source_whose_keys_are_all_withdrawn_gives_nothing() {
    let address = format!("{}/ok", serve(base().join("repo")));
    let apps = account(&address);
    order(&apps.folders, &format!("{SOURCE} confirmed\nother\n"));
    keep_source(&apps, &address, &["good"]);
    sign_in(&apps);
    add_source(&apps, "other", &address);
    change(&apps, &asked(&apps, EDITOR));
    let seen = || {
        let (list, about) = (apps.list().unwrap(), apps.about(EDITOR).unwrap());
        (list.sources.into_iter().map(|s| s.name).collect::<Vec<_>>(), list.apps[0].update, about.maker, about.title)
    };
    assert_eq!(seen(), (vec![SOURCE.into(), "other".into()], Ok(false), Maker::Confirmed, Ok("The Shop".into())));
    keep_source(&apps, &address, &[]);
    let gone = (vec!["other".to_string()], Err("unknown-source"), Maker::NotConfirmed, Err("unknown-source"));
    // From the start of the new image on. The sign-in then takes them from the
    // account too.
    assert_eq!(seen(), gone);
    sign_in(&apps);
    assert_eq!(seen(), gone);
    assert_eq!(std::fs::read(apps.account.join(format!("repo/{SOURCE}.trustedkeys.gpg"))).unwrap(), b"");
    assert_eq!(apps.look(EDITOR, SOURCE).err(), Some(Reason::UnknownSource));
    assert_eq!(pull(&apps, &Ask::Update { id: EDITOR.into(), installations: None }), Err((Reason::UnknownSource, None)));
    assert_eq!(apps.look(EDITOR, "other").unwrap().can, Ok(Can::OtherSource));
}

/// What the account's configuration says of its source.
fn entry(apps: &Apps) -> BTreeSet<String> {
    let config = std::fs::read_to_string(apps.account.join("repo/config")).unwrap();
    let lines = config.lines().skip_while(|l| *l != format!("[remote \"{SOURCE}\"]")).skip(1).take_while(|l| !l.starts_with('['));
    lines.filter(|l| !l.is_empty()).map(String::from).collect()
}

/// The sign-in puts right each thing that is not as the image has it, and
/// touches nothing when all is.
#[test]
fn the_sign_in_puts_a_kept_source_right() {
    let address = "http://127.0.0.1:1/x";
    let read = |apps: &Apps| {
        let key = apps.account.join(format!("repo/{SOURCE}.trustedkeys.gpg"));
        (entry(apps), key.symlink_metadata().ok().map(|m| (m.is_file(), std::fs::read(&key).ok())))
    };
    let changes: &[(&str, &str)] = &[
        ("gpg-verify", "false"), ("gpg-verify-summary", "false"), ("url", "http://127.0.0.1:2/"), ("url-is-set", "false"), ("xa.title", "Other"),
        ("xa.title-is-set", "false"), ("gpgkeypath", "/etc/keys"), ("gpgkeypath", ""), ("xa.nodeps", "false"), ("xa.nodeps", "true"),
    ];
    for kind in ["ours", "", " apps-only"] {
        let apps = account(address);
        order(&apps.folders, &format!("{SOURCE}{kind}\n").replace("ours", ""));
        if kind == "ours" {
            std::fs::remove_file(apps.folders.others.join(format!("{SOURCE}.flatpakrepo"))).unwrap();
            std::fs::write(apps.folders.ours.join(format!("{SOURCE}.source")), format!("url={address}\ntitle=The Shop\n")).unwrap();
        } else {
            keep_source(&apps, address, &["good", "spare"]);
        }
        sign_in(&apps);
        let source = sources::of_image(&apps.folders).remove(0);
        let (good, key) = (read(&apps), apps.account.join(format!("repo/{SOURCE}.trustedkeys.gpg")));
        assert_eq!((good.0.contains("xa.nodeps=true"), good.1.is_some(), sources::check(&source, &apps.account)), (kind == " apps-only", kind != "ours", Ok(())));
        let is_put_right = |what: &str| {
            assert_ne!(read(&apps), good, "{kind}: {what}: nothing was changed");
            sign_in(&apps);
            assert_eq!(read(&apps), good, "{kind}: {what}");
            // And then nothing is written.
            let config = apps.account.join("repo/config");
            let of = |p: &Path| std::os::unix::fs::MetadataExt::ino(&std::fs::metadata(p).unwrap());
            let before = of(&config);
            sign_in(&apps);
            assert_eq!(of(&config), before, "{kind}: {what}");
        };
        for (name, value) in changes {
            if !good.0.contains(&format!("{name}={value}")) {
                set_source(&apps, SOURCE, name, value);
                is_put_right(&format!("{name}={value}"));
            }
        }
        for keys in [Some("good"), Some("other"), Some("nothing"), None] {
            let _ = std::fs::remove_file(&key);
            match keys {
                Some("nothing") => std::fs::write(&key, "").unwrap(),
                Some(name) => drop(std::fs::copy(base().join(format!("{name}.gpg")), &key).unwrap()),
                None if kind == "ours" => continue,
                None => {}
            }
            is_put_right(&format!("keys: {keys:?}"));
        }
        for to in [PathBuf::from("nowhere"), base().join("good.gpg")] {
            let _ = std::fs::remove_file(&key);
            std::os::unix::fs::symlink(&to, &key).unwrap();
            is_put_right(&format!("a link to {to:?}"));
        }
        // One that the person switched off stays so, whatever else is put right.
        set_source(&apps, SOURCE, "xa.disable", "true");
        set_source(&apps, SOURCE, "xa.title", "Other");
        sign_in(&apps);
        assert_eq!(read(&apps), (good.0.iter().cloned().chain(["xa.disable=true".into()]).collect(), good.1.clone()));
    }
}

/// A sign-in that ends between any two of its steps, for an account that has
/// the source with the keys from before, and for one that never had it. Its entry
/// is never there without a key file of its own, and the next sign-in makes all
/// of it right.
#[test]
fn a_sign_in_that_is_cut_is_made_good_by_the_next() {
    // Before a step that changes something: ends the script, or fails.
    let tools = fresh("tools");
    for name in ["rm", "cp", "mv", "ostree"] {
        program(&tools.join(name), r#"case "$*" in *" config get "*) ;; *)
  n=$(($(cat "$CUT/n") + 1)); echo $n > "$CUT/n"; echo "${0##*/}" >> "$CUT/steps"
  if [ $n = "$AT" ]; then [ -z "$FAILS" ] || exit 1; kill -9 $PPID; exit 1; fi ;;
esac
PATH=${PATH#*:}; exec "${0##*/}" "$@""#);
    }
    let address = format!("{}/ok", serve(base().join("repo")));
    for (had_it, fails) in [(true, false), (false, false), (true, true)] {
        for at in 1.. {
            let apps = account(&address);
            order(&apps.folders, &format!("{SOURCE} apps-only\n"));
            if had_it {
                keep_source(&apps, &address, &["good"]);
                sign_in(&apps);
                refresh(&apps).unwrap();
                set_source(&apps, SOURCE, "xa.disable", "true");
            } else {
                sh(&apps.account, &format!("ostree --repo=repo remote delete {SOURCE}"));
            }
            keep_source(&apps, &address, &["other", "next"]);
            let before = entry(&apps);
            let cut = fresh("cut");
            std::fs::write(cut.join("n"), "0").unwrap();
            let set = format!("export CUT={} AT={at} FAILS={} PATH={}:$PATH", cut.display(), if fails { "yes" } else { "" }, tools.display());
            let is_whole = run(&apps.account, &format!("{set}; {}", script(&apps))).status.success();
            let steps = std::fs::read_to_string(cut.join("steps")).unwrap();
            let steps: Vec<&str> = steps.lines().collect();
            if is_whole {
                // One whose keys alone were others is right without the last.
                assert_eq!((steps, at), (vec!["rm", "rm", "cp", "mv", "ostree"], if fails { 5 } else { 6 }));
                assert_eq!(entry(&apps).contains("xa.disable=true"), had_it);
                break;
            }
            let (key, list) = (apps.account.join(format!("repo/{SOURCE}.trustedkeys.gpg")), apps.account.join(format!("repo/tmp/cache/summaries/{SOURCE}.idx")));
            assert!(entry(&apps).is_empty() || key.is_file(), "{had_it} {at}: an entry with no keys of its own");
            if at <= 4 {
                assert_eq!(entry(&apps), before, "{had_it} {at}: the entry is the last");
            }
            // Its list went first: none that the keys from before signed is left
            // beside the new ones.
            assert!(!list.exists() || (std::fs::read(&key).unwrap() == std::fs::read(base().join("good.gpg")).unwrap() && at == 1), "{had_it} {at}");
            sign_in(&apps);
            let source = sources::of_image(&apps.folders).remove(0);
            assert_eq!((sources::check(&source, &apps.account), list.exists()), (Ok(()), false), "{had_it} {at}");
            assert_eq!(entry(&apps).contains("xa.disable=true"), had_it, "{had_it} {at}");
        }
    }
}

/// With a fault in the order nobody knows what it says of a source of others':
/// none is added or changed. Ours is.
#[test]
fn a_sign_in_with_a_fault_in_the_order_leaves_the_others() {
    let address = "http://127.0.0.1:1/x";
    let apps = account(address);
    keep_source(&apps, address, &["good"]);
    std::fs::write(apps.folders.ours.join("ours.source"), format!("url={address}\ntitle=Ours\n")).unwrap();
    let before = entry(&apps);
    let ends = || run(&apps.account, &script(&apps)).status.code();
    for fault in ["", "nonsense\n", "rouge-sources 1\nshop apps-onl\n", "rouge-sources 1\nshop apps-only\nshop\n", "rouge-sources 1\nshop \n"] {
        std::fs::write(&apps.folders.order, fault).unwrap();
        assert_eq!((ends(), entry(&apps) == before, sources::of_image(&apps.folders).len()), (Some(1), true, 1), "{fault:?}");
    }
    std::fs::remove_file(&apps.folders.order).unwrap();
    assert_eq!((ends(), entry(&apps) == before), (Some(1), true), "none");
    let names = run(&apps.account, "flatpak remotes --user --show-disabled --columns=name | sort | tr '\\n' ' '");
    assert_eq!(String::from_utf8_lossy(&names.stdout), format!("ours {SOURCE} "));
    order(&apps.folders, "# x\n\nours\nshop confirmed apps-only\n");
    assert_eq!((ends(), entry(&apps).contains("xa.nodeps=true"), sources::of_image(&apps.folders).len()), (Some(0), true, 2));
}

/// The sign-in and the service agree on what a source's name may be.
#[test]
fn the_sign_in_knows_a_name_as_the_service_does() {
    let apps = account("http://127.0.0.1:1/x");
    let (longest, over) = ("n".repeat(255), "n".repeat(256));
    let names = [
        ("flathub", true), ("our_source-2", true), ("a.b", true), ("_x", true), ("9", true), ("X.", true), (longest.as_str(), true),
        (over.as_str(), false), (".x", false), ("-x", false), ("../x", false), ("a/b", false), ("a b", false), ("a\"]", false), ("a*", false), ("\u{e9}", false), ("a\t", false),
    ];
    for (name, may) in names {
        order(&apps.folders, &format!("{name}\n"));
        let signs_in = run(&apps.account, &script(&apps)).status.success();
        assert_eq!((signs_in, crate::wire::is_source_name(name)), (may, may), "{name:?}");
    }
}

/// To publish an app with a part of its own, and what apps share.
const PARTS: &str = r#"
part() { # APP PART [RUNTIME]: the app, and a part that it declares
  app "$1" "${3:-org.example.Platform}" 1
  printf '\n[Extension %s]\ndirectory=extra\nversion=1\n' "$2" >> "$1/metadata"
  flatpak build-export repo "$1" stable
  shared "$2" "\n[ExtensionOf]\nref=app/$1/$ARCH/stable\n"
}
shared() { # ID EXTRA-METADATA
  mkdir -p "$1/files"; date +%N > "$1/files/x"; printf '[Runtime]\nname=%s\n%b' "$1" "$2" > "$1/metadata"
  flatpak build-export --runtime --files=files repo "$1" 1
}
declare -f part shared > shared.sh
"#;

/// A source that gives apps only: a runtime that it has too is not used, for its
/// own apps neither, and nothing else comes from it than the parts of those. Each
/// time with the same source without that word beside it.
#[test]
fn a_source_that_gives_apps_only_gives_nothing_shared() {
    let (shop, other) = (copied(), copied());
    publish(&shop.join("repo"), &format!(r#"{PARTS}
part org.example.Own org.example.Own.Extra
part org.example.Taker org.example.Shared.Extra
shared org.example.Only ''"#));
    publish(&other.join("repo"), "app org.example.Alone org.example.Only 1");
    let (address, others) = (format!("{}/ok", serve(shop.join("repo"))), format!("{}/ok", serve(other.join("repo"))));
    let with = |words: &str, has_other: bool| {
        let apps = account(&address);
        order(&apps.folders, &format!("{SOURCE}{words}\nother\n"));
        keep_source(&apps, &address, &["good"]);
        sign_in(&apps);
        if has_other {
            add_source(&apps, "other", &others);
        }
        apps
    };

    // It is the only one with the runtime. Flatpak's own command holds to the
    // rule as well.
    let (only, any) = (with(" confirmed apps-only", false), with(" confirmed", false));
    let seen = |apps: &Apps| (apps.look(EDITOR, SOURCE).map(|l| (l.can, l.brings.len())).unwrap(), soon(apps, &asked(apps, EDITOR)).0.map(|parts| parts.len()));
    assert_eq!(seen(&only), ((Ok(Can::NoRuntime), 0), Err(Reason::NoRuntime)));
    assert_eq!(seen(&any), ((Ok(Can::Yes), 3), Ok(4)));
    let command = |apps: &Apps| run(&apps.account, &format!("flatpak install --user -y --noninteractive {SOURCE} {EDITOR}")).status.success();
    assert_eq!((command(&only), command(&any)), (false, true));

    // Another source has it as well.
    let (only, any) = (with(" apps-only", true), with("", true));
    let from = |apps: &Apps, id: &str| {
        let parts = pull(apps, &asked(apps, id)).unwrap();
        parts.iter().map(|p| format!("{} {}", p.piece.split('/').nth(1).unwrap(), p.source)).collect::<BTreeSet<_>>()
    };
    let platform = |source: &str| ["", ".Extra", ".Locale"].map(|part| format!("org.example.Platform{part} {source}"));
    let own = ["org.example.Own", "org.example.Own.Extra"].map(|id| format!("{id} {SOURCE}"));
    assert_eq!(from(&only, "org.example.Own"), own.iter().cloned().chain(platform("other")).collect());
    assert_eq!(from(&any, "org.example.Own"), own.into_iter().chain(platform(SOURCE)).collect());

    // An app that brings a part which is not its own: neither half takes it.
    assert_eq!(pull(&only, &asked(&only, "org.example.Taker")), Err((Reason::Failed, None)));
    let late = with("", true);
    let parts = pull(&late, &asked(&late, "org.example.Taker")).unwrap();
    assert!(parts.iter().any(|p| p.piece.contains("/org.example.Shared.Extra/")));
    order(&late.folders, &format!("{SOURCE} apps-only\n"));
    assert_eq!(halves::place(&late, &fresh("home"), &parts), Err((Reason::Failed, None)));
    assert!(installed(&late).is_empty() && installed(&only).is_empty());

    // An app of the other source needs what this one alone has: not even asked.
    let alone = |apps: &Apps| {
        let commit = apps.look("org.example.Alone", "other").unwrap().commit;
        let (parts, asks) = soon(apps, &Ask::Install { id: "org.example.Alone".into(), source: "other".into(), commit });
        (parts.map(|p| p.len()), asks)
    };
    assert_eq!(alone(&only), (Err(Reason::NoRuntime), vec!["".into()]));
    assert_eq!(alone(&any), (Ok(2), vec![SOURCE.into(), "".into()]));

    // A shared part that the person took from it by hand gets nothing newer
    // here. The parts of its own apps do.
    for apps in [&only, &any] {
        change(apps, &asked(apps, "org.example.Own"));
        sh(&apps.account, &format!("flatpak install --user -y --noninteractive {SOURCE} runtime/org.example.Only//1"));
    }
    publish(&shop.join("repo"), "source shared.sh; shared org.example.Only ''; shared org.example.Own.Extra \"\\n[ExtensionOf]\\nref=app/org.example.Own/$ARCH/stable\\n\"");
    let newer = |apps: &Apps| {
        let (apps, shared) = apps.ask_all(&|| {}).unwrap();
        (apps.len(), shared.into_iter().collect::<BTreeSet<_>>())
    };
    assert_eq!(newer(&only), (0, ids(&["org.example.Own.Extra"])));
    assert_eq!(newer(&any), (0, ids(&["org.example.Only", "org.example.Own.Extra"])));
    let parts = pull(&only, &Ask::Shared).unwrap();
    assert_eq!(parts.iter().map(|p| p.piece.split('/').nth(1).unwrap()).collect::<Vec<_>>(), ["org.example.Own.Extra"]);
}

/// Nor what another source's apps would use, whatever its own app is called:
/// not beside those that are here, and not before one that comes later. An app
/// with parts of its own, its translation among them, comes and is updated.
#[test]
fn a_source_that_gives_apps_only_gives_nothing_that_others_would_use() {
    let (shop, other) = (copied(), copied());
    let script = r#"
source shared.sh
part org.example.Own org.example.Own.Extra org.example.Base
printf '\n[Extension org.example.Own.Locale]\ndirectory=share/locale\nversion=1\nlocale-subset=true\n' >> org.example.Own/metadata
flatpak build-export repo org.example.Own stable
shared org.example.Own.Locale "\n[ExtensionOf]\nref=app/org.example.Own/$ARCH/stable\n"
"#;
    // An app that is called as the other source's runtime is, with a part that
    // this one declares and does not bring by itself.
    publish(&shop.join("repo"), &format!("{PARTS}{script}part org.example.Platform org.example.Platform.Later org.example.Base"));
    publish(&other.join("repo"), &format!("{PARTS}shared org.example.Base ''"));
    let (address, others) = (format!("{}/ok", serve(shop.join("repo"))), format!("{}/ok", serve(other.join("repo"))));
    let with = |words: &str| {
        let apps = account(&address);
        order(&apps.folders, &format!("{SOURCE}{words}\nother\n"));
        keep_source(&apps, &address, &["good"]);
        sign_in(&apps);
        add_source(&apps, "other", &others);
        apps
    };
    let odd = |apps: &Apps| pull(apps, &asked(apps, "org.example.Platform"));
    let editor = |apps: &Apps| {
        let commit = apps.look(EDITOR, "other").unwrap().commit;
        pull(apps, &Ask::Install { id: EDITOR.into(), source: "other".into(), commit })
    };
    let put = |apps: &Apps, parts: Result<Vec<Part>, halves::Failure>| parts.and_then(|parts| halves::place(apps, &fresh("home"), &parts));
    let refused = || Err((Reason::Failed, None));

    for words in ["", " apps-only"] {
        // The other source's app first, then the part; and the other way round.
        let (one, two) = (with(words), with(words));
        assert_eq!(put(&one, editor(&one)), Ok(PLACED));
        assert_eq!(put(&two, odd(&two)), Ok(PLACED), "nothing here would use it yet");
        let (first, then) = (put(&one, odd(&one)), put(&two, editor(&two)));
        if words.is_empty() {
            assert_eq!((first, then), (Ok(PLACED), Ok(PLACED)), "what the rule is for");
            continue;
        }
        assert_eq!((first, then), (refused(), refused()));
        assert!(!installed(&two).contains(EDITOR) && !installed(&two).contains("org.example.Platform.Locale"));
        // Once the app that brought it is gone, so is the part.
        assert_eq!(halves::remove(&two, &fresh("home"), "org.example.Platform", &read(&two, "org.example.Platform")), Ok(GONE));
        assert_eq!(put(&two, editor(&two)), Ok(PLACED));
        assert!(!installed(&two).contains("org.example.Platform.Later"));

        // The second half asks it too, of what it is about to put in place.
        let late = with("");
        assert_eq!(put(&late, odd(&late)), Ok(PLACED));
        let parts = editor(&late);
        order(&late.folders, &format!("{SOURCE} apps-only\n"));
        assert_eq!(put(&late, parts), refused());
        assert!(!installed(&late).contains(EDITOR));

        // Both here, by the flatpak command. The other source's app is updated,
        // until there is a newer one of the part.
        let both = with("");
        assert!(put(&both, odd(&both)).and(put(&both, editor(&both))).is_ok());
        order(&both.folders, &format!("{SOURCE} apps-only\nother\n"));
        // An app with parts of its own beside all that.
        for apps in [&one, &both] {
            assert_eq!(put(apps, pull(apps, &asked(apps, "org.example.Own"))), Ok(PLACED));
            assert!(installed(apps).is_superset(&ids(&["org.example.Own", "org.example.Own.Extra", "org.example.Own.Locale"])));
        }
        let update = |apps: &Apps, id: &str| put(apps, pull(apps, &Ask::Update { id: id.into(), installations: None }));
        publish(&other.join("repo"), "app org.example.Editor org.example.Platform 2");
        assert_eq!((update(&one, EDITOR), update(&both, EDITOR)), (Ok(PLACED), Ok(PLACED)));
        publish(&shop.join("repo"), &format!("{script}part org.example.Platform org.example.Platform.Later org.example.Base"));
        publish(&other.join("repo"), "app org.example.Editor org.example.Platform 3");
        for apps in [&one, &both] {
            let (newer, shared) = apps.ask_all(&|| {}).unwrap();
            assert!(!shared.iter().any(|id| id == "org.example.Platform.Later") && newer.iter().any(|(id, _)| id == "org.example.Own"), "{newer:?} {shared:?}");
            assert_eq!(update(apps, "org.example.Own"), Ok(PLACED));
            assert!(pull(apps, &Ask::Shared).is_ok());
        }
        assert_eq!((update(&one, EDITOR), update(&both, EDITOR)), (Ok(PLACED), refused()));
        sh(&both.account, "flatpak uninstall --user -y --noninteractive org.example.Platform.Later");
        assert_eq!(update(&both, EDITOR), Ok(PLACED));
    }
}

/// A runtime that somebody took by hand from a source that gives apps only: no
/// app that would run on it is installed. One that is here already is updated
/// until there is a newer one of the runtime. Removed by hand, with the part
/// that came with it, they come from the other source.
#[test]
fn a_runtime_by_hand_from_a_source_that_gives_apps_only() {
    let (shop, other) = (copied(), copied());
    let address = format!("{}/ok", serve(shop.join("repo")));
    let apps = account(&address);
    order(&apps.folders, &format!("{SOURCE} apps-only\nother\n"));
    keep_source(&apps, &address, &["good"]);
    sign_in(&apps);
    add_source(&apps, "other", &format!("{}/ok", serve(other.join("repo"))));
    sh(&apps.account, &format!("flatpak install --user -y --noninteractive {SOURCE} runtime/org.example.Platform//1"));
    let commit = apps.look(EDITOR, "other").unwrap().commit;
    assert_eq!(pull(&apps, &Ask::Install { id: EDITOR.into(), source: "other".into(), commit }), Err((Reason::Failed, None)));
    assert_eq!(pull(&apps, &asked(&apps, EDITOR)), Err((Reason::Failed, None)), "nor an app of its own");
    sh(&apps.account, &format!("flatpak install --user -y --noninteractive other {EDITOR}"));
    let update = || pull(&apps, &Ask::Update { id: EDITOR.into(), installations: None }).and_then(|parts| halves::place(&apps, &fresh("home"), &parts));
    publish(&other.join("repo"), "app org.example.Editor org.example.Platform 2; app org.example.Second org.example.Platform 1");
    assert_eq!(update(), Ok(PLACED));
    let commit = apps.look("org.example.Second", "other").unwrap().commit;
    let second = Ask::Install { id: "org.example.Second".into(), source: "other".into(), commit };
    assert_eq!(pull(&apps, &second), Err((Reason::Failed, None)), "nor beside one that has it already");
    publish(&shop.join("repo"), MORE_OF_PLATFORM);
    publish(&other.join("repo"), "app org.example.Editor org.example.Platform 3");
    assert_eq!(apps.ask_all(&|| {}).map(|(apps, shared)| (apps.len(), shared)), Ok((1, vec![])));
    // Each that the journal names.
    for piece in ["org.example.Platform", "org.example.Platform.Extra"] {
        assert_eq!(update(), Err((Reason::Failed, None)), "{piece}");
        sh(&apps.account, &format!("flatpak uninstall --user -y --noninteractive --force-remove runtime/{piece}//1"));
    }
    assert_eq!(update(), Ok(PLACED));
    change(&apps, &second);
    let shared: BTreeSet<_> = apps.in_account().unwrap().into_iter().map(|i| format!("{} {}", i.piece.id, i.source)).collect();
    assert!(["org.example.Platform other", "org.example.Platform.Extra other"].iter().all(|i| shared.contains(*i)), "{shared:?}");
}

/// Publishes a new build of the runtime.
const MORE_OF_PLATFORM: &str = r#"ostree --repo=repo checkout -U "runtime/org.example.Platform/$ARCH/1" new; echo more > new/files/more; flatpak build-export --runtime --files=files repo new 1"#;

/// What an app runs on never comes from a source that gives apps only, by what
/// name ever: for an app of its own neither.
#[test]
fn a_source_that_gives_apps_only_gives_no_app_its_runtime() {
    let (shop, other) = (copied(), copied());
    // By its name the runtime is a part of the shop's own app. One app there
    // runs on it, and one declares it as an extension.
    publish(&shop.join("repo"), &format!("{PARTS}app org.example.Own org.example.Own.Base 1\npart org.example.Half org.example.Half.Base"));
    publish(&shop.join("repo"), "source shared.sh; shared org.example.Own.Base ''");
    publish(&other.join("repo"), &format!("{PARTS}shared org.example.Half.Base ''\napp org.example.Guest org.example.Half.Base 1"));
    let (address, others) = (format!("{}/ok", serve(shop.join("repo"))), format!("{}/ok", serve(other.join("repo"))));
    let with = |words: &str| {
        let apps = account(&address);
        order(&apps.folders, &format!("{SOURCE}{words}\nother\n"));
        keep_source(&apps, &address, &["good"]);
        sign_in(&apps);
        add_source(&apps, "other", &others);
        apps
    };
    let own = |apps: &Apps| (apps.look("org.example.Own", SOURCE).unwrap().can, pull(apps, &asked(apps, "org.example.Own")).map(|p| p.len()));
    let (only, any) = (with(" apps-only"), with(""));
    assert_eq!(own(&only), (Ok(Can::NoRuntime), Err((Reason::NoRuntime, None))));
    assert_eq!(own(&any), (Ok(Can::Yes), Ok(2)));
    // The second half asks it too.
    let parts = pull(&any, &asked(&any, "org.example.Own")).unwrap();
    order(&any.folders, &format!("{SOURCE} apps-only\n"));
    assert_eq!(halves::place(&any, &fresh("home"), &parts), Err((Reason::Failed, None)));
    assert!(installed(&any).is_empty());

    // As a part of its own app it comes. Then no other app is put on it, though
    // it is here.
    let guest = |apps: &Apps| {
        let commit = apps.look("org.example.Guest", "other").unwrap().commit;
        pull(apps, &Ask::Install { id: "org.example.Guest".into(), source: "other".into(), commit }).and_then(|parts| halves::place(apps, &fresh("home"), &parts))
    };
    change(&only, &asked(&only, "org.example.Half"));
    assert!(installed(&only).contains("org.example.Half.Base"));
    assert_eq!(guest(&only), Err((Reason::Failed, None)));
    // The other way round it stays the other source's.
    let late = with(" apps-only");
    assert_eq!(guest(&late), Ok(PLACED));
    change(&late, &asked(&late, "org.example.Half"));
    assert_eq!(late.in_account().unwrap().into_iter().find(|i| i.piece.id == "org.example.Half.Base").map(|i| i.source), Some("other".into()));
}

/// What apps share is updated beside a part that somebody took by hand from a
/// source that gives apps only: all but the runtime that would bring the newer
/// one of it.
#[test]
fn what_apps_share_is_updated_beside_a_part_by_hand() {
    for has_it_too in [true, false] {
        let (shop, other) = (copied(), copied());
        let without = if has_it_too { "" } else { "ostree --repo=repo refs --delete runtime/org.example.Platform.Later/$ARCH/1\n" };
        publish(&other.join("repo"), &format!("{PARTS}{without}shared org.example.Base ''"));
        let address = format!("{}/ok", serve(shop.join("repo")));
        let apps = account(&address);
        order(&apps.folders, &format!("{SOURCE} apps-only\nother\n"));
        keep_source(&apps, &address, &["good"]);
        sign_in(&apps);
        add_source(&apps, "other", &format!("{}/ok", serve(other.join("repo"))));
        sh(&apps.account, &format!("flatpak install --user -y --noninteractive other {EDITOR} runtime/org.example.Base//1; flatpak install --user -y --noninteractive {SOURCE} runtime/org.example.Platform.Later//1"));
        let newer = || apps.ask_all(&|| {}).unwrap().1.into_iter().collect::<BTreeSet<_>>();
        let update = || pull(&apps, &Ask::Shared).map(|parts| {
            assert_eq!(halves::place(&apps, &fresh("home"), &parts), Ok(PLACED));
            parts.iter().map(|p| p.piece.split('/').nth(1).unwrap().to_string()).collect::<BTreeSet<_>>()
        });
        let publish_both = || publish(&other.join("repo"), &format!("rm -rf new\n{MORE_OF_PLATFORM}\nsource shared.sh; shared org.example.Base ''"));
        // Nothing newer of the part: nothing is in the way.
        publish_both();
        let both = ids(&["org.example.Base", "org.example.Platform"]);
        assert_eq!((newer(), update()), (both.clone(), Ok(both.clone())));
        publish(&shop.join("repo"), "source $BASE/app.sh; mkdir -p l/files; date +%N > l/files/x; printf '[Runtime]\\nname=org.example.Platform.Later\\n\\n[ExtensionOf]\\nref=runtime/org.example.Platform/%s/1\\n' $ARCH > l/metadata; flatpak build-export --runtime --files=files repo l 1");
        publish_both();
        let these = if has_it_too { ids(&["org.example.Base"]) } else { both.clone() };
        assert_eq!((newer(), update()), (these.clone(), Ok(these)), "{has_it_too}");
        // Removed by hand, as the journal says.
        sh(&apps.account, "flatpak uninstall --user -y --noninteractive runtime/org.example.Platform.Later//1");
        publish_both();
        assert_eq!((newer(), update()), (both.clone(), Ok(both)));
    }
}

/// A source that the image prefers has the same app, a newer one: what is
/// installed stays with the source it came from.
#[test]
fn an_installed_app_stays_with_its_source() {
    let (one, two) = (copied(), copied());
    let apps = account(&format!("{}/ok", serve(one.join("repo"))));
    change(&apps, &asked(&apps, EDITOR));
    publish(&two.join("repo"), "app org.example.Editor org.example.Platform 9");
    add_source(&apps, "first", &format!("{}/ok", serve(two.join("repo"))));
    order(&apps.folders, &format!("rouge\nfirst\n{SOURCE}\n"));
    let names = || apps.list().unwrap().sources.into_iter().map(|s| s.name).collect::<Vec<_>>();
    assert_eq!(names(), ["first", SOURCE]);
    for source in ["first", SOURCE] {
        apps.refresh(source, &|_| {}).unwrap();
    }
    let app = || apps.list().unwrap().apps.remove(0);
    let had = app();
    assert_eq!((had.source.as_str(), had.update), (SOURCE, Ok(false)), "another source's build is no update");
    let update = Ask::Update { id: EDITOR.into(), installations: None };
    assert_eq!(soon(&apps, &update), (Ok(vec![]), vec![]));
    let first = apps.look(EDITOR, "first").unwrap();
    assert_eq!(first.can, Ok(Can::OtherSource));
    assert_eq!(apps.may(&Ask::Install { id: EDITOR.into(), source: "first".into(), commit: first.commit.clone() }).err(), Some(Reason::OtherSource));

    publish(&one.join("repo"), "app org.example.Editor org.example.Platform 2");
    let parts = pull(&apps, &update).unwrap();
    assert!(parts.iter().all(|p| p.source == SOURCE), "{parts:?}");
    // The second half takes it from nowhere else than the first half said.
    let elsewhere: Vec<Part> = parts.iter().cloned().map(|p| Part { source: "first".into(), ..p }).collect();
    assert_eq!(halves::place(&apps, &fresh("home"), &elsewhere), Err((Reason::Changed, None)));
    assert_eq!(app().commit, had.commit);
    assert_eq!(halves::place(&apps, &fresh("home"), &parts), Ok(PLACED));
    let has = app();
    assert_eq!((has.source.as_str(), has.commit != had.commit && has.commit != first.commit), (SOURCE, true));

    // Its own is switched off: no update, from the other one neither.
    publish(&one.join("repo"), "app org.example.Editor org.example.Platform 3");
    sh(&apps.account, &format!("flatpak remote-modify --user --disable {SOURCE}"));
    assert_eq!((app().update, apps.ask_all(&|| {})), (Err("source-off"), Ok((vec![], vec![]))));
    assert_eq!((apps.may(&update).err(), pull(&apps, &update)), (Some(Reason::SourceOff), Err((Reason::SourceOff, None))));
    assert_eq!(apps.look(EDITOR, "first").unwrap().can, Ok(Can::OtherSource));
    assert_eq!((app().source, app().commit), (has.source, has.commit));
}

/// The app's own source answers and has no runtime; others are asked for it,
/// each by its name's order, `down` before `good`.
#[test]
fn a_runtime_from_another_source() {
    let dir = fresh("no-runtime");
    sh(&dir, &format!("cp -a {} repo; for r in $(ostree --repo=repo refs | grep ^runtime/); do ostree --repo=repo refs --delete $r; done", base().join("repo").display()));
    // Three that Flatpak's own tool does not export: one names an app of the
    // source as its runtime, one names a second runtime in a group with a
    // space before it, and one is no key file.
    publish(
        &dir.join("repo"),
        r#"odd() { ostree --repo=repo commit -b "app/org.example.$1/$ARCH/stable" --tree="ref=app/org.example.Lost/$ARCH/stable" --add-metadata-string=xa.metadata="$(printf "$2" "$ARCH" "$ARCH")"; }
odd Odd '[Application]\nname=x\nruntime=app/org.example.Editor/%s/stable\n'
odd Twice '[Application]\nname=x\nruntime=org.example.Platform/%s/1\n\n[Other]\nx=y\n [Application]\nruntime=org.example.Missing/%s/1\n'
odd Broken '[Application]\nname=x\nnonsense\n'"#,
    );
    let (own, others) = (serve(dir.join("repo")), serve(base().join("repo")));
    let of = |sources: &[(&str, &str)]| {
        let apps = account(&format!("{own}/ok"));
        for (name, how) in sources {
            add_source(&apps, name, &format!("{others}/{how}"));
        }
        apps
    };
    let ids = |l: &LookAnswer| l.brings.iter().map(|b| b.id.trim_start_matches("org.example.").to_string()).collect::<std::collections::BTreeSet<_>>();
    let whole = ["Platform", "Platform.Extra", "Platform.Locale"].map(String::from).into();

    // One that is down does not matter when another has the runtime.
    let look = of(&[("down", "broken"), ("good", "ok")]).look(EDITOR, SOURCE).unwrap();
    assert_eq!((look.can, ids(&look)), (Ok(Can::Yes), whole));
    // It does when none has it: nobody knows whether it can be had.
    let apps = of(&[("down", "broken")]);
    assert_eq!(apps.look(EDITOR, SOURCE).err(), Some(Reason::SourceDown));
    let odd = apps.look("org.example.Odd", SOURCE).unwrap();
    assert_eq!((odd.can, ids(&odd).len()), (Ok(Can::NoRuntime), 0), "an app is no runtime");
    // All were asked, and none has it.
    assert_eq!(of(&[]).look(EDITOR, SOURCE).unwrap().can, Ok(Can::NoRuntime));

    // The library reads the second runtime of the two, and nothing of what is
    // no key file.
    let apps = of(&[("good", "ok")]);
    let twice = apps.look("org.example.Twice", SOURCE).unwrap();
    assert_eq!((twice.can, ids(&twice).len()), (Ok(Can::NoRuntime), 0));
    assert_eq!(apps.look("org.example.Broken", SOURCE).err(), Some(Reason::Failed));

    // One that is silent is not waited for when another had the runtime the
    // last time it was asked.
    let apps = of(&[("down", "hang"), ("good", "ok")]);
    apps.refresh("good", &|_| {}).unwrap();
    let look = || call(&service(apps.clone(), 5000, 5000), r#"{"method":"com.rougeos.Apps.Look","parameters":{"id":"org.example.Editor","source":"shop"}}"#).remove(0).0;
    let answer = look();
    assert_eq!((&answer["parameters"]["can"], answer["parameters"]["brings"].as_array().map(Vec::len)), (&json!("yes"), Some(3)), "{answer}");
    // Its old list alone is not enough: what comes with the runtime would be
    // left out without a word.
    sh(&apps.account, &format!("ostree --repo=repo config set --group='remote \"good\"' url {others}/broken; flatpak remote-modify --user --disable down"));
    let answer = look();
    assert_eq!(answer["error"], "com.rougeos.Apps.SourceDown", "{answer}");
}

#[test]
fn a_source_that_fails_says_how() {
    let server = serve(base().join("repo"));
    for (how, is) in [("broken", Reason::SourceDown), ("gone", Reason::SourceDown), ("unsigned", Reason::BadSignature)] {
        let apps = account(&format!("{server}/{how}"));
        assert_eq!(apps.look(EDITOR, SOURCE).err(), Some(is), "Look, {how}");
        assert_eq!(refresh(&apps), Err(is), "Refresh, {how}");
        assert_eq!(apps.list().unwrap().sources[0].catalogue, Err("never-fetched"));
    }
    // Nothing listens there.
    let apps = account("http://127.0.0.1:1/ok");
    let failed = apps.look(EDITOR, SOURCE).err();
    assert!(matches!(failed, Some(Reason::SourceDown | Reason::Offline)), "{failed:?}");

    // Signed, by a key the account does not trust.
    let apps = account(&format!("{server}/ok"));
    std::fs::copy(base().join("other.gpg"), apps.account.join(format!("repo/{SOURCE}.trustedkeys.gpg"))).unwrap();
    assert_eq!(apps.look(EDITOR, SOURCE).err(), Some(Reason::BadSignature));
    assert_eq!(refresh(&apps), Err(Reason::BadSignature));

    // No longer checked in the account: not asked at all.
    let apps = account(&format!("{server}/ok"));
    sh(&apps.account, &format!("ostree --repo=repo config set --group='remote \"{SOURCE}\"' gpg-verify false"));
    assert_eq!(apps.look(EDITOR, SOURCE).err(), Some(Reason::BadSignature));
    assert_eq!(refresh(&apps), Err(Reason::BadSignature));
}

#[test]
fn a_source_without_a_catalogue() {
    let dir = fresh("bare");
    let key = r#"$(gpg --list-keys --with-colons good | sed -n 's/^fpr:*\([^:]*\):$/\1/p')"#;
    sh(
        &dir,
        &format!(
            "cp -a {} repo; for r in $(ostree --repo=repo refs | grep ^appstream); do ostree --repo=repo refs --delete $r; done; flatpak build-update-repo --no-update-appstream --gpg-sign=\"{key}\" repo",
            base().join("repo").display()
        ),
    );
    let apps = account(&format!("{}/ok", serve(dir.join("repo"))));
    assert_eq!(refresh(&apps), Err(Reason::NoCatalogue));
    assert_eq!(apps.look(EDITOR, SOURCE).unwrap().name, Err("no-catalogue"));
}

/// Calls the service as a program would, and gives each answer with the time
/// it took to come.
fn call(service: &Arc<Service>, message: &str) -> Vec<(Value, Duration)> {
    let (mut ours, mut theirs) = UnixStream::pair().unwrap();
    let service = service.clone();
    std::thread::spawn(move || service.answer(&mut theirs, Who::Person));
    let _ = ours.write_all(message.as_bytes()).and_then(|()| ours.write_all(b"\0"));
    let (mut answers, mut before) = (Vec::new(), Instant::now());
    let mut reader = BufReader::new(ours);
    loop {
        let mut piece = Vec::new();
        // Closed; or reset, when it was closed before it had read the call.
        if reader.read_until(0, &mut piece).unwrap_or(0) == 0 {
            return answers;
        }
        assert_eq!(piece.pop(), Some(0), "an answer cut short");
        answers.push((serde_json::from_slice(&piece).unwrap(), before.elapsed()));
        before = Instant::now();
    }
}

/// A caller that takes its answers one at a time.
struct Slow(BufReader<UnixStream>);

impl Slow {
    fn call(service: &Arc<Service>, who: Who, message: &str) -> Slow {
        let (mut ours, mut theirs) = UnixStream::pair().unwrap();
        let service = service.clone();
        std::thread::spawn(move || service.admit(&mut theirs, who));
        let _ = ours.write_all(message.as_bytes()).and_then(|()| ours.write_all(b"\0"));
        Slow(BufReader::new(ours))
    }

    /// None: closed.
    fn next(&mut self) -> Option<Value> {
        let mut piece = Vec::new();
        self.0.read_until(0, &mut piece).ok().filter(|n| *n > 0)?;
        // One that was cut short is no answer.
        (piece.pop() == Some(0)).then(|| serde_json::from_slice(&piece).unwrap())
    }

    fn rest(mut self) -> Vec<Value> {
        std::iter::from_fn(|| self.next()).collect()
    }
}

/// Puts a catalogue of the source in place as Flatpak does, and notes that it was
/// fetched. Its two marks.
fn put_catalogue(apps: &Apps, name: &str, files: &[(&str, &[u8])]) -> (String, String) {
    let known = sources::of_image(&apps.folders).into_iter().find(|s| s.name == SOURCE).unwrap();
    let look = || changed::look(&apps.account, &apps.state, std::slice::from_ref(&known)).sources.pop().unwrap();
    let before = look().mark;
    let dir = apps.account.join("appstream").join(SOURCE).join(arch());
    for (file, bytes) in files {
        let file = dir.join(name).join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, bytes).unwrap();
    }
    let _ = std::fs::remove_file(dir.join("active"));
    std::os::unix::fs::symlink(name, dir.join("active")).unwrap();
    changed::fetched(&apps.account, &apps.state, &known, before);
    let seen = look();
    (seen.mark.unwrap(), seen.catalogue.unwrap().mark)
}

fn asks_text(source: &str, marks: &(String, String)) -> String {
    json!({"method": "com.rougeos.Apps.Text", "parameters": {"source": source, "source_mark": marks.0, "catalogue_mark": marks.1}, "more": true}).to_string()
}

fn asks_icons(size: u32, marks: &(String, String), names: &[&str]) -> String {
    let catalogue = json!({"source": SOURCE, "source_mark": marks.0, "catalogue_mark": marks.1, "names": names});
    json!({"method": "com.rougeos.Apps.Art", "parameters": {"size": size, "catalogue": catalogue}, "more": true}).to_string()
}

fn ends(word: &str) -> Value {
    json!({"parameters": {"end": word}})
}

fn fails(reason: &str) -> Value {
    json!({"error": format!("com.rougeos.Apps.{reason}"), "parameters": {}})
}

fn picture(item: usize, there: Option<(&str, &[u8])>) -> Value {
    let picture = match there {
        Some((kind, bytes)) => json!({"item": item, "kind": kind, "bytes": crate::flatpak::base64(bytes)}),
        None => json!({"item": item, "bytes_missing": "unavailable"}),
    };
    json!({"parameters": {"picture": picture}, "continues": true})
}

const TEXT: &str = "appstream.xml.gz";

/// Bytes that no two parts have alike.
fn noise(size: usize) -> Vec<u8> {
    (0..size as u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect()
}

#[test]
fn a_catalogues_text_comes_in_parts() {
    let apps = account("http://127.0.0.1:1/x");
    let text = noise((1 << 20) + 5);
    let marks = put_catalogue(&apps, "one", &[(TEXT, &text)]);
    let service = service(apps.clone(), 1000, 1000);
    let of = |message: &str| Slow::call(&service, Who::Software, message).rest();
    let part = |bytes: &[u8]| json!({"parameters": {"size": text.len(), "bytes": crate::flatpak::base64(bytes)}, "continues": true});
    let half = 512 << 10;
    assert!(of(&asks_text(SOURCE, &marks)) == [part(&text[..half]), part(&text[half..2 * half]), part(&text[2 * half..]), ends("done")]);

    // Not this one, or of a source as it was before.
    for other in [("0".repeat(32), marks.1.clone()), (marks.0.clone(), "0".repeat(32)), (marks.1.clone(), marks.0.clone()), Default::default()] {
        assert_eq!(of(&asks_text(SOURCE, &other)), [ends("changed")]);
    }
    assert_eq!(of(&asks_text("elsewhere", &marks)), [fails("UnknownSource")]);
    assert_eq!(of(&asks_text(SOURCE, &marks).replace(r#""more":true"#, r#""more":false"#)), [fails("BadRequest")]);
    // Nobody is known to have supplied it.
    let notes = apps.state.join("catalogues");
    std::fs::rename(&notes, apps.state.join("aside")).unwrap();
    assert_eq!(of(&asks_text(SOURCE, &marks)), [ends("changed")]);
    std::fs::rename(apps.state.join("aside"), &notes).unwrap();

    // What stands in its place is not read: nothing, nothing in it, too much, a
    // link to a file that is right, a folder, and a pipe that nobody writes to.
    let file = apps.account.join("appstream").join(SOURCE).join(arch()).join("one").join(TEXT);
    let aside = file.with_file_name("aside");
    std::fs::rename(&file, &aside).unwrap();
    for put in ["true", ": > F", "truncate -s 16777217 F", "ln -s aside F", "ln -s \"$PWD/aside\" F", "mkdir F", "mkfifo F"] {
        sh(file.parent().unwrap(), &format!("rm -rf F; {put}").replace('F', TEXT));
        assert_eq!(of(&asks_text(SOURCE, &marks)), [fails("Failed")], "{put}");
    }
    sh(file.parent().unwrap(), &format!("rm {TEXT}; mv aside {TEXT}"));
    assert_eq!(of(&asks_text(SOURCE, &marks)).last(), Some(&ends("done")));
    // The folder itself is a link: it is no catalogue.
    let dir = file.parent().unwrap();
    std::fs::rename(dir, dir.with_file_name("two")).unwrap();
    std::os::unix::fs::symlink("two", dir).unwrap();
    assert_eq!(of(&asks_text(SOURCE, &marks)), [ends("changed")]);
}

#[test]
fn a_catalogue_that_is_replaced_ends_the_answer() {
    let apps = account("http://127.0.0.1:1/x");
    // More than waits between the two ends.
    let (text, icon) = (noise(4 << 20), noise(400_000));
    let files: Vec<(String, &[u8])> = (0..24).map(|i| (format!("icons/64x64/{i}.png"), &icon[..])).chain([(TEXT.to_string(), &text[..])]).collect();
    let files: Vec<(&str, &[u8])> = files.iter().map(|(name, bytes)| (name.as_str(), *bytes)).collect();
    let service = service(apps.clone(), 1000, 1000);
    let names: Vec<String> = (0..24).map(|i| format!("{i}.png")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    for (n, gone) in [false, true].into_iter().enumerate() {
        let (was, next) = (format!("a{n}"), format!("b{n}"));
        let marks = put_catalogue(&apps, &was, &files);
        let mut calls = [asks_text(SOURCE, &marks), asks_icons(64, &marks, &names)].map(|m| Slow::call(&service, Who::Software, &m));
        for call in &mut calls {
            assert_eq!(call.next().unwrap()["continues"], true);
        }
        let now = put_catalogue(&apps, &next, &files);
        assert_ne!(now, marks);
        if gone {
            std::fs::remove_dir_all(apps.account.join("appstream").join(SOURCE).join(arch()).join(&was)).unwrap();
        }
        for call in calls {
            let rest = call.rest();
            assert!(rest.len() > 1 && rest[..rest.len() - 1].iter().all(|a| a["continues"] == true), "{}", rest.len());
            assert_eq!(rest.last(), Some(&ends("changed")), "gone: {gone}");
        }
        assert_eq!(Slow::call(&service, Who::Software, &asks_icons(64, &marks, &["0.png"])).rest(), [ends("changed")]);
        assert_eq!(Slow::call(&service, Who::Software, &asks_icons(64, &now, &["0.png"])).rest(), [picture(0, Some(("png", &icon))), ends("done")]);
    }
}

// Names are a stranger's: one that is no file of that folder is one picture that is
// not there, and the others are.
#[test]
fn a_picture_that_is_not_there_is_one() {
    let apps = account("http://127.0.0.1:1/x");
    let largest = noise(512 << 10);
    let marks = put_catalogue(
        &apps,
        "one",
        &[
            (TEXT, b"x"), ("secret.png", b"no"), ("icons/secret.png", b"no"), ("icons/128x128/a.png", b"a, large"), ("icons/128x128/only.png", b"no"), ("icons/64x64/a.png", b"a"),
            ("icons/64x64/ .png", b"space"), ("icons/64x64/largest.png", &largest), ("icons/64x64/over.png", &noise((512 << 10) + 1)), ("icons/64x64/empty.png", b""),
            ("icons/64x64/a.svg", b"no"), ("icons/64x64/below/b.png", b"no"),
        ],
    );
    let dir = apps.account.join("appstream").join(SOURCE).join(arch()).join("one/icons/64x64");
    sh(&dir, "ln -s a.png link.png; ln -s \"$PWD/a.png\" far.png; mkdir folder.png; mkfifo pipe.png");
    let service = service(apps.clone(), 1000, 1000);
    let absolute = dir.join("a.png").display().to_string();
    let names = [
        "a.png", "only.png", "../secret.png", "../../secret.png", "../64x64/a.png", "below/b.png", "./a.png", &absolute, "link.png", "far.png", "folder.png", "pipe.png",
        "over.png", "empty.png", "a.svg", "", ".", "..", "a.png\0", "a.png/", "largest.png", " .png", "a.png",
    ];
    let there = |name: &str| match name {
        "a.png" => Some(("png", &b"a"[..])),
        " .png" => Some(("png", &b"space"[..])),
        "largest.png" => Some(("png", &largest[..])),
        _ => None,
    };
    let mut right: Vec<Value> = names.iter().enumerate().map(|(i, name)| picture(i, there(name))).collect();
    right.push(ends("done"));
    let given = Slow::call(&service, Who::Software, &asks_icons(64, &marks, &names)).rest();
    for (given, right) in given.iter().zip(&right) {
        assert!(given == right, "{:.200} is not {:.200}", given.to_string(), right.to_string());
    }
    assert_eq!(given.len(), right.len());
    assert_eq!(Slow::call(&service, Who::Person, &asks_icons(128, &marks, &["a.png"])).rest(), [picture(0, Some(("png", b"a, large"))), ends("done")]);
    // One of the folders is a link.
    sh(&dir, "cd ..; mv 128x128 aside; ln -s aside 128x128");
    assert_eq!(Slow::call(&service, Who::Software, &asks_icons(128, &marks, &["a.png"])).rest(), [picture(0, None), ends("done")]);
}

// Out of the very build that is asked for, while it is the installed one.
#[test]
fn an_installed_apps_icon() {
    let apps = Apps { image: fresh("image"), ..account("http://127.0.0.1:1/x") };
    let commit = |c: &str| c.repeat(64);
    let put = |installation: &Path, id: &str, c: &str, is_active: bool, files: &[(&str, &str)]| {
        let branch = installation.join("app").join(id).join(arch()).join("stable");
        let build = branch.join(commit(c));
        std::fs::create_dir_all(&build).unwrap();
        for (file, text) in files {
            let file = build.join(file.replace("ID", id));
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        if is_active {
            let _ = std::fs::remove_file(branch.join("active"));
            std::os::unix::fs::symlink(commit(c), branch.join("active")).unwrap();
            let _ = std::fs::remove_file(branch.join("../../current"));
            std::os::unix::fs::symlink(format!("{}/stable", arch()), branch.join("../../current")).unwrap();
        }
    };
    let (own, shown, drawn) = ("files/share/app-info/icons/flatpak/64x64/ID.png", "export/share/icons/hicolor/64x64/apps/ID.png", "export/share/icons/hicolor/scalable/apps/ID.svg");
    put(&apps.account, "org.example.All", "a", true, &[(own, "own"), (shown, "shown"), (drawn, "drawn")]);
    put(&apps.account, "org.example.Shown", "b", true, &[(shown, "shown"), (drawn, "drawn")]);
    put(&apps.account, "org.example.Drawn", "c", true, &[(drawn, "drawn"), (&own.replace("64", "128"), "large")]);
    put(&apps.account, "org.example.None", "d", true, &[]);
    put(&apps.account, "org.example.Old", "e", false, &[(shown, "old")]);
    put(&apps.account, "org.example.Old", "f", true, &[(shown, "new")]);
    put(&apps.image, "com.rougeos.Files", "a", true, &[(shown, "ours")]);
    put(&apps.account, "org.example.Link", "a", true, &[(drawn, "drawn"), ("secret", "no")]);
    let link = apps.account.join("app/org.example.Link").join(arch()).join("stable").join(commit("a")).join(shown.replace("ID", "org.example.Link"));
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink("../../../../../../secret", &link).unwrap();

    let service = service(apps.clone(), 1000, 1000);
    let asks = |size: u32, all: &[(&str, &str, &str)]| {
        let all: Vec<Value> = all.iter().map(|(id, place, c)| json!({"id": id, "place": place, "commit": commit(c)})).collect();
        Slow::call(&service, Who::Software, &json!({"method": "com.rougeos.Apps.Art", "parameters": {"size": size, "installed": all}, "more": true}).to_string()).rest()
    };
    let rows = [
        (("org.example.All", "account", "a"), Some(("png", "own"))),
        (("org.example.Shown", "account", "b"), Some(("png", "shown"))),
        (("org.example.Drawn", "account", "c"), Some(("svg", "drawn"))),
        (("org.example.None", "account", "d"), None),
        (("org.example.Old", "account", "e"), None),
        (("org.example.Old", "account", "f"), Some(("png", "new"))),
        (("com.rougeos.Files", "image", "a"), Some(("png", "ours"))),
        (("com.rougeos.Files", "account", "a"), None),
        (("org.example.All", "image", "a"), None),
        (("org.example.All", "account", "b"), None),
        (("org.example.Gone", "account", "a"), None),
        (("org.example.Link", "account", "a"), Some(("svg", "drawn"))),
    ];
    let mut right: Vec<Value> = rows.iter().enumerate().map(|(i, (_, there))| picture(i, there.map(|(kind, text)| (kind, text.as_bytes())))).collect();
    right.push(ends("done"));
    assert_eq!(asks(64, &rows.map(|(asked, _)| asked)), right);
    assert_eq!(asks(128, &[("org.example.Drawn", "account", "c"), ("org.example.Shown", "account", "b")]), [picture(0, Some(("png", b"large"))), picture(1, Some(("svg", b"drawn"))), ends("done")]);
}

#[test]
fn software_may_show_and_change_apps() {
    let service = service(account("http://127.0.0.1:1/x"), 10_000, 10_000);
    let of = |who, method: &str, parameters: Value| Slow::call(&service, who, &json!({"method": format!("com.rougeos.Apps.{method}"), "parameters": parameters}).to_string()).rest();
    let id = "org.example.Editor";
    // What Software has no use for, and could only harm with.
    for (method, parameters) in [
        ("About", json!({"id": id})), ("Read", json!({"id": id})), ("Links", json!({"scheme": "example"})),
        ("Settings", json!({})), ("SetUpdates", json!({"on": false})),
    ] {
        assert_eq!(of(Who::Software, method, parameters), [fails("NotAllowed")], "{method}");
    }
    for (method, parameters) in [
        ("Look", json!({"id": id, "source": SOURCE})), ("Access", json!({"id": id})), ("Refresh", json!({"source": "elsewhere"})),
        ("Install", json!({"id": id, "source": "elsewhere", "commit": "0f".repeat(32)})), ("Update", json!({"id": id})), ("UpdateAll", json!({})),
        ("Remove", json!({"id": id, "installations": ["1f-2"]})), ("Cancel", json!({"job": "1-1"})),
    ] {
        let answer = of(Who::Software, method, parameters);
        assert!(!answer.is_empty() && answer != [fails("NotAllowed")], "{method}: {answer:?}");
    }
    let marks = |mut answers: Vec<Value>| answers.pop().map(|a| a["parameters"]["sources_mark"].clone());
    for method in ["List", "Watch"] {
        let theirs = marks(of(Who::Person, method, json!({})));
        assert!(theirs.as_ref().is_some_and(|m| m.is_string()), "{method}");
        assert_eq!(marks(of(Who::Software, method, json!({}))), theirs, "{method}");
    }
    assert_eq!(of(Who::Software, "Nothing", json!({}))[0]["error"], "org.varlink.service.MethodNotFound");
}

// The socket is one person's: a caller of another account is refused, Software
// and the person's programs alike.
#[test]
fn another_account_is_nobody() {
    let mut service = service(account("http://127.0.0.1:1/x"), 10_000, 10_000);
    Arc::get_mut(&mut service).unwrap().uid = 1000;
    let (ours, _theirs) = UnixStream::pair().unwrap();
    let who = |uid: u32| {
        let path = format!("/user.slice/user-{uid}.slice/user@{uid}.service/app.slice/x.service");
        service.who(&ours, &rouge_peer::caller_for_tests(&path, uid).unwrap())
    };
    assert_eq!((who(1000), who(1001)), (Some(Who::Person), None));
}

// Software cancels its own jobs alone, takes ten places of the line at most,
// and leaves room on the disk.
#[test]
fn what_software_asks_for_is_bounded() {
    let Played { jobs, say, tasks, .. } = played(fresh("state"));
    let theirs = jobs.ask(install_of("A"), By::Person).unwrap();
    let own = jobs.ask(Ask::All, By::Itself).unwrap();
    let software = |id: &str| jobs.ask_of(install_of(id), By::Person, true);
    let first = software("S0").unwrap();
    for job in [&theirs, &own] {
        assert_eq!(jobs.cancel(job, true), Err(Reason::NotAllowed));
    }
    // One that was there stays its first caller's.
    assert_eq!(software("A"), Ok(theirs.clone()));
    assert_eq!(jobs.cancel(&theirs, true), Err(Reason::NotAllowed));
    for i in 1..10 {
        software(&format!("S{i}")).unwrap();
    }
    assert_eq!(software("S10"), Err(Reason::Busy));
    assert!(jobs.ask(install_of("B"), By::Person).is_ok(), "the person's places are their own");
    assert_eq!(jobs.cancel(&first, true), Ok(()));
    assert!(software("S10").is_ok());
    // And the person cancels any.
    assert_eq!(jobs.cancel(&theirs, false), Ok(()));
    drop((say, tasks));
}

#[test]
fn software_leaves_room_on_the_disk() {
    let Played { mut jobs, say, tasks, .. } = played(fresh("state"));
    Arc::get_mut(&mut jobs).unwrap().room = u64::MAX;
    jobs.run().unwrap();
    let job = jobs.ask_of(install_of("A"), By::Person, true).unwrap();
    assert_eq!(until(&jobs, &job, is_end).step, JobStep::Failed { error: Reason::NoRoom, too_old: None });
    assert!(!tasks.lock().unwrap().iter().any(|t| t.starts_with("pull")), "nothing is downloaded");
    // The person's own program is not held to it.
    let job = jobs.ask(install_of("B"), By::Person).unwrap();
    say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
    assert_eq!(until(&jobs, &job, is_end).step, SOURCE_DOWN);
}

// The person's own programs go ahead of Software's jobs that wait, and
// Software ahead of the service's own updates.
#[test]
fn the_persons_jobs_go_ahead_of_softwares() {
    let Played { mut jobs, say, tasks, .. } = played(fresh("state"));
    Arc::get_mut(&mut jobs).unwrap().room = 0;
    jobs.run().unwrap();
    let a = jobs.ask(install_of("A"), By::Person).unwrap();
    until(&jobs, &a, |s| *s == JobStep::Preparing);
    let software = jobs.ask_of(install_of("S"), By::Person, true).unwrap();
    let theirs = jobs.ask(install_of("P"), By::Person).unwrap();
    say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
    until(&jobs, &theirs, |s| *s == JobStep::Preparing);
    assert_eq!(until(&jobs, &software, |_| true).step, JobStep::Waiting);
    drop((say, tasks));
}

// Software puts an update of the service's own aside, since a person pressed
// the button, but the same one once in ten minutes only; joining it, it does
// not make it a person's.
#[test]
fn software_puts_an_update_aside_once() {
    let Played { mut jobs, say, tasks, .. } = played(fresh("state"));
    Arc::get_mut(&mut jobs).unwrap().room = 0;
    jobs.run().unwrap();
    let own = jobs.ask(update_of("X"), By::Itself).unwrap();
    until(&jobs, &own, |s| *s == JobStep::Preparing);
    assert_eq!(jobs.ask_of(update_of("X"), By::Person, true), Ok(own.clone()));
    assert_eq!(until(&jobs, &own, |_| true).by, By::Itself);
    assert_eq!(jobs.cancel(&own, true), Err(Reason::NotAllowed));
    let first = jobs.ask_of(install_of("A"), By::Person, true).unwrap();
    until(&jobs, &first, |s| *s == JobStep::Preparing);
    assert_eq!(jobs.cancel(&first, true), Ok(()));
    until(&jobs, &own, |s| *s == JobStep::Preparing);
    let second = jobs.ask_of(install_of("B"), By::Person, true).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(until(&jobs, &own, |_| true).step, JobStep::Preparing, "not put aside again");
    assert_eq!(until(&jobs, &second, |_| true).step, JobStep::Waiting);
    // A program of the person's puts it aside all the same.
    let theirs = jobs.ask(install_of("P"), By::Person).unwrap();
    until(&jobs, &theirs, |s| *s == JobStep::Preparing);
    drop((say, tasks));
}

// A job that a program of the person's joins is the person's: Software cancels
// it no more, neither by itself nor with the whole that it is part of.
#[test]
fn a_job_that_the_person_joins_is_theirs() {
    let Played { mut jobs, say, tasks, .. } = played(fresh("state"));
    Arc::get_mut(&mut jobs).unwrap().room = 0;
    jobs.run().unwrap();
    let all = jobs.ask_of(Ask::All, By::Person, true).unwrap();
    let part = parts_of(&jobs, &all).remove(0);
    let id = until(&jobs, &part, |_| true).id.unwrap();
    assert_eq!(jobs.ask(Ask::Update { id, installations: None }, By::Person), Ok(part.clone()));
    assert_eq!(jobs.cancel(&part, true), Err(Reason::NotAllowed));
    let _ = jobs.cancel(&all, true);
    std::thread::sleep(Duration::from_millis(300));
    assert!(!is_end(&until(&jobs, &part, |_| true).step), "cancelled with the whole");
    drop((say, tasks));
}

// What is to be fetched is known only once the sources are asked: Software's
// job ends then, as at a cancel, if that would not leave the room.
#[test]
fn software_stops_a_download_that_leaves_no_room() {
    let Played { mut jobs, say, tasks, .. } = played(fresh("state"));
    Arc::get_mut(&mut jobs).unwrap().room = 0;
    jobs.run().unwrap();
    let job = jobs.ask_of(install_of("A"), By::Person, true).unwrap();
    has_asked(&tasks, &["pull org.example.A"]);
    say.send(Word::Needs(u64::MAX)).unwrap();
    assert_eq!(until(&jobs, &job, is_end).step, JobStep::Failed { error: Reason::NoRoom, too_old: None });
    has_asked(&tasks, &["pull org.example.A", "clean false"]);
    // The person's own program is not held to it.
    let job = jobs.ask(install_of("B"), By::Person).unwrap();
    has_asked(&tasks, &["pull org.example.A", "clean false", "pull org.example.B"]);
    say.send(Word::Needs(u64::MAX)).unwrap();
    say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
    assert_eq!(until(&jobs, &job, is_end).step, SOURCE_DOWN);
}

// Watch says another mark, the caller reads List, and List starts a fetch: not
// again, whatever the last one ended with, also where no age comes of it.
#[test]
fn a_source_is_not_fetched_again_and_again() {
    for said in [r#"{"Failed":"Offline"}"#, r#"{"Done":false}"#] {
        let apps = account("http://127.0.0.1:1/x");
        let dir = fresh("loop");
        let (script, tries) = (dir.join("worker"), dir.join("tries"));
        let real = built("rouge-apps");
        program(&script, &format!("in=$(cat)\ncase \"$in\" in\n*Refresh*) echo >> {0}; echo '{said}';;\n*) printf %s \"$in\" | {1} --answer;;\nesac", tries.display(), real.display()));
        let mut service = fetching(apps, || false, false);
        let inner = Arc::get_mut(&mut service).unwrap();
        let limit = Limits { silence: Duration::from_secs(20), total: Duration::from_secs(60) };
        inner.worker = Arc::new(Worker { program: script, apps: inner.worker.apps.clone(), one: limit, refresh: limit });
        for _ in 0..10 {
            listed(&service, Who::Software);
            std::thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(std::fs::read_to_string(&tries).unwrap().lines().count(), 1, "{said}");
    }
}

/// A service that fetches catalogues by itself.
fn fetching(apps: Apps, is_offline: fn() -> bool, is_metered: bool) -> Arc<Service> {
    let mut service = service(apps, 10_000, 10_000);
    let inner = Arc::get_mut(&mut service).unwrap();
    (inner.is_fetching, inner.is_offline) = (true, is_offline);
    // The states of a service and of what reads them are one folder.
    inner.fetches = Arc::new(Fetches::new(inner.worker.apps.state.clone()));
    let network = fresh("network").join("state.json");
    std::fs::write(&network, format!(r#"{{"version":1,"metered":{is_metered}}}"#)).unwrap();
    Arc::get_mut(&mut inner.jobs).unwrap().network = network;
    service
}

/// What `List` says of the one source: its catalogue's mark, and why it is not
/// there.
fn listed(service: &Arc<Service>, who: Who) -> (Option<String>, Option<String>) {
    let message = r#"{"method":"com.rougeos.Apps.List","parameters":{}}"#;
    let answer = Slow::call(service, who, message).rest().remove(0);
    let source = answer["parameters"]["sources"][0].clone();
    let word = |v: &Value| v.as_str().map(String::from);
    (word(&source["catalogue"]["source_mark"]), word(&source["catalogue_fetch"]))
}

fn listed_until(service: &Arc<Service>, is: impl Fn(&(Option<String>, Option<String>)) -> bool) -> (Option<String>, Option<String>) {
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        let now = listed(service, Who::Software);
        if is(&now) || Instant::now() > end {
            return now;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn a_missing_catalogue_is_fetched_when_it_is_read() {
    let repo = copied().join("repo");
    let service = fetching(account(&format!("{}/ok", serve(repo))), || false, false);
    assert_eq!(listed(&service, Who::Software), (None, Some("fetching".into())), "answered at once");
    let there = listed_until(&service, |(mark, word)| mark.is_some() && word.is_none());
    assert!(there.0.is_some() && there.1.is_none(), "{there:?}");
    // Software's word does not have it asked again so soon.
    let asked = service.worker.apps.account.join("appstream").join(SOURCE).join(arch()).join(".timestamp");
    let set = |ago: u64| std::fs::File::options().write(true).open(&asked).unwrap().set_modified(std::time::SystemTime::now() - Duration::from_secs(ago)).unwrap();
    let age = || std::fs::metadata(&asked).unwrap().modified().unwrap().elapsed().unwrap().as_secs();
    set(120);
    let refresh = json!({"method": "com.rougeos.Apps.Refresh", "parameters": {"source": SOURCE}}).to_string();
    assert_eq!(Slow::call(&service, Who::Software, &refresh).rest(), [json!({"parameters": {"step": "done", "changed": false}})]);
    assert!(age() >= 100, "asked all the same");
    // A day later it is.
    set(25 * 3600);
    service.fetches.forget();
    assert_eq!(listed(&service, Who::Person).1, Some("fetching".into()));
    listed_until(&service, |(_, word)| word.is_none());
    assert!(age() < 60);
}

#[test]
fn a_catalogue_that_cannot_be_fetched_says_why() {
    let gone = || account("http://127.0.0.1:1/x");
    // Offline and over a connection that costs, no source is asked.
    for (service, word) in [(fetching(gone(), || true, false), "offline"), (fetching(gone(), || false, true), "metered")] {
        assert_eq!(listed(&service, Who::Software), (None, Some(word.into())));
        assert_eq!(listed(&service, Who::Software), (None, Some(word.into())));
        assert_eq!(service.fetches.lately(SOURCE), None, "{word}");
    }
    // A source that answers each that connects with an error of its own, and
    // counts them. One that answers is down on any computer; one that only
    // hangs up is "offline" where there is no way out, as where this is built.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    // The first List must see the fetch in progress. Even a local error can
    // arrive before List reads the state, so hold the reply until it has.
    let (go, held) = mpsc::channel::<()>();
    std::thread::spawn(move || listener.incoming().flatten().for_each(|mut s| {
        counted.fetch_add(1, Ordering::SeqCst);
        let _ = std::io::Read::read(&mut s, &mut [0; 4096]);
        let _ = held.recv();
        let _ = std::io::Write::write_all(&mut s, b"HTTP/1.1 500 no\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
    }));
    let service = fetching(account(&address), || false, false);
    assert_eq!(listed(&service, Who::Software).1, Some("fetching".into()));
    drop(go);
    let failed = listed_until(&service, |(_, word)| word.as_deref() != Some("fetching"));
    assert_eq!(failed, (None, Some("failed".into())));
    // Left alone for a while, also on Software's word; the person's own
    // program asks again.
    assert_eq!(listed(&service, Who::Software).1, Some("failed".into()));
    let refresh = json!({"method": "com.rougeos.Apps.Refresh", "parameters": {"source": SOURCE}}).to_string();
    let (why, asked) = (service.fetches.lately(SOURCE).unwrap().unwrap(), calls.load(Ordering::SeqCst));
    assert!(asked > 0);
    assert_eq!(Slow::call(&service, Who::Software, &refresh).rest(), [fails(&format!("{why:?}"))]);
    assert_eq!(calls.load(Ordering::SeqCst), asked);
    Slow::call(&service, Who::Person, &refresh).rest();
    assert!(calls.load(Ordering::SeqCst) > asked);
}

// A fetch of the service's own looks at the network when its turn comes, not
// only when it got in line; one that a call asked for goes on. And while one is
// under way, that is what is said of it.
#[test]
fn a_fetch_that_waited_looks_at_the_network_again() {
    let service = fetching(account("http://127.0.0.1:1/x"), || false, false);
    let network = service.jobs.network.clone();
    let metered = |is: bool| std::fs::write(&network, format!(r#"{{"version":1,"metered":{is}}}"#)).unwrap();
    let (go, held) = mpsc::channel::<()>();
    service.refreshes.join(OTHER, move |_| Ok(held.recv().is_err())).unwrap();
    // Gets in line behind it, on a connection that costs nothing yet.
    service.fetch_old();
    assert!(service.refreshes.is_under_way(SOURCE));
    metered(true);
    assert_eq!(listed(&service, Who::Software).1, Some("fetching".into()), "one under way");
    drop(go);
    let after = listed_until(&service, |(_, word)| word.as_deref() != Some("fetching"));
    assert_eq!(after, (None, Some("metered".into())));
    assert_eq!(service.fetches.lately(SOURCE), None, "no source was asked");
    // Asked for by a call, it is fetched all the same.
    let refresh = json!({"method": "com.rougeos.Apps.Refresh", "parameters": {"source": SOURCE}}).to_string();
    Slow::call(&service, Who::Person, &refresh).rest();
    assert!(service.fetches.lately(SOURCE).is_some());
}

// Offline as the fetch found it, and the network not yet known to be gone: not
// again at the next List, nor on Software's word.
#[test]
fn a_fetch_that_found_no_network_is_not_repeated_at_once() {
    let service = fetching(account("http://127.0.0.1:1/x"), || false, false);
    service.fetches.ended(SOURCE, &Err(Reason::Offline));
    assert_eq!(listed(&service, Who::Software).1, Some("offline".into()));
    assert!(!service.refreshes.is_under_way(SOURCE));
    let refresh = json!({"method": "com.rougeos.Apps.Refresh", "parameters": {"source": SOURCE}}).to_string();
    assert_eq!(Slow::call(&service, Who::Software, &refresh).rest(), [fails("Offline")]);
}

// Nothing is left said of a source that is turned off, and what `List` says is
// what its mark of the sources was made of.
#[test]
fn nothing_is_said_of_a_source_that_is_off() {
    let service = fetching(account("http://127.0.0.1:1/x"), || true, false);
    let apps = &service.worker.apps;
    assert_eq!(listed(&service, Who::Person).1, Some("offline".into()));
    let known = sources::of_image(&apps.folders);
    let look = changed::look(&apps.account, &apps.state, &known);
    assert_eq!(look.sources[0].fetch.as_deref(), Some("offline"));
    sh(&apps.account, &format!("flatpak --user remote-modify --disable {SOURCE}"));
    assert_eq!(listed(&service, Who::Person).1, None);
}

#[test]
fn a_caller_that_stops_reading_costs_only_itself() {
    let apps = account("http://127.0.0.1:1/x");
    let icon = noise(500_000);
    let marks = put_catalogue(&apps, "one", &[(TEXT, &noise(8 << 20)), ("icons/64x64/a.png", &icon), ("icons/64x64/b.png", b"b")]);
    let mut service = service(apps.clone(), 1000, 1000);
    let s = Duration::from_millis;
    Arc::get_mut(&mut service).unwrap().times = crate::catalogue::Times { part: s(5000), text: s(8000), art: s(8000) };
    let (text, list, one) = (asks_text(SOURCE, &marks), asks_icons(64, &marks, &["a.png"; 24]), asks_icons(64, &marks, &["b.png"]));

    // One text and three lists that nobody reads: the next is told so, and one
    // picture does not wait for them, nor do the person's own calls.
    let start = Instant::now();
    let mut open: Vec<Slow> = [&text, &list, &list, &list].map(|m| Slow::call(&service, Who::Software, m)).into();
    for call in &mut open {
        assert_eq!(call.next().unwrap()["continues"], true);
    }
    for message in [&text, &list] {
        assert_eq!(Slow::call(&service, Who::Software, message).rest(), [fails("Busy")]);
    }
    assert_eq!(Slow::call(&service, Who::Software, &one).rest().last(), Some(&ends("done")));
    assert_eq!(Slow::call(&service, Who::Person, &text).rest().last(), Some(&ends("done")));
    // None of them waited for one that stands, which takes the whole time of a part.
    assert!(start.elapsed() < s(4000), "{:?}", start.elapsed());
    // Each is closed after its time, without an end, and its place is free.
    std::thread::sleep(s(6000));
    for call in open {
        assert!(call.rest().iter().all(|a| a["continues"] == true));
    }
    assert_eq!(Slow::call(&service, Who::Software, &text).rest().last(), Some(&ends("done")));

    // One that takes each part in time, and not all of them.
    let (mut slow, start) = (Slow::call(&service, Who::Software, &text), Instant::now());
    let mut last = None;
    while let Some(answer) = slow.next() {
        last = Some(answer);
        std::thread::sleep(s(1000));
    }
    assert_eq!(last.unwrap()["continues"], true);
    assert!(start.elapsed() > s(7500), "{:?}", start.elapsed());

    // One that leaves lets go at once.
    let mut left = Slow::call(&service, Who::Software, &text);
    left.next().unwrap();
    drop(left);
    let start = Instant::now();
    while Slow::call(&service, Who::Software, &text).next() == Some(fails("Busy")) {
        assert!(start.elapsed() < s(3000));
        std::thread::sleep(s(20));
    }
}

// Those that say nothing count too: they never take the person's places.
#[test]
fn software_has_eight_calls() {
    let service = service(account("http://127.0.0.1:1/x"), 10_000, 10_000);
    let silent = |who| {
        let (ours, mut theirs) = UnixStream::pair().unwrap();
        let service = service.clone();
        std::thread::spawn(move || service.admit(&mut theirs, who));
        ours
    };
    let open: Vec<UnixStream> = (0..8).map(|_| silent(Who::Software)).collect();
    std::thread::sleep(Duration::from_millis(200));
    let watch = r#"{"method":"com.rougeos.Apps.Watch"}"#;
    assert_eq!(Slow(BufReader::new(silent(Who::Software))).rest(), [fails("Busy")]);
    assert_eq!(Slow::call(&service, Who::Person, watch).rest().len(), 1);
    drop(open);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(Slow::call(&service, Who::Software, watch).rest().len(), 1);
    // Two that watch.
    let more = r#"{"method":"com.rougeos.Apps.Watch","more":true}"#;
    let mut watching: Vec<Slow> = (0..2).map(|_| Slow::call(&service, Who::Software, more)).collect();
    assert!(watching.iter_mut().all(|w| w.next().is_some()));
    assert_eq!(Slow::call(&service, Who::Software, watch).rest(), [fails("Busy")]);
    assert_eq!(Slow::call(&service, Who::Person, watch).rest().len(), 1);
}

/// Its limits in milliseconds: a call's, and a refresh's without a word.
fn service(apps: Apps, one: u64, silence: u64) -> Arc<Service> {
    let limits = |silence, total| Limits { silence: Duration::from_millis(silence), total: Duration::from_millis(total) };
    let worker = Arc::new(Worker { program: built("rouge-apps"), apps, one: limits(one, one), refresh: limits(silence, 60_000) });
    let none = root().join("none");
    let halves = Halves { pull: none.join("pull"), place: none.join("place"), limits: limits(silence, 60_000), place_time: Duration::from_secs(60) };
    let jobs = Arc::new(Jobs::new(worker.clone(), halves, none.join("bus"), fresh("state")));
    let fetches = Arc::new(Fetches::new(fresh("fetches")));
    Arc::new(Service { worker, refreshes: Arc::new(Refreshes::default()), fetches, is_fetching: false, is_offline: || false, jobs, watches: AtomicUsize::new(0), marks: Marks::new(Box::new(|| Ok("m".into())), Duration::ZERO), sources: Marks::new(Box::new(|| Ok("s".into())), Duration::ZERO), uid: 0, repeat: Duration::from_millis(200), times: crate::catalogue::TIMES, callers: Callers::by(root().join("none/software"), root().join("none/reserved-ids"), root().join("none/core")) })
}

const REFRESH: &str = r#"{"method":"com.rougeos.Apps.Refresh","parameters":{"source":"shop"},"more":true}"#;

// The page's promise: something is heard at least every ten seconds (here,
// every 200 ms), and the work ends by the service's own limits.
#[test]
fn a_source_that_hangs_is_heard_of_and_ends() {
    let server = serve(base().join("repo"));
    for how in ["hang", "stall"] {
        let apps = account(&format!("{server}/{how}"));
        let service = service(apps.clone(), 1500, 3000);
        let start = Instant::now();
        let answers = call(&service, REFRESH);
        let took = start.elapsed();
        let (last, steps) = answers.split_last().unwrap();
        assert!(steps.len() >= 8, "{how}: {} answers", steps.len());
        assert!(steps.iter().all(|(a, _)| a["continues"] == true && a["parameters"]["step"].is_string()), "{how}: {steps:?}");
        assert!(answers.iter().all(|(_, wait)| *wait < Duration::from_secs(2)), "{how}: {answers:?}");
        assert_eq!(last.0["continues"], Value::Null);
        let name = last.0["error"].as_str().unwrap_or_default();
        assert!(["com.rougeos.Apps.SourceDown", "com.rougeos.Apps.Offline"].contains(&name), "{how}: {last:?}");
        assert!(took >= Duration::from_secs(3) && took < Duration::from_secs(6), "{how}: {took:?}");
        if how == "hang" {
            let answers = call(&service, r#"{"method":"com.rougeos.Apps.Look","parameters":{"id":"org.example.Editor","source":"shop"}}"#);
            assert_eq!(answers.len(), 1);
            assert!(answers[0].1 < Duration::from_secs(4) && answers[0].0["error"].is_string(), "{answers:?}");
        }
        // What was cut in the middle is no hindrance once the source answers.
        assert_eq!(apps.list().unwrap().sources[0].catalogue, Err("never-fetched"));
        sh(&apps.account, &format!("ostree --repo=repo config set --group='remote \"{SOURCE}\"' url {server}/ok"));
        assert_eq!(refresh(&apps), Ok(true));
    }
}

// The process that fetches is killed in the middle of a new catalogue, as the
// service kills one that is silent (the test above), but once the source was
// asked for a first file of it and not after a time. The old one is whole,
// List answers from it, and the next refresh ends well.
#[test]
fn a_refresh_that_is_killed_leaves_the_old_catalogue() {
    let dir = fresh("killed");
    sh(&dir, &format!("cp -a {} repo", base().join("repo").display()));
    let server = serve(dir.join("repo"));
    let apps = account(&format!("{server}/ok"));
    assert_eq!(refresh(&apps), Ok(true));
    let read = || {
        let c = apps.list().unwrap().sources.remove(0).catalogue.unwrap();
        (std::fs::canonicalize(&c.path).unwrap(), std::fs::read(Path::new(&c.path).join("appstream.xml.gz")).unwrap())
    };
    let old = read();

    publish(&dir.join("repo"), "app org.example.Editor org.example.Platform 2");
    let from = |how: &str| sh(&apps.account, &format!("ostree --repo=repo config set --group='remote \"{SOURCE}\"' url {server}/{how}"));
    from("stall");
    let mut worker = Command::new(built("rouge-apps")).arg("--answer").stdin(Stdio::piped()).stdout(Stdio::null()).process_group(0).spawn().unwrap();
    let work = serde_json::to_string(&(&apps, Call::Refresh { source: SOURCE.into(), more: true })).unwrap();
    worker.stdin.take().unwrap().write_all(work.as_bytes()).unwrap();
    let end = Instant::now() + Duration::from_secs(60);
    let half = loop {
        let half = std::fs::read_to_string(dir.join("half")).unwrap_or_default();
        if !half.is_empty() {
            break half;
        }
        assert!(Instant::now() < end && worker.try_wait().unwrap().is_none(), "no file was asked for");
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(half.starts_with("objects/"), "{half}");
    assert_eq!(worker.try_wait().unwrap(), None);
    // SAFETY: a number and a signal. The group is the child's, which is not
    // waited for yet.
    unsafe { libc::killpg(worker.id() as i32, libc::SIGKILL) };
    worker.wait().unwrap();
    assert_eq!(read(), old);
    sh(&apps.account, "ostree --repo=repo fsck --quiet");

    from("ok");
    assert_eq!(refresh(&apps), Ok(true));
    assert_ne!(read(), old);
}

#[test]
fn calls_over_a_socket() {
    let service = service(account(&format!("{}/ok", serve(base().join("repo")))), 28_000, 60_000);
    let one = |message: &str| {
        let mut answers = call(&service, message);
        assert_eq!(answers.len(), 1, "{message}");
        answers.remove(0).0
    };
    let answers = call(&service, REFRESH);
    let mut percent = 0;
    for (a, _) in &answers[..answers.len() - 1] {
        assert_eq!(a["continues"], true);
        let now = &a["parameters"];
        assert_eq!(now["step"] == "fetching", now["percent"].is_u64(), "{a}");
        if let Some(p) = now["percent"].as_u64() {
            assert!((percent..=100).contains(&p));
            percent = p;
        }
    }
    assert_eq!(answers.last().unwrap().0, json!({"parameters": {"step": "done", "changed": true}}));
    assert_eq!(one(&REFRESH.replace(r#","more":true"#, "")), json!({"parameters": {"step": "done", "changed": false}}));
    assert_eq!(one(r#"{"method":"com.rougeos.Apps.List"}"#)["parameters"]["sources"][0]["name"], SOURCE);
    assert_eq!(one(r#"{"method":"com.rougeos.Apps.Access","parameters":{"id":"org.example.Editor"}}"#)["error"], "com.rougeos.Apps.UnknownApp");
    assert_eq!(one(&REFRESH.replace("shop", "none"))["error"], "com.rougeos.Apps.UnknownSource");
    assert_eq!(one("hello")["error"], "com.rougeos.Apps.BadRequest");
    assert_eq!(one(r#"{"method":"com.rougeos.Apps.Erase"}"#)["error"], "org.varlink.service.MethodNotFound");
    assert_eq!(one(r#"{"method":"org.example.Other.List"}"#), json!({"error": "org.varlink.service.InterfaceNotFound", "parameters": {"interface": "org.example.Other"}}));
    let long = format!(r#"{{"method":"com.rougeos.Apps.List"{}}}"#, " ".repeat(5000));
    assert!(call(&service, &long).is_empty(), "over the bound: closed without an answer");
}

// A caller that leaves frees its thread; the refresh goes on, and the next
// caller joins it.
#[test]
fn a_refresh_outlives_its_caller() {
    let service = service(account(&format!("{}/hang", serve(base().join("repo")))), 28_000, 8_000);
    for message in [REFRESH.to_string(), REFRESH.replace(r#","more":true"#, "")] {
        let (mut ours, mut theirs) = UnixStream::pair().unwrap();
        ours.write_all(message.as_bytes()).unwrap();
        ours.write_all(b"\0").unwrap();
        // Saying that no more will be sent is not leaving.
        ours.shutdown(std::net::Shutdown::Write).unwrap();
        let mine = service.clone();
        let serving = std::thread::spawn(move || mine.answer(&mut theirs, Who::Person));
        std::thread::sleep(Duration::from_millis(1500));
        assert!(!serving.is_finished());
        drop(ours);
        let left = Instant::now();
        serving.join().unwrap();
        assert!(left.elapsed() < Duration::from_secs(3));
    }
    let job = service.refreshes.join(SOURCE, |_| panic!("a second refresh")).unwrap();
    assert!(matches!(job.wait(None, Duration::ZERO), Ok(Step::Asking)));
}

// ---- what changes an app

const PLATFORM: &str = "org.example.Platform";
/// For `publish`: another build of the extension that several apps share.
const EXTRA_AGAIN: &str = r#"cp -a "$BASE/org.example.Platform.Extra" .; echo x > org.example.Platform.Extra/files/share/data; flatpak build-export --runtime --files=files repo org.example.Platform.Extra 1"#;

/// The build that an install takes now, by Look.
fn build(apps: &Apps, id: &str) -> String {
    apps.look(id, SOURCE).unwrap().commit
}

fn asked(apps: &Apps, id: &str) -> Ask {
    Ask::Install { id: id.into(), source: SOURCE.into(), commit: build(apps, id) }
}

fn pull(apps: &Apps, ask: &Ask) -> Result<Vec<Part>, (Reason, Option<TooOld>)> {
    halves::pull(apps, ask, &|_| {})
}

/// A first half that must be over soon, and the sources it said it asks: an
/// empty name once it asks none any more.
fn soon(apps: &Apps, ask: &Ask) -> (Result<Vec<Part>, Reason>, Vec<String>) {
    let (apps, ask, (say, heard)) = (apps.clone(), ask.clone(), mpsc::channel());
    std::thread::spawn(move || {
        let asks = Mutex::new(Vec::new());
        let result = halves::pull(&apps, &ask, &|word| if let Word::Asks(name) = word { asks.lock().unwrap().push(name.clone().unwrap_or_default()) });
        say.send((result.map_err(|(reason, _)| reason), asks.into_inner().unwrap()))
    });
    heard.recv_timeout(Duration::from_secs(20)).expect("it waits for a source that is silent")
}

const PLACED: Word = Word::Placed { changed: true, restart: false };
const NOTHING_NEW: Word = Word::Placed { changed: false, restart: false };
const GONE: Word = Word::Removed { is_gone: true };

/// Both halves.
#[track_caller]
fn change(apps: &Apps, ask: &Ask) {
    let parts = pull(apps, ask).unwrap();
    assert_eq!(halves::place(apps, &fresh("home"), &parts), Ok(PLACED));
}

/// The ids of what is installed, runtimes too.
fn installed(apps: &Apps) -> BTreeSet<String> {
    apps.in_account().unwrap().into_iter().map(|i| i.piece.id).collect()
}

fn ids(all: &[&str]) -> BTreeSet<String> {
    all.iter().map(|i| i.to_string()).collect()
}

/// An app's set of installations, as a caller puts it together from List.
fn read(apps: &Apps, id: &str) -> BTreeSet<String> {
    let list = apps.list().unwrap();
    let app = list.apps.iter().find(|a| a.id == id).unwrap();
    app.others.iter().map(|o| &o.installation).chain([&app.installation]).map(|i| i.clone().unwrap()).collect()
}

#[test]
fn an_app_comes_in_two_halves_and_goes_whole() {
    let source = copied();
    let apps = account(&format!("{}/ok", serve(source.join("repo"))));
    let home = fresh("home");
    let install = asked(&apps, EDITOR);
    assert_eq!(apps.may(&install), Ok(SOURCE.into()));

    // The first half gets all of it, and nothing is in place.
    let seen = Mutex::new(Vec::new());
    let parts = halves::pull(&apps, &install, &|word| if let Word::Came(percent) = word { seen.lock().unwrap().push(*percent) }).unwrap();
    let of = |id: &str| parts.iter().find(|p| p.piece.contains(&format!("/{id}/")));
    assert_eq!(parts.len(), 4, "{parts:?}");
    assert_eq!((of(EDITOR).unwrap().is_vital, of(PLATFORM).unwrap().is_vital, of("org.example.Platform.Extra").unwrap().is_vital), (true, true, false));
    assert_eq!(of("org.example.Platform.Locale").unwrap().paths, ["/en"]);
    assert_eq!(installed(&apps), ids(&[]));
    assert!(seen.lock().unwrap().iter().is_sorted() && seen.lock().unwrap().last() <= Some(&100));

    // A second half told another build than the one that came.
    let mut other = parts.clone();
    other[0].commit = "0f".repeat(32);
    assert_eq!(halves::place(&apps, &fresh("home"), &other), Err((Reason::Changed, None)));
    assert_eq!(installed(&apps), ids(&[]));

    assert_eq!(halves::place(&apps, &fresh("home"), &parts), Ok(PLACED));
    let all = ids(&[EDITOR, PLATFORM, "org.example.Platform.Extra", "org.example.Platform.Locale"]);
    assert_eq!(installed(&apps), all);
    assert_eq!(apps.may(&install), Err(Reason::AlreadyInstalled));
    assert_eq!(pull(&apps, &install), Err((Reason::AlreadyInstalled, None)));
    // The same second half again, after a cut say: there already.
    assert_eq!(halves::place(&apps, &fresh("home"), &parts), Ok(NOTHING_NEW));

    let list = apps.list().unwrap();
    let app = &list.apps[0];
    let Ask::Install { commit, .. } = &install else { unreachable!() };
    assert_eq!((&app.commit, app.running, &app.restart, app.others.len()), (commit, false, &Ok(false), 0));
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    assert!(now - app.installed.unwrap() < 100, "{app:?}");
    // The build's own time, which need not be near: BuildStream has a fixed
    // one for what is made in it.
    sh(&home, &format!("date -d \"$(ostree --repo='{}' show {commit} | sed -n 's/^Date: *//p')\" +%s > made", source.join("repo").display()));
    assert_eq!(app.date.unwrap().to_string(), std::fs::read_to_string(home.join("made")).unwrap().trim());
    let first = read(&apps, EDITOR);

    // Nothing newer, then something: only the app.
    let update = Ask::Update { id: EDITOR.into(), installations: Some(first.clone()) };
    assert_eq!(apps.may(&update), Ok(SOURCE.into()));
    assert_eq!(apps.ask_all(&|| {}), Ok((vec![], vec![])));
    assert_eq!(pull(&apps, &update), Ok(vec![]));
    publish(&source.join("repo"), "app org.example.Editor org.example.Platform 2");
    assert_eq!(apps.ask_all(&|| {}), Ok((vec![(EDITOR.into(), SOURCE.into())], vec![])));
    assert_eq!(pull(&apps, &install), Err((Reason::Changed, None)), "the source has another build than the one that was shown");
    change(&apps, &update);
    let app = &apps.list().unwrap().apps[0];
    assert_eq!((app.commit == build(&apps, EDITOR), app.commit == *commit, &app.version), (true, false, &Ok("2".into())));
    assert_eq!(read(&apps, EDITOR), first, "an update is no new install");
    assert_eq!(app.update, Ok(false), "right after the update");
    halves::clean(&apps, false).unwrap();
    assert_eq!(apps.list().unwrap().apps[0].update, Ok(false), "and after the cleaning");
    // What several apps share.
    publish(&source.join("repo"), EXTRA_AGAIN);
    assert_eq!(apps.ask_all(&|| {}), Ok((vec![], vec!["org.example.Platform.Extra".into()])));
    change(&apps, &Ask::Shared);
    assert_eq!(apps.ask_all(&|| {}), Ok((vec![], vec![])));

    // The removal takes what was shown, and leaves the data.
    let remove = |set: &BTreeSet<String>| halves::remove(&apps, &home, EDITOR, set);
    sh(&home, &format!("mkdir -p apps/{EDITOR}/{{data,config,cache/x,tmp}} config/xdg; echo '[Default Applications]' > config/xdg/mimeapps.list"));
    sh(&apps.account, &format!("mkdir -p overrides; echo > overrides/{EDITOR}; echo > overrides/org.example.Other"));
    assert_eq!(remove(&ids(&["1-1"])), Err((Reason::Changed, None)));
    assert_eq!(apps.may(&Ask::Remove { id: EDITOR.into(), installations: ids(&["1-1"]) }), Err(Reason::Changed));
    assert_eq!(apps.may(&Ask::Update { id: EDITOR.into(), installations: Some(ids(&["1-1"])) }), Err(Reason::Changed));
    assert_eq!(installed(&apps), all);
    assert_eq!(remove(&first), Ok(GONE));
    assert_eq!(installed(&apps), ids(&[]), "the runtime that nothing needs goes too");
    let there = |path: &str| home.join("apps").join(EDITOR).join(path).exists();
    assert_eq!(["data", "config", "cache", "tmp"].map(there), [true, true, false, false]);
    let overrides = |id: &str| apps.account.join("overrides").join(id).exists();
    assert_eq!((overrides(EDITOR), overrides("org.example.Other")), (false, true));
    assert_eq!(remove(&first), Err((Reason::NotInstalled, None)));
    assert_eq!(apps.may(&update), Err(Reason::NotInstalled));

    // Installed again: another install.
    change(&apps, &asked(&apps, EDITOR));
    assert!(read(&apps, EDITOR).is_disjoint(&first));
}

#[test]
fn an_app_gets_its_settings_at_its_first_install_and_not_at_an_update() {
    let source = copied();
    let apps = account(&format!("{}/ok", serve(source.join("repo"))));
    let home = fresh("home");
    std::fs::write(&apps.settings, format!("{EDITOR} any editor.conf - a=b\n")).unwrap();
    let file = home.join("apps").join(EDITOR).join("config/editor.conf");

    let parts = pull(&apps, &asked(&apps, EDITOR)).unwrap();
    assert_eq!(halves::place(&apps, &home, &parts), Ok(PLACED));
    assert!(std::fs::read_to_string(&file).unwrap().ends_with("\na=b\n"));

    std::fs::remove_file(&file).unwrap();
    publish(&source.join("repo"), "app org.example.Editor org.example.Platform 2");
    let parts = pull(&apps, &Ask::Update { id: EDITOR.into(), installations: None }).unwrap();
    assert_eq!(halves::place(&apps, &home, &parts), Ok(PLACED));
    assert!(!file.exists(), "an update writes nothing");
}

// The runtime is in the app's own source, and another one never answers (T1309).
#[test]
fn a_silent_source_does_not_hold_up_what_another_has() {
    let source = copied();
    let address = serve(source.join("repo"));
    let with_silent = || {
        let apps = account(&format!("{address}/ok"));
        // By its name it would be asked first.
        add_source(&apps, "another", &format!("{address}/hang"));
        apps
    };
    let apps = with_silent();
    let install = asked(&apps, EDITOR);
    let (parts, asks) = soon(&apps, &install);
    let parts = parts.unwrap();
    assert_eq!((parts.len(), asks.len()), (4, 0), "{parts:?}");
    assert!(parts.iter().all(|p| p.source == SOURCE));
    assert_eq!(halves::place(&apps, &fresh("home"), &parts), Ok(PLACED));

    // An update that needs another runtime than the one that is here.
    publish(&source.join("repo"), r#"cp -a "$BASE/org.example.Platform" org.example.Next; sed -i s/org.example.Platform/org.example.Next/ org.example.Next/metadata
flatpak build-export --runtime --files=files repo org.example.Next 1; app org.example.Editor org.example.Next 2"#);
    let (parts, asks) = soon(&apps, &Ask::Update { id: EDITOR.into(), installations: None });
    let next = parts.unwrap().into_iter().find(|p| p.piece.contains("/org.example.Next/")).unwrap();
    assert_eq!((next.source.as_str(), next.is_vital, asks.len()), (SOURCE, true, 0));

    // A runtime that the system carries is not fetched.
    let mut apps = with_silent();
    let image = fresh("image");
    sh(&image, &format!("ostree --repo=repo init --mode=bare-user-only; ostree --repo=repo remote add --set=gpg-verify=true --set=gpg-verify-summary=true --gpg-import={} {SOURCE} {address}/ok; flatpak install --user -y --noninteractive {SOURCE} org.example.Next", base().join("good.gpg").display()));
    apps.image = image;
    let (parts, asks) = soon(&apps, &asked(&apps, EDITOR));
    assert_eq!((parts.unwrap().iter().map(|p| p.piece.contains("/org.example.Editor/")).collect::<Vec<_>>(), asks.len()), (vec![true], 0));
}

// The runtime is in a later source than one that never answers (T1987).
#[test]
fn a_silent_source_is_passed_over_for_one_that_has_the_runtime() {
    let source = copied();
    sh(&source, "for r in $(ostree --repo=repo refs | grep ^runtime/); do ostree --repo=repo refs --delete $r; done");
    publish(&source.join("repo"), "true");
    let (own, others) = (serve(source.join("repo")), serve(base().join("repo")));
    let with = |sources: &[(&str, &str)]| {
        let apps = account(&format!("{own}/ok"));
        sources.iter().for_each(|(name, how)| add_source(&apps, name, &format!("{others}/{how}")));
        apps
    };
    let look = |apps: Apps, limit| {
        let message = r#"{"method":"com.rougeos.Apps.Look","parameters":{"id":"org.example.Editor","source":"shop"}}"#;
        call(&service(apps, limit, limit), message).remove(0)
    };

    // Asked first by its name, and waited for a few seconds only.
    let apps = with(&[("down", "hang"), ("good", "ok")]);
    let (answer, took) = look(apps.clone(), 20_000);
    assert_eq!((&answer["parameters"]["can"], took < Duration::from_secs(12)), (&json!("yes"), true), "{answer} {took:?}");
    let commit = std::fs::read_to_string(source.join(format!("repo/refs/heads/app/{EDITOR}/{}/stable", arch()))).unwrap();
    let install = Ask::Install { id: EDITOR.into(), source: SOURCE.into(), commit: commit.trim().into() };
    let fresh_account = with(&[("down", "hang"), ("good", "ok")]);
    let (parts, asks) = soon(&fresh_account, &install);
    let from: BTreeSet<(bool, String)> = parts.unwrap().into_iter().map(|p| (p.piece.starts_with("app/"), p.source)).collect();
    assert_eq!((from, asks), ([(true, SOURCE.into()), (false, "good".into())].into(), vec!["down".to_string(), "good".into(), "".into()]));

    // When no other has it, the silent one may have had it: it is waited for
    // as long as the call has, and the answer says so, not that there is none.
    for sources in [&[("down", "hang")][..], &[("down", "hang"), ("good", "broken")][..]] {
        let (answer, took) = look(with(sources), 8_000);
        let error = answer["error"].as_str().unwrap_or_default();
        assert!(["com.rougeos.Apps.SourceDown", "com.rougeos.Apps.Offline"].contains(&error), "{answer}");
        assert!(took >= Duration::from_secs(8), "{took:?}");
    }
}

// Flatpak looks for a runtime that is gone also when the app has nothing new.
#[test]
fn an_update_brings_back_a_runtime_from_the_apps_own_source() {
    let address = serve(base().join("repo"));
    let apps = account(&format!("{address}/ok"));
    change(&apps, &asked(&apps, EDITOR));
    add_source(&apps, "another", &format!("{address}/hang"));
    let update = Ask::Update { id: EDITOR.into(), installations: None };
    assert_eq!(soon(&apps, &update), (Ok(vec![]), vec![]));
    sh(&apps.account, "flatpak uninstall --user -y --noninteractive --force-remove org.example.Platform");
    let (parts, asks) = soon(&apps, &update);
    let parts = parts.unwrap();
    assert!(parts.iter().any(|p| p.piece.contains("/org.example.Platform/") && p.source == SOURCE) && asks.is_empty(), "{parts:?} {asks:?}");
}

#[test]
fn a_job_says_which_other_source_it_asks() {
    // The app alone in its source: the runtime is in others.
    let source = copied();
    sh(&source, "for r in $(ostree --repo=repo refs | grep ^runtime/); do ostree --repo=repo refs --delete $r; done");
    publish(&source.join("repo"), "true");
    let (own, others) = (serve(source.join("repo")), serve(base().join("repo")));
    let with = |sources: &[(&str, &str)]| {
        let apps = account(&format!("{own}/ok"));
        sources.iter().for_each(|(name, how)| add_source(&apps, name, &format!("{others}/{how}")));
        apps
    };
    let commit = std::fs::read_to_string(source.join(format!("repo/refs/heads/app/{EDITOR}/{}/stable", arch()))).unwrap();
    let install = Ask::Install { id: EDITOR.into(), source: SOURCE.into(), commit: commit.trim().into() };

    let (parts, asks) = soon(&with(&[("down", "broken"), ("good", "ok")]), &install);
    let from: BTreeSet<(bool, String)> = parts.unwrap().into_iter().map(|p| (p.piece.starts_with("app/"), p.source)).collect();
    assert_eq!((from, asks), ([(true, SOURCE.into()), (false, "good".into())].into(), vec!["down".to_string(), "good".into(), "".into()]));
    // As in Look: one that does not answer may have had it.
    assert_eq!(soon(&with(&[("down", "broken")]), &install), (Err(Reason::SourceDown), vec!["down".into(), "".into()]));
    assert_eq!(soon(&with(&[]), &install), (Err(Reason::NoRuntime), vec!["".into()]));

    // A terminal installs the runtime while the first half asks around: from
    // the source that it finds, or from another one.
    for from in ["good", "also"] {
        let apps = with(&[("good", "ok"), ("also", "ok")]);
        let meanwhile = |word: &Word| {
            if *word == Word::Asks(None) {
                sh(&apps.account, &format!("flatpak install --user -y --noninteractive {from} org.example.Platform"));
            }
        };
        let parts = halves::pull(&apps, &install, &meanwhile).unwrap();
        assert!(parts.iter().any(|p| p.piece.contains("/org.example.Editor/")) && installed(&apps).contains(PLATFORM), "{from}: {parts:?}");
        assert_eq!(halves::place(&apps, &fresh("home"), &parts), Ok(PLACED), "{from}");
    }
}

#[test]
fn nothing_comes_under_an_id_that_is_kept() {
    let mut apps = account(&format!("{}/ok", serve(base().join("repo"))));
    apps.reserved = fresh("reserved").join("list");
    std::fs::write(&apps.reserved, "rouge-reserved-ids 1\norg.example.Kept\n").unwrap();
    let install = asked(&apps, EDITOR);
    assert_eq!(pull(&apps, &install).map(|parts| parts.len()), Ok(4));
    // The runtime, and what comes with it: the app's own id is free.
    for (kept, end) in [("org.example.Platform", Reason::Reserved), ("org.example.Platform.Extra", Reason::Reserved), ("no name", Reason::Failed)] {
        std::fs::write(&apps.reserved, format!("rouge-reserved-ids 1\n{kept}\n")).unwrap();
        assert_eq!(pull(&apps, &install), Err((end, None)), "{kept}");
    }
}

#[test]
fn an_app_goes_with_all_its_branches_or_not_at_all() {
    let source = copied();
    publish(&source.join("repo"), "app org.example.Editor org.example.Platform 3 beta");
    let apps = account(&format!("{}/ok", serve(source.join("repo"))));
    let home = fresh("home");
    change(&apps, &asked(&apps, EDITOR));
    let one = read(&apps, EDITOR);
    sh(&apps.account, &format!("flatpak install --user -y --noninteractive {SOURCE} {EDITOR}//beta"));
    let both = read(&apps, EDITOR);
    assert_eq!((one.len(), both.len()), (1, 2));
    let remove = |set: &BTreeSet<String>| halves::remove(&apps, &home, EDITOR, set);
    assert_eq!(remove(&one), Err((Reason::Changed, None)));
    assert_eq!(apps.list().unwrap().apps[0].others.len(), 1);
    assert_eq!(remove(&both), Ok(GONE));
    assert_eq!(installed(&apps), ids(&[]));
}

#[test]
fn a_runtime_stays_while_an_app_needs_it() {
    let source = copied();
    publish(&source.join("repo"), "app org.example.Two org.example.Platform 1");
    let apps = account(&format!("{}/ok", serve(source.join("repo"))));
    let home = fresh("home");
    let shared = [PLATFORM, "org.example.Platform.Extra", "org.example.Platform.Locale"];
    let with = |more: &[&str]| ids(&[&shared[..], more].concat());
    change(&apps, &asked(&apps, EDITOR));
    change(&apps, &asked(&apps, "org.example.Two"));
    halves::remove(&apps, &home, EDITOR, &read(&apps, EDITOR)).unwrap();
    halves::clean(&apps, false).unwrap();
    assert_eq!(installed(&apps), with(&["org.example.Two"]));
    // One that the person installed by its name in a terminal stays without
    // an app too.
    sh(&apps.account, &format!("flatpak install --user -y --noninteractive {SOURCE} org.example.Platform.Later"));
    halves::remove(&apps, &home, "org.example.Two", &read(&apps, "org.example.Two")).unwrap();
    halves::clean(&apps, false).unwrap();
    assert_eq!(installed(&apps), ids(&["org.example.Platform.Later"]));
}

#[test]
fn an_id_of_the_systems_is_taken_from_no_source() {
    let apps = account(&format!("{}/ok", serve(base().join("repo"))));
    let ask = |id: &str| Ask::Install { id: id.into(), source: SOURCE.into(), commit: "0f".repeat(32) };
    assert_eq!(apps.may(&ask("com.rougeos.Fake")), Err(Reason::Reserved), "an image without the list");
    std::fs::write(&apps.reserved, "rouge-reserved-ids 1\norg.example\n").unwrap();
    assert_eq!((apps.may(&ask(EDITOR)), apps.look(EDITOR, SOURCE).unwrap().can), (Err(Reason::Reserved), Ok(Can::Reserved)));
    // Nor from one whose apps the image confirms.
    order(&apps.folders, &format!("{SOURCE} confirmed\n"));
    std::fs::write(&apps.reserved, "rouge-reserved-ids 1\ncom.rougeos\n").unwrap();
    assert_eq!((apps.may(&ask("com.rougeos.Fake")), apps.look("com.rougeos.Fake", SOURCE).unwrap().can), (Err(Reason::Reserved), Ok(Can::Reserved)));
    std::fs::write(&apps.reserved, "nonsense").unwrap();
    assert_eq!((apps.may(&ask(EDITOR)), apps.look(EDITOR, SOURCE).unwrap().can), (Err(Reason::Failed), Err("not-known")));
    assert_eq!(apps.may(&Ask::Install { id: EDITOR.into(), source: "other".into(), commit: "0f".repeat(32) }), Err(Reason::UnknownSource));
    assert_eq!(pull(&apps, &ask("org.example.Nobody")), Err((Reason::UnknownApp, None)));
    std::fs::remove_file(&apps.reserved).unwrap();
    assert_eq!(pull(&apps, &asked(&apps, "org.example.Lost")), Err((Reason::NoRuntime, None)));
}

// The framework's step (T427): held before anything is downloaded.
#[test]
fn an_app_and_its_framework_have_to_fit() {
    let source = copied();
    sh(&source, "mkdir -p org.example.Fw/files");
    let fw = |serves: &str| format!("printf '[Runtime]\\nname=org.example.Fw\\n\\n[ExtensionOf]\\nref=app/org.example.Kit/%s/stable\\n{serves}' \"$ARCH\" > org.example.Fw/metadata; head -c 5000 /dev/urandom > org.example.Fw/files/fw; flatpak build-export --runtime --files=files repo org.example.Fw 1\n");
    let kit_with = |id: &str, says: &str| {
        let more = format!("\\n[Extension org.example.Fw]\\ndirectory=fw\\nversion=1\\nno-autodownload=false\\nautodelete=false\\n{says}");
        format!("app {id} org.example.Platform 1; mkdir -p {id}/files/fw; printf '{more}' >> {id}/metadata; flatpak build-export repo {id} stable\n")
    };
    let kit = |id: &str, needs: &str| kit_with(id, &format!("\\n[Rouge Framework]\\nneeds={needs}\\n"));
    let serves = |s: &str| fw(&format!("\\n[Rouge Framework]\\nserves={s}\\n"));
    let (one, two) = ("org.example.Kit", "org.example.KitTwo");
    let repo = source.join("repo");
    publish(&repo, &(fw("") + &kit(one, "1.4") + &kit(two, "1.2")));
    let apps = account(&format!("{}/ok", serve(repo.clone())));

    // One that does not say what it serves is not held to it yet.
    assert!(pull(&apps, &asked(&apps, one)).is_ok());
    halves::clean(&apps, false).unwrap();

    publish(&repo, &(serves("1.0-1.3") + &kit_with("org.example.KitOld", "")));
    assert_eq!(pull(&apps, &asked(&apps, one)), Err((Reason::NoFramework, Some(TooOld::Framework))));
    // Nor is an app of it that does not say what it needs (T1183).
    let parts = pull(&apps, &asked(&apps, "org.example.KitOld")).unwrap();
    assert!(parts.iter().any(|p| p.piece.contains("/org.example.Fw/")), "{parts:?}");
    halves::clean(&apps, false).unwrap();
    // It fits the other, and both are part of what must not fail.
    let parts = pull(&apps, &asked(&apps, two)).unwrap();
    assert!(parts.iter().any(|p| p.piece.contains("/org.example.Fw/") && p.is_vital), "{parts:?}");
    halves::place(&apps, &fresh("home"), &parts).unwrap();
    // The one that is installed counts when the plan has none.
    assert_eq!(pull(&apps, &asked(&apps, one)), Err((Reason::NoFramework, Some(TooOld::Framework))));

    // A framework that would leave an installed app behind.
    publish(&repo, &serves("1.3-1.9"));
    apps.ask_all(&|| {}).unwrap();
    assert_eq!(pull(&apps, &Ask::Shared), Err((Reason::NoFramework, Some(TooOld::App))));
    publish(&repo, &serves("1.0-1.9"));
    apps.ask_all(&|| {}).unwrap();
    change(&apps, &Ask::Shared);
    change(&apps, &asked(&apps, one));
    assert!(installed(&apps).is_superset(&ids(&[one, two, "org.example.Fw"])));
}

#[test]
fn what_a_cut_left_goes() {
    let source = copied();
    let apps = account(&format!("{}/ok", serve(source.join("repo"))));
    change(&apps, &asked(&apps, EDITOR));
    let commit = "0f".repeat(32);
    let branch = apps.account.join("app").join(EDITOR).join(arch()).join("stable");
    let left = [branch.join(format!(".{commit}-AbCdEf")), apps.account.join("repo/tmp/staging-1-x")];
    let make = || left.iter().for_each(|l| std::fs::create_dir_all(l.join("files")).unwrap());
    let there = || left.each_ref().map(|l| l.exists());

    // Between the halves only what was being put in place goes.
    publish(&source.join("repo"), "app org.example.Editor org.example.Platform 2");
    let update = Ask::Update { id: EDITOR.into(), installations: None };
    let parts = pull(&apps, &update).unwrap();
    make();
    halves::clean(&apps, true).unwrap();
    assert_eq!(there(), [false, true]);
    halves::place(&apps, &fresh("home"), &parts).unwrap();
    halves::clean(&apps, false).unwrap();
    assert_eq!(there(), [false, false]);
    assert_eq!(apps.list().unwrap().apps[0].version, Ok("2".into()));

    // Got and not put in place: it goes, of a new app and of one that is here,
    // and the second half finds nothing of it. The build that is in place
    // stays in the repository, so that the next update is a small one.
    publish(&source.join("repo"), "app org.example.Editor org.example.Platform 3; app org.example.Two org.example.Platform 1");
    let new = pull(&apps, &asked(&apps, "org.example.Two")).unwrap();
    let newer = pull(&apps, &update).unwrap();
    halves::clean(&apps, false).unwrap();
    assert!(halves::place(&apps, &fresh("home"), &new).is_err());
    assert_eq!((apps.list().unwrap().apps.len(), &apps.list().unwrap().apps[0].version), (1, &Ok("2".into())));
    assert!(halves::place(&apps, &fresh("home"), &newer).is_err());
    assert_eq!(apps.list().unwrap().apps[0].version, Ok("2".into()));
    let kept = |commit: &str| apps.account.join("repo/objects").join(&commit[..2]).join(format!("{}.commit", &commit[2..])).exists();
    // Flatpak leaves the files where they are while somebody holds the lock,
    // which can be what another test starts: the next cleaning takes them.
    let end = Instant::now() + Duration::from_secs(10);
    while kept(&newer[0].commit) && Instant::now() < end {
        halves::clean(&apps, false).unwrap();
    }
    assert_eq!((kept(&apps.list().unwrap().apps[0].commit), kept(&newer[0].commit), kept(&new[0].commit)), (true, false, false));
    change(&apps, &update);
    assert_eq!(apps.list().unwrap().apps[0].version, Ok("3".into()));

    // An update that needs another runtime: the one from before goes.
    publish(&source.join("repo"), r#"cp -a "$BASE/org.example.Platform" org.example.Next; sed -i s/org.example.Platform/org.example.Next/ org.example.Next/metadata
flatpak build-export --runtime --files=files repo org.example.Next 1; app org.example.Editor org.example.Next 4"#);
    change(&apps, &update);
    assert!(installed(&apps).contains(PLATFORM));
    halves::clean(&apps, false).unwrap();
    assert_eq!(installed(&apps), ids(&[EDITOR, "org.example.Next"]));

    // Either is held, by a flatpak in a terminal that puts its download in
    // place, say: nothing is touched, and it is said that it was not cleaned.
    publish(&source.join("repo"), "app org.example.Editor org.example.Next 5");
    let theirs = pull(&apps, &update).unwrap();
    make();
    for file in ["lock", "repo-lock"] {
        let held = lock(&apps.account.join(file), false);
        assert_eq!(halves::clean(&apps, false), Err((Reason::Failed, None)));
        assert_eq!((there(), kept(&theirs[0].commit)), ([true, true], true), "{file}");
        drop(held);
    }
    assert_eq!(halves::place(&apps, &fresh("home"), &theirs), Ok(PLACED));
    halves::clean(&apps, false).unwrap();
    assert_eq!(there(), [false, false]);
}

#[test]
fn a_second_half_says_what_became_of_it() {
    let source = copied();
    let apps = account(&format!("{}/ok", serve(source.join("repo"))));
    change(&apps, &asked(&apps, EDITOR));
    let platform = apps.in_account().unwrap().into_iter().find(|i| i.piece.id == PLATFORM).unwrap();
    let there = Part { source: SOURCE.into(), piece: platform.piece.to_string(), commit: platform.commit, paths: vec![], is_update: true, is_vital: false };

    // All of what was still to be done fails, and what was there already does
    // not make it a success.
    let objects = || -> BTreeSet<PathBuf> {
        let below = |f: PathBuf| std::fs::read_dir(f).unwrap().flatten().map(|f| f.path()).collect::<Vec<_>>();
        below(apps.account.join("repo/objects")).into_iter().flat_map(below).filter(|f| f.extension().is_some_and(|e| e == "file")).collect()
    };
    let before = objects();
    publish(&source.join("repo"), EXTRA_AGAIN);
    apps.ask_all(&|| {}).unwrap();
    let mut parts = pull(&apps, &Ask::Shared).unwrap();
    assert_eq!((parts.len(), parts[0].is_vital, parts[0].is_update), (1, false, true));
    parts.push(there);
    for new in objects().difference(&before) {
        std::fs::remove_file(new).unwrap();
    }
    assert!(halves::place(&apps, &fresh("home"), &parts).is_err());

    // An app that went between the halves is not installed by its update.
    publish(&source.join("repo"), "app org.example.Editor org.example.Platform 2");
    let parts = pull(&apps, &Ask::Update { id: EDITOR.into(), installations: None }).unwrap();
    sh(&apps.account, &format!("flatpak uninstall --user -y --noninteractive {EDITOR}"));
    assert_eq!(halves::place(&apps, &fresh("home"), &parts), Err((Reason::Changed, None)));
    assert!(!installed(&apps).contains(EDITOR));
}

// A language added in Settings, and an update that brings no other build.
#[test]
fn another_language_comes_with_an_update() {
    let source = copied();
    let apps = account(&format!("{}/ok", serve(source.join("repo"))));
    change(&apps, &asked(&apps, EDITOR));
    let paths = |id: &str| apps.in_account().unwrap().into_iter().find(|i| i.piece.id == format!("{id}.Locale")).unwrap().paths;
    let languages = |all: &str| sh(&apps.account, &format!("flatpak config --user --set languages '{all}'"));
    assert_eq!(paths(PLATFORM), ["/en"]);
    languages("en;de");
    change(&apps, &Ask::Update { id: EDITOR.into(), installations: None });
    assert_eq!(paths(PLATFORM), ["/de", "/en"]);

    // An app with a translation of its own, and all of them (T1250). The last
    // two are in no translation here, as are most languages of the world.
    let two = "org.example.Two";
    publish(&source.join("repo"), &format!(r#"app {two} org.example.Platform 1
printf '\n[Extension {two}.Locale]\ndirectory=share/locale\nautodelete=true\nlocale-subset=true\n' >> {two}/metadata; mkdir -p {two}/files/share/locale; flatpak build-export repo {two} stable
mkdir -p {two}.Locale/files/de; echo Hallo > {two}.Locale/files/de/x; printf '[Runtime]\nname={two}.Locale\n\n[ExtensionOf]\nref=app/{two}/%s/stable\n' "$ARCH" > {two}.Locale/metadata
flatpak build-export --runtime --files=files repo {two}.Locale stable"#));
    change(&apps, &asked(&apps, two));
    let has_update = || apps.list().unwrap().apps.into_iter().map(|a| a.update).collect::<Vec<_>>();
    let its = Ask::Update { id: two.into(), installations: None };
    let strings = |all: &[&str]| all.iter().map(|p| p.to_string()).collect::<Vec<_>>();
    for (all, now) in [("en;de;eo", vec!["/de", "/en", "/eo"]), ("de;tlh", vec!["/de", "/en", "/eo", "/tlh"])] {
        assert_eq!((apps.ask_all(&|| {}), has_update()), (Ok((vec![], vec![])), vec![Ok(false); 2]), "before {all}");
        languages(all);
        assert_eq!((apps.ask_all(&|| {}), has_update()), (Ok((vec![(two.into(), SOURCE.into())], vec!["org.example.Platform.Locale".into()])), vec![Ok(false), Ok(true)]), "{all}");
        // The app's own is of its own job alone, which can be cancelled.
        let before = paths(two);
        change(&apps, &Ask::Shared);
        assert_eq!((paths(PLATFORM), paths(two)), (strings(&now), before), "{all}");
        change(&apps, &its);
        assert_eq!(paths(two), strings(&now), "{all}");
        assert_eq!((pull(&apps, &its), pull(&apps, &Ask::Shared)), (Ok(vec![]), Ok(vec![])), "{all}");
    }

    // A build that no longer declares its translation leaves it here.
    publish(&source.join("repo"), &format!("app {two} org.example.Platform 2"));
    apps.ask_all(&|| {}).unwrap();
    change(&apps, &its);
    languages("fr");
    assert_eq!((apps.ask_all(&|| {}), has_update()), (Ok((vec![(two.into(), SOURCE.into())], vec!["org.example.Platform.Locale".into()])), vec![Ok(false), Ok(true)]));
    change(&apps, &its);
    assert!(paths(two).contains(&"/fr".to_string()), "{:?}", paths(two));
    assert_eq!(has_update(), vec![Ok(false); 2]);

    // When the languages cannot be read, another build still shows.
    let account = apps.in_account().unwrap();
    for i in &account {
        let more = |commit: &str| crate::apps::has_more(i, Some(&commit.into()), None);
        assert_eq!((more("0f"), more(&i.commit)), (Ok(true), if i.is_translation() { Err("not-known") } else { Ok(false) }), "{}", i.piece);
    }
    assert!(account.iter().any(|i| i.is_translation()));

    // All of them.
    languages("");
    change(&apps, &its);
    assert_eq!((paths(PLATFORM), paths(two)), (vec![], vec![]));
    assert_eq!((apps.ask_all(&|| {}), has_update()), (Ok((vec![], vec![])), vec![Ok(false); 2]));
}

// The image's copy of an app uses the same settings and folders.
#[test]
fn what_is_an_apps_alone_goes_with_its_last_copy() {
    let mut apps = account(&format!("{}/ok", serve(base().join("repo"))));
    let home = fresh("home");
    change(&apps, &asked(&apps, EDITOR));
    let account = apps.account.clone();
    let make = || {
        sh(&home, &format!("mkdir -p apps/{EDITOR}/{{data,cache,tmp}}"));
        sh(&account, &format!("mkdir -p overrides; echo > overrides/{EDITOR}"));
    };
    let there = || [home.join("apps").join(EDITOR).join("cache"), account.join("overrides").join(EDITOR)].map(|f| f.exists());
    make();
    // As the image would have it.
    let image = fresh("image");
    sh(&image, &format!("cp -a {}/. .", account.display()));
    apps.image = image;
    assert_eq!(halves::remove(&apps, &home, EDITOR, &read(&apps, EDITOR)), Ok(Word::Removed { is_gone: false }));
    assert_eq!((installed(&apps).contains(EDITOR), there()), (false, [true, true]));
    // What a removal that was cut left, with no copy anywhere.
    apps.image = root().join("none");
    assert_eq!(halves::leftovers(&apps, &home, EDITOR), Ok(GONE));
    assert_eq!((there(), home.join("apps").join(EDITOR).join("data").exists()), ([false, false], true));
    // Installed again: they are that one's.
    change(&apps, &asked(&apps, EDITOR));
    make();
    assert_eq!(halves::leftovers(&apps, &home, EDITOR), Ok(Word::Removed { is_gone: false }));
    assert_eq!(there(), [true, true]);
}

#[test]
fn a_first_half_is_held_to_what_it_was_asked_for() {
    let sources = [Source { name: SOURCE.into(), title: "The Shop".into(), is_ours: false, is_confirmed: false, is_apps_only: false, kept: None }];
    let commit = "0f".repeat(32);
    let one = |piece: &str| Part { source: SOURCE.into(), piece: piece.into(), commit: commit.clone(), paths: vec![], is_update: true, is_vital: true };
    let (a, beta, b, runtime) = (one("app/org.example.A/x/stable"), one("app/org.example.A/x/beta"), one("app/org.example.B/x/stable"), one("runtime/org.example.P/x/1"));
    let is_of = |ask: &Ask, parts: &[&Part]| halves::is_of(ask, &parts.iter().map(|p| (*p).clone()).collect::<Vec<_>>(), &sources);
    let install = install_of("A");
    assert!(is_of(&install, &[&runtime, &a]));
    let (other_build, other_source, new) = (Part { commit: "1f".repeat(32), ..a.clone() }, Part { source: "other".into(), ..runtime.clone() }, Part { is_update: false, ..beta.clone() });
    for wrong in [&[&runtime][..], &[&b], &[&a, &b], &[&a, &beta], &[&other_build], &[&other_source, &a], &[&one("app/org.example.A"), &a]] {
        assert!(!is_of(&install, wrong), "{wrong:?}");
    }
    let update = Ask::Update { id: "org.example.A".into(), installations: None };
    assert!(is_of(&update, &[&runtime]) && is_of(&update, &[&other_build, &beta, &runtime]));
    for wrong in [&[&b][..], &[&a, &b], &[&a, &new], &[&other_source]] {
        assert!(!is_of(&update, wrong), "{wrong:?}");
    }
    assert!(is_of(&Ask::Shared, &[&runtime]) && !is_of(&Ask::Shared, &[&runtime, &a]) && !is_of(&Ask::All, &[&runtime]));
}

/// Both halves as their sockets give them, by `answer`, which gets each
/// connection and the task that came over it. One at a time, as the units are.
fn halves_by(answer: impl Fn(UnixStream, Half) + Send + Clone + 'static) -> Halves {
    let dir = fresh("halves");
    let listen = |half: Half, name: &str| {
        let (path, answer) = (dir.join(name), answer.clone());
        let listener = UnixListener::bind(&path).unwrap();
        std::thread::spawn(move || listener.incoming().flatten().for_each(|s| answer(s, half)));
        path
    };
    let s = Duration::from_secs;
    Halves { pull: listen(Half::Pull, "pull"), place: listen(Half::Place, "place"), limits: Limits { silence: s(20), total: s(60) }, place_time: s(60) }
}

/// Waits until a job is as `is` says, and gives its row.
fn until(jobs: &Jobs, job: &str, is: impl Fn(&JobStep) -> bool) -> Job {
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        let list = jobs.list().jobs;
        let row = list.iter().find(|j| j.job == job).unwrap_or_else(|| panic!("{job} is not in {list:?}"));
        if is(&row.step) {
            return row.clone();
        }
        assert!(Instant::now() < end, "{list:?}");
        jobs.wait(Duration::from_millis(50));
    }
}

fn is_end(step: &JobStep) -> bool {
    matches!(step, JobStep::Done { .. } | JobStep::Failed { .. } | JobStep::Cancelled)
}

const DONE: JobStep = JobStep::Done { changed: true, restart: false };

// Real halves, asked by the service: install, update of all, remove.
#[test]
fn jobs_change_apps() {
    let source = copied();
    let apps = account(&format!("{}/ok", serve(source.join("repo"))));
    let (theirs, home, state) = (apps.clone(), fresh("home"), fresh("state"));
    let halves = halves_by(move |mut s, half| halves::answer(&mut s, &theirs, &home, half).unwrap());
    let limit = Limits { silence: Duration::from_secs(20), total: Duration::from_secs(60) };
    let worker = Arc::new(Worker { program: built("rouge-apps"), apps: apps.clone(), one: limit, refresh: limit });
    let jobs = Arc::new(Jobs::new(worker, halves, root().join("none/bus"), state));
    jobs.run().unwrap();
    let run = |ask: &Ask| until(&jobs, &jobs.ask(ask.clone(), By::Person).unwrap(), is_end);

    let install = asked(&apps, EDITOR);
    let row = run(&install);
    assert_eq!((row.step, row.source.as_deref(), &row.id), (DONE, Some(SOURCE), &Ok(EDITOR.into())));
    assert_eq!(jobs.ask(install, By::Person), Err(Reason::AlreadyInstalled));
    assert_eq!(run(&Ask::All).step, JobStep::Done { changed: false, restart: false });

    publish(&source.join("repo"), &format!("app org.example.Editor org.example.Platform 2; {EXTRA_AGAIN}"));
    let all = run(&Ask::All);
    assert_eq!((all.step, &all.id), (DONE, &Err("many")));
    let list = jobs.list().jobs;
    // The newest first: the two parts, then the whole. The app's update came
    // first, and brought what it shares.
    let rows: Vec<_> = list[..3].iter().map(|j| (j.id.clone(), j.step)).collect();
    assert_eq!(rows, [(Err("shared"), JobStep::Done { changed: false, restart: false }), (Ok(EDITOR.into()), DONE), (Err("many"), DONE)]);
    assert_eq!(apps.list().unwrap().apps[0].version, Ok("2".into()));

    // A language that was added comes with a round of the service's own, and
    // the one after it has nothing to do.
    sh(&apps.account, "flatpak config --user --set languages 'en;de'");
    for (day, end) in [(1000, DONE), (1001, JobStep::Done { changed: false, restart: false })] {
        assert!(jobs.make_round(day * 24 * 3600));
        let row = jobs.list().jobs.into_iter().find(|j| j.kind == JobKind::UpdateAll).unwrap();
        assert_eq!((row.step, row.by), (end, By::Itself));
    }

    // One that the person chose for their account comes on the same day, once
    // (T2089). What they told Flatpak themselves stays.
    sh(&apps.account, "flatpak config --user --set languages ''; flatpak config --user --unset languages; flatpak config --user --set extra-languages eo");
    let paths = || apps.in_account().unwrap().into_iter().find(|i| i.piece.id == "org.example.Platform.Locale").unwrap().paths;
    let set = || apps.open().unwrap().extra_languages().unwrap();
    let rounds = || jobs.list().jobs.iter().filter(|j| j.kind == JobKind::UpdateAll).count();
    let now = 1001 * 24 * 3600 + 60;
    assert!(!paths().contains(&"/fr".to_string()) && !jobs.make_round(now));
    let before = rounds();
    for (chosen, all, made) in [(vec!["fr"], vec!["eo", "fr"], 1), (vec!["fr"], vec!["eo", "fr"], 1), (vec!["eo"], vec!["eo"], 2), (vec![], vec!["eo"], 2), (vec!["it"], vec!["eo", "it"], 3),
                               // Several; and one less, which leaves nothing to fetch.
                               (vec!["de", "fr", "it"], vec!["eo", "de", "fr", "it"], 4), (vec!["de", "it"], vec!["eo", "de", "it"], 4), (vec![], vec!["eo"], 4)] {
        jobs.fetch_languages(chosen.iter().map(|l| l.to_string()).collect(), now);
        assert_eq!((set(), rounds() - before), (all.into_iter().map(String::from).collect::<Vec<_>>(), made), "{chosen:?}");
    }
    assert!(["/fr", "/eo", "/it"].iter().all(|l| paths().contains(&l.to_string())), "{:?}", paths());

    let remove = Ask::Remove { id: EDITOR.into(), installations: read(&apps, EDITOR) };
    assert_eq!(run(&remove).step, DONE);
    assert_eq!(installed(&apps), ids(&[]));
    // Its answer was lost: the same call is safe. Another one is told.
    let again = run(&remove);
    assert_eq!((again.step, again.source.as_deref()), (JobStep::Done { changed: false, restart: false }, Some(SOURCE)));
    assert_eq!(jobs.ask(Ask::Update { id: EDITOR.into(), installations: None }, By::Person), Err(Reason::NotInstalled));
}

/// A service whose worker takes every install, and whose first halves do as
/// the test says: the words to say, one at a time.
struct Played {
    /// How often the second half was asked for the apps' records.
    records: Arc<AtomicUsize>,
    jobs: Arc<Jobs>,
    say: mpsc::Sender<Word>,
    /// What the halves were asked.
    tasks: Arc<Mutex<Vec<String>>>,
    /// And the bus.
    errands: Arc<Mutex<Vec<String>>>,
    /// Both, as they came.
    order: Arc<Mutex<Vec<String>>>,
    /// What the jobs find in use, and whether the bus says that nobody uses
    /// the computer.
    in_use: Arc<Mutex<Or<BTreeSet<String>>>>,
    is_idle: Arc<AtomicBool>,
    /// A line for each question about the app that is refused.
    refused: PathBuf,
}

fn played(state: PathBuf) -> Played {
    played_with(state, &["A"], crate::jobs::KEPT)
}

/// `newer`: the apps that `UpdateAll` finds something newer for. `kept`: how
/// long an ended job stays in the list.
fn played_with(state: PathBuf, newer: &[&str], kept: Duration) -> Played {
    played_sharing(state, newer, &[], kept)
}

/// As `played_with`; `shared`: what apps share that has something newer.
fn played_sharing(state: PathBuf, newer: &[&str], shared: &[&str], kept: Duration) -> Played {
    let shared = json!(shared);
    let newer = Value::from_iter(newer.iter().map(|id| json!([format!("org.example.{id}"), SOURCE])));
    let program = fresh("worker").join("worker");
    // One app is refused whatever is asked of it, and each time is noted.
    let refused = program.with_file_name("refused");
    self::program(&program, &format!(r#"call=$(cat); case "$call" in *'"Installed"'*) echo '{{"Installed":["org.example.A"]}}';; *Newer*) sleep 1; echo '{{"Newer":{{"apps":{newer},"shared":{shared}}}}}';; *'"Speak"'*) echo '{{"Speaks":[]}}';; *org.example.Gone*) echo asked >> {}; echo '{{"Failed":"NotInstalled"}}';; *) echo '{{"May":"shop"}}';; esac"#, refused.display()));
    let (say, words) = mpsc::channel::<Word>();
    let (words, tasks) = (Arc::new(Mutex::new(words)), Arc::new(Mutex::new(Vec::new())));
    let (noted, order) = (tasks.clone(), Arc::new(Mutex::new(Vec::new())));
    let (back, both) = (Arc::new(Mutex::new(None::<Word>)), order.clone());
    let records = Arc::new(AtomicUsize::new(0));
    let asked = records.clone();
    let halves = halves_by(move |mut s, half| {
        let line = |s: &mut UnixStream, w: &Word| s.write_all(&[serde_json::to_vec(w).unwrap(), b"\n".to_vec()].concat());
        line(&mut s, &Word::Begun).unwrap();
        let task: Task = serde_json::from_slice(&rouge_peer::read_message(&mut s, 1 << 20, Duration::from_secs(5)).unwrap()).unwrap();
        let name = match &task {
            Task::Pull(ask) => format!("pull {}", ask.id().unwrap_or("-")),
            Task::Place(parts) => format!("place {}", parts.len()),
            Task::Remove { id, .. } => format!("remove {id}"),
            Task::Leftovers { id } => format!("leftovers {id}"),
            Task::Clean { keeps_pulls } => format!("clean {keeps_pulls}"),
            Task::Records => "records".into(),
            Task::Data { .. } => "data".into(),
        };
        // Asked at each start: counted, and not in the list of what a job asks.
        if let Task::Records = task {
            asked.fetch_add(1, Ordering::SeqCst);
            return line(&mut s, &Word::Recorded { is_removed: false }).unwrap();
        }
        both.lock().unwrap().push(name.clone());
        noted.lock().unwrap().push(name);
        if let Task::Leftovers { .. } = task {
            return line(&mut s, &GONE).unwrap();
        }
        if let Task::Clean { .. } = task {
            return line(&mut s, &Word::Cleaned).unwrap();
        }
        s.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
        loop {
            // As a real one: it ends when the service closes its side.
            if half == Half::Pull && matches!(s.read(&mut [0; 1]), Ok(0)) {
                return;
            }
            let word = back.lock().unwrap().take().or_else(|| words.lock().unwrap().recv_timeout(Duration::from_millis(20)).ok());
            if let Some(word) = word {
                // It may have been ended while it waited for the word, which
                // is then the next one's.
                if half == Half::Pull && matches!(s.read(&mut [0; 1]), Ok(0)) {
                    *back.lock().unwrap() = Some(word);
                    return;
                }
                let is_last = !matches!(word, Word::Needs(_) | Word::Came(_) | Word::Asks(_));
                let _ = line(&mut s, &word);
                if is_last {
                    return;
                }
            }
        }
    });
    let limit = Limits { silence: Duration::from_secs(20), total: Duration::from_secs(60) };
    let mut apps = Apps::of_account(root().join("none"), &root().join("none"));
    let others = fresh("others");
    apps.folders = Folders { order: others.join("order"), others, ..Folders::of(&root().join("none")) };
    std::fs::write(&apps.folders.order, "rouge-sources 1\n").unwrap();
    for name in [SOURCE, OTHER] {
        std::fs::write(apps.folders.others.join(format!("{name}.flatpakrepo")), "[Flatpak Repo]\n").unwrap();
    }
    let worker = Arc::new(Worker { program, apps, one: limit, refresh: limit });
    let (bus, errands) = (fresh("bus").join("bus"), Arc::new(Mutex::new(Vec::new())));
    let (listener, noted, both) = (UnixListener::bind(&bus).unwrap(), errands.clone(), order.clone());
    let is_idle = Arc::new(AtomicBool::new(false));
    let idle = is_idle.clone();
    std::thread::spawn(move || {
        for mut s in listener.incoming().flatten() {
            let errand = rouge_peer::read_message(&mut s, 1024, Duration::from_secs(5)).unwrap();
            let errand = String::from_utf8(errand).unwrap();
            let said: &[u8] = if errand == "\"IsIdle\"" && idle.load(Ordering::SeqCst) { b"true" } else { b"null" };
            both.lock().unwrap().push(errand.clone());
            noted.lock().unwrap().push(errand);
            rouge_peer::write_message(&mut s, said, Duration::from_secs(5)).unwrap();
        }
    });
    let mut jobs = Jobs::new(worker, halves, bus, state);
    jobs.kept = kept;
    let in_use: Arc<Mutex<Or<BTreeSet<String>>>> = Arc::new(Mutex::new(Ok(BTreeSet::new())));
    let found = in_use.clone();
    jobs.in_use = Box::new(move || found.lock().unwrap().clone());
    Played { jobs: Arc::new(jobs), say, tasks, errands, order, in_use, is_idle, refused, records }
}

/// Waits until the halves were asked for these, and nothing else. A job
/// prepares a moment before its first half is asked: what stops it in between
/// leaves nothing asked, so a test that stops one waits for this and not for
/// the step.
fn has_asked(tasks: &Mutex<Vec<String>>, these: &[&str]) {
    let end = Instant::now() + Duration::from_secs(10);
    while tasks.lock().unwrap().len() < these.len() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(*tasks.lock().unwrap(), these);
}

fn install_of(id: &str) -> Ask {
    Ask::Install { id: format!("org.example.{id}"), source: SOURCE.into(), commit: "0f".repeat(32) }
}

fn update_of(id: &str) -> Ask {
    Ask::Update { id: format!("org.example.{id}"), installations: None }
}

fn part_of(id: &str) -> Vec<Part> {
    vec![Part { source: SOURCE.into(), piece: format!("app/org.example.{id}/x/stable"), commit: "0f".repeat(32), paths: vec![], is_update: true, is_vital: true }]
}

const PULLING: JobStep = JobStep::Downloading { percent: 0 };
const SOURCE_DOWN: JobStep = JobStep::Failed { error: Reason::SourceDown, too_old: None };

/// The parts of an `UpdateAll` that has made them, in their order.
fn parts_of(jobs: &Jobs, all: &str) -> Vec<String> {
    until(jobs, all, |s| *s == PULLING);
    let list = jobs.list().jobs;
    let its = list.iter().position(|j| j.job == all).unwrap();
    list[..its].iter().rev().map(|j| j.job.clone()).collect()
}

#[test]
fn jobs_run_one_by_one_and_can_be_cancelled() {
    let Played { jobs, say, tasks, .. } = played(fresh("state"));
    jobs.run().unwrap();
    let ask = |id: &str| jobs.ask(install_of(id), By::Person);
    let a = ask("A").unwrap();
    until(&jobs, &a, |s| *s == JobStep::Preparing);
    assert_eq!(ask("A"), Ok(a.clone()), "the same call gives the same job");
    let b = ask("B").unwrap();
    assert_eq!(jobs.ask(Ask::Update { id: "org.example.B".into(), installations: None }, By::Person), Err(Reason::Busy));
    // The percent never goes down.
    for (sent, is) in [(30, 30), (10, 30), (60, 60)] {
        say.send(Word::Came(sent)).unwrap();
        until(&jobs, &a, |s| *s == JobStep::Downloading { percent: is });
    }
    assert_eq!(until(&jobs, &b, |_| true).step, JobStep::Waiting);

    // Cancelled while it downloads: its process ends, and what it got goes.
    assert_eq!(jobs.cancel(&a, false), Ok(()));
    until(&jobs, &a, |s| *s == JobStep::Cancelled);
    has_asked(&tasks, &["pull org.example.A", "clean false", "pull org.example.B"]);
    assert_eq!((jobs.cancel(&a, false), jobs.cancel("1-1", false)), (Err(Reason::TooLate), Err(Reason::UnknownJob)));

    // In place: too late.
    say.send(Word::Pulled(part_of("B"))).unwrap();
    until(&jobs, &b, |s| *s == JobStep::Installing);
    assert_eq!(jobs.cancel(&b, false), Err(Reason::TooLate));
    // One that waits is cancelled at once, and never runs.
    let c = ask("C").unwrap();
    assert_eq!(jobs.cancel(&c, false), Ok(()));
    assert_eq!(until(&jobs, &c, |_| true).step, JobStep::Cancelled);
    say.send(Word::Placed { changed: true, restart: true }).unwrap();
    assert_eq!(until(&jobs, &b, is_end).step, JobStep::Done { changed: true, restart: true });

    // All of them, while the sources are asked: at once, and nothing follows.
    let all = jobs.ask(Ask::All, By::Person).unwrap();
    until(&jobs, &all, |s| *s == JobStep::Preparing);
    assert_eq!(jobs.cancel(&all, false), Ok(()));
    assert_eq!(until(&jobs, &all, |_| true).step, JobStep::Cancelled);
    // And once more, to its part: that one is cancelled with it.
    let all = jobs.ask(Ask::All, By::Person).unwrap();
    until(&jobs, &all, |s| *s == JobStep::Downloading { percent: 0 });
    assert_eq!(jobs.cancel(&all, false), Ok(()));
    assert_eq!(until(&jobs, &all, is_end).step, JobStep::Cancelled);
    let parts: Vec<_> = jobs.list().jobs.into_iter().filter(|j| j.kind == JobKind::Update).map(|j| (j.id, j.step)).collect();
    assert_eq!(parts, [(Ok("org.example.A".into()), JobStep::Cancelled)]);

    // Twenty wait, and no more.
    let first = ask("D0").unwrap();
    until(&jobs, &first, |s| *s == JobStep::Preparing);
    for i in 1..=20 {
        ask(&format!("D{i}")).unwrap();
    }
    assert_eq!(ask("D21"), Err(Reason::Busy));
    assert!(!tasks.lock().unwrap().iter().any(|t| t.contains("org.example.C")));
}

#[test]
fn the_person_does_not_wait_for_the_services_own() {
    let Played { jobs, say, tasks, .. } = played(fresh("state"));
    let own = jobs.ask(install_of("A"), By::Itself).unwrap();
    let theirs = ["B", "C"].map(|id| jobs.ask(install_of(id), By::Person).unwrap());
    jobs.run().unwrap();
    for job in theirs.iter().chain([&own]) {
        say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
        until(&jobs, job, is_end);
    }
    has_asked(&tasks, &["pull org.example.B", "clean false", "pull org.example.C", "clean false", "pull org.example.A", "clean false"]);
}

#[test]
fn a_job_waits_for_another_source_only_while_it_prepares() {
    let Played { jobs, say, .. } = played(fresh("state"));
    jobs.run().unwrap();
    let job = jobs.ask(install_of("A"), By::Person).unwrap();
    until(&jobs, &job, |s| *s == JobStep::Preparing);
    let row = || jobs.list().jobs.into_iter().find(|j| j.job == job).unwrap();
    let waits_for = |name: Option<&str>| {
        let end = Instant::now() + Duration::from_secs(10);
        while row().waits_for.as_deref() != name && Instant::now() < end {
            jobs.wait(Duration::from_millis(50));
        }
        assert_eq!((row().waits_for.as_deref(), row().step), (name, JobStep::Preparing));
    };
    let asks = |name: Option<&str>| say.send(Word::Asks(name.map(String::from))).unwrap();
    // The first half has read what a source sent: a name that is none is not
    // given on, nor is the app's own source.
    for name in ["nobody", SOURCE] {
        asks(Some(OTHER));
        waits_for(Some(OTHER));
        asks(Some(name));
        waits_for(None);
    }
    // It answered, and nothing has come yet.
    asks(Some(OTHER));
    waits_for(Some(OTHER));
    asks(None);
    waits_for(None);
    asks(Some(OTHER));
    waits_for(Some(OTHER));
    say.send(Word::Came(1)).unwrap();
    assert_eq!(until(&jobs, &job, |s| matches!(s, JobStep::Downloading { .. })).waits_for, None);
    say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
    assert_eq!((until(&jobs, &job, is_end).step, row().waits_for), (SOURCE_DOWN, None));
}

#[test]
fn a_download_of_the_services_own_makes_way() {
    let Played { jobs, say, tasks, .. } = played_with(fresh("state"), &["A", "B"], crate::jobs::KEPT);
    jobs.run().unwrap();
    let step = |job: &str| until(&jobs, job, |_| true).step;
    let all = jobs.ask(Ask::All, By::Itself).unwrap();
    let parts = parts_of(&jobs, &all);
    let (a, b) = (&parts[0], &parts[1]);
    say.send(Word::Asks(Some(OTHER.into()))).unwrap();
    say.send(Word::Came(40)).unwrap();
    until(&jobs, a, |s| *s == JobStep::Downloading { percent: 40 });

    // A job of the person's comes: the download ends, and waits again.
    let theirs = jobs.ask(install_of("C"), By::Person).unwrap();
    until(&jobs, &theirs, |s| *s == JobStep::Preparing);
    assert_eq!((step(a), step(b), step(&all)), (JobStep::Waiting, JobStep::Waiting, PULLING));
    say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
    until(&jobs, &theirs, is_end);
    assert_eq!(until(&jobs, a, |s| *s == JobStep::Preparing).waits_for, None);
    has_asked(&tasks, &["pull org.example.A", "clean false", "pull org.example.C", "clean false", "pull org.example.A"]);
    // So does one of the service's that waits, once the person asks for it.
    assert_eq!(jobs.ask(update_of("B"), By::Person), Ok(b.clone()));
    until(&jobs, b, |s| *s == JobStep::Preparing);
    assert_eq!(step(a), JobStep::Waiting);
    say.send(Word::Pulled(vec![])).unwrap();
    until(&jobs, b, is_end);

    // One that is being put in place goes on.
    until(&jobs, a, |s| *s == JobStep::Preparing);
    say.send(Word::Pulled(part_of("A"))).unwrap();
    until(&jobs, a, |s| *s == JobStep::Installing);
    let theirs = jobs.ask(install_of("C"), By::Person).unwrap();
    assert_eq!((step(a), step(&theirs)), (JobStep::Installing, JobStep::Waiting));
    say.send(PLACED).unwrap();
    assert_eq!((until(&jobs, a, is_end).step, until(&jobs, &all, is_end).step), (DONE, DONE));
    say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
    until(&jobs, &theirs, is_end);
    let pulls: Vec<String> = tasks.lock().unwrap().iter().filter(|t| !t.starts_with("clean")).cloned().collect();
    assert_eq!(pulls, ["A", "C", "A", "B", "A", "-", "C"].map(|id| if id == "-" { "place 1".into() } else { format!("pull org.example.{id}") }));
}

/// A state with the parts of an update that was cut after its first half.
fn state_with_parts(ask: &Ask) -> PathBuf {
    let state = fresh("state");
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    std::fs::write(state.join("jobs"), json!({"jobs": [], "pulled": {"ask": ask, "parts": part_of("A"), "when": now}, "is_unclean": true}).to_string()).unwrap();
    state
}

#[test]
fn a_cancelled_job_does_not_go_on_with_what_came_before() {
    let Played { jobs, say, tasks, .. } = played(state_with_parts(&update_of("A")));
    let own = jobs.ask(update_of("A"), By::Person).unwrap();
    // Cancelled when it has just begun.
    let (job, ask) = jobs.next().unwrap();
    assert_eq!((&job, jobs.cancel(&job, false)), (&own, Ok(())));
    say.send(PLACED).unwrap();
    assert_eq!(jobs.change(&job, &ask), JobStep::Cancelled);
    assert_eq!(*tasks.lock().unwrap(), Vec::<String>::new());
}

#[test]
fn nothing_is_downloaded_for_an_update_that_was_stopped() {
    // While what came before is being put in place, which then fails.
    let stopped = |stop: &dyn Fn(&Jobs, &str)| {
        let Played { jobs, say, tasks, .. } = played(state_with_parts(&update_of("A")));
        jobs.run().unwrap();
        let all = jobs.ask(Ask::All, By::Itself).unwrap();
        let its = parts_of(&jobs, &all).remove(0);
        until(&jobs, &its, |s| *s == JobStep::Installing);
        stop(&jobs, &all);
        say.send(Word::Failed(Reason::Failed, None)).unwrap();
        say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
        assert_eq!((until(&jobs, &its, is_end).step, until(&jobs, &all, is_end).step), (JobStep::Cancelled, JobStep::Cancelled));
        has_asked(&tasks, &["clean true", "place 1", "clean false"]);
    };
    stopped(&|jobs, _| assert!(jobs.set_updates(Updates::Off, &|| true).is_ok()));
    stopped(&|jobs, all| jobs.cancel(all, false).unwrap());
}

#[test]
fn a_setting_that_cannot_be_read_stops_updates_too() {
    let state = fresh("state");
    let Played { jobs, tasks, .. } = played(state.clone());
    jobs.run().unwrap();
    let all = jobs.ask(Ask::All, By::Itself).unwrap();
    let its = parts_of(&jobs, &all).remove(0);
    has_asked(&tasks, &["pull org.example.A"]);
    // Nothing can be written or read in this place.
    std::fs::create_dir_all(state.join("updates/in-the-way")).unwrap();
    assert!(jobs.set_updates(Updates::On, &|| true).is_err());
    assert_eq!(jobs.setting(), Setting(Err("not-readable")));
    assert_eq!((until(&jobs, &its, is_end).step, until(&jobs, &all, is_end).step), (JobStep::Cancelled, JobStep::Cancelled));
    has_asked(&tasks, &["pull org.example.A", "clean false"]);
}

#[test]
fn an_update_of_all_ends_as_its_parts_did() {
    let Played { jobs, say, .. } = played_with(fresh("state"), &["A", "B", "C"], crate::jobs::KEPT);
    jobs.run().unwrap();
    let failed = |error: Reason| Word::Failed(error, None);
    let ends = |words: [Word; 3]| {
        let all = jobs.ask(Ask::All, By::Person).unwrap();
        words.into_iter().for_each(|w| say.send(w).unwrap());
        until(&jobs, &all, is_end).step
    };
    let nothing = || Word::Pulled(vec![]);
    let framework = || Word::Failed(Reason::NoFramework, Some(TooOld::App));
    assert_eq!(ends([framework(), failed(Reason::SourceDown), failed(Reason::NoRoom)]), JobStep::Failed { error: Reason::NoFramework, too_old: Some(TooOld::App) });
    assert_eq!(ends([failed(Reason::SourceDown), failed(Reason::Offline), failed(Reason::NoRoom)]), JobStep::Failed { error: Reason::Offline, too_old: None });
    assert_eq!(ends([failed(Reason::SourceDown), nothing(), failed(Reason::Offline)]), JobStep::Done { changed: false, restart: false });
    assert_eq!(ends([nothing(), nothing(), nothing()]), JobStep::Done { changed: false, restart: false });
}

#[test]
fn the_parts_of_a_long_update_stay_in_the_list() {
    let kept = Duration::from_millis(1500);
    let Played { jobs, say, .. } = played_with(fresh("state"), &["A", "B"], kept);
    jobs.run().unwrap();
    let all = jobs.ask(Ask::All, By::Person).unwrap();
    let parts = parts_of(&jobs, &all);
    say.send(Word::Pulled(part_of("A"))).unwrap();
    say.send(Word::Placed { changed: true, restart: true }).unwrap();
    until(&jobs, &parts[0], is_end);
    std::thread::sleep(kept + Duration::from_millis(200));
    assert_eq!(until(&jobs, &parts[0], is_end).step, JobStep::Done { changed: true, restart: true });
    assert_eq!(until(&jobs, &all, |_| true).step, JobStep::Downloading { percent: 50 });
    say.send(Word::Pulled(vec![])).unwrap();
    assert_eq!(until(&jobs, &all, is_end).step, JobStep::Done { changed: true, restart: true });
    std::thread::sleep(kept + Duration::from_millis(200));
    assert_eq!(jobs.list().jobs, []);
}

#[test]
fn a_removal_that_was_cut_is_made_whole() {
    let state = fresh("state");
    let saved = |job: &str, ask: Ask| json!({"job": job, "ask": ask, "source": SOURCE, "by": "person"});
    let remove = Ask::Remove { id: "org.example.A".into(), installations: ids(&["1-1"]) };
    let jobs = json!([saved("1-1", remove), saved("1-2", install_of("B"))]);
    std::fs::write(state.join("jobs"), json!({"jobs": jobs, "pulled": null, "is_unclean": true}).to_string()).unwrap();
    let Played { jobs, tasks, errands, .. } = played(state);
    jobs.run().unwrap();
    has_asked(&tasks, &["leftovers org.example.A", "clean false"]);
    has_asked(&errands, &[r#"{"Forget":"org.example.A"}"#, r#""Reload""#, KEEP]);
}

/// At the start, with the one app that the worker here says is installed.
const KEEP: &str = r#"{"Keep":["org.example.A"]}"#;

/// At each start, once, and before the answers are looked at.
#[test]
fn the_records_are_asked_for_at_each_start() {
    let Played { jobs, records, errands, .. } = played(fresh("state"));
    jobs.run().unwrap();
    has_asked(&errands, &[KEEP]);
    assert_eq!(records.load(Ordering::SeqCst), 1);
}

/// The answers of an app that had the name before go before the new one is in
/// place. An update keeps them.
#[test]
fn a_new_app_is_asked_about_anew() {
    let Played { jobs, say, order, errands, .. } = played(fresh("state"));
    jobs.run().unwrap();
    let job = jobs.ask(install_of("B"), By::Person).unwrap();
    say.send(Word::Pulled(part_of("B"))).unwrap();
    has_asked(&order, &[KEEP, "pull org.example.B", r#"{"Forget":"org.example.B"}"#, "place 1"]);
    say.send(PLACED).unwrap();
    until(&jobs, &job, is_end);
    let job = jobs.ask(update_of("A"), By::Person).unwrap();
    say.send(Word::Pulled(part_of("A"))).unwrap();
    say.send(PLACED).unwrap();
    until(&jobs, &job, is_end);
    has_asked(&errands, &[KEEP, r#"{"Forget":"org.example.B"}"#, r#""Reload""#, r#""Reload""#]);
}

#[test]
fn what_nobody_asked_for_is_not_put_in_place() {
    let Played { jobs, say, tasks, .. } = played(fresh("state"));
    jobs.run().unwrap();
    let job = jobs.ask(install_of("B"), By::Person).unwrap();
    say.send(Word::Pulled(part_of("A"))).unwrap();
    say.send(PLACED).unwrap();
    assert_eq!(until(&jobs, &job, is_end).step, JobStep::Failed { error: Reason::Failed, too_old: None });
    has_asked(&tasks, &["pull org.example.B", "clean false"]);
}

#[test]
fn updates_that_are_turned_off_stop() {
    let Played { jobs, say, tasks, .. } = played(fresh("state"));
    jobs.run().unwrap();
    let off = || jobs.set_updates(Updates::Off, &|| true).unwrap();
    let on = || jobs.set_updates(Updates::On, &|| true).unwrap();
    let own = || jobs.ask(Ask::All, By::Itself);
    let its_part = |all: &str| parts_of(&jobs, all).remove(0);

    // One that downloads, with one of the person's behind it.
    let all = own().unwrap();
    let its = its_part(&all);
    has_asked(&tasks, &["pull org.example.A"]);
    let theirs = jobs.ask(install_of("B"), By::Person).unwrap();
    off();
    for job in [&all, &its] {
        assert_eq!(until(&jobs, job, is_end).step, JobStep::Cancelled);
    }
    until(&jobs, &theirs, |s| *s == JobStep::Preparing);
    assert_eq!(own(), Err(Reason::TooLate), "a round that began before");

    // One that waits.
    on();
    let all = own().unwrap();
    off();
    assert_eq!(until(&jobs, &all, |_| true).step, JobStep::Cancelled);
    say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
    until(&jobs, &theirs, is_end);
    has_asked(&tasks, &["pull org.example.A", "clean false", "pull org.example.B", "clean false"]);

    // One that is being put in place goes on to its end.
    on();
    let all = own().unwrap();
    let its = its_part(&all);
    say.send(Word::Pulled(part_of("A"))).unwrap();
    until(&jobs, &its, |s| *s == JobStep::Installing);
    off();
    assert_eq!(until(&jobs, &its, |_| true).step, JobStep::Installing);
    say.send(PLACED).unwrap();
    assert_eq!((until(&jobs, &its, is_end).step, until(&jobs, &all, is_end).step), (DONE, JobStep::Cancelled));

    // One that the person asked for as well is theirs.
    on();
    let all = own().unwrap();
    let its = its_part(&all);
    assert_eq!(jobs.ask(Ask::All, By::Person), Ok(all.clone()));
    off();
    until(&jobs, &its, |s| *s == JobStep::Preparing);
    say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
    assert!(matches!(until(&jobs, &its, is_end).step, JobStep::Failed { .. }));
    assert_eq!((until(&jobs, &all, is_end).step, until(&jobs, &all, is_end).by), (SOURCE_DOWN, By::Person));
    // Or only a part of it.
    on();
    let all = own().unwrap();
    let its = its_part(&all);
    assert_eq!(jobs.ask(Ask::Update { id: "org.example.A".into(), installations: None }, By::Person), Ok(its.clone()));
    off();
    assert_eq!(until(&jobs, &all, |_| true).step, JobStep::Cancelled);
    say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
    assert!(matches!(until(&jobs, &its, is_end).step, JobStep::Failed { .. }));
}

#[test]
fn a_round_is_made_once_a_day_also_on_a_full_disk() {
    const DAY: u64 = 24 * 3600;
    let state = fresh("state");
    // Nothing can be written in this place.
    std::fs::create_dir_all(state.join("round/in-the-way")).unwrap();
    let Played { jobs, say, tasks, .. } = played(state.clone());
    jobs.run().unwrap();
    let round = |now: u64| {
        say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
        assert!(jobs.make_round(now));
    };
    round(10 * DAY);
    assert!(!jobs.make_round(10 * DAY + 600) && !jobs.make_round(11 * DAY - 1));
    round(11 * DAY);
    // Written down, it outlives the service.
    std::fs::remove_dir_all(state.join("round")).unwrap();
    round(12 * DAY);
    assert!(!played(state).jobs.make_round(12 * DAY + 600));
    has_asked(&tasks, &["pull org.example.A", "clean false"].repeat(3));
}

/// The network service's file (os/services/network/examples.jsonl). None: there
/// is none.
#[test]
fn no_round_over_a_connection_that_costs() {
    let state = |version: u8, metered: &str| Some(format!(r#"{{"version":{version},"kept":true,"saved":41,"internet":"unknown",{metered}"cable":"unplugged"}}"#));
    let costs = r#""metered":true,"#;
    let mut p = played(fresh("state"));
    let file = fresh("network").join("state.json");
    Arc::get_mut(&mut p.jobs).unwrap().network = file.clone();
    p.jobs.run().unwrap();
    let states = [(state(1, costs), false), (state(1, r#""metered":false,"#), true), (state(1, ""), true), (state(2, costs), true), (Some("{".into()), true), (None, true)];
    for (day, (state, goes)) in (1..).zip(states) {
        match &state {
            Some(state) => std::fs::write(&file, state).unwrap(),
            None => std::fs::remove_file(&file).unwrap(),
        }
        if goes {
            p.say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
        }
        assert_eq!(p.jobs.make_round(day * 24 * 3600), goes, "{state:?}");
    }
}

// A new language does not go over a connection that costs, nor is it lost when
// the service ends meanwhile (T2089).
#[test]
fn a_new_language_waits_as_a_round_does() {
    const NOW: u64 = 10 * 24 * 3600;
    let (state, file) = (fresh("state"), fresh("network").join("state.json"));
    std::fs::write(state.join("round"), (NOW - 60).to_string()).unwrap();
    std::fs::write(&file, r#"{"version":1,"metered":true}"#).unwrap();
    let start = || {
        let mut p = played(state.clone());
        Arc::get_mut(&mut p.jobs).unwrap().network = file.clone();
        p.jobs.run().unwrap();
        p
    };
    let p = start();
    assert!(!p.jobs.make_round(NOW));
    p.jobs.fetch_languages(vec!["fr".into()], NOW);
    pulls_are(&p, &[]);
    let again = start();
    std::fs::remove_file(&file).unwrap();
    round_of(&again, NOW + 600, 1);
    pulls_are(&again, &["A"]);
    // The same one is no news, also after a restart.
    again.jobs.fetch_languages(vec!["fr".into()], NOW + 700);
    assert!(!again.jobs.make_round(NOW + 700));
    pulls_are(&again, &["A"]);
}

// What the person asked for goes first, and has asked the sources without the
// new language: a round of its own comes after it.
#[test]
fn a_new_language_comes_after_an_update_of_all() {
    let p = played(fresh("state"));
    p.jobs.run().unwrap();
    let all = p.jobs.ask(Ask::All, By::Person).unwrap();
    pulls_are(&p, &["A"]);
    let (jobs, (say, said)) = (p.jobs.clone(), mpsc::channel());
    std::thread::spawn(move || {
        jobs.fetch_languages(vec!["fr".into()], 10 * DAY_S);
        say.send(())
    });
    assert!(said.recv_timeout(Duration::from_millis(500)).is_err());
    pulls_are(&p, &["A"]);
    p.say.send(Word::Pulled(vec![])).unwrap();
    until(&p.jobs, &all, is_end);
    p.say.send(Word::Pulled(vec![])).unwrap();
    said.recv_timeout(Duration::from_secs(10)).unwrap();
    pulls_are(&p, &["A", "A"]);
}

#[test]
fn a_cut_job_is_said_and_its_second_half_goes_on() {
    let state = fresh("state");
    let before = played(state.clone());
    before.jobs.run().unwrap();
    let ask = install_of("A");
    let job = before.jobs.ask(ask.clone(), By::Person).unwrap();
    before.say.send(Word::Pulled(part_of("A"))).unwrap();
    until(&before.jobs, &job, |s| *s == JobStep::Installing);
    let waits = before.jobs.ask(install_of("B"), By::Person).unwrap();

    // Another start of the service, with what the first wrote down.
    let after = played(state.clone());
    let list = after.jobs.list().jobs;
    let interrupted = JobStep::Failed { error: Reason::Interrupted, too_old: None };
    assert_eq!(list.iter().map(|j| (j.job.clone(), j.step)).collect::<Vec<_>>(), [(waits, interrupted), (job.clone(), interrupted)]);
    after.jobs.run().unwrap();
    let again = after.jobs.ask(ask, By::Person).unwrap();
    assert_ne!(again, job);
    until(&after.jobs, &again, |s| *s == JobStep::Installing);
    after.say.send(PLACED).unwrap();
    assert_eq!(until(&after.jobs, &again, is_end).step, DONE);
    // Nothing is downloaded again.
    has_asked(&after.tasks, &["clean true", "place 1", "clean false"]);
    // Nothing is left to go on with, which is written down after the cleaning.
    let (left, end) = (|| std::fs::read_to_string(state.join("jobs")).unwrap(), Instant::now() + Duration::from_secs(10));
    while left().contains(r#""is_unclean":true"#) && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(left(), r#"{"jobs":[],"pulled":null,"is_unclean":false}"#);
}

#[test]
fn a_download_that_nobody_wants_is_let_go() {
    let start = |when: u64| {
        let state = fresh("state");
        let pulled = json!({"ask": install_of("A"), "parts": part_of("A"), "when": when});
        std::fs::write(state.join("jobs"), json!({"jobs": [], "pulled": pulled, "is_unclean": true}).to_string()).unwrap();
        let played = played(state);
        played.jobs.run().unwrap();
        played
    };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    has_asked(&start(now - 25 * 3600).tasks, &["clean false"]);
    let young = start(now - 3600);
    has_asked(&young.tasks, &["clean true"]);
    // Another job ends its wait too.
    let other = young.jobs.ask(install_of("B"), By::Person).unwrap();
    young.say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
    until(&young.jobs, &other, is_end);
    has_asked(&young.tasks, &["clean true", "pull org.example.B", "clean false"]);
}

#[test]
fn the_setting_is_what_was_saved() {
    let state = fresh("state");
    let jobs = |state: &Path| played(state.to_path_buf()).jobs;
    let first = jobs(&state);
    assert_eq!(first.setting(), Setting(Ok(Updates::On)), "never set");
    assert_eq!(first.set_updates(Updates::Off, &|| false), Err(Reason::Failed), "its caller has left");
    assert_eq!(jobs(&state).setting(), Setting(Ok(Updates::On)));
    assert_eq!(first.set_updates(Updates::Off, &|| true), Ok(Setting(Ok(Updates::Off))));
    assert_eq!((first.list().updates, jobs(&state).setting()), (Setting(Ok(Updates::Off)), Setting(Ok(Updates::Off))));
    std::fs::write(state.join("updates"), "?").unwrap();
    let broken = jobs(&state);
    assert_eq!(broken.setting(), Setting(Err("not-readable")));
    assert_eq!(broken.set_updates(Updates::On, &|| true), Ok(Setting(Ok(Updates::On))));
}

// Over the socket: the first answer is the state, and a change comes.
#[test]
fn a_watch_hears_of_a_change() {
    let apps = account(&format!("{}/ok", serve(base().join("repo"))));
    let service = service(apps, 5000, 5000);
    let (mut ours, mut theirs) = UnixStream::pair().unwrap();
    let its = service.clone();
    let ended = std::thread::spawn(move || its.answer(&mut theirs, Who::Person));
    ours.write_all(b"{\"method\":\"com.rougeos.Apps.Watch\",\"more\":true}\0").unwrap();
    // A change that is never told ends the test.
    ours.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    let mut reader = BufReader::new(ours.try_clone().unwrap());
    let mut next = || {
        let mut piece = Vec::new();
        reader.read_until(0, &mut piece).unwrap();
        serde_json::from_slice::<Value>(&piece[..piece.len() - 1]).unwrap()
    };
    let state = |updates: &str| json!({"parameters": {"jobs": [], "updates": updates, "open_mark": "m", "sources_mark": "s"}, "continues": true});
    assert_eq!(next(), state("on"));
    let off = call(&service, r#"{"method":"com.rougeos.Apps.SetUpdates","parameters":{"on":false}}"#);
    assert_eq!(off[0].0, json!({"parameters": {"updates": "off"}}));
    let end = Instant::now() + Duration::from_secs(5);
    while next() != state("off") {
        assert!(Instant::now() < end);
    }
    drop((ours, reader));
    ended.join().unwrap();
    assert_eq!(service.watches.load(Ordering::SeqCst), 0);
    assert_eq!(call(&service, r#"{"method":"com.rougeos.Apps.Watch"}"#)[0].0, json!({"parameters": {"jobs": [], "updates": "off", "open_mark": "m", "sources_mark": "s"}}));
    assert_eq!(call(&service, r#"{"method":"com.rougeos.Apps.Cancel","parameters":{"job":"1-1"}}"#)[0].0, json!({"error": "com.rougeos.Apps.UnknownJob", "parameters": {}}));
}

// A start that has said what it is of and not yet its pid, or that died
// there, is not open. Without the folder nothing was ever started.
#[test]
fn what_is_open_is_read_from_the_notes_of_each_start() {
    let dir = fresh("runtime");
    let folder = dir.join(".flatpak");
    assert_eq!(open::of(&folder), Ok(vec![]));
    let mut ended = Command::new("true").spawn().unwrap();
    let dead = ended.id();
    ended.wait().unwrap();
    instance(&dir, 1, "Open", Some(std::process::id()));
    instance(&dir, 2, "Starting", None);
    instance(&dir, 3, "Ended", Some(dead));
    // What is beside a start's folder, and what has no number, is not one.
    std::fs::create_dir_all(folder.join("1-private")).unwrap();
    std::fs::write(folder.join("4"), "").unwrap();
    let one = Running { id: "org.example.Open".into(), branch: "stable".into(), commit: "c1".into(), took: vec![] };
    assert_eq!(open::of(&folder), Ok(vec![one]));
    // A file in its place: it is there, and no folder to list.
    let broken = fresh("runtime");
    std::fs::write(broken.join(".flatpak"), "").unwrap();
    assert_eq!(open::of(&broken.join(".flatpak")), Err("not-known"));
}

/// The notes are read, and in no time.
fn read_at_once(runtime: &Path) -> Or<Vec<Running>> {
    let folder = runtime.join(".flatpak");
    let (say, said) = mpsc::channel();
    std::thread::spawn(move || say.send(open::of(&folder)));
    said.recv_timeout(Duration::from_secs(5)).expect("the reading ends")
}

// What no start of Flatpak's leaves there is not waited for and not read.
#[test]
fn a_note_that_is_no_small_plain_file_is_not_known() {
    for name in ["pid", "info"] {
        // With a whole start beside it, so that the reading gets that far.
        let start = || {
            let dir = fresh("runtime");
            instance(&dir, 1, "Open", Some(std::process::id()));
            let note = dir.join(".flatpak/1").join(name);
            (dir, note)
        };
        let (dir, note) = start();
        std::fs::remove_file(&note).unwrap();
        assert!(Command::new("mkfifo").arg(&note).status().unwrap().success());
        assert_eq!(read_at_once(&dir), Err("not-known"), "a pipe as {name}");
        // All holes: no room is taken, and it would all be read.
        let (dir, note) = start();
        std::fs::OpenOptions::new().write(true).open(&note).unwrap().set_len(1 << 30).unwrap();
        assert_eq!(read_at_once(&dir), Err("not-known"), "1 GB as {name}");
        let (dir, note) = start();
        let elsewhere = dir.join("elsewhere");
        std::fs::rename(&note, &elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &note).unwrap();
        assert_eq!(read_at_once(&dir), Err("not-known"), "a link as {name}");
    }
}

#[test]
fn a_start_that_cannot_be_understood_is_not_left_out() {
    let of = |name: &str, says: Option<&str>| {
        let dir = fresh("runtime");
        instance(&dir, 1, "Open", Some(std::process::id()));
        let note = dir.join(".flatpak/1").join(name);
        match says {
            Some(says) => std::fs::write(note, says).unwrap(),
            None => std::fs::remove_file(note).unwrap(),
        }
        open::of(&dir.join(".flatpak"))
    };
    for pid in ["", "no number", "0", "-1"] {
        assert_eq!(of("pid", Some(pid)), Err("not-known"), "{pid:?}");
    }
    assert_eq!(of("info", None), Err("not-known"));
    for info in ["", "no key file", "[Application]\nname=org.example.Open\n", "[Instance]\nbranch=stable\n"] {
        assert_eq!(of("info", Some(info)), Err("not-known"), "{info:?}");
    }
    // A runtime alone is no app, and a build may not say which it is.
    assert_eq!(of("info", Some("[Runtime]\nname=org.example.Platform\n[Instance]\nbranch=1\n")), Ok(vec![]));
    let unsaid = Running { id: "org.example.Open".into(), branch: "stable".into(), commit: String::new(), took: vec![] };
    assert_eq!(of("info", Some("[Application]\nname=org.example.Open\n[Instance]\nbranch=stable\n")), Ok(vec![unsaid]));
}

// What a start took beside its app is in use with it.
#[test]
fn what_an_open_app_took_is_in_use() {
    let dir = fresh("runtime");
    instance(&dir, 1, "Open", Some(std::process::id()));
    let info = dir.join(".flatpak/1/info");
    let says = "[Application]\nname=org.example.Open\nruntime=runtime/org.example.Platform/x86_64/1\n[Instance]\nbranch=stable\nruntime-extensions=org.example.Platform.GL.default=0f0f;org.example.Platform.Locale=1a1a\napp-extensions=org.example.Open.Plugin=2b2b\n";
    std::fs::write(info, says).unwrap();
    let all = ["Open", "Open.Plugin", "Platform", "Platform.GL.default", "Platform.Locale"];
    assert_eq!(open::in_use_of(&dir.join(".flatpak")), Ok(all.map(|id| format!("org.example.{id}")).into()));
}

#[test]
fn too_many_starts_are_not_known() {
    let dir = fresh("runtime");
    let make = |all: std::ops::Range<u32>| all.for_each(|i| std::fs::create_dir_all(dir.join(format!(".flatpak/{i}"))).unwrap());
    make(0..1024);
    assert_eq!(read_at_once(&dir), Ok(vec![]));
    make(1024..100_000);
    assert_eq!(read_at_once(&dir), Err("not-known"));
}

// `now` and List look in the session's folder, which the environment names:
// each case is a process of its own.
#[test]
fn the_session_folder_is_where_it_looks() {
    const INSIDE: &str = "ROUGE_APPS_TEST_FOLDER";
    let name = "the_session_folder_is_where_it_looks";
    match std::env::var(INSIDE).as_deref() {
        Ok("open") => assert_eq!(open::now().unwrap().iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["org.example.Open"]),
        // Nothing seen is not nothing open: neither `restart` nor the mark.
        Ok("broken") => {
            let apps = account(&format!("{}/ok", serve(base().join("repo"))));
            install(&apps, EDITOR);
            let list = apps.list().unwrap();
            assert_eq!((&list.apps[0].restart, &list.open_mark), (&Err("not-known"), &Err("not-known")));
        }
        Ok(other) => panic!("no such folder: {other}"),
        Err(_) => {
            let open = fresh("runtime");
            instance(&open, 1, "Open", Some(std::process::id()));
            in_session(&open, INSIDE, "open", name);
            let broken = fresh("runtime");
            std::fs::write(broken.join(".flatpak"), "").unwrap();
            in_session(&broken, INSIDE, "broken", name);
        }
    }
}

/// What Flatpak writes of one start of an app, in a session's folder.
fn instance(runtime: &Path, number: u32, name: &str, pid: Option<u32>) {
    let folder = runtime.join(format!(".flatpak/{number}"));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("info"), format!("[Application]\nname=org.example.{name}\n\n[Instance]\nbranch=stable\napp-commit=c{number}\n")).unwrap();
    if let Some(pid) = pid {
        std::fs::write(folder.join("pid"), pid.to_string()).unwrap();
    }
}

/// Runs one test again in a process whose session's folder is this one, with
/// `inside` set to `value`.
fn in_session(runtime: &Path, inside: &str, value: &str, test: &str) {
    let out = Command::new(std::env::current_exe().unwrap()).args([test, "--test-threads", "1"]).env("XDG_RUNTIME_DIR", runtime).env(inside, value).output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && said.contains("1 passed"), "{said}{}", String::from_utf8_lossy(&out.stderr));
}

// Task T1988: the log's reader goes away in the middle of a change, and the
// change is finished. The log is a stream socket, as the journal's is, and the
// change is made in a process of its own: this test's program with the
// service's code, since the service itself answers only a caller of a person's
// session, which a build's sandbox does not have.
#[test]
fn a_change_is_finished_with_nobody_reading_the_log() {
    const INSIDE: &str = "ROUGE_APPS_TEST_UNREAD";
    // What it says between its two halves; the harness writes around it.
    const WAITING: &str = "WAITING";
    if std::env::var_os(INSIDE).is_none() {
        let (mut log, theirs) = UnixStream::pair().unwrap();
        let name = "tests::a_change_is_finished_with_nobody_reading_the_log";
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([name, "--exact", "--nocapture", "--test-threads", "1"])
            .env(INSIDE, "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(std::os::fd::OwnedFd::from(theirs))
            .spawn()
            .unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let mut said = String::new();
        while !said.contains(WAITING) {
            if out.read_line(&mut said).unwrap() == 0 {
                let mut logged = String::new();
                let _ = log.read_to_string(&mut logged);
                panic!("ended before the change: {said}{logged}");
            }
        }
        // The reader of the log goes away.
        drop(log);
        child.stdin.take().unwrap().write_all(b"\n").unwrap();
        out.read_to_string(&mut said).unwrap();
        let status = child.wait().unwrap();
        assert!(status.success() && said.contains("1 passed"), "{status}: {said}");
        return;
    }
    let apps = account(&format!("{}/ok", serve(base().join("repo"))));
    let (theirs, home, state) = (apps.clone(), fresh("home"), fresh("state"));
    let halves = halves_by(move |mut s, half| halves::answer(&mut s, &theirs, &home, half).unwrap());
    let mut service = service(apps.clone(), 28_000, 60_000);
    let jobs = Arc::new(Jobs::new(service.worker.clone(), halves, root().join("none/bus"), state.clone()));
    Arc::get_mut(&mut service).unwrap().jobs = jobs.clone();
    jobs.run().unwrap();
    // The list of jobs cannot be written from here on: the service says so in
    // the log at each step of the change.
    std::fs::create_dir_all(state.join("jobs/in-the-way")).unwrap();
    let call = json!({"method": "com.rougeos.Apps.Install", "parameters": {"id": EDITOR, "source": SOURCE, "commit": build(&apps, EDITOR)}});
    writeln!(std::io::stdout(), "{WAITING}").unwrap();
    std::io::stdin().read_line(&mut String::new()).unwrap();
    // On this thread: a panic here ends the program, as it does the service.
    let (mut ours, mut theirs) = UnixStream::pair().unwrap();
    ours.write_all(format!("{call}\0").as_bytes()).unwrap();
    service.answer(&mut theirs, Who::Person);
    drop(theirs);
    let mut answer = Vec::new();
    ours.read_to_end(&mut answer).unwrap();
    assert_eq!(answer.pop(), Some(0), "no answer");
    let answer: Value = serde_json::from_slice(&answer).unwrap();
    let job = answer["parameters"]["job"].as_str().unwrap_or_else(|| panic!("{answer}"));
    assert_eq!(until(&jobs, job, is_end).step, DONE);
    assert!(apps.list().unwrap().apps.iter().any(|a| a.id == EDITOR));
}

// A held Watch says another mark when there is one, and nothing for the same.
#[test]
fn a_watch_hears_of_another_mark() {
    let mark = Arc::new(Mutex::new(Ok("one".to_string())));
    let mut service = service(account(&format!("{}/ok", serve(base().join("repo")))), 5000, 5000);
    let its_mark = mark.clone();
    let inner = Arc::get_mut(&mut service).unwrap();
    inner.marks = Marks::new(Box::new(move || its_mark.lock().unwrap().clone()), Duration::ZERO);
    // No answer is repeated while this runs.
    inner.repeat = Duration::from_secs(60);
    let (mut ours, mut theirs) = UnixStream::pair().unwrap();
    let ended = std::thread::spawn({
        let service = service.clone();
        move || service.answer(&mut theirs, Who::Person)
    });
    ours.write_all(b"{\"method\":\"com.rougeos.Apps.Watch\",\"more\":true}\0").unwrap();
    ours.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    let mut reader = BufReader::new(ours.try_clone().unwrap());
    let mut next = || {
        let mut piece = Vec::new();
        reader.read_until(0, &mut piece).unwrap();
        serde_json::from_slice::<Value>(&piece[..piece.len() - 1]).unwrap()["parameters"].take()
    };
    assert_eq!(next()["open_mark"], "one");
    // Looked at again, more than once.
    std::thread::sleep(Duration::from_millis(2500));
    *mark.lock().unwrap() = Ok("two".into());
    assert_eq!(next()["open_mark"], "two");
    *mark.lock().unwrap() = Err("not-known");
    let answer = next();
    assert_eq!((&answer["open_mark_missing"], answer.get("open_mark")), (&json!("not-known"), None));
    drop((ours, reader));
    ended.join().unwrap();
}

#[test]
fn the_watchers_share_one_reading() {
    let reads = Arc::new(AtomicU32::new(0));
    let marks = |every| {
        let counted = reads.clone();
        let read = move || {
            std::thread::sleep(Duration::from_millis(100));
            Ok(counted.fetch_add(1, Ordering::SeqCst).to_string())
        };
        Marks::new(Box::new(read), every)
    };
    // Eight at the same moment, while the one reading takes its time.
    let held = marks(Duration::from_secs(3600));
    let all = std::sync::Barrier::new(8);
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                all.wait();
                assert_eq!(held.get(), Ok("0".to_string()));
            });
        }
    });
    assert_eq!(reads.load(Ordering::SeqCst), 1);
    // And an old one is read again.
    let short = marks(Duration::from_millis(10));
    assert_eq!(short.get(), Ok("1".to_string()));
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(short.get(), Ok("2".to_string()));
}

// A watcher waits for what is left of the last look, and one that comes when
// there is none gets a look of its own.
#[test]
fn a_new_watcher_alone_gets_a_fresh_look() {
    let reads = Arc::new(AtomicU32::new(0));
    let mut service = service(account(&format!("{}/ok", serve(base().join("repo")))), 5000, 5000);
    let counted = reads.clone();
    Arc::get_mut(&mut service).unwrap().marks = Marks::new(Box::new(move || Ok(counted.fetch_add(1, Ordering::SeqCst).to_string())), Duration::from_secs(3600));
    assert_eq!(service.marks.due(), Duration::ZERO);
    for seen in ["0", "1"] {
        assert_eq!(call(&service, r#"{"method":"com.rougeos.Apps.Watch"}"#)[0].0["parameters"]["open_mark"], seen);
    }
    let left = service.marks.due();
    assert!(left > Duration::from_secs(3500) && left < Duration::from_secs(3600), "{left:?}");
}

#[test]
fn the_mark_is_of_what_is_open() {
    let open = |id: &str, commit: &str| Running { id: id.into(), branch: "stable".into(), commit: commit.into(), took: vec![] };
    let mark = |all: &[Running]| open::mark(all);
    let (a, b) = (open("org.example.A", "1"), open("org.example.B", "1"));
    assert_eq!(mark(&[a.clone(), b.clone()]), mark(&[b.clone(), a.clone()]));
    let beta = Running { branch: "beta".into(), ..a.clone() };
    let others = [vec![], vec![a.clone()], vec![beta], vec![a.clone(), a.clone()], vec![open("org.example.A", "2")], vec![open("org.example.A", "2"), b.clone()], vec![a, b]];
    let marks: std::collections::BTreeSet<String> = others.iter().map(|o| mark(o)).collect();
    assert_eq!(marks.len(), others.len(), "{marks:?}");
    assert!(marks.iter().all(|m| m.len() == 16));
}

// What an app says of itself goes into the note of every start of it, which
// the service reads again and again while it is open.
#[test]
fn an_app_that_says_too_much_of_itself_is_not_installed() {
    let source = copied();
    let repo = source.join("repo");
    let app = |id: &str, names: u32| {
        format!("app {id} org.example.Platform 1; {{ printf '\\n[Session Bus Policy]\\n'; for i in $(seq {names}); do echo \"org.example.Name$i.of.a.long.enough.name=talk\"; done; }} >> {id}/metadata; flatpak build-export repo {id} stable\n")
    };
    publish(&repo, &(app("org.example.Says", 1000) + &app("org.example.SaysMore", 1600)));
    let apps = account(&format!("{}/ok", serve(repo.clone())));
    assert!(pull(&apps, &asked(&apps, "org.example.Says")).is_ok());
    halves::clean(&apps, false).unwrap();
    assert_eq!(pull(&apps, &asked(&apps, "org.example.SaysMore")), Err((Reason::Failed, None)));
}

/// A source's own mark and its catalogue's.
type Marked = (Or<String>, Or<String>);

/// What List says of the marks: of each source its own and its catalogue's,
/// and the one over all.
fn source_marks(apps: &Apps) -> (Vec<Marked>, Or<String>) {
    let list = apps.list().unwrap();
    let each = list.sources.into_iter().map(|s| (s.mark, s.catalogue.and_then(|c| c.mark))).collect();
    // The service's own look, for Watch, says the same.
    assert_eq!(changed::look(&apps.account, &apps.state, &sources::of_image(&apps.folders)).all, list.sources_mark);
    (each, list.sources_mark)
}

/// Writes one line of a source in the account's configuration, as `flatpak
/// remote-modify` does.
fn set_source(apps: &Apps, name: &str, key: &str, value: &str) {
    sh(&apps.account, &format!("ostree --repo=repo config set --group='remote \"{name}\"' {key} '{value}'"));
}

// A reader that kept a list, over restarts, tells by these whether a source
// is still the one that supplied it and its catalogue still the same.
#[test]
fn a_source_and_its_catalogue_have_marks_of_their_own() {
    let (one, two) = (copied(), copied());
    let server = serve(one.join("repo"));
    let other = serve(two.join("repo"));
    let apps = account(&format!("{server}/ok"));
    add_source(&apps, "second", &format!("{other}/ok"));
    for name in [SOURCE, "second"] {
        apps.refresh(name, &|_| {}).unwrap();
    }
    let (first, all) = source_marks(&apps);
    // Ours of the image come first, then the others by name.
    let [(second, second_catalogue), (shop, catalogue)] = &first[..] else { panic!("{first:?}") };
    assert!(shop.is_ok() && catalogue.is_ok() && all.is_ok() && second.is_ok() && second_catalogue.is_ok(), "{first:?} {all:?}");
    assert_ne!(shop, second);
    // Nothing that was not there the last time: also after a refresh, which
    // only says again when the source answered.
    apps.refresh(SOURCE, &|_| {}).unwrap();
    assert_eq!(source_marks(&apps), (first.clone(), all.clone()));

    // Another catalogue of the same source.
    publish(&one.join("repo"), "app org.example.Newer org.example.Platform 1; flatpak build-export repo org.example.Newer stable");
    apps.refresh(SOURCE, &|_| {}).unwrap();
    let (newer, newer_all) = source_marks(&apps);
    assert_eq!((&newer[0], &newer[1].0), (&first[0], shop));
    assert!(newer[1].1.is_ok() && newer[1].1 != *catalogue && newer_all != all, "{newer:?}");

    // Off, and on again: the same source, and said to have changed.
    set_source(&apps, SOURCE, "xa.disable", "true");
    let (off, off_all) = source_marks(&apps);
    assert_eq!((&off[0], &off[1].0), (&first[0], shop));
    assert_ne!(off_all, newer_all);
    set_source(&apps, SOURCE, "xa.disable", "false");
    assert_eq!(source_marks(&apps), (newer.clone(), newer_all.clone()));

    // Another source under the same name, with the catalogue that was fetched
    // still there, under the same path and time.
    let before = apps.list().unwrap().sources.remove(1).catalogue.unwrap();
    set_source(&apps, SOURCE, "url", &format!("{other}/ok"));
    let replaced = apps.list().unwrap().sources.remove(1);
    let kept = replaced.catalogue.unwrap();
    assert_eq!((kept.path, kept.asked, kept.mark), (before.path, before.asked, before.mark));
    assert_ne!(replaced.mark, *shop);
    let (marks, marks_all) = source_marks(&apps);
    assert_eq!(marks[0], first[0]);
    assert_ne!(marks_all, newer_all);
    set_source(&apps, SOURCE, "url", &format!("{server}/ok"));
    assert_eq!(source_marks(&apps), (newer.clone(), newer_all.clone()));

    // What an address holds of the person is no part of the mark.
    let private = |who: &str| format!("{}/ok?token={who}", server.replace("://", &format!("://{who}:{who}-secret@")));
    for who in ["ana", "bob"] {
        set_source(&apps, SOURCE, "url", &private(who));
        assert_eq!(source_marks(&apps).0[1].0, *shop, "{who}");
    }
    set_source(&apps, SOURCE, "url", &format!("{server}/ok"));

    // Of another collection, unchecked or checked by other keys, it is not
    // the same: each setting by itself.
    for (key, value, was) in [("collection-id", "org.example.Other", None), ("gpg-verify", "false", Some("true")), ("gpg-verify-summary", "false", Some("true")), ("gpgkeypath", "/nowhere/key.gpg", None)] {
        set_source(&apps, SOURCE, key, value);
        assert_ne!(source_marks(&apps).0[1].0, *shop, "{key}");
        match was {
            Some(was) => set_source(&apps, SOURCE, key, was),
            None => sh(&apps.account, &format!("ostree --repo=repo config unset --group='remote \"{SOURCE}\"' {key}")),
        }
        assert_eq!(source_marks(&apps).0[1].0, *shop, "{key} as before");
    }
    let again = |key: &str| {
        sh(&apps.account, &format!("ostree --repo=repo remote delete {SOURCE}; ostree --repo=repo remote add --set=gpg-verify=true --set=gpg-verify-summary=true --gpg-import={} {SOURCE} {server}/ok", base().join(key).display()));
        source_marks(&apps).0[1].0.clone()
    };
    assert_eq!(again("good.gpg"), *shop, "removed and added again as it was");
    assert_ne!(again("other.gpg"), *shop);

    // Removed: nothing to say of it, and the other stays as it is.
    let had = source_marks(&apps).1;
    sh(&apps.account, &format!("ostree --repo=repo remote delete {SOURCE}"));
    let (gone, gone_all) = source_marks(&apps);
    assert_eq!((&gone[0], &gone[1].0), (&first[0], &Err("not-known")));
    assert!(gone_all.is_ok() && gone_all != had);
}

#[test]
fn a_change_while_the_list_is_read_is_still_told() {
    let apps = account(&format!("{}/ok", serve(base().join("repo"))));
    let before = source_marks(&apps).1;
    let list = apps.list_and(&|| set_source(&apps, SOURCE, "xa.disable", "true")).unwrap();
    // The answer may hold what came after; its mark is from before.
    assert_eq!((list.sources_mark, list.sources[0].is_on), (before.clone(), false));
    assert_ne!(source_marks(&apps).1, before);
}

#[test]
fn what_cannot_be_told_of_the_sources_is_not_known() {
    let apps = account(&format!("{}/ok", serve(base().join("repo"))));
    let known = sources::of_image(&apps.folders);
    let config = apps.account.join("repo/config");
    std::fs::remove_file(&config).unwrap();
    assert!(Command::new("mkfifo").arg(&config).status().unwrap().success());
    let look = changed::look(&apps.account, &apps.state, &known);
    assert_eq!((look.all, look.sources[0].mark.clone()), (Err("not-known"), Err("not-known")));
}

// A Watch gives the mark that a List of its own process would, hears of a
// change, and one that comes after nobody was there hears what was missed.
#[test]
fn a_watch_tells_of_the_sources() {
    let apps = account(&format!("{}/ok", serve(base().join("repo"))));
    let mut service = service(apps.clone(), 20_000, 20_000);
    Arc::get_mut(&mut service).unwrap().sources = Marks::of_sources(apps.clone());
    let watched = |service: &Arc<Service>| call(service, r#"{"method":"com.rougeos.Apps.Watch"}"#)[0].0["parameters"]["sources_mark"].clone();
    let listed = call(&service, r#"{"method":"com.rougeos.Apps.List"}"#)[0].0["parameters"].take();
    assert_eq!(watched(&service), listed["sources_mark"], "{listed}");

    let (mut ours, mut theirs) = UnixStream::pair().unwrap();
    let ended = std::thread::spawn({
        let service = service.clone();
        move || service.answer(&mut theirs, Who::Person)
    });
    ours.write_all(b"{\"method\":\"com.rougeos.Apps.Watch\",\"more\":true}\0").unwrap();
    ours.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    let mut reader = BufReader::new(ours.try_clone().unwrap());
    let mut next = || {
        let mut piece = Vec::new();
        reader.read_until(0, &mut piece).unwrap();
        serde_json::from_slice::<Value>(&piece[..piece.len() - 1]).unwrap()["parameters"]["sources_mark"].take()
    };
    assert_eq!(next(), listed["sources_mark"]);
    set_source(&apps, SOURCE, "xa.disable", "true");
    // Within some of the answers, which are repeated: else this would not end.
    let off = std::iter::repeat_with(&mut next).take(50).find(|m| *m != listed["sources_mark"]).expect("the change is told");
    drop((ours, reader));
    ended.join().unwrap();
    set_source(&apps, SOURCE, "xa.disable", "false");
    assert_ne!(listed["sources_mark"], off);
    assert_eq!(watched(&service), listed["sources_mark"]);
}

// A reader reads files under `path` while refreshes may move on: what is under
// one path is one catalogue's.
#[test]
fn a_catalogues_path_is_of_that_catalogue_alone() {
    let source = copied();
    let apps = account(&format!("{}/ok", serve(source.join("repo"))));
    let catalogue = || apps.list().unwrap().sources.remove(0).catalogue.unwrap();
    let read = |path: &str| std::fs::read(Path::new(path).join("appstream.xml.gz"));
    apps.refresh(SOURCE, &|_| {}).unwrap();
    let a = catalogue();
    let of_a = read(&a.path).unwrap();
    assert!(!a.path.ends_with("/active"), "{}", a.path);

    publish(&source.join("repo"), "app org.example.Newer org.example.Platform 1; flatpak build-export repo org.example.Newer stable");
    apps.refresh(SOURCE, &|_| {}).unwrap();
    let b = catalogue();
    assert!(a.path != b.path && a.mark != b.mark);
    let of_b = read(&b.path).unwrap();
    assert_ne!(of_a, of_b);
    // Gone, or still as it was.
    assert!(read(&a.path).map_or(true, |now| now == of_a));

    // The first again, as Flatpak puts it there: a new folder of the same name.
    std::fs::create_dir_all(&a.path).unwrap();
    std::fs::write(Path::new(&a.path).join("appstream.xml.gz"), &of_a).unwrap();
    let active = Path::new(&a.path).with_file_name("active");
    let point = |to: &std::ffi::OsStr| {
        std::fs::remove_file(&active).unwrap();
        std::os::unix::fs::symlink(to, &active).unwrap();
    };
    point(Path::new(&a.path).file_name().unwrap());
    let again = catalogue();
    assert_eq!((&again.path, &again.mark), (&a.path, &a.mark));
    assert_eq!(read(&again.path).unwrap(), of_a);

    // A link that leads to no folder beside it: no path is made of it.
    let arch_dir = active.parent().unwrap();
    std::fs::create_dir_all(arch_dir.join("sub/dir")).unwrap();
    std::fs::write(arch_dir.join("sub/dir/appstream.xml.gz"), &of_a).unwrap();
    std::fs::write(arch_dir.join("file"), "").unwrap();
    std::os::unix::fs::symlink(&a.path, arch_dir.join("link")).unwrap();
    let known = sources::of_image(&apps.folders);
    for to in [".", "..", "sub/dir", "nothing", "file", "link", &a.path, "sub/"] {
        point(to.as_ref());
        assert_eq!(changed::look(&apps.account, &apps.state, &known).sources[0].catalogue.as_ref().map(|c| &c.mark), Err(&"not-known"), "{to}");
    }
    point("sub/dir".as_ref());
    let odd = catalogue();
    assert_eq!((odd.path.ends_with("/active"), odd.mark), (true, Err("not-known")));
}

fn in_use(ids: &[&str]) -> Or<BTreeSet<String>> {
    Ok(ids.iter().map(|id| format!("org.example.{id}")).collect())
}

/// A round with `halves` pulls in it, each of which ends with nothing to do,
/// and nothing after it is running.
fn round_of(p: &Played, now: u64, pulls: usize) {
    for _ in 0..pulls {
        p.say.send(Word::Pulled(vec![])).unwrap();
    }
    let ended = begin_round(p, now).recv_timeout(Duration::from_secs(10));
    assert_eq!(ended, Ok(true), "the round ends");
}

/// A round that goes on beside the test: a test that fails does not wait for
/// it.
fn begin_round(p: &Played, now: u64) -> mpsc::Receiver<bool> {
    let (say, said) = mpsc::channel();
    let jobs = p.jobs.clone();
    std::thread::spawn(move || say.send(jobs.make_round(now)));
    said
}

/// The apps of the pulls that the halves were asked for.
fn pulled(p: &Played) -> Vec<String> {
    p.tasks.lock().unwrap().iter().filter_map(|t| Some(t.strip_prefix("pull ")?.replace("org.example.", ""))).collect()
}

fn pulls_are(p: &Played, these: &[&str]) {
    let end = Instant::now() + Duration::from_secs(10);
    while pulled(p).len() < these.len() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(pulled(p), these);
}

const DAY_S: u64 = 24 * 3600;

// The service's own round leaves an open app alone, updates it when it is
// closed, and does what apps share the same way.
#[test]
fn an_update_of_its_own_waits_for_the_app_to_close() {
    let state = fresh("state");
    let p = played_sharing(state.clone(), &["A", "B"], &["org.example.Platform"], crate::jobs::KEPT);
    p.jobs.run().unwrap();
    *p.in_use.lock().unwrap() = in_use(&["A", "Platform"]);
    round_of(&p, 10 * DAY_S, 1);
    pulls_are(&p, &["B"]);
    assert!(p.jobs.release(), "both still wait");
    pulls_are(&p, &["B"]);
    // What cannot be told to be free is in use.
    *p.in_use.lock().unwrap() = Err("not-known");
    assert!(p.jobs.release());
    pulls_are(&p, &["B"]);
    // Kept over a restart.
    let again = played_sharing(state, &["A", "B"], &["org.example.Platform"], crate::jobs::KEPT);
    again.jobs.run().unwrap();
    again.say.send(Word::Pulled(vec![])).unwrap();
    again.say.send(Word::Pulled(vec![])).unwrap();
    *again.in_use.lock().unwrap() = in_use(&["Platform"]);
    assert!(again.jobs.release(), "what is shared still waits");
    pulls_are(&again, &["A"]);
    *again.in_use.lock().unwrap() = in_use(&[]);
    assert!(!again.jobs.release());
    pulls_are(&again, &["A", "-"]);
}

#[test]
fn an_update_of_its_own_goes_on_when_nobody_is_there() {
    let p = played(fresh("state"));
    p.jobs.run().unwrap();
    *p.in_use.lock().unwrap() = in_use(&["A"]);
    round_of(&p, 10 * DAY_S, 0);
    assert!(p.jobs.release());
    p.is_idle.store(true, Ordering::SeqCst);
    p.say.send(Word::Pulled(vec![])).unwrap();
    assert!(!p.jobs.release());
    pulls_are(&p, &["A"]);
}

// A computer that never says that nobody uses it, and an app that is never
// closed: the update waits, however long, and nothing else comes of it.
#[test]
fn with_nobody_ever_away_an_open_app_is_left_alone() {
    let p = played(fresh("state"));
    p.jobs.run().unwrap();
    *p.in_use.lock().unwrap() = in_use(&["A"]);
    for day in 10..40 {
        round_of(&p, day * DAY_S, 0);
        assert!(p.jobs.release());
    }
    pulls_are(&p, &[]);
    assert!(p.jobs.list().jobs.iter().all(|j| j.kind == JobKind::UpdateAll));
}

// The computer's sleep waits while an update that the service began itself
// runs, and for no other.
#[test]
fn an_own_update_holds_off_sleep_while_it_runs() {
    let mut p = played_with(fresh("state"), &["A"], crate::jobs::KEPT);
    Arc::get_mut(&mut p.jobs).unwrap().supplies = fresh("power");
    let listener = UnixListener::bind(p.jobs.see_somebody()).unwrap();
    let (accepted, holds) = mpsc::channel();
    std::thread::spawn(move || listener.incoming().flatten().for_each(|s| drop(accepted.send(s))));
    p.jobs.run().unwrap();
    let person = p.jobs.ask(update_of("A"), By::Person).unwrap();
    pulls_are(&p, &["A"]);
    assert!(holds.recv_timeout(Duration::from_millis(500)).is_err(), "the person's own");
    p.say.send(Word::Pulled(vec![])).unwrap();
    until(&p.jobs, &person, is_end);

    let round = begin_round(&p, 10 * DAY_S);
    let mut held = holds.recv_timeout(Duration::from_secs(10)).expect("no hold");
    held.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    pulls_are(&p, &["A", "A"]);
    p.say.send(Word::Pulled(vec![])).unwrap();
    assert_eq!(round.recv_timeout(Duration::from_secs(10)), Ok(true));
    assert_eq!(held.read(&mut [0; 1]).unwrap(), 0, "let go with the last of them");
    assert!(holds.try_recv().is_err(), "one for all of them");
}

// One that the network's absence cut waits, and runs again after a pause.
#[test]
fn an_own_update_that_is_cut_runs_again_after_a_pause() {
    let mut p = played_with(fresh("state"), &["A"], crate::jobs::KEPT);
    Arc::get_mut(&mut p.jobs).unwrap().pause = Duration::from_secs(2);
    p.jobs.run().unwrap();
    *p.in_use.lock().unwrap() = in_use(&["A"]);
    round_of(&p, 10 * DAY_S, 0);
    *p.in_use.lock().unwrap() = in_use(&[]);
    assert!(!p.jobs.release());
    pulls_are(&p, &["A"]);
    p.say.send(Word::Failed(Reason::Offline, None)).unwrap();
    let end = Instant::now() + Duration::from_secs(10);
    while p.jobs.list().jobs.iter().any(|j| j.kind == JobKind::Update && !is_end(&j.step)) && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(20));
    }
    // It waits, also for a round that is due.
    assert!(p.jobs.release());
    assert!(!p.jobs.make_round(20 * DAY_S));
    pulls_are(&p, &["A"]);
    std::thread::sleep(Duration::from_millis(2100));
    assert!(!p.jobs.release());
    pulls_are(&p, &["A", "A"]);
    // Any other failure is the end of it, until the next round.
    p.say.send(Word::Failed(Reason::SourceDown, None)).unwrap();
    std::thread::sleep(Duration::from_millis(2100));
    assert!(!p.jobs.release());
}

// What the person asks for is made at once, also while the service's own
// round has left it out.
#[test]
fn what_the_person_asks_for_does_not_wait() {
    let p = played_with(fresh("state"), &["A", "B"], crate::jobs::KEPT);
    p.jobs.run().unwrap();
    *p.in_use.lock().unwrap() = in_use(&["A", "B"]);
    let update = p.jobs.ask(update_of("A"), By::Person).unwrap();
    pulls_are(&p, &["A"]);
    p.say.send(Word::Pulled(vec![])).unwrap();
    until(&p.jobs, &update, is_end);
    let all = p.jobs.ask(Ask::All, By::Person).unwrap();
    p.say.send(Word::Pulled(vec![])).unwrap();
    p.say.send(Word::Pulled(vec![])).unwrap();
    until(&p.jobs, &all, is_end);
    pulls_are(&p, &["A", "A", "B"]);

    // While a round of its own is at its parts.
    let p = played_with(fresh("state"), &["A", "B"], crate::jobs::KEPT);
    p.jobs.run().unwrap();
    *p.in_use.lock().unwrap() = in_use(&["A"]);
    let round = begin_round(&p, 10 * DAY_S);
    pulls_are(&p, &["B"]);
    let all = p.jobs.ask(Ask::All, By::Person).unwrap();
    p.say.send(Word::Pulled(vec![])).unwrap();
    until(&p.jobs, &all, is_end);
    // The one that made way comes again, after the person's.
    pulls_are(&p, &["B", "A", "B"]);
    p.say.send(Word::Pulled(vec![])).unwrap();
    assert_eq!(round.recv_timeout(Duration::from_secs(10)), Ok(true));
}

// An app that was removed while its update waited, or that has nothing newer
// any more: it is asked once, and not again at every look.
#[test]
fn a_waiting_update_that_is_refused_is_asked_once() {
    let p = played_with(fresh("state"), &["Gone"], crate::jobs::KEPT);
    p.jobs.run().unwrap();
    *p.in_use.lock().unwrap() = in_use(&["Gone"]);
    round_of(&p, 10 * DAY_S, 0);
    let asked = || std::fs::read_to_string(&p.refused).unwrap_or_default().lines().count();
    assert!(p.jobs.release());
    assert_eq!(asked(), 0);
    *p.in_use.lock().unwrap() = in_use(&[]);
    for _ in 0..3 {
        assert!(!p.jobs.release());
    }
    assert_eq!(asked(), 1);
}

/// Of each source, its own mark and that of the source which supplied its
/// catalogue.
fn supplied(apps: &Apps) -> Vec<(Or<String>, Or<String>)> {
    let list = apps.list().unwrap();
    // The service's own look, for Watch, knows the same.
    assert_eq!(changed::look(&apps.account, &apps.state, &sources::of_image(&apps.folders)).all, list.sources_mark);
    list.sources.into_iter().map(|s| (s.mark, s.catalogue.and_then(|c| c.source_mark))).collect()
}

// A catalogue counts as a source's only when the service noted that this very
// source supplied it.
#[test]
fn a_catalogue_says_which_source_supplied_it() {
    let (one, two) = (copied(), copied());
    let (server, other) = (serve(one.join("repo")), serve(two.join("repo")));
    let apps = account(&format!("{server}/ok"));
    add_source(&apps, "second", &format!("{other}/ok"));
    // A new account: no catalogue, so nothing of it either.
    assert!(apps.list().unwrap().sources.iter().all(|s| s.catalogue.is_err()));
    for name in [SOURCE, "second"] {
        apps.refresh(name, &|_| {}).unwrap();
    }
    let first = supplied(&apps);
    assert!(first.iter().all(|(mark, from)| mark.is_ok() && mark == from), "{first:?}");
    let [_, (shop, _)] = &first[..] else { panic!("{first:?}") };
    // What Look reads of the catalogue is read from the source's own only.
    let named = || apps.look(EDITOR, SOURCE).map(|l| l.name).unwrap();
    assert!(named().is_ok(), "{:?}", named());
    // It is read from the state folder, whoever reads.
    assert_eq!(supplied(&apps.clone()), first);

    // Another address: what is there was supplied by the one before.
    set_source(&apps, SOURCE, "url", &format!("{other}/ok"));
    let changed = supplied(&apps);
    assert_eq!((&changed[0], &changed[1].1), (&first[0], shop));
    assert_ne!(changed[1].0, *shop);
    assert_eq!(named(), Err("no-catalogue"));
    // A fetch that fails says nothing new.
    set_source(&apps, SOURCE, "url", "http://127.0.0.1:1/");
    assert!(apps.refresh(SOURCE, &|_| {}).is_err());
    assert_eq!(supplied(&apps)[1].1, *shop);
    // One that works does, though the content is the same.
    set_source(&apps, SOURCE, "url", &format!("{other}/ok"));
    apps.refresh(SOURCE, &|_| {}).unwrap();
    assert!(named().is_ok(), "{:?}", named());
    let after = supplied(&apps);
    assert_eq!((&after[0], &after[1].1), (&first[0], &after[1].0));
    assert_eq!(after[1].0, changed[1].0);

    // What the flatpak command fetched, the service did not see come.
    publish(&two.join("repo"), "app org.example.Newer org.example.Platform 1; flatpak build-export repo org.example.Newer stable");
    sh(&apps.account, &format!("flatpak --user update --appstream {SOURCE}"));
    let told = supplied(&apps);
    assert_eq!((&told[0], &told[1].1), (&first[0], &Err("not-known")));
    assert_eq!(named(), Err("no-catalogue"));
    let all = || changed::look(&apps.account, &apps.state, &sources::of_image(&apps.folders)).all;
    let before = all();
    apps.refresh(SOURCE, &|_| {}).unwrap();
    assert_eq!(supplied(&apps)[1].1, told[1].0);
    assert_ne!(all(), before, "a Watch hears of it");

    // Notes that cannot be read say nothing of any source, and List goes on.
    let notes = apps.state.join("catalogues");
    for spoil in ["garbage", "pipe"] {
        std::fs::remove_file(&notes).unwrap();
        match spoil {
            "pipe" => assert!(Command::new("mkfifo").arg(&notes).status().unwrap().success()),
            _ => std::fs::write(&notes, "{").unwrap(),
        }
        assert!(supplied(&apps).iter().all(|(_, from)| from.is_err()), "{spoil}");
        // And the next fetch puts them right.
        apps.refresh(SOURCE, &|_| {}).unwrap();
        assert_eq!(supplied(&apps)[1].1, told[1].0, "{spoil}");
    }
}

// Changed while the fetch ran, so who supplied what came cannot be told.
#[test]
fn a_source_changed_while_it_is_fetched_is_noted_nowhere() {
    let (one, two) = (copied(), copied());
    let (server, other) = (serve(one.join("repo")), serve(two.join("repo")));
    let apps = account(&format!("{server}/ok"));
    apps.refresh(SOURCE, &|_| {}).unwrap();
    let notes = || std::fs::read(apps.state.join("catalogues")).unwrap();
    let before = notes();
    publish(&one.join("repo"), "app org.example.Newer org.example.Platform 1; flatpak build-export repo org.example.Newer stable");
    let is_changed = std::cell::Cell::new(false);
    apps.refresh(SOURCE, &|_| {
        if !is_changed.replace(true) {
            set_source(&apps, SOURCE, "url", &format!("{other}/ok"));
        }
    })
    .unwrap();
    assert!(is_changed.get(), "the fetch told of no step");
    assert_eq!(notes(), before);
    let (mark, from) = &supplied(&apps)[0];
    assert_ne!(mark, from);
}


// An extension that two apps of the framework share, as the web engine is
// (T1662): it must not fail, and the two words and the mark of what is open
// follow it as they follow a new build of an app. What is open is read in the
// session's folder: a process of its own.
#[test]
fn two_apps_share_an_engine() {
    const INSIDE: &str = "ROUGE_APPS_TEST_ENGINE";
    if std::env::var_os(INSIDE).is_none() {
        in_session(&fresh("runtime"), INSIDE, "1", "two_apps_share_an_engine");
        return;
    }
    const ENGINE: &str = "org.example.Engine";
    let (one, two) = ("org.example.One", "org.example.Two");
    let source = copied();
    let repo = source.join("repo");
    let engine = format!("mkdir -p {ENGINE}/files; printf '[Runtime]\\nname={ENGINE}\\n\\n[ExtensionOf]\\nref=app/{one}/%s/stable\\n' \"$ARCH\" > {ENGINE}/metadata; head -c 5000 /dev/urandom > {ENGINE}/files/engine; flatpak build-export --runtime --files=files repo {ENGINE} 1\n");
    let app = |id: &str, version: u32| {
        let more = format!("\\n[Extension {ENGINE}]\\ndirectory=engine\\nversion=1\\nno-autodownload=false\\nautodelete=false\\n\\n[Rouge Framework]\\nneeds=1.0\\n");
        format!("app {id} org.example.Platform {version}; mkdir -p {id}/files/engine; printf '{more}' >> {id}/metadata; flatpak build-export repo {id} stable\n")
    };
    publish(&repo, &(engine.clone() + &app(one, 1) + &app(two, 1)));
    let apps = account(&format!("{}/ok", serve(repo.clone())));
    let parts = pull(&apps, &asked(&apps, one)).unwrap();
    let is_vital = |parts: &[Part]| parts.iter().find(|p| p.piece.contains(&format!("/{ENGINE}/"))).map(|p| p.is_vital);
    assert_eq!(is_vital(&parts), Some(true), "{parts:?}");
    halves::place(&apps, &fresh("home"), &parts).unwrap();
    change(&apps, &asked(&apps, two));

    let commit = |id: &str| apps.in_account().unwrap().into_iter().find(|i| i.piece.id == id).unwrap().commit;
    // What Flatpak writes of one start: the app's own metadata, and what it took.
    let session = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap());
    let start = |number: u32, id: &str| {
        let folder = session.join(format!(".flatpak/{number}"));
        std::fs::create_dir_all(&folder).unwrap();
        let info = format!("[Application]\nname={id}\n\n[Extension {ENGINE}]\ndirectory=engine\nversion=1\n\n[Instance]\nbranch=stable\napp-commit={}\napp-extensions={ENGINE}={}\n", commit(id), commit(ENGINE));
        std::fs::write(folder.join("info"), info).unwrap();
        std::fs::write(folder.join("pid"), std::process::id().to_string()).unwrap();
    };
    let close = |number: u32| std::fs::remove_dir_all(session.join(format!(".flatpak/{number}"))).unwrap();
    // The mark, and of each of the two: `update`, `restart`.
    let seen = || {
        let list = apps.list().unwrap();
        let of = |id: &str| list.apps.iter().find(|a| a.id == id).map(|a| (a.update.clone(), a.restart.clone())).unwrap();
        (list.open_mark.unwrap(), of(one), of(two))
    };
    let is = |update: bool, restart: bool| (Ok(update), Ok(restart));

    start(1, one);
    let (old_open, a, b) = seen();
    assert_eq!((a, b), (is(false, false), is(false, false)));

    // A repair of the engine alone, at the source and then in place.
    publish(&repo, &engine);
    assert_eq!(apps.ask_all(&|| {}), Ok((vec![], vec![ENGINE.into()])));
    let (mark, a, b) = seen();
    assert_eq!((a, b), (is(true, false), is(true, false)), "both apps have something to fetch");
    assert_eq!(mark, old_open);
    let parts = pull(&apps, &Ask::Shared).unwrap();
    assert_eq!(is_vital(&parts), Some(true), "{parts:?}");
    assert_eq!(halves::place(&apps, &fresh("home"), &parts), Ok(Word::Placed { changed: true, restart: true }), "an app is open with the engine from before");
    let (mark, a, b) = seen();
    assert_eq!((a, b), (is(false, true), is(false, false)));
    assert_eq!(mark, old_open, "nothing opened or closed, as after a new build of an app");

    // The last one with the old engine closes, and opens again: the same build
    // of the same app, and still another mark.
    close(1);
    let (closed, a, b) = seen();
    assert_ne!(closed, old_open);
    assert_eq!((a, b), (is(false, false), is(false, false)));
    start(2, one);
    let (new_open, a, _) = seen();
    assert_ne!(new_open, old_open, "a reader that kept the old start's mark sees that it went");
    assert_eq!(a, is(false, false));

    // The other app that shares it: open before a repair, and another one
    // opened after it.
    publish(&repo, &engine);
    apps.ask_all(&|| {}).unwrap();
    // Software's button: the update of one app brings the engine, also when
    // its own build is the newest, and neither has anything left to fetch.
    let (_, a, b) = seen();
    assert_eq!((a.0, b.0), (Ok(true), Ok(true)));
    let before = commit(ENGINE);
    change_and_restart(&apps, &Ask::Update { id: one.into(), installations: None });
    assert_ne!(commit(ENGINE), before);
    let (_, a, b) = seen();
    assert_eq!((a.0, b.0), (Ok(false), Ok(false)));
    start(3, two);
    let (both, a, b) = seen();
    assert_ne!(both, new_open);
    assert_eq!((a, b), (is(false, true), is(false, false)));
    close(2);
    let (only_new, a, b) = seen();
    assert_ne!(only_new, both);
    assert_eq!((a, b), (is(false, false), is(false, false)));

    // An app's translations are an extension of its own, which a start notes
    // too, and which has no lock file: an update of them alone takes the files
    // from under an open app, so it says `restart` of that app and no other.
    let locale = format!("{one}.Locale");
    let translations = |text: &str| format!("mkdir -p {locale}/files/en; echo {text} > {locale}/files/en/x; printf '[Runtime]\\nname={locale}\\n\\n[ExtensionOf]\\nref=app/{one}/%s/stable\\n' \"$ARCH\" > {locale}/metadata; flatpak build-export --runtime --files=files repo {locale} stable\n");
    sh(&apps.account, "flatpak config --user --set languages en");
    let declares = format!("app {one} org.example.Platform 1; mkdir -p {one}/files/engine {one}/files/share/locale; printf '\\n[Extension {ENGINE}]\\ndirectory=engine\\nversion=1\\nno-autodownload=false\\nautodelete=false\\n\\n[Extension {locale}]\\ndirectory=share/locale\\nautodelete=true\\nlocale-subset=true\\n\\n[Rouge Framework]\\nneeds=1.0\\n' >> {one}/metadata; flatpak build-export repo {one} stable\n");
    publish(&repo, &(translations("Hello") + &declares));
    apps.ask_all(&|| {}).unwrap();
    change(&apps, &Ask::Update { id: one.into(), installations: None });
    let number = 4;
    start(number, one);
    let info = session.join(format!(".flatpak/{number}/info"));
    let noted = std::fs::read_to_string(&info).unwrap().replace("app-extensions=", &format!("app-extensions={locale}={};", commit(&locale)));
    std::fs::write(&info, noted).unwrap();
    let (_, a, b) = seen();
    assert_eq!((a, b), (is(false, false), is(false, false)));
    let app = commit(one);
    publish(&repo, &translations("Bonjour"));
    apps.ask_all(&|| {}).unwrap();
    let (_, a, b) = seen();
    assert_eq!((a.0, b.0), (Ok(true), Ok(false)), "its own translations alone are something to fetch");
    change_and_restart(&apps, &Ask::Update { id: one.into(), installations: None });
    assert_eq!(commit(one), app, "the app's build is the same");
    let (_, a, b) = seen();
    assert_eq!((a, b), (is(false, true), is(false, false)));
}

/// Both halves, of a change that leaves an open app behind.
#[track_caller]
fn change_and_restart(apps: &Apps, ask: &Ask) {
    let parts = pull(apps, ask).unwrap();
    assert_eq!(halves::place(apps, &fresh("home"), &parts), Ok(Word::Placed { changed: true, restart: true }));
}

// --- The step at sign-in (sweep.rs; T515, D403) ------------------------------

// The ids are not com.rougeos's: our Flatpak installs those in the image's
// installation only, and these tests run on it.
const JUNE: &str = "2026-06-01T00:00:00Z";
const MAY: &str = "2026-05-01T00:00:00Z";
const JULY: &str = "2026-07-01T00:00:00Z";
/// What a build that was given no time has.
const NONE: &str = "2011-11-11T11:11:11Z";

/// An installation with these pieces, each `KIND ID BRANCH DATE WORDS`.
fn installation(what: &str, pieces: &[(&str, &str, &str, &str, &str)]) -> PathBuf {
    let (dir, arch) = (fresh(what), arch());
    let mut script = String::from("ostree --repo=source init --mode=archive\n");
    for (kind, id, branch, date, words) in pieces {
        let (metadata, flag) = match *kind {
            "app" => (format!("[Application]\\nname={id}\\nruntime=org.example.Platform/{arch}/1\\n"), ""),
            _ => (format!("[Runtime]\\nname={id}\\n"), "--runtime"),
        };
        script += &format!(
            "rm -rf piece; mkdir -p piece/files piece/export\nprintf '{metadata}' > piece/metadata\necho '{words}' > piece/files/words\nflatpak build-export {flag} --files=files --timestamp={date} --subject=x --no-update-summary source piece {branch}\n"
        );
    }
    script += "flatpak build-update-repo source\nflatpak remote-add --user --no-gpg-verify source \"file://$PWD/source\"\n";
    for (kind, id, branch, ..) in pieces {
        script += &format!("flatpak install --user -y --noninteractive --no-deps --no-related source {kind}/{id}/{arch}/{branch}\n");
    }
    sh(&dir, &script);
    dir
}

fn kept_list(dir: &Path) -> PathBuf {
    let file = dir.join("reserved-ids");
    std::fs::write(&file, "rouge-reserved-ids 1\norg.example.kept\n").unwrap();
    file
}

/// The step, with a trigger of the test's own: it notes that it was run. The
/// image's are not there in the element's build.
fn sweep(apps: &Apps) -> Vec<crate::flatpak::Piece> {
    let triggers = fresh("triggers");
    let note = triggers.join("note.trigger");
    std::fs::write(&note, "#!/bin/sh\necho run > \"$1/triggered\"\n").unwrap();
    std::fs::set_permissions(&note, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    crate::sweep::sweep(apps, &triggers)
}

fn has(dir: &Path, kind: &str, id: &str, branch: &str) -> bool {
    dir.join(kind).join(id).join(arch()).join(branch).join("active/files").exists()
}

#[test]
fn what_is_not_newer() {
    let build = |commit: &str, date| crate::flatpak::Build { commit: commit.into(), date, version: None };
    let not_newer = |a: (&str, u64), i: (&str, u64)| crate::sweep::is_not_newer(&build(a.0, a.1), &build(i.0, i.1));
    let fixed = 1_321_009_871;
    for (account, image, is, what) in [
        (("a", 5), ("a", 5), true, "the same build"),
        (("a", fixed), ("a", fixed), true, "the same build, with no time"),
        (("a", 4), ("b", 5), true, "older"),
        (("a", 5), ("b", 5), true, "the same time, another build: a change of our packaging alone"),
        (("a", 6), ("b", 5), false, "newer"),
        (("a", 4), ("b", fixed), false, "the image's build has no time"),
        (("a", fixed), ("b", 5), false, "the account's build has no time"),
        (("a", fixed), ("b", fixed), false, "neither has one"),
        (("a", 0), ("b", 5), false, "no time recorded"),
    ] {
        assert_eq!(not_newer(account, image), is, "{what}");
    }
}

#[test]
fn an_older_copy_goes_at_sign_in_and_everything_else_stays() {
    const KIT: &str = "org.example.kept.Kit";
    let image = installation(
        "image",
        &[
            ("app", "org.example.kept.Old", "stable", JUNE, "image"),
            ("app", "org.example.kept.Same", "stable", JUNE, "image"),
            ("app", "org.example.kept.Repacked", "stable", JUNE, "image"),
            ("app", "org.example.kept.Newer", "stable", JUNE, "image"),
            ("app", "org.example.kept.Undated", "stable", NONE, "image"),
            ("app", "org.example.kept.Branch", "stable", JUNE, "image"),
            ("app", "org.example.Theirs", "stable", JUNE, "image"),
            ("runtime", KIT, "1", JUNE, "image"),
            ("runtime", "org.example.Platform", "1", JUNE, "image"),
        ],
    );
    let account = installation(
        "account",
        &[
            ("app", "org.example.kept.Old", "stable", MAY, "account"),
            ("app", "org.example.kept.Same", "stable", JUNE, "image"),
            ("app", "org.example.kept.Repacked", "stable", JUNE, "account"),
            ("app", "org.example.kept.Newer", "stable", JULY, "account"),
            ("app", "org.example.kept.Undated", "stable", MAY, "account"),
            ("app", "org.example.kept.Branch", "beta", MAY, "account"),
            ("app", "org.example.kept.OnlyHere", "stable", MAY, "account"),
            ("app", "org.example.Theirs", "stable", MAY, "account"),
            ("runtime", KIT, "1", MAY, "account"),
            ("runtime", "org.example.Platform", "1", MAY, "account"),
        ],
    );
    // What the person gave, and what the app keeps: beside the installation,
    // where the step is not asked to look, and in it.
    sh(&account, "flatpak override --user --filesystem=/tmp org.example.kept.Old\nmkdir -p apps/org.example.kept.Old; echo mine > apps/org.example.kept.Old/kept");
    let apps = Apps { account: account.clone(), image, reserved: kept_list(&account), ..Apps::of_account(account.clone(), Path::new("/nonexistent")) };
    // What the store last heard from a source.
    let heard = account.join("repo/tmp/cache/summaries/source-x.sub");
    std::fs::create_dir_all(heard.parent().unwrap()).unwrap();
    std::fs::write(&heard, "x").unwrap();
    let commit = crate::flatpak::Build::read(&account.join("app/org.example.kept.Old").join(arch()).join("stable/active")).unwrap().commit;
    let object = account.join("repo/objects").join(&commit[..2]).join(format!("{}.commit", &commit[2..]));
    assert!(object.exists());
    let mut gone: Vec<String> = sweep(&apps).iter().map(|p| p.id.clone()).collect();
    gone.sort();
    assert_eq!(gone, ["org.example.kept.Old", KIT, "org.example.kept.Repacked", "org.example.kept.Same"].map(String::from).into_iter().collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>());
    for id in ["org.example.kept.Old", "org.example.kept.Same", "org.example.kept.Repacked"] {
        assert!(!has(&account, "app", id, "stable"), "{id}");
    }
    assert!(!has(&account, "runtime", KIT, "1"));
    for (kind, id, branch) in [("app", "org.example.kept.Newer", "stable"), ("app", "org.example.kept.Undated", "stable"), ("app", "org.example.kept.Branch", "beta"), ("app", "org.example.kept.OnlyHere", "stable"), ("app", "org.example.Theirs", "stable"), ("runtime", "org.example.Platform", "1")] {
        assert!(has(&account, kind, id, branch), "{id} stays");
    }
    assert!(std::fs::read_to_string(account.join("overrides/org.example.kept.Old")).unwrap().contains("/tmp"));
    assert_eq!(std::fs::read_to_string(account.join("apps/org.example.kept.Old/kept")).unwrap(), "mine\n");
    assert!(!object.exists(), "the removed build takes no room");
    assert!(heard.exists(), "what a source said stays");
    assert!(!account.join(crate::sweep::MARK).exists());
    assert!(sweep(&apps).is_empty(), "a second time there is nothing");
}

#[test]
fn a_platform_that_is_left_unused_stays() {
    let image = installation("image", &[("app", "org.example.kept.Old", "stable", JUNE, "y")]);
    // Out of support, so Flatpak would take it along with its last app.
    let account = installation("account", &[("runtime", "org.example.Platform", "1", MAY, "x"), ("app", "org.example.kept.Old", "stable", MAY, "x")]);
    sh(&account, "flatpak build-commit-from --end-of-life=gone --no-update-summary --force --src-repo=source --src-ref=runtime/org.example.Platform/$(flatpak --default-arch)/1 source runtime/org.example.Platform/$(flatpak --default-arch)/1\nflatpak build-update-repo source\nflatpak update --user -y --noninteractive --no-deps --no-related runtime/org.example.Platform\n# Not asked for by its name, as one that came with its app.\nflatpak pin --user --remove runtime/org.example.Platform/$(flatpak --default-arch)/1");
    let apps = Apps { account: account.clone(), image, reserved: kept_list(&account), ..Apps::of_account(account.clone(), Path::new("/nonexistent")) };
    assert_eq!(sweep(&apps).len(), 1);
    assert!(!has(&account, "app", "org.example.kept.Old", "stable"));
    assert!(has(&account, "runtime", "org.example.Platform", "1"));
}

#[test]
fn what_cannot_be_read_stays_and_the_mark_is_minded() {
    let image = installation("image", &[("app", "org.example.kept.Old", "stable", JUNE, "y")]);
    let account = installation("account", &[("app", "org.example.kept.Old", "stable", MAY, "x")]);
    let apps = Apps { account: account.clone(), image: image.clone(), reserved: kept_list(&account), ..Apps::of_account(account.clone(), Path::new("/nonexistent")) };
    // Without the list, or with an image whose record is broken, nothing goes.
    let no_list = Apps { reserved: account.join("none"), ..apps.clone() };
    assert!(sweep(&no_list).is_empty());
    let deploy = image.join("app/org.example.kept.Old").join(arch()).join("stable/active/deploy");
    let record = std::fs::read(&deploy).unwrap();
    std::fs::write(&deploy, "broken").unwrap();
    assert!(sweep(&apps).is_empty());
    assert!(has(&account, "app", "org.example.kept.Old", "stable"));
    std::fs::write(&deploy, record).unwrap();
    // A link in the mark's place is not followed, and nothing goes.
    let mark = account.join(crate::sweep::MARK);
    std::fs::write(account.join("other"), "kept").unwrap();
    std::os::unix::fs::symlink("other", &mark).unwrap();
    assert!(sweep(&apps).is_empty());
    assert!(has(&account, "app", "org.example.kept.Old", "stable"));
    assert_eq!(std::fs::read_to_string(account.join("other")).unwrap(), "kept");
    std::fs::remove_file(&mark).unwrap();
    assert_eq!(sweep(&apps).len(), 1);
    // As a run that was cut before the triggers leaves it: nothing to remove,
    // and the mark.
    let note = account.join("triggered");
    std::fs::remove_file(&note).unwrap();
    std::fs::write(&mark, "").unwrap();
    assert!(sweep(&apps).is_empty());
    assert!(note.exists(), "the triggers are run");
    assert!(!mark.exists());
}

// ---- the record of an installed app (records.rs, T770)

fn record_of(apps: &Apps, id: &str) -> Option<Record> {
    Record::read(&std::fs::read_to_string(apps.home.join("apps").join(id).join(records::FILE)).ok()?)
}

/// The editor, installed by both halves.
fn with_editor() -> (PathBuf, Apps) {
    let source = copied();
    let apps = account(&format!("{}/ok", serve(source.join("repo"))));
    let parts = pull(&apps, &asked(&apps, EDITOR)).unwrap();
    assert_eq!(halves::place(&apps, &apps.home, &parts), Ok(PLACED));
    (source, apps)
}

fn remove_editor(apps: &Apps) {
    assert_eq!(halves::remove(apps, &apps.home, EDITOR, &read(apps, EDITOR)), Ok(GONE));
}

fn by_hand(apps: &Apps, command: &str) {
    sh(&apps.account, &format!("flatpak {command}"));
}

/// The identifier in the record is the one that List says.
#[test]
fn an_install_writes_the_record() {
    let (_source, apps) = with_editor();
    let record = record_of(&apps, EDITOR).expect("a record");
    let [branch] = &record.branches[..] else { panic!("{record:?}") };
    assert_eq!((record.id.as_str(), record.name.as_deref(), record.state, record.removed), (EDITOR, Some("The Editor"), State::Installed, None));
    assert_eq!((branch.branch.as_str(), branch.source.as_str(), branch.installation.len()), ("stable", SOURCE, 32));
    let app = apps.list().unwrap().apps.remove(0);
    assert_eq!((app.installation, app.installed), (Ok(branch.installation.clone()), Ok(branch.installed)));
    // Nothing else is made in the app's folder.
    let folder = apps.home.join("apps").join(EDITOR);
    assert_eq!(std::fs::read_dir(folder).unwrap().count(), 1);
}

#[test]
fn an_update_keeps_the_identifier_and_a_reinstall_does_not() {
    let (source, apps) = with_editor();
    let first = record_of(&apps, EDITOR).unwrap().branches;
    publish(&source.join("repo"), "app org.example.Editor org.example.Platform 2");
    change(&apps, &Ask::Update { id: EDITOR.into(), installations: None });
    assert_eq!(record_of(&apps, EDITOR).unwrap().branches, first);
    // Removed and installed again at once, by the command: the records hear of
    // it at the next start.
    by_hand(&apps, &format!("uninstall --user -y --noninteractive {EDITOR}"));
    by_hand(&apps, &format!("install --user -y --noninteractive {SOURCE} {EDITOR}"));
    halves::record(&apps, &apps.home).unwrap();
    let again = record_of(&apps, EDITOR).unwrap().branches;
    assert_ne!(again[0].installation, first[0].installation);
    assert_eq!(read(&apps, EDITOR), ids(&[&again[0].installation]));
}

#[test]
fn a_removal_keeps_the_name_the_picture_and_the_data() {
    let (_source, apps) = with_editor();
    let installed = record_of(&apps, EDITOR).unwrap().branches;
    let folder = apps.home.join("apps").join(EDITOR);
    sh(&folder, "mkdir data config; echo d > data/d; echo c > config/c");
    let icons = apps.account.join(format!("app/{EDITOR}/{}/stable/active/export/share/icons/hicolor/128x128/apps", arch()));
    std::fs::create_dir_all(&icons).unwrap();
    std::fs::write(icons.join(format!("{EDITOR}.png")), b"picture").unwrap();
    remove_editor(&apps);
    let record = record_of(&apps, EDITOR).unwrap();
    assert_eq!((record.state, record.removed.is_some(), record.name.as_deref()), (State::Removed, true, Some("The Editor")));
    assert_eq!(record.branches, installed);
    assert_eq!(std::fs::read(folder.join("icon.png")).unwrap(), b"picture");
    assert_eq!(std::fs::read_to_string(folder.join("data/d")).unwrap() + &std::fs::read_to_string(folder.join("config/c")).unwrap(), "d\nc\n");
    let list = apps.list().unwrap();
    let [kept] = &list.kept[..] else { panic!("{:?}", list.kept) };
    assert_eq!((kept.id.as_str(), kept.name.as_deref(), kept.icon.as_deref()), (EDITOR, Ok("The Editor"), Ok(folder.join("icon.png").to_str().unwrap())));
    assert_eq!((kept.branches[0].installation.as_str(), kept.branches[0].source.as_str()), (installed[0].installation.as_str(), SOURCE));
    assert!(list.apps.is_empty());
    // Installed again: a new one, and no longer kept.
    let parts = pull(&apps, &asked(&apps, EDITOR)).unwrap();
    assert_eq!(halves::place(&apps, &apps.home, &parts), Ok(PLACED));
    let again = record_of(&apps, EDITOR).unwrap();
    assert_eq!((again.state, again.removed, again.icon), (State::Installed, None, None));
    assert_ne!(again.branches[0].installation, installed[0].installation);
    assert!(apps.list().unwrap().kept.is_empty());
}

#[test]
fn a_removal_that_was_cut_is_finished_from_the_record() {
    let (_source, apps) = with_editor();
    // As far as a removal gets before the program goes.
    records::removing(&apps, &apps.home, EDITOR, &apps.in_account().unwrap()).unwrap();
    assert_eq!(record_of(&apps, EDITOR).unwrap().state, State::Removed);
    assert!(installed(&apps).contains(EDITOR));
    assert_eq!(halves::record(&apps, &apps.home), Ok(Word::Recorded { is_removed: true }));
    assert!(installed(&apps).is_empty());
    assert_eq!(apps.list().unwrap().kept.len(), 1);
    assert_eq!(halves::record(&apps, &apps.home), Ok(Word::Recorded { is_removed: false }));
}

/// Its removal was made, and another install of it since: that one stays.
#[test]
fn an_install_after_a_removal_is_not_removed_again() {
    let (_source, apps) = with_editor();
    remove_editor(&apps);
    by_hand(&apps, &format!("install --user -y --noninteractive {SOURCE} {EDITOR}"));
    assert_eq!(halves::record(&apps, &apps.home), Ok(Word::Recorded { is_removed: false }));
    assert!(installed(&apps).contains(EDITOR));
    assert_eq!(record_of(&apps, EDITOR).unwrap().state, State::Installed);
}

#[test]
fn an_app_from_before_the_records_gets_one_once() {
    let (_source, apps) = with_editor();
    let folder = apps.home.join("apps").join(EDITOR);
    std::fs::remove_dir_all(&folder).unwrap();
    std::fs::remove_dir_all(apps.account.join(records::COPY_DIR)).unwrap();
    sh(&apps.home, &format!("mkdir -p apps/{EDITOR}/data; echo d > apps/{EDITOR}/data/d"));
    halves::record(&apps, &apps.home).unwrap();
    let first = std::fs::read_to_string(folder.join(records::FILE)).unwrap();
    assert_eq!(std::fs::read_to_string(folder.join("data/d")).unwrap(), "d\n");
    halves::record(&apps, &apps.home).unwrap();
    assert_eq!(std::fs::read_to_string(folder.join(records::FILE)).unwrap(), first);
    // The whole folder is deleted by the person: no record is made again.
    std::fs::remove_dir_all(&folder).unwrap();
    halves::record(&apps, &apps.home).unwrap();
    assert!(!folder.exists());
}

/// A branch that came after the person read the list: nothing is removed, and
/// the record says of both that they are installed.
#[test]
fn a_record_has_every_branch_and_a_removal_that_is_refused_leaves_it() {
    let (source, apps) = with_editor();
    let one = read(&apps, EDITOR);
    publish(&source.join("repo"), "app org.example.Editor org.example.Platform 3 beta");
    by_hand(&apps, &format!("install --user -y --noninteractive {SOURCE} {EDITOR}//beta"));
    assert_eq!(halves::remove(&apps, &apps.home, EDITOR, &one), Err((Reason::Changed, None)));
    assert_eq!(record_of(&apps, EDITOR).unwrap().state, State::Installed);
    halves::record(&apps, &apps.home).unwrap();
    assert_eq!(record_of(&apps, EDITOR).unwrap().branches.len(), 2);
    remove_editor(&apps);
    let kept = apps.list().unwrap().kept.remove(0);
    assert_eq!(kept.branches.len(), 2);
}

#[test]
fn an_app_of_the_system_has_no_record() {
    let (_source, mut apps) = with_editor();
    let image = fresh("image");
    sh(&image, &format!("cp -a {}/. .", apps.account.display()));
    apps.image = image;
    let _ = std::fs::remove_dir_all(apps.home.join("apps"));
    let _ = std::fs::remove_dir_all(apps.account.join(records::COPY_DIR));
    halves::record(&apps, &apps.home).unwrap();
    assert!(!apps.home.join("apps").join(EDITOR).exists());
}

/// What is written is read back, and a link in the folder's place is not
/// written through.
#[test]
fn a_record_is_text_that_reads_back() {
    let branch = records::Branch { branch: "stable".into(), source: "s".into(), installation: "i".into(), installed: 7, flatpak: "1-2".into() };
    let record = Record { id: "a.b.C".into(), name: Some("A \"name\"\nstate = x".into()), icon: Some("icon.png".into()), state: State::Removed, removed: Some(9), branches: vec![branch] };
    assert_eq!(Record::read(&record.write()), Some(record));
    for wrong in ["", "id = 1", "id = \"a.b.C\"\nstate = \"gone\"", "nonsense"] {
        assert_eq!(Record::read(wrong), None, "{wrong}");
    }
    let (_source, apps) = with_editor();
    let (folder, other) = (apps.home.join("apps").join(EDITOR), fresh("elsewhere"));
    std::fs::remove_dir_all(&folder).unwrap();
    std::os::unix::fs::symlink(&other, &folder).unwrap();
    std::fs::remove_dir_all(apps.account.join(records::COPY_DIR)).unwrap();
    halves::record(&apps, &apps.home).unwrap();
    assert_eq!(std::fs::read_dir(&other).unwrap().count(), 0);
}

/// The person deleted the folder, then removes the app: nothing of theirs is
/// there to keep, so no folder is made and none is said as kept.
#[test]
fn a_removal_makes_no_folder_that_the_person_deleted() {
    let (_source, apps) = with_editor();
    let folder = apps.home.join("apps").join(EDITOR);
    std::fs::remove_dir_all(&folder).unwrap();
    remove_editor(&apps);
    assert!(!folder.exists());
    assert!(apps.list().unwrap().kept.is_empty());
}

/// Uninstalled by the `flatpak` command: kept, and an install that the person
/// makes the same way afterwards is not taken away.
#[test]
fn an_app_uninstalled_without_the_service_is_kept() {
    let (_source, apps) = with_editor();
    let installed_as = record_of(&apps, EDITOR).unwrap().branches[0].installation.clone();
    by_hand(&apps, &format!("uninstall --user -y --noninteractive {EDITOR}"));
    halves::record(&apps, &apps.home).unwrap();
    let record = record_of(&apps, EDITOR).unwrap();
    assert_eq!((record.state, record.removed.is_some()), (State::Removed, true));
    let kept = apps.list().unwrap().kept.remove(0);
    assert_eq!((kept.id.as_str(), kept.branches[0].installation.as_str()), (EDITOR, installed_as.as_str()));
    by_hand(&apps, &format!("install --user -y --noninteractive {SOURCE} {EDITOR}"));
    assert_eq!(halves::record(&apps, &apps.home), Ok(Word::Recorded { is_removed: false }));
    assert!(installed(&apps).contains(EDITOR));
}

/// A restored account has its records and not yet its installation, nor the
/// copy that lies in it: nothing is said to be removed.
#[test]
fn a_record_without_its_installation_stays_installed() {
    let (_source, apps) = with_editor();
    by_hand(&apps, &format!("uninstall --user -y --noninteractive {EDITOR}"));
    std::fs::remove_dir_all(apps.account.join(records::COPY_DIR)).unwrap();
    halves::record(&apps, &apps.home).unwrap();
    assert_eq!(record_of(&apps, EDITOR).unwrap().state, State::Installed);
}

/// A record that cannot be written costs the copy nothing.
#[test]
fn a_record_that_cannot_be_written_keeps_its_identifier() {
    let (_source, apps) = with_editor();
    let before = records::copy(&apps.account).unwrap();
    let folder = apps.home.join("apps").join(EDITOR);
    std::fs::remove_dir_all(&folder).unwrap();
    std::os::unix::fs::symlink(fresh("elsewhere"), &folder).unwrap();
    halves::record(&apps, &apps.home).unwrap();
    assert_eq!(records::copy(&apps.account).unwrap(), before);
}

// ---- whether an app has data (data.rs)

fn data_of(home: &Path, id: &str) -> Has {
    data::of(home, id, data::LIMITS, Instant::now() + data::LIMITS.time)
}

#[test]
fn what_counts_as_an_apps_data() {
    let home = fresh("data");
    let at = home.join("apps/a.b.C");
    assert_eq!(data_of(&home, "a.b.C"), Has::NoFolder);
    // As an app's folder is after a start in which it saved nothing.
    sh(&home, "mkdir -p apps/a.b.C/{data,config,.local/state,sandbox,reserved,cache,tmp,home/apps,home/config,home/files}; cd apps/a.b.C; echo r > app.toml; echo i > icon.svg; echo c > cache/c; echo t > tmp/t; mkdir data/empty");
    assert_eq!(data_of(&home, "a.b.C"), Has::No);
    for file in ["data/d", "config/c", ".local/state/s", "home/notes", "home/apps/x", "home/config/x", "reserved/r", "data.set-aside", "home/files.set-aside/f"] {
        sh(&at, &format!("mkdir -p $(dirname {file}); echo x > {file}"));
        assert_eq!(data_of(&home, "a.b.C"), Has::Yes, "{file}");
        std::fs::remove_file(at.join(file)).unwrap();
    }
    // A folder of its own in its home counts, though empty.
    std::fs::remove_dir(at.join("home/files.set-aside")).unwrap();
    assert_eq!(data_of(&home, "a.b.C"), Has::No);
    std::fs::create_dir(at.join("home/Documents")).unwrap();
    assert_eq!(data_of(&home, "a.b.C"), Has::Yes);
}

/// A link is data itself, and what it leads to is never looked at.
#[test]
fn the_walk_follows_no_link() {
    let home = fresh("data-links");
    sh(&home, "mkdir -p apps elsewhere/data full; echo x > elsewhere/data/f; echo x > full/f");
    std::os::unix::fs::symlink(home.join("elsewhere"), home.join("apps/a.b.C")).unwrap();
    assert_eq!(data_of(&home, "a.b.C"), Has::NotKnown);
    sh(&home, "mkdir -p apps/a.b.D/data");
    std::os::unix::fs::symlink(home.join("full"), home.join("apps/a.b.D/home")).unwrap();
    // The link in the home's place: something that is there.
    assert_eq!(data_of(&home, "a.b.D"), Has::Yes);
}

#[test]
fn a_walk_that_reaches_its_end_or_cannot_read_says_not_known() {
    let home = fresh("data-limits");
    sh(&home, "mkdir -p apps/a.b.C/data/1/2/3");
    let limits = |entries, depth| data::Limits { entries, depth, ..data::LIMITS };
    let end = Instant::now() + Duration::from_secs(60);
    for (entries, depth, end, has) in [(100, 32, end, Has::No), (2, 32, end, Has::NotKnown), (100, 1, end, Has::NotKnown), (100, 32, Instant::now(), Has::NotKnown)] {
        assert_eq!(data::of(&home, "a.b.C", limits(entries, depth), end), has, "{entries} {depth}");
    }
    let closed = home.join("apps/a.b.C/data");
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o0)).unwrap();
    // Root reads it all the same.
    if std::fs::read_dir(&closed).is_err() {
        assert_eq!(data_of(&home, "a.b.C"), Has::NotKnown);
    }
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert!(data::of_all(&home, &["../a".to_string(), "..".to_string()].into()).is_empty());
}

/// A second half of the test's own, at the socket that `apps` asks.
fn second_half(apps: &mut Apps) {
    let socket = fresh("sockets").join("place");
    let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    apps.place = socket;
    let home = apps.home.clone();
    let other = account("none");
    std::thread::spawn(move || {
        for s in listener.incoming() {
            let _ = halves::answer(&mut s.unwrap(), &other, &home, Half::Place);
        }
    });
}

#[test]
fn list_and_read_say_whether_there_is_data() {
    let (_source, mut apps) = with_editor();
    let has = |apps: &Apps| apps.list().unwrap().apps.remove(0).has_data;
    // Nobody to ask.
    assert_eq!(has(&apps), "not-known");
    second_half(&mut apps);
    assert_eq!(has(&apps), "no");
    let folder = apps.home.join("apps").join(EDITOR);
    sh(&folder, "mkdir data; echo d > data/d");
    assert_eq!(has(&apps), "yes");
    let read = apps.read(EDITOR).unwrap();
    assert_eq!((read.app.map(|a| a.has_data), read.kept), (Some("yes"), None));
    remove_editor(&apps);
    let read = apps.read(EDITOR).unwrap();
    assert_eq!((read.app, read.kept.map(|k| k.has_data)), (None, Some("yes")));
    assert_eq!(apps.list().unwrap().kept[0].has_data, "yes");
    assert_eq!(apps.read("org.example.None"), Err(Reason::UnknownApp));
    // The person deletes the folder: gone, with no start of the service.
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(apps.list().unwrap().kept.is_empty());
    assert_eq!(apps.read(EDITOR), Err(Reason::UnknownApp));
}

/// More than `List` says are counted, not dropped without a word.
#[test]
fn kept_apps_beyond_the_most_are_counted() {
    let apps = account("none");
    let mut all = records::All::new();
    for n in 0..records::KEPT_MAX + 3 {
        let id = format!("org.example.N{n:03}");
        std::fs::create_dir_all(apps.home.join("apps").join(&id)).unwrap();
        all.insert(id.clone(), Record { id, name: None, icon: None, state: State::Removed, removed: Some(1), branches: vec![] });
    }
    let dir = apps.account.join(records::COPY_DIR);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("index.json"), serde_json::to_vec(&all).unwrap()).unwrap();
    let list = apps.list().unwrap();
    assert_eq!((list.kept.len(), list.kept_left_out), (records::KEPT_MAX, 3));
}

// ---- a reading that is not whole says so

fn copy_file(apps: &Apps) -> PathBuf {
    apps.account.join(records::COPY_DIR).join("index.json")
}

#[test]
fn read_says_how_whole_it_is() {
    let (_source, mut apps) = with_editor();
    let read = apps.read(EDITOR).unwrap();
    assert_eq!((read.image_apps, read.kept_apps), ("known", "known"));
    assert_eq!(read.open_mark, apps.list().unwrap().open_mark);
    // The system's apps cannot be read.
    let image = fresh("broken-image");
    std::fs::write(image.join("repo"), "x").unwrap();
    apps.image = image;
    assert_eq!(apps.read(EDITOR).unwrap().image_apps, "not-known");
    assert_eq!(apps.read("org.example.None"), Err(Reason::Failed));
}

#[test]
fn a_copy_that_is_wrong_or_cannot_be_read_is_not_empty() {
    let (_source, apps) = with_editor();
    remove_editor(&apps);
    let index = copy_file(&apps);
    let whole = std::fs::read(&index).unwrap();
    // A new account has none.
    std::fs::remove_file(&index).unwrap();
    assert_eq!(apps.list().unwrap().kept_apps, "known");
    assert_eq!(apps.read(EDITOR), Err(Reason::UnknownApp));
    for wrong in [&whole[..whole.len() / 2], b"[]", b""] {
        std::fs::write(&index, wrong).unwrap();
        assert_eq!(apps.list().unwrap().kept_apps, "not-known");
        assert_eq!(apps.read(EDITOR), Err(Reason::Failed));
    }
    let dir = index.parent().unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    std::fs::write(dir, "a file").unwrap();
    assert_eq!(records::copy(&apps.account), Err(records::Unread::Failed));
    assert_eq!(apps.list().unwrap().kept_apps, "not-known");
}

/// Made again from the records: the identifiers stay, and an app that was
/// uninstalled without the service is not lost.
#[test]
fn a_copy_that_is_wrong_is_made_again_from_the_records() {
    let (_source, apps) = with_editor();
    let before = records::copy(&apps.account).unwrap();
    std::fs::write(copy_file(&apps), "{cut").unwrap();
    halves::record(&apps, &apps.home).unwrap();
    assert_eq!(records::copy(&apps.account), Ok(before));
    by_hand(&apps, &format!("uninstall --user -y --noninteractive {EDITOR}"));
    std::fs::write(copy_file(&apps), "{cut").unwrap();
    halves::record(&apps, &apps.home).unwrap();
    assert_eq!(apps.list().unwrap().kept.len(), 1);
}

/// One that could not be read is not written over, and no record is made of
/// what is not known.
#[test]
fn a_copy_that_cannot_be_read_stops_the_records() {
    let (_source, apps) = with_editor();
    let folder = apps.home.join("apps").join(EDITOR);
    std::fs::remove_dir_all(&folder).unwrap();
    let dir = apps.account.join(records::COPY_DIR);
    std::fs::remove_dir_all(&dir).unwrap();
    std::fs::write(&dir, "a file").unwrap();
    halves::record(&apps, &apps.home).unwrap();
    assert!(!folder.exists());
    assert_eq!(std::fs::read_to_string(&dir).unwrap(), "a file");
}

/// Removed while it is open: the kept entry says so.
#[test]
fn a_kept_app_that_is_still_open_is_running() {
    const INSIDE: &str = "ROUGE_APPS_TEST_KEPT_OPEN";
    let name = "a_kept_app_that_is_still_open_is_running";
    if std::env::var_os(INSIDE).is_none() {
        return in_session(&fresh("runtime"), INSIDE, "1", name);
    }
    let session = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").unwrap());
    let (_source, apps) = with_editor();
    instance(&session, 1, "Editor", Some(std::process::id()));
    remove_editor(&apps);
    let running = || (apps.list().unwrap().kept[0].running, apps.read(EDITOR).unwrap().kept.unwrap().running);
    assert_eq!(running(), (true, true));
    std::fs::remove_dir_all(session.join(".flatpak/1")).unwrap();
    assert_eq!(running(), (false, false));
}

#[test]
fn the_walk_ends_at_two_thousand_entries() {
    let home = fresh("edge");
    let folder = home.join("apps").join(EDITOR);
    let empty = |from: usize, to: usize| (from..to).for_each(|n| std::fs::create_dir_all(folder.join(format!("f{n}"))).unwrap());
    let of = || data::of(&home, EDITOR, data::LIMITS, std::time::Instant::now() + data::LIMITS.time);
    empty(0, 1999);
    std::fs::write(folder.join("mine"), "x").unwrap();
    assert_eq!(of(), data::Has::Yes);
    std::fs::remove_file(folder.join("mine")).unwrap();
    empty(1999, 2000);
    assert_eq!(of(), data::Has::No);
    empty(2000, 2001);
    assert_eq!(of(), data::Has::NotKnown);
}

/// While the second half is at work it closes each call at once.
#[test]
fn a_second_half_at_work_holds_the_list_up_only_briefly() {
    let socket = fresh("busy").join("place");
    let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    std::thread::spawn(move || listener.incoming().for_each(drop));
    let begun = std::time::Instant::now();
    assert_eq!(data::ask(&socket, [EDITOR.to_string()].into()), Default::default());
    assert!(begun.elapsed() < std::time::Duration::from_millis(600), "{:?}", begun.elapsed());
}

/// A build of `org.example.Folders` with these `filesystems=`, offered by the
/// source of a fresh account on an image that asks about files.
fn with_folders(name: &str, filesystems: &str) -> Apps {
    let dir = fresh(name);
    sh(&dir, &format!("cp -a {} repo", base().join("repo").display()));
    // As the other apps of these tests are built, with more in its metadata.
    publish(
        &dir.join("repo"),
        &format!(
            r#"eval "$(declare -f app | sed 's#flatpak build-export#printf "[Context]\\nfilesystems=%s;\\n" "$FILES" >> "$1/metadata"; flatpak build-export#')"
FILES='{filesystems}' app org.example.Folders org.example.Platform 1"#
        ),
    );
    let apps = account(&format!("{}/ok", serve(dir.join("repo"))));
    std::fs::write(&apps.folders.ceiling, "flatpak-ceiling 1\nask files\n").unwrap();
    apps
}

fn folder(name: &str, level: FolderLevel) -> Folder {
    Folder { name: name.into(), level, missing: None }
}

// What Software shows before an install is the list that the first start asks.
#[test]
fn the_folders_that_an_install_would_ask_about() {
    use FolderLevel::{Read, Write};
    let look = |name: &str, filesystems: &str| {
        let apps = with_folders(name, filesystems);
        let look = apps.look("org.example.Folders", SOURCE).unwrap();
        (look.asks.unwrap(), look.folders)
    };
    let files = || vec!["files".to_string()];
    assert_eq!(
        look("folders-named", "~/files/Projects:ro;xdg-download;xdg-documents/Zoom:create;/media;~/Games"),
        (files(), Some(vec![folder("xdg-download", Write), folder("~/files/Projects", Read), folder("xdg-documents/Zoom", Write)])),
    );
    assert_eq!(look("folders-read", "home:ro"), (files(), Some(vec![folder("files", Read)])));
    // All of them: no list.
    assert_eq!(look("folders-all", "home;xdg-download"), (files(), None));
    // Eight of nine, the last by name left out, as at a start.
    let nine = ["a", "b", "c", "d", "e", "f", "g", "h", "i"].map(|n| format!("~/files/{n}")).join(";");
    let (asks, folders) = look("folders-nine", &nine);
    assert_eq!((asks, folders.unwrap().len()), (files(), 8));
    // Only what no yes gives: the start asks nothing of it.
    assert_eq!(look("folders-disk", "/media"), (vec![], None));
    assert_eq!(look("folders-disk-beside", "/media;xdg-download"), (files(), Some(vec![folder("xdg-download", Write)])));
    assert_eq!(look("folders-host", "host"), (files(), None));
}

// An image that asks about nothing names no folder in Look.
#[test]
fn no_folders_where_files_are_not_asked_about() {
    let apps = with_folders("folders-unasked", "xdg-download");
    std::fs::write(&apps.folders.ceiling, "flatpak-ceiling 1\n").unwrap();
    let look = apps.look("org.example.Folders", SOURCE).unwrap();
    assert_eq!((look.asks, look.folders), (Ok(vec![]), None));
}

// Settings says which are not there; what Software is told says nothing of it,
// and Look never looks. A home of its own, so in a process of its own.
#[test]
fn which_of_the_folders_are_not_there() {
    const HOME: &str = "ROUGE_APPS_TEST_HOME";
    if std::env::var_os(HOME).is_none() {
        let home = fresh("folders-home");
        for there in ["files/Downloads", "files/Elsewhere", "files/Music"] {
            std::fs::create_dir_all(home.join(there)).unwrap();
        }
        std::fs::write(home.join("files/Pictures"), "").unwrap();
        std::os::unix::fs::symlink("Elsewhere", home.join("files/Videos")).unwrap();
        let result = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::which_of_the_folders_are_not_there", "--nocapture"])
            .env("HOME", &home)
            .env(HOME, &home)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&result.stdout).into_owned() + &String::from_utf8_lossy(&result.stderr);
        assert!(result.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    use FolderLevel::Write;
    let apps = with_folders("folders-missing", "xdg-documents;xdg-download;xdg-pictures;xdg-music;xdg-videos");
    let id = "org.example.Folders";
    let shown = |missing: &[&str]| {
        Some(["documents", "download", "pictures", "music", "videos"]
            .map(|n| Folder { missing: missing.contains(&n).then_some(true), ..folder(&format!("xdg-{n}"), Write) })
            .to_vec())
    };
    assert_eq!(apps.look(id, SOURCE).unwrap().folders, shown(&[]));
    install(&apps, id);
    // Not there, a file in its place, a link in its place.
    assert_eq!(apps.access(id, false).unwrap().folders, shown(&["documents", "pictures", "videos"]));
    assert_eq!(apps.access(id, true).unwrap().folders, shown(&[]));
    // No folder of the person's, or something else in its place: none is there.
    let all = shown(&["documents", "download", "pictures", "music", "videos"]);
    let user = PathBuf::from(std::env::var_os("HOME").unwrap()).join("files");
    std::fs::remove_dir_all(&user).unwrap();
    assert_eq!(apps.access(id, false).unwrap().folders, all);
    std::fs::write(&user, "").unwrap();
    assert_eq!(apps.access(id, false).unwrap().folders, all);
    std::fs::remove_file(&user).unwrap();
    std::os::unix::fs::symlink(".", &user).unwrap();
    assert_eq!(apps.access(id, false).unwrap().folders, all);
}

// Access says what a start gives: the person's overrides count, by their
// words. Only where the image's rules are, as for all of `access`.
#[test]
fn access_has_what_the_overrides_leave() {
    const HOME: &str = "ROUGE_APPS_TEST_OVERRIDES";
    if std::env::var_os(HOME).is_none() {
        let home = fresh("overrides-home");
        std::fs::create_dir_all(home.join("flatpak/overrides")).unwrap();
        std::fs::write(home.join("flatpak/overrides/global"), "[Context]\nfilesystems=~/files;\n").unwrap();
        std::fs::write(home.join("flatpak/overrides/org.example.Folders"), "[Context]\nfilesystems=!xdg-download;xdg-documents:ro;\n").unwrap();
        let result = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "tests::access_has_what_the_overrides_leave", "--nocapture"])
            .env("HOME", &home)
            .env("FLATPAK_USER_DIR", home.join("flatpak"))
            .env(HOME, &home)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&result.stdout).into_owned() + &String::from_utf8_lossy(&result.stderr);
        assert!(result.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    let apps = with_folders("folders-overrides", "xdg-documents;xdg-download");
    let id = "org.example.Folders";
    install(&apps, id);
    // The override is all that stands between what was said yes to and this.
    let words = vec!["folder:rw:xdg-documents".to_string(), "folder:rw:xdg-download".to_string()];
    let metadata = std::fs::read(apps.account.join("app").join(id).join("current/active/metadata")).unwrap();
    let (_, _, permissions) = crate::rules::ask_both(&apps.rules, id, metadata, words, false);
    if !Path::new("/usr/share/rouge/flatpak/ceiling").exists() {
        assert_eq!(permissions.err(), Some("rules-not-readable"));
        return;
    }
    let permissions = permissions.unwrap();
    let folders: Vec<_> = permissions.gets.iter().filter(|g| g.what.name.starts_with("~/files/")).map(|g| (g.what.name.as_str(), g.what.level.as_deref())).collect();
    // Documents is not there in this home: it is said by the words all the same.
    assert_eq!(folders, [("~/files/Documents", Some("read"))], "{permissions:?}");
    assert!(permissions.refused.iter().any(|r| r.what.name == "xdg-download"), "{permissions:?}");
}

// The most that is kept of an app, in the longest words, beside the most that
// is read of what it says of itself.
#[test]
fn the_longest_answers_reach_access() {
    let a = Asked::new();
    let words: Vec<String> = (0..rouge_peer::folder::KEPT_MAX)
        .map(|n| {
            let name = format!("~/files/{n:02}");
            format!("folder:rw:{name}{}", "\u{1f600}".repeat(rouge_peer::folder::NAME_MAX - name.len()))
        })
        .collect();
    assert!(words.iter().all(|w| rouge_peer::folder::parse(w).is_some()));
    let file = a.apps.account.join("app").join(EDITOR).join("current/active/metadata");
    let mut text = std::fs::read_to_string(&file).unwrap();
    text.push('#');
    text.push_str(&"\u{1}".repeat(crate::permissions::METADATA_MAX - text.len() - 1));
    text.push('\n');
    std::fs::remove_file(&file).unwrap();
    std::fs::write(&file, &text[..crate::permissions::METADATA_MAX]).unwrap();
    a.says(&words.iter().map(String::as_str).collect::<Vec<_>>(), Some(a.install()));
    let access = a.apps.access(EDITOR, false).unwrap();
    assert_eq!((access.first_start, access.asks), (Ok(false), Ok(vec![])));
}
