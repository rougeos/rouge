//! The reader of desktop entries and default lists over files made to harm it (crate::entries):
//! whatever they hold, it ends in time, holds little, and gives only what is of its form. A binary
//! of its own, because it counts what is allocated.

use std::alloc::{GlobalAlloc, Layout, System};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

use kit_core::entries::*;

/// The system's allocator, with what is held now and the most there was.
struct Counted;
static HELD: AtomicUsize = AtomicUsize::new(0);
static MOST: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call goes to the system's allocator as it came.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        MOST.fetch_max(HELD.fetch_add(l.size(), Relaxed) + l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        HELD.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static ALLOCATOR: Counted = Counted;

/// One test at a time: what is allocated is counted for the whole process.
static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn alone() -> std::sync::MutexGuard<'static, ()> {
    ALONE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Runs `f`; what it gave, how long it took, and the most it held at once.
fn measured<T>(f: impl FnOnce() -> T) -> (T, Duration, usize) {
    let before = HELD.load(Relaxed);
    MOST.store(before, Relaxed);
    let began = Instant::now();
    let out = f();
    (out, began.elapsed(), MOST.load(Relaxed).saturating_sub(before))
}

/// The bounds for one file of the most bytes allowed, in the tests' own unoptimized build.
/// Measured on the build machine: see the lines this test prints.
const ONE_FILE: Duration = Duration::from_secs(2);
const ONE_FILE_HOLDS: usize = 64 * 1024 * 1024;

fn check(what: &str, bytes: &[u8]) {
    let locale = Locale::new("fr_CA.UTF-8");
    let ((parsed, list), took, held) = measured(|| (parse_entry("org.example.App", Path::new("/a"), false, bytes, &locale), Defaults::parse(bytes)));
    if bytes.len() > 1000 {
        println!("hostile {what}: {} bytes in {} us, {} KB held", bytes.len(), took.as_micros(), held / 1024);
    }
    assert!(took < ONE_FILE, "{what}: {took:?}");
    assert!(held < ONE_FILE_HOLDS, "{what}: {held} bytes held");
    drop(list);
    let Parsed::App(e) = parsed else { return };
    assert!(!e.name.is_empty() && e.name.chars().count() <= MAX_NAME_CHARS && !e.name.chars().any(char::is_control), "{what}: {:?}", e.name);
    assert!(e.kinds.len() <= MAX_KINDS && e.kinds.iter().all(|k| k.contains('/') && !k.contains('*')), "{what}");
    // A file's name reaches the program whole, in one argument, as one of its two forms, alone or as
    // the end of an option, or the command line is refused.
    let path = b"/tmp/$(x) \"'`;\\ %f\n\xff";
    let (command, took, _) = measured(|| e.command(&[path]));
    assert!(took < ONE_FILE, "{what}: {took:?} for its command line");
    if let Ok(args) = command {
        assert!(args.len() <= MAX_ARGS && args.iter().all(|a| a.len() <= MAX_ARG_BYTES), "{what}");
        let uri = file_uri(path).into_bytes();
        let holds = |a: &Vec<u8>, p: &[u8]| a.windows(p.len()).any(|w| w == p);
        let with_it: Vec<_> = args.iter().filter(|a| holds(a, path) || holds(a, &uri)).collect();
        let is_whole = |a: &Vec<u8>| [path.as_slice(), &uri].iter().any(|p| a == p || (a[0] == b'-' && a.ends_with(p)));
        assert!(matches!(with_it[..], [a] if is_whole(a)), "{what}: {args:?}");
    }
}

fn filled(start: &str, with: &str, end: &str) -> Vec<u8> {
    let room = MAX_FILE_BYTES as usize - start.len() - end.len();
    [start.as_bytes(), with.repeat(room / with.len()).as_bytes(), end.as_bytes()].concat()
}

#[test]
fn files_of_every_bad_shape_are_read_within_their_bounds() {
    let _alone = alone();
    const HEAD: &str = "[Desktop Entry]\nType=Application\nName=A\n";
    for (what, bytes) in [
        ("nothing but blanks", filled("", " ", "")),
        ("no line end", filled("", "a", "")),
        ("one long line", filled("[Desktop Entry]\nType=Application\nExec=", "a", " %f")),
        ("a long name", filled("[Desktop Entry]\nType=Application\nName=", "\u{202e}x", "")),
        ("NULs", vec![0; MAX_FILE_BYTES as usize]),
        ("not text", vec![0xff; MAX_FILE_BYTES as usize]),
        ("line ends", filled(HEAD, "\n", "")),
        ("as many keys as fit", filled(HEAD, "a=\n", "")),
        ("as many names as fit", filled(HEAD, "Name[fr]=b\n", "")),
        ("groups", filled(HEAD, "[a]\n", "")),
        ("its own group again and again", filled(HEAD, "[Desktop Entry]\n", "")),
        ("kinds", filled(&format!("{HEAD}MimeType="), "a/b;", "")),
        ("the same kinds twice", filled(HEAD, "MimeType=a/b;c/d;\n", "")),
        ("separators", filled(&format!("{HEAD}MimeType="), ";", "")),
        ("escapes", filled(&format!("{HEAD}Exec="), "\\", "")),
        ("words", filled(&format!("{HEAD}Exec="), "a ", "%f")),
        ("quotes", filled(&format!("{HEAD}Exec="), "\"\"", " %f")),
        ("open quotes", filled(&format!("{HEAD}Exec="), "'\"", "")),
        ("codes", filled(&format!("{HEAD}Exec=a "), "%f", "")),
        ("the name as a code", filled(&format!("{HEAD}Exec=a "), "%c", " %f")),
        ("the entry's path as a code", filled(&format!("{HEAD}Exec=a "), "%k", " %f")),
        ("codes of nothing", filled(&format!("{HEAD}Exec=a "), "%d ", " %f")),
        ("defaults", filled("[Default Applications]\n", "a/b=a.desktop;b.desktop\n", "")),
        ("one long default", filled("[Default Applications]\na/b=", "a.desktop;", "")),
    ] {
        check(what, &bytes);
    }
}

/// Entries put together from the pieces that mean something, in every order chance gives.
#[test]
fn entries_of_pieces_in_any_order_keep_every_promise() {
    let _alone = alone();
    const PIECES: &[&str] = &[
        "[Desktop Entry]", "[", "]", "\n", "\n", "\n", "=", ";", "Type=Application", "Name=", "Name[fr]=", "Name[", "Hidden=", "true", "MimeType=", "image/png", "image/*", "*/*", "/", "Exec=", "Exec=view ",
        "%f", "%F", "%u", "%U", "-o%f", "'sh -c '", "%i", "%c", "%k", "%%", "%", "%d", "%x", "\"", "'", "\\", "\\\\", "\\s", "\\n", " ", " ", "\t", "\r", "a", "é", "\u{202e}", "\0", "#", "$(x)", "`", "@@", "Icon=i", "Terminal=true",
        "DBusActivatable=true", "X-Flatpak=a", "[Default Applications]", "a.desktop",
    ];
    // Always the same run (xorshift).
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    for i in 0..60_000 {
        let mut bytes = if next(4) == 0 { Vec::new() } else { b"[Desktop Entry]\nType=Application\n".to_vec() };
        if next(2) == 0 {
            bytes.extend(b"Exec=view ");
        }
        for _ in 0..next(24) {
            bytes.extend(PIECES[next(PIECES.len())].as_bytes());
            if next(40) == 0 {
                bytes.push(next(256) as u8);
            }
        }
        check(&format!("run {i}: {}", bytes.escape_ascii()), &bytes);
    }
}

struct Temp(PathBuf);

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn temp(name: &str) -> Temp {
    let t = Temp(std::env::temp_dir().join(format!("kit-entries-{}-{name}", std::process::id())));
    let _ = std::fs::remove_dir_all(&t.0);
    std::fs::create_dir_all(t.0.join("image")).unwrap();
    std::fs::create_dir_all(t.0.join("home")).unwrap();
    t
}

/// No file in `home` is of an app that is counted, so what bounds a reading is seen by itself.
fn folders(t: &Temp) -> [Folder; 2] {
    [Folder { path: t.0.join("home"), of: Owner::Apps }, Folder { path: t.0.join("image"), of: Owner::Image }]
}

fn ids(t: &Temp) -> Vec<String> {
    let mut ids: Vec<_> = read_installed(&folders(t), &Locale::default()).into_iter().map(|e| e.id).collect();
    ids.sort();
    ids
}

const GOOD: &str = "[Desktop Entry]\nType=Application\nName=Good\nExec=view %f\nMimeType=image/png;\n";

#[cfg(target_os = "linux")]
#[test]
fn folders_of_every_bad_shape_are_read_within_their_bounds() {
    let _alone = alone();
    use std::os::unix::fs::symlink;
    let t = temp("shapes");
    let home = t.0.join("home");
    let put = |p: &str, bytes: &[u8]| {
        let p = home.join(p);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, bytes).unwrap();
    };
    put("good.desktop", GOOD.as_bytes());
    put("a/b/deep.desktop", GOOD.as_bytes());
    put("1/2/3/4/5/too-deep.desktop", GOOD.as_bytes());
    put("too-long.desktop", &[GOOD.as_bytes(), &vec![b'\n'; MAX_FILE_BYTES as usize]].concat());
    put(".desktop", GOOD.as_bytes());
    put("good.desktop.bak", GOOD.as_bytes());
    std::fs::create_dir(home.join("folder.desktop")).unwrap();
    symlink(&home, home.join("loop")).unwrap();
    symlink("loop.desktop", home.join("loop.desktop")).unwrap();
    symlink("/dev/zero", home.join("zero.desktop")).unwrap();
    symlink("/dev/tty", home.join("tty.desktop")).unwrap();
    symlink("nowhere", home.join("nowhere.desktop")).unwrap();
    symlink(home.join("good.desktop"), home.join("linked.desktop")).unwrap();
    assert!(std::process::Command::new("mkfifo").arg(home.join("pipe.desktop")).status().unwrap().success());
    let (found, took, _) = measured(|| ids(&t));
    assert_eq!(found, ["a-b-deep", "good", "linked"]);
    assert!(took < Duration::from_secs(1), "{took:?}");
}

/// A file that grows as fast as it is read: read to the bound at most, whole or left out.
#[test]
fn a_file_that_grows_while_it_is_read_is_read_to_the_bound() {
    let _alone = alone();
    use std::io::Write;
    let t = temp("grows");
    let file = t.0.join("home/grows.desktop");
    std::fs::write(&file, GOOD).unwrap();
    let is_over = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| {
        s.spawn(|| {
            let mut f = std::fs::File::options().append(true).open(&file).unwrap();
            let more = [b'\n'; 4096];
            while !is_over.load(Relaxed) && f.metadata().unwrap().len() < 64 << 20 {
                f.write_all(&more).unwrap();
            }
        });
        for _ in 0..200 {
            let (found, took, held) = measured(|| ids(&t));
            assert!(found.is_empty() || found == ["grows"]);
            assert!(took < ONE_FILE && held < ONE_FILE_HOLDS, "{took:?} {held}");
        }
        is_over.store(true, Relaxed);
    });
}

/// More files than are looked at, in the person's folder: the image's apps are all there.
#[test]
fn a_flood_of_files_keeps_no_app_of_the_image_out() {
    let _alone = alone();
    let t = temp("flood");
    for i in 0..20 {
        std::fs::write(t.0.join(format!("image/ours{i}.desktop")), GOOD).unwrap();
    }
    for i in 0..MAX_FILES + 100 {
        std::fs::write(t.0.join(format!("home/a{i}.desktop")), GOOD).unwrap();
    }
    let (found, took, held) = measured(|| read_installed(&folders(&t), &Locale::default()));
    println!("hostile flood: {} entries in {} ms, {} KB held", found.len(), took.as_millis(), held / 1024);
    assert_eq!(found.iter().filter(|e| e.is_image).count(), 20);
    assert_eq!(found.len(), MAX_FILES, "every name looked at was an entry");
    assert!(took < Duration::from_secs(10) && held < 256 * 1024 * 1024, "{took:?} {held}");
}

/// Files that hold together more than is read: the same.
#[test]
fn a_flood_of_bytes_is_read_to_its_bound() {
    let _alone = alone();
    let t = temp("bytes");
    std::fs::write(t.0.join("image/ours.desktop"), GOOD).unwrap();
    let big = filled(GOOD, "x=aaaaaaaaaaaaaaaaaaaaaaaaaaa\n", "");
    let most = (MAX_TOTAL_BYTES / MAX_FILE_BYTES) as usize;
    for i in 0..most + 20 {
        std::fs::write(t.0.join(format!("home/a{i}.desktop")), &big).unwrap();
    }
    let (found, took, held) = measured(|| read_installed(&folders(&t), &Locale::default()));
    println!("hostile bytes: {} entries in {} ms, {} KB held", found.len(), took.as_millis(), held / 1024);
    assert!(found.iter().any(|e| e.id == "ours") && found.len() <= most + 2, "{}", found.len());
    assert!(took < Duration::from_secs(20) && held < ONE_FILE_HOLDS, "{took:?} {held}");
}

/// An installed app's entry `name`, as Flatpak leaves it: a link into the app's folder.
#[cfg(unix)]
fn install(t: &Temp, app: &str, name: &str, text: &[u8]) {
    let own = format!("app/{app}/current/active/export/share/applications");
    std::fs::create_dir_all(t.0.join(&own)).unwrap();
    std::fs::create_dir_all(t.0.join("exports/share/applications")).unwrap();
    std::fs::write(t.0.join(&own).join(name), text).unwrap();
    std::os::unix::fs::symlink(Path::new("../../..").join(&own).join(name), t.0.join("exports/share/applications").join(name)).unwrap();
}

/// What each installed app has: how many entries, and kinds in all of them.
#[cfg(unix)]
fn shares(t: &Temp) -> std::collections::BTreeMap<String, (usize, usize)> {
    let folders = [Folder { path: t.0.join("exports/share/applications"), of: Owner::Apps }];
    let (found, took, held) = measured(|| read_installed(&folders, &Locale::default()));
    println!("hostile app: {} entries in {} ms, {} KB held", found.len(), took.as_millis(), held / 1024);
    assert!(took < Duration::from_secs(5), "{took:?}");
    let mut all = std::collections::BTreeMap::new();
    for e in found {
        let app = e.id.split('-').next().unwrap().to_string();
        let share: &mut (usize, usize) = all.entry(app).or_default();
        *share = (share.0 + 1, share.1 + e.kinds.len());
    }
    all
}

/// An app that brings more entries than are looked at, each with every kind it may have; one with more bytes than
/// are read; and one that shares their names. The apps around them, by name, lose nothing.
#[cfg(unix)]
#[test]
fn an_app_that_brings_thousands_of_entries_takes_no_other_apps_place() {
    let _alone = alone();
    let t = temp("app");
    let kinds = |n: usize| format!("[Desktop Entry]\nType=Application\nExec=view %f\nMimeType={}\n", (0..n).map(|k| format!("a/k{k};")).collect::<String>());
    for app in ["org.a.First", "org.m.Flood.More", "org.z.Last"] {
        for i in 0..10 {
            install(&t, app, &format!("{app}-{i}.desktop"), kinds(50).as_bytes());
        }
    }
    let every = kinds(MAX_KINDS / 2 + 1);
    for i in 0..MAX_FILES + 100 {
        install(&t, "org.m.Flood", &format!("org.m.Flood-{i:05}.desktop"), every.as_bytes());
    }
    let big = filled(&kinds(1), "x=aaaaaaaaaaaaaaaaaaaaaaaaaaa\n", "");
    for i in 0..(MAX_TOTAL_BYTES / MAX_FILE_BYTES) as usize + 20 {
        install(&t, "org.n.Big", &format!("org.n.Big-{i:05}.desktop"), &big);
    }
    let all = shares(&t);
    for app in ["org.a.First", "org.m.Flood.More", "org.z.Last"] {
        assert_eq!(all[app], (10, 500), "{app}");
    }
    assert_eq!(all["org.m.Flood"], (AN_APP.entries, AN_APP.kinds));
    assert!((1..=(AN_APP.bytes / big.len() as u64) as usize).contains(&all["org.n.Big"].0), "{:?}", all["org.n.Big"]);
}

/// More apps than a person has, each with more than most bring: all of it is there.
#[cfg(unix)]
#[test]
fn two_hundred_large_apps_lose_nothing() {
    let _alone = alone();
    let t = temp("large");
    let kinds: String = (0..100).map(|k| format!("a/k{k};")).collect();
    for app in 0..200 {
        for i in 0..8 {
            install(&t, &format!("org.a.App{app}"), &format!("org.a.App{app}-{i}.desktop"), format!("[Desktop Entry]\nType=Application\nExec=view %f\nMimeType={kinds}\n").as_bytes());
        }
    }
    let all = shares(&t);
    assert!(all.len() == 200 && all.values().all(|share| *share == (8, 800)), "{all:?}");
}

/// The person's own folder is one app's, and what is kept of it is the first by name, however it is listed.
#[test]
fn the_persons_folder_keeps_its_first_entries_by_name() {
    let _alone = alone();
    let t = temp("person");
    for i in (0..THE_PERSON.entries + 50).rev() {
        std::fs::write(t.0.join(format!("home/a{i:04}.desktop")), GOOD).unwrap();
    }
    let found = read_installed(&[Folder { path: t.0.join("home"), of: Owner::Person }], &Locale::default());
    let first: Vec<String> = (0..THE_PERSON.entries).map(|i| format!("a{i:04}")).collect();
    assert_eq!(found.into_iter().map(|e| e.id).collect::<Vec<_>>(), first);
}

/// Files that say they are empty and are not, each read to its bound and left out: they are counted
/// too, so that reading ends, and the image's app is there.
#[cfg(target_os = "linux")]
#[test]
fn what_is_read_and_left_out_is_counted() {
    let _alone = alone();
    // The kernel's list of its symbols, a few megabytes made as they are read.
    let endless = Path::new("/proc/kallsyms");
    if std::fs::read(endless).map_or(0, |b| b.len() as u64) <= MAX_FILE_BYTES {
        println!("hostile left out: not checked, this kernel's {} is short", endless.display());
        return;
    }
    let t = temp("left-out");
    std::fs::write(t.0.join("image/ours.desktop"), GOOD).unwrap();
    for i in 0..2 * MAX_TOTAL_BYTES / MAX_FILE_BYTES {
        std::os::unix::fs::symlink(endless, t.0.join(format!("home/a{i}.desktop"))).unwrap();
    }
    // Read after the person's folder: never reached.
    let last = t.0.join("last");
    std::fs::create_dir(&last).unwrap();
    std::fs::write(last.join("last.desktop"), GOOD).unwrap();
    let all = [folders(&t).to_vec(), vec![Folder { path: last, of: Owner::Apps }]].concat();
    let (found, took, held) = measured(|| read_installed(&all, &Locale::default()));
    println!("hostile left out: {} entries in {} ms, {} KB held", found.len(), took.as_millis(), held / 1024);
    assert_eq!(found.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["ours"]);
    assert!(took < Duration::from_secs(20) && held < ONE_FILE_HOLDS, "{took:?} {held}");
}

/// What a person's folders cost: 500 entries of a common size.
#[test]
fn five_hundred_entries() {
    let _alone = alone();
    let t = temp("common");
    let common = format!("{GOOD}{}", (0..60).map(|i| format!("Comment[l{i}]=A program that shows pictures, in one more language\n")).collect::<String>());
    for i in 0..500 {
        std::fs::write(t.0.join(format!("home/a{i}.desktop")), &common).unwrap();
    }
    let (found, took, held) = measured(|| read_installed(&folders(&t), &Locale::default()));
    println!("common: {} entries of {} bytes in {} us, {} KB held", found.len(), common.len(), took.as_micros(), held / 1024);
    assert_eq!(found.len(), 500);
}
