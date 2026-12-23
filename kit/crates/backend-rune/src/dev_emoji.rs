//! Dev-only trial (T131), on its branch only: not to land as it is. Emoji fonts to compare while
//! the owner chooses the system's: `KIT_DEV_EMOJI_FONTS` lists them as `label=path` pairs
//! separated by `:`. Each file is registered under a family of its own, renamed in memory
//! (`Kit Dev Emoji <label>`), since the builds compared all call themselves "Noto Color Emoji"
//! and would replace each other; the first is the emoji family from the first frame, and
//! `choose` (the canvas's dev call) switches it while the window is open (`Tx::set_emoji_family`, which re-shapes). A pair `label=@Family`
//! names a family the system already has (found through fontconfig on Linux) instead of a file.
//! Without the variable nothing here does anything.

use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use rune::Tx;
use serde_json::{Value, json};

/// One font of the list: its label, the family it was registered as, or why it was not.
struct Given {
    label: String,
    family: Option<String>,
    bytes: u64,
    reason: Option<String>,
}

static GIVEN: Mutex<Vec<Given>> = Mutex::new(Vec::new());
/// The label of the emoji family in use.
static CHOSEN: Mutex<Option<String>> = Mutex::new(None);

/// The trial's measurements: with `KIT_DEV_EMOJI_TRACE=<file>`, one line a step appended there,
/// each with the milliseconds since `register` began and the process's memory (Linux: `Pss` and
/// `Rss` from /proc/self/smaps_rollup; macOS: the physical footprint): each font registered,
/// each drawn frame (its update and encode times), and each time the entry asks for the list
/// (`fonts`), which marks an entry's mount.
struct Trace {
    file: Mutex<std::fs::File>,
    start: Instant,
}

static TRACE: OnceLock<Option<Trace>> = OnceLock::new();

fn trace() -> Option<&'static Trace> {
    TRACE
        .get_or_init(|| {
            let path = std::env::var("KIT_DEV_EMOJI_TRACE").ok()?;
            let file = std::fs::OpenOptions::new().create(true).append(true).open(path).ok()?;
            Some(Trace { file: Mutex::new(file), start: Instant::now() })
        })
        .as_ref()
}

fn note(what: &str) {
    if let Some(t) = trace() {
        let ms = t.start.elapsed().as_secs_f64() * 1e3;
        let _ = writeln!(t.file.lock().unwrap(), "{ms:.1} {what} {}", memory());
    }
}

#[cfg(target_os = "linux")]
fn memory() -> String {
    let s = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
    let kb = |k: &str| s.lines().find(|l| l.starts_with(k)).and_then(|l| l.split_whitespace().nth(1)).unwrap_or("?").to_string();
    // Private_Clean holds a mapped file's pages while one process alone maps it (they can be
    // dropped and read again); Private_Dirty and Anonymous are the process's own.
    format!(
        "pss_kb={} rss_kb={} private_clean_kb={} private_dirty_kb={} shared_clean_kb={} anon_kb={}",
        kb("Pss:"),
        kb("Rss:"),
        kb("Private_Clean:"),
        kb("Private_Dirty:"),
        kb("Shared_Clean:"),
        kb("Anonymous:")
    )
}

/// The font files the process maps, from /proc/self/smaps, each as `map=name:size:rss:pss:dirty`
/// in kB. Read at marks only (the whole smaps is long).
#[cfg(target_os = "linux")]
fn mapped_fonts() -> String {
    let s = std::fs::read_to_string("/proc/self/smaps").unwrap_or_default();
    let mut files: std::collections::BTreeMap<&str, [u64; 4]> = std::collections::BTreeMap::new();
    let mut inside = None;
    for l in s.lines() {
        let mut words = l.split_whitespace();
        let first = words.next().unwrap_or("");
        if !first.ends_with(':') {
            // A mapping's own line: addresses, rights, offset, device, inode, path.
            inside = words.nth(4).filter(|p| [".ttf", ".otf", ".ttc"].iter().any(|e| p.ends_with(e))).and_then(|p| p.rsplit('/').next());
            continue;
        }
        let (Some(name), Some(kb)) = (inside, words.next().and_then(|v| v.parse::<u64>().ok())) else {
            continue;
        };
        let at = match first {
            "Size:" => 0,
            "Rss:" => 1,
            "Pss:" => 2,
            "Private_Dirty:" | "Shared_Dirty:" => 3,
            _ => continue,
        };
        files.entry(name).or_default()[at] += kb;
    }
    files.iter().map(|(name, [size, rss, pss, dirty])| format!("map={name}:{size}:{rss}:{pss}:{dirty}")).collect::<Vec<_>>().join(" ")
}

#[cfg(not(target_os = "linux"))]
fn mapped_fonts() -> String {
    String::new()
}

/// With KIT_DEV_EMOJI_SYNC=<folder> and KIT_DEV_EMOJI_SYNC_N=<count>, processes started together
/// wait for each other at each mark, so that each measures while all have drawn the same and none
/// has gone on: a file a process a step, counted in the folder (at most 30 s a wait).
fn barrier(mark: usize, step: &str) {
    let (Ok(dir), Some(count)) = (std::env::var("KIT_DEV_EMOJI_SYNC"), std::env::var("KIT_DEV_EMOJI_SYNC_N").ok().and_then(|n| n.parse::<usize>().ok())) else {
        return;
    };
    let suffix = format!(".{mark}.{step}");
    let _ = std::fs::write(format!("{dir}/{}{suffix}", std::process::id()), b"");
    let until = Instant::now() + std::time::Duration::from_secs(30);
    while Instant::now() < until {
        let arrived = std::fs::read_dir(&dir).map(|d| d.filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().ends_with(&suffix)).count()).unwrap_or(0);
        if arrived >= count {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    note(&format!("barrier mark={mark} step={step} timed out"));
}

#[cfg(target_vendor = "apple")]
fn memory() -> String {
    let mut info: libc::rusage_info_v2 = unsafe { std::mem::zeroed() };
    // SAFETY: the buffer is a rusage_info_v2, the flavor asked for.
    let r = unsafe { libc::proc_pid_rusage(libc::getpid(), libc::RUSAGE_INFO_V2, (&raw mut info).cast()) };
    if r == 0 { format!("footprint_kb={}", info.ri_phys_footprint / 1024) } else { "footprint_kb=?".into() }
}

#[cfg(not(any(target_os = "linux", target_vendor = "apple")))]
fn memory() -> String {
    String::new()
}

/// Each drawn frame, for the trace.
pub fn frame(f: &rune::FrameEncoded) {
    if trace().is_some() {
        note(&format!("frame seq={} outcome={:?} update_ms={:.2} encode_ms={:.2}", f.seq(), f.outcome(), f.update_ms().unwrap_or(-1.0), f.encode_ms().unwrap_or(-1.0)));
    }
}

/// Registers the list's fonts and makes the first the emoji family. On the drawing thread,
/// before the window opens.
pub fn register() {
    note("start");
    let Ok(list) = std::env::var("KIT_DEV_EMOJI_FONTS") else {
        return;
    };
    let mut given = Vec::new();
    for pair in list.split(':').filter(|s| !s.is_empty()) {
        let Some((label, path)) = pair.split_once('=') else {
            eprintln!("kit: KIT_DEV_EMOJI_FONTS: {pair:?} is not label=path");
            continue;
        };
        given.push(load(label, path));
    }
    let first = given.iter().find_map(|g| g.family.clone().map(|f| (g.label.clone(), f)));
    if let Some((label, family)) = first {
        rune::text::choose_emoji_family(Some(&family));
        *CHOSEN.lock().unwrap() = Some(label);
    }
    *GIVEN.lock().unwrap() = given;
}

fn load(label: &str, path: &str) -> Given {
    let label = label.to_string();
    if let Some(family) = path.strip_prefix('@') {
        return Given { label, family: Some(family.to_string()), bytes: 0, reason: None };
    }
    // Read once into a buffer with room for the new name table, so the font is copied once more
    // only, into the renderer's own shared buffer (`add_font`).
    let read = std::fs::File::open(path).and_then(|mut f| {
        use std::io::Read;
        let len = f.metadata()?.len() as usize;
        let mut b = Vec::with_capacity(len + 4096);
        f.read_to_end(&mut b)?;
        Ok(b)
    });
    let bytes = match read {
        Ok(b) => b,
        Err(e) => return Given { label, family: None, bytes: 0, reason: Some(format!("{e}")) },
    };
    let size = bytes.len() as u64;
    let family = format!("Kit Dev Emoji {label}");
    let Some(renamed) = renamed(bytes, &family) else {
        return Given { label, family: None, bytes: size, reason: Some("not a font file this trial can rename".into()) };
    };
    let t = Instant::now();
    let shared: std::sync::Arc<[u8]> = renamed.into();
    let families = rune::text::add_font(shared);
    note(&format!("registered label={label:?} bytes={size} ms={:.1} loaded={}", t.elapsed().as_secs_f64() * 1e3, !families.is_empty()));
    if families.is_empty() {
        // The renderer refuses font bytes over 64 MiB, and data it cannot read.
        return Given { label, family: None, bytes: size, reason: Some("the renderer did not register it (over 64 MiB, or not readable)".into()) };
    }
    eprintln!("kit: dev emoji font {label}: {path} as {:?}", families[0]);
    Given { label, family: families.into_iter().next(), bytes: size, reason: None }
}

/// The font's bytes with a new `name` table, appended at the end, that names `family` (IDs 1, 2,
/// 4 and 6, Windows platform, English): the other tables are left as they are.
fn renamed(mut font: Vec<u8>, family: &str) -> Option<Vec<u8>> {
    let u16_at = |b: &[u8], o: usize| Some(u16::from_be_bytes(b.get(o..o + 2)?.try_into().ok()?));
    let tables = u16_at(&font, 4)? as usize;
    let record = (0..tables).map(|i| 12 + 16 * i).find(|&r| font.get(r..r + 4) == Some(b"name"))?;
    let postscript: String = family.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let strings = [(1u16, family), (2, "Regular"), (4, family), (6, postscript.as_str())];
    let mut records = Vec::new();
    let mut data = Vec::new();
    for (id, s) in strings {
        let encoded: Vec<u8> = s.encode_utf16().flat_map(u16::to_be_bytes).collect();
        for v in [3u16, 1, 0x409, id, encoded.len() as u16, data.len() as u16] {
            records.extend_from_slice(&v.to_be_bytes());
        }
        data.extend_from_slice(&encoded);
    }
    let mut table = Vec::new();
    for v in [0u16, strings.len() as u16, (6 + records.len()) as u16] {
        table.extend_from_slice(&v.to_be_bytes());
    }
    table.extend_from_slice(&records);
    table.extend_from_slice(&data);
    while font.len() % 4 != 0 {
        font.push(0);
    }
    let offset = font.len() as u32;
    let length = table.len() as u32;
    let mut padded = table.clone();
    while padded.len() % 4 != 0 {
        padded.push(0);
    }
    let checksum = padded.chunks(4).fold(0u32, |s, c| s.wrapping_add(u32::from_be_bytes(c.try_into().unwrap())));
    font.extend_from_slice(&padded);
    font[record + 4..record + 8].copy_from_slice(&checksum.to_be_bytes());
    font[record + 8..record + 12].copy_from_slice(&offset.to_be_bytes());
    font[record + 12..record + 16].copy_from_slice(&length.to_be_bytes());
    Some(font)
}

/// The list as registered, for the entry: `[{label, loaded, bytes, reason}]`, and which is chosen.
pub fn fonts() -> Value {
    static MARKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let mark = MARKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    barrier(mark, "a");
    if trace().is_some() {
        note(&format!("mark n={mark} {}", mapped_fonts()));
    }
    barrier(mark, "b");
    let given = GIVEN.lock().unwrap();
    let chosen = CHOSEN.lock().unwrap().clone();
    json!({
        "chosen": chosen,
        "fonts": given.iter().map(|g| json!({ "label": g.label, "isLoaded": g.family.is_some(), "bytes": g.bytes, "reason": g.reason })).collect::<Vec<_>>(),
    })
}

/// Makes the font labelled `label` the emoji family, on the drawing thread's next frame.
pub fn choose(label: &str) -> Result<(), String> {
    let family = {
        let given = GIVEN.lock().unwrap();
        match given.iter().find(|g| g.label == label) {
            Some(Given { family: Some(f), .. }) => f.clone(),
            Some(g) => return Err(format!("emoji font {label} is not loaded: {}", g.reason.as_deref().unwrap_or("unknown"))),
            None => return Err(format!("no emoji font {label}")),
        }
    };
    let h = crate::HANDLE.get().ok_or("not running")?;
    *CHOSEN.lock().unwrap() = Some(label.to_string());
    h.update_if(move |_, tx: &mut Tx| {
        tx.set_emoji_family(Some(&family));
        true
    });
    Ok(())
}
