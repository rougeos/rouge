//! The service against a source made here: a signed repository, served over
//! HTTP by this process, which can also answer badly or not at all. Needs
//! the `flatpak`, `ostree` and `gpg` commands, and no network.

use crate::apps::Apps;
use crate::flatpak::arch;
use crate::refresh::Refreshes;
use crate::sources::Folders;
use crate::wire::{Can, LookAnswer, Place, Reason, Step};
use crate::worker::{Limits, Worker};
use crate::Service;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

const SOURCE: &str = "shop";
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
    let out = Command::new("bash")
        .args(["-euc", script])
        .current_dir(dir)
        .env("HOME", root())
        .env("GNUPGHOME", root().join("gnupg"))
        .env("FLATPAK_SYSTEM_DIR", root().join("none"))
        .env("FLATPAK_USER_DIR", dir)
        .env("ARCH", arch())
        .env("BASE", root().join("base"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{script}\n{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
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
for k in good other; do gpg --batch --quiet --passphrase '' --quick-gen-key "$k" rsa2048 sign never; gpg --batch --export "$k" > "$k.gpg"; done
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

/// Publishes in `repo` whatever `script` exports there.
fn publish(repo: &Path, script: &str) {
    let key = r#"$(gpg --list-keys --with-colons good | sed -n 's/^fpr:*\([^:]*\):$/\1/p')"#;
    let dir = repo.parent().unwrap();
    sh(dir, &format!("source \"$BASE/app.sh\"\n{script}\nflatpak build-update-repo --gpg-sign=\"{key}\" repo"));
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
    let folders = Folders { ours: dir.join("ours"), others: dir.join("others") };
    std::fs::create_dir(&folders.others).unwrap();
    std::fs::write(folders.others.join(format!("{SOURCE}.flatpakrepo")), "[Flatpak Repo]\nTitle=The Shop\n").unwrap();
    let rules = rules(&dir);
    Apps { account: dir, image: root().join("none"), folders, rules, helper: built("rouge-apps-names") }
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
    std::fs::write(&every, "[Context]\nfilesystems=~/user;\n").unwrap();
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
    assert_eq!(unread.access(EDITOR).err(), Some(Reason::Failed));

    install(&apps, EDITOR);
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
    let access = apps.access(EDITOR).unwrap();
    assert_eq!((access.place, access.source.as_str(), access.commit, access.access.err()), (Place::Account, SOURCE, look.commit, (!has_rules).then_some("rules-not-readable")));
    assert_eq!(apps.access("org.example.Lost").err(), Some(Reason::UnknownApp));

    // A new build is seen once the source is asked again.
    publish(&dir.join("repo"), "app org.example.Editor org.example.Platform 2");
    assert_eq!(apps.list().unwrap().apps[0].update, Ok(false));
    assert_eq!(refresh(&apps), Ok(true));
    assert_eq!(apps.list().unwrap().apps[0].update, Ok(true));

    // The image carries it too: another build may be older.
    let with_image = Apps { image: apps.account.clone(), account: account("http://127.0.0.1:1/ok").account, ..apps.clone() };
    let list = with_image.list().unwrap();
    assert_eq!((list.apps[0].place, list.apps[0].in_image, &list.apps[0].update), (Place::Image, true, &Err("never-asked")));
    assert_eq!(list.shared_disk, Ok(0), "the image's own runtime is not the account's");
    assert_eq!(with_image.look(EDITOR, SOURCE).err(), Some(Reason::InImage));
    assert_eq!(with_image.access(EDITOR).map(|a| a.place), Ok(Place::Image));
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
        assert_eq!(without.access(EDITOR).map(|a| a.place), Ok(Place::Account));
        assert_eq!(without.access("org.example.Lost").err(), Some(other));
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
    let access = apps.access(EDITOR).unwrap();
    assert_eq!((access.branch, access.commit), ("stable".into(), stable.3));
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
    std::thread::spawn(move || service.answer(&mut theirs));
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

/// Its limits in milliseconds: a call's, and a refresh's without a word.
fn service(apps: Apps, one: u64, silence: u64) -> Arc<Service> {
    let limits = |silence, total| Limits { silence: Duration::from_millis(silence), total: Duration::from_millis(total) };
    let worker = Worker { program: built("rouge-apps"), apps, one: limits(one, one), refresh: limits(silence, 60_000) };
    Arc::new(Service { worker: Arc::new(worker), refreshes: Arc::new(Refreshes::default()), uid: 0, repeat: Duration::from_millis(200) })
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

// The process that fetches is killed in the middle of a new catalogue. The
// old one is whole, List answers from it, and the next refresh ends well.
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
    let answers = call(&service(apps.clone(), 1500, 1500), REFRESH);
    let half = std::fs::read_to_string(dir.join("half")).unwrap();
    assert!(half.starts_with("objects/"), "{half}");
    assert!(answers.last().unwrap().0["error"].is_string(), "{answers:?}");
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
    assert_eq!(one(r#"{"method":"com.rougeos.Apps.Install"}"#)["error"], "org.varlink.service.MethodNotFound");
    assert_eq!(one(r#"{"method":"org.example.Other.List"}"#), json!({"error": "org.varlink.service.InterfaceNotFound", "parameters": {"interface": "org.example.Other"}}));
    // By its first name, a call and a refresh: the errors come under it.
    assert_eq!(one(r#"{"method":"io.rouge.Apps.Access","parameters":{"id":"org.example.Editor"}}"#)["error"], "io.rouge.Apps.UnknownApp");
    assert_eq!(one(&REFRESH.replace("com.rougeos", "io.rouge").replace("shop", "none"))["error"], "io.rouge.Apps.UnknownSource");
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
        let serving = std::thread::spawn(move || mine.answer(&mut theirs));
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
