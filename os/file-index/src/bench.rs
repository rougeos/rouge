//! The speed check (spec 33 section 6): a generated home folder of about a
//! million indexed names, built into the index, then queried; the p50 and
//! p99 of each kind of query are printed (each query is run twice and its
//! better time kept), and the check fails if any p99 is above the bound. Run in every image build (base.yml, "Lint and
//! measure"), and by hand on real hardware:
//!
//!     rouge-file-index bench [--entries N] [--seed S] [--bound-ms B] [--compare] [--burst N]
//!
//! The names follow round one's generator (T144): projects with source
//! trees, node_modules and .git (which the rules and the hidden-name rule
//! then leave out), pictures, documents, music, downloads; plus names in
//! other scripts and with accents (5% of documents and pictures), which
//! round one did not have. Everything happens in memory: the walk is not
//! measured here (the disk is not the machine's).

use crate::index::{Dir, Index, Node, Scratch, NONE};
use crate::rules::Rules;
use std::collections::HashMap;
use std::time::Instant;

pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_add(0x9E3779B97F4A7C15))
    }
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
    pub fn chance(&mut self, p: f64) -> bool {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64 <= p
    }
    pub fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len() as u64) as usize]
    }
}

const WORDS: &[&str] = &[
    "report", "invoice", "budget", "notes", "meeting", "summary", "draft", "final", "project", "plan", "proposal", "contract", "letter", "resume", "photo", "holiday", "family", "trip", "paris", "london", "berlin", "tokyo",
    "beach", "mountain", "wedding", "birthday", "party", "school", "work", "home", "tax", "receipt", "bank", "statement", "insurance", "health", "medical", "car", "house", "rent", "design", "logo", "mockup", "sketch",
    "screen", "shot", "recording", "video", "audio", "podcast", "lecture", "chapter", "thesis", "paper", "review", "analysis", "data", "results", "figure", "table", "quarterly", "annual", "monthly", "weekly", "daily",
    "january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december", "spring", "summer", "autumn", "winter", "client", "customer", "vendor", "partner", "team",
    "board", "agenda", "minutes", "slides", "deck", "pitch", "roadmap", "spec", "requirements", "architecture", "diagram", "backup", "archive", "old", "new", "copy", "version", "update", "release", "build", "test",
    "debug", "config", "settings", "user", "admin", "server", "api", "model", "view", "controller", "service", "helper", "utils", "common", "core", "main", "index", "app", "component", "button", "dialog", "window",
    "menu", "list", "item", "parser", "lexer", "token", "buffer", "stream", "socket", "network", "cache", "store", "state", "event", "handler", "router", "layout", "style", "theme", "icon", "image", "font", "color",
    "render", "draw", "paint", "canvas", "shader", "texture", "mesh", "garden", "recipe", "cooking", "travel", "music", "guitar", "piano", "song", "album", "artist", "live", "remix", "edit", "mix", "demo", "session",
    "studio", "concert", "festival", "tour",
];
/// Names a person writes in other languages: accents, other scripts.
const INTL: &[&str] = &[
    "résumé", "café", "élève", "déjà vu", "naïve", "Über", "Straße", "Müller", "Größe", "año", "niño", "señor", "façade", "crème brûlée", "Ελλάδα", "φωτογραφία", "Москва", "отчёт", "東京", "写真", "日本語",
    "会議", "報告書", "서울", "사진", "København", "Łódź", "Kraków", "İstanbul", "Ærø",
];
const SYL: &[&str] = &["ka", "lo", "mi", "ra", "ten", "vor", "bel", "san", "dri", "qu", "xo", "zen", "pha", "lum", "tor", "nik", "sha", "pel", "gra", "wen", "dal", "fio", "ber", "cor", "mun", "ste", "vik", "lar", "dor", "ise"];
const CODE_EXT: &[&str] = &["js", "ts", "tsx", "rs", "py", "c", "h", "go", "json", "md", "css", "html", "java", "kt", "cpp", "hpp", "toml", "yaml", "sh", "txt"];
const DOC_EXT: &[&str] = &["pdf", "docx", "xlsx", "pptx", "txt", "md", "odt", "pages", "key", "csv", "rtf"];
const COMMON_CODE: &[&str] = &["index.js", "package.json", "README.md", "LICENSE", "index.d.ts", "CHANGELOG.md", "tsconfig.json", "mod.rs", "lib.rs", "main.rs", "__init__.py", "Makefile", "setup.py", "Cargo.toml"];

fn pseudo(r: &mut Rng) -> String {
    let n = 2 + r.below(3);
    (0..n).map(|_| *r.pick(SYL)).collect()
}
fn word(r: &mut Rng) -> String {
    if r.chance(0.7) {
        r.pick(WORDS).to_string()
    } else {
        pseudo(r)
    }
}
fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}
fn code_name(r: &mut Rng) -> String {
    if r.chance(0.12) {
        return r.pick(COMMON_CODE).to_string();
    }
    let n = 1 + r.below(3);
    let ws: Vec<String> = (0..n).map(|_| word(r)).collect();
    let base = match r.below(3) {
        0 => ws.join("_"),
        1 => ws.iter().enumerate().map(|(i, w)| if i == 0 { w.clone() } else { cap(w) }).collect(),
        _ => ws.iter().map(|w| cap(w)).collect(),
    };
    format!("{}.{}", base, r.pick(CODE_EXT))
}
fn doc_name(r: &mut Rng) -> String {
    let n = 1 + r.below(4);
    let mut s: Vec<String> = (0..n).map(|_| if r.chance(0.05) { r.pick(INTL).to_string() } else if r.chance(0.5) { cap(&word(r)) } else { word(r) }).collect();
    if r.chance(0.3) {
        s.push(format!("{}", 2015 + r.below(12)));
    }
    if r.chance(0.15) {
        s.push(format!("v{}", 1 + r.below(5)));
    }
    let sep = if r.chance(0.6) { " " } else if r.chance(0.5) { "_" } else { "-" };
    let mut name = s.join(sep);
    if r.chance(0.08) {
        name.push_str(&format!(" ({})", 1 + r.below(4)));
    }
    format!("{}.{}", name, r.pick(DOC_EXT))
}
fn photo_name(r: &mut Rng, y: u64) -> String {
    match r.below(4) {
        0 | 1 => format!("IMG_{}{:02}{:02}_{:02}{:02}{:02}.jpg", y, 1 + r.below(12), 1 + r.below(28), r.below(24), r.below(60), r.below(60)),
        2 => format!("DSC{:05}.{}", r.below(99999), if r.chance(0.5) { "JPG" } else { "ARW" }),
        _ => format!("PXL_{}{:02}{:02}_{:09}.jpg", y, 1 + r.below(12), 1 + r.below(28), r.below(999_999_999)),
    }
}
fn hex(r: &mut Rng, n: usize) -> String {
    const H: &[u8] = b"0123456789abcdef";
    (0..n).map(|_| H[r.below(16) as usize] as char).collect()
}

/// Builds the tree as it goes: folders by path, files appended.
struct Gen {
    nodes: Vec<Node>,
    at: HashMap<String, u32>,
    rules: Rules,
    out: Vec<bool>,
    ino: u64,
}

impl Gen {
    fn folder(&mut self, path: &str) -> u32 {
        if path.is_empty() {
            return 0;
        }
        if let Some(&x) = self.at.get(path) {
            return x;
        }
        let (parent, name) = match path.rfind('/') {
            Some(i) => (self.folder(&path[..i].to_string()), &path[i + 1..]),
            None => (0, path),
        };
        self.ino += 1;
        let out = self.out[parent as usize] || self.rules.leaves_out(name.as_bytes(), true);
        self.nodes.push(Node { parent, name: name.as_bytes().to_vec(), dir: Some(Dir { ino: self.ino, ctime: (1, 0) }), hidden: false });
        self.out.push(out);
        let id = self.nodes.len() as u32 - 1;
        self.at.insert(path.to_string(), id);
        id
    }
    fn file(&mut self, dir: &str, name: String) {
        let p = self.folder(dir);
        let out = self.out[p as usize] || self.rules.leaves_out(name.as_bytes(), false);
        self.nodes.push(Node { parent: p, name: name.into_bytes(), dir: None, hidden: false });
        self.out.push(out);
    }
    fn pool(&mut self, r: &mut Rng, root: &str, count: usize, namer: &dyn Fn(&mut Rng) -> String) -> Vec<String> {
        let mut v = vec![root.to_string()];
        for _ in 0..count {
            let i = if r.chance(0.5) { v.len() - 1 - r.below(v.len().min(8) as u64) as usize } else { r.below(v.len() as u64) as usize };
            let d = format!("{}/{}", v[i], namer(r));
            v.push(d);
        }
        v
    }
    fn indexed(&self) -> usize {
        self.out.iter().filter(|&&o| !o).count() - 1
    }
}

/// A generated tree with at least `target` indexed entries (the rules
/// applied, as a walk would), as nodes with the left-out ones removed.
pub fn generate(target: usize, seed: u64, rules: &Rules) -> Vec<Node> {
    let mut g = Gen {
        nodes: vec![Node { parent: NONE, name: Vec::new(), dir: Some(Dir { ino: 256, ctime: (1, 0) }), hidden: false }],
        at: HashMap::new(),
        rules: rules.clone(),
        out: vec![false],
        ino: 256,
    };
    let mut r = Rng::new(seed);
    let mut round = 0;
    while g.indexed() < target {
        // Each round adds about 100,000 files in round one's proportions.
        let n = 100_000usize;
        let share = |s: f64| (n as f64 * s) as usize;
        let mut made = 0;
        while made < share(0.55) {
            let repo = format!("Projects/{}-{}-{}", word(&mut r), round, made);
            let size = (2_000 + r.below(40_000) as usize).min(share(0.55) - made).max(1);
            let objs = size / 5;
            for _ in 0..objs {
                let d = format!("{repo}/.git/objects/{:02x}", r.below(256));
                g.file(&d, hex(&mut r, 38));
            }
            let nm = if r.chance(0.6) { size / 2 } else { 0 };
            let mut k = 0;
            while k < nm {
                let pkg = format!("{}-{}", pseudo(&mut r), word(&mut r));
                let files = 3 + r.below(60) as usize;
                let dirs = g.pool(&mut r, &format!("{repo}/node_modules/{pkg}"), files / 8, &|r: &mut Rng| r.pick(&["lib", "dist", "src", "esm", "types", "test", "utils"]).to_string());
                for _ in 0..files {
                    let d = r.pick(&dirs).clone();
                    g.file(&d, code_name(&mut r));
                }
                k += files;
            }
            let rest = size.saturating_sub(objs + k);
            let dirs = g.pool(&mut r, &repo, rest / 10, &|r: &mut Rng| word(r));
            for _ in 0..rest {
                let d = r.pick(&dirs).clone();
                g.file(&d, code_name(&mut r));
            }
            made += size;
        }
        let albums = g.pool(&mut r, "Pictures", share(0.15) / 100, &|r: &mut Rng| format!("{} {}", if r.chance(0.05) { r.pick(INTL).to_string() } else { cap(&word(r)) }, 2012 + r.below(15)));
        for _ in 0..share(0.15) {
            let y = 2012 + r.below(15);
            let d = if r.chance(0.7) { format!("Pictures/{y}/{y}-{:02}", 1 + r.below(12)) } else { r.pick(&albums).clone() };
            g.file(&d, photo_name(&mut r, y));
        }
        let dirs = g.pool(&mut r, "Documents", share(0.12) / 10, &|r: &mut Rng| cap(&word(r)));
        for _ in 0..share(0.12) {
            let d = r.pick(&dirs).clone();
            g.file(&d, doc_name(&mut r));
        }
        let mut m = 0;
        while m < share(0.08) {
            let artist = format!("{} {}", cap(&pseudo(&mut r)), cap(&word(&mut r)));
            for _ in 0..1 + r.below(5) {
                let album = format!("{} {}", cap(&word(&mut r)), cap(&word(&mut r)));
                for t in 0..8 + r.below(10) {
                    g.file(&format!("Music/{artist}/{album}"), format!("{:02} {} {}.{}", t + 1, cap(&word(&mut r)), word(&mut r), if r.chance(0.5) { "flac" } else { "m4a" }));
                    m += 1;
                }
            }
        }
        let dirs = g.pool(&mut r, "Downloads", share(0.06) / 40, &|r: &mut Rng| word(r));
        for _ in 0..share(0.06) {
            let d = if r.chance(0.7) { "Downloads".to_string() } else { r.pick(&dirs).clone() };
            let name = if r.chance(0.3) { format!("{}-{}.{}", hex(&mut r, 8), hex(&mut r, 12), r.pick(&["tmp", "zip", "bin", "iso"])) } else { doc_name(&mut r) };
            g.file(&d, name);
        }
        let mut other = vec![];
        for top in ["Desktop", "Videos", "Books", "Games"] {
            other.extend(g.pool(&mut r, top, share(0.01) / 10, &|r: &mut Rng| cap(&word(r))));
        }
        for _ in 0..share(0.04) {
            let d = r.pick(&other).clone();
            g.file(&d, doc_name(&mut r));
        }
        round += 1;
    }
    // Drop the left-out nodes (and duplicates of a name in a folder).
    let mut new_of = vec![NONE; g.nodes.len()];
    let mut out = Vec::with_capacity(g.nodes.len());
    let mut seen: std::collections::HashSet<(u32, Vec<u8>)> = std::collections::HashSet::new();
    for (i, n) in g.nodes.into_iter().enumerate() {
        if g.out[i] {
            continue;
        }
        let parent = if n.parent == NONE { NONE } else { new_of[n.parent as usize] };
        if i > 0 && !seen.insert((parent, n.name.clone())) {
            continue;
        }
        new_of[i] = out.len() as u32;
        out.push(Node { parent, name: n.name, dir: n.dir, hidden: n.hidden });
    }
    out
}

fn pct(v: &mut [f64], p: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[((v.len() as f64 - 1.0) * p).round() as usize]
}

/// Query texts of a kind, cut from real names so that they hit.
fn queries(ix: &Index, r: &mut Rng, kind: &str, count: usize) -> Vec<String> {
    let mut out = Vec::new();
    let n = ix.slots() as u64;
    let mut tries = 0;
    while out.len() < count && tries < count * 1000 {
        tries += 1;
        let id = 1 + r.below(n - 1) as u32;
        let name = String::from_utf8_lossy(ix.raw_name(id)).into_owned();
        let chars: Vec<char> = name.chars().collect();
        let take = |a: usize, l: usize| -> Option<String> { (a + l <= chars.len()).then(|| chars[a..a + l].iter().collect::<String>()) };
        let q = match kind {
            "1 char" => take(0, 1),
            "2 chars" => {
                // The start of a word.
                let words: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() >= 2).collect();
                words.get(r.below(words.len().max(1) as u64) as usize).map(|w| w.chars().take(2).collect())
            }
            "3 chars" | "8 chars" => {
                let l = if kind == "3 chars" { 3 } else { 8 };
                if chars.len() < l {
                    None
                } else {
                    take(r.below((chars.len() - l + 1) as u64) as usize, l)
                }
            }
            "two words" => {
                let words: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() >= 3).collect();
                (words.len() >= 2).then(|| format!("{} {}", words[0].chars().take(4).collect::<String>(), words[1].chars().take(3).collect::<String>()))
            }
            "non-ASCII" => {
                if name.is_ascii() {
                    None
                } else {
                    // What a person types: the word without its accents, or the script itself.
                    INTL.iter()
                        .find(|w| name.contains(*w))
                        .and_then(|w| String::from_utf8(crate::fold::folded(w.as_bytes())).ok())
                        .map(|f| f.chars().take(4).collect())
                }
            }
            "fuzzy" => {
                // Letters of a name in order with gaps: matches little, so the
                // fuzzy pass over everything runs.
                if chars.len() < 12 || !name.is_ascii() {
                    None
                } else {
                    Some([chars[0], chars[2], chars[5], chars[8], chars[11]].iter().collect::<String>().to_lowercase())
                }
            }
            "miss" => Some(format!("zq{}x", hex(r, 3))),
            _ => None,
        };
        if let Some(q) = q {
            if !q.trim().is_empty() {
                out.push(q);
            }
        }
    }
    out
}

pub struct Opts {
    pub entries: usize,
    pub seed: u64,
    pub bound_ms: f64,
    pub compare: bool,
    pub burst: usize,
    pub per_kind: usize,
    pub verbose: bool,
}

pub fn run(o: &Opts) -> Result<bool, String> {
    let rules = Rules::parse(include_str!("../rules"))?;
    let t = Instant::now();
    let nodes = generate(o.entries, o.seed, &rules);
    let gen_s = t.elapsed().as_secs_f64();
    let t = Instant::now();
    let ix = Index::build(b"/home/bench/user".to_vec(), &nodes, HashMap::new(), false);
    let build_s = t.elapsed().as_secs_f64();
    let non_ascii = (1..ix.slots() as u32).filter(|&i| !ix.raw_name(i).is_ascii()).count();
    let (names, arrays, folders, lists) = ix.memory_parts();
    println!(
        "bench: memory: names {:.1} MB, per-entry arrays {:.1} MB, folders {:.1} MB, lists {:.1} MB",
        names as f64 / 1e6,
        arrays as f64 / 1e6,
        folders as f64 / 1e6,
        lists as f64 / 1e6
    );
    println!(
        "bench: {} entries ({} not ASCII), generated in {:.2} s, built in {:.2} s, {:.1} MB in memory (lists compressed), seed {}",
        ix.len(),
        non_ascii,
        gen_s,
        build_s,
        ix.memory_bytes() as f64 / 1e6,
        o.seed
    );
    // A save and a load, as at a sign-out and the next sign-in (to memory
    // here: the temporary folder; the disk is not the machine's).
    let dir = std::env::temp_dir().join(format!("rouge-file-index-bench-{}", std::process::id()));
    let t = Instant::now();
    let store = crate::store::Store::at(&dir).map_err(|e| e.to_string())?;
    let size = store.save(&ix, &crate::store::Label { uuid: [0; 16], generation: 1 }).map_err(|e| e.to_string())?;
    let save_s = t.elapsed().as_secs_f64();
    let t = Instant::now();
    let loaded = store.load().map_err(|e| e.to_string())?;
    let load_s = t.elapsed().as_secs_f64();
    let _ = std::fs::remove_dir_all(&dir);
    println!("bench: saved {:.1} MB in {:.3} s, loaded in {:.3} s ({} entries)", size as f64 / 1e6, save_s, load_s, loaded.0.len());
    drop(loaded);
    let plain = if o.compare {
        let t = Instant::now();
        let p = Index::build(b"/home/bench/user".to_vec(), &nodes, HashMap::new(), true);
        println!("bench: plain lists built in {:.2} s, {:.1} MB in memory", t.elapsed().as_secs_f64(), p.memory_bytes() as f64 / 1e6);
        Some(p)
    } else {
        None
    };
    let mut r = Rng::new(o.seed ^ 0xA5A5);
    let kinds = ["1 char", "2 chars", "3 chars", "8 chars", "two words", "non-ASCII", "fuzzy", "miss"];
    let mut ok = true;
    let mut worst = 0.0f64;
    for kind in kinds {
        let qs = queries(&ix, &mut r, kind, o.per_kind);
        for (label, x) in [("compressed", Some(&ix)), ("plain", plain.as_ref())] {
            let Some(x) = x else { continue };
            let mut s = Scratch::default();
            // Warm: one pass that is not counted.
            for q in qs.iter().take(20) {
                x.query(q, 50, &mut s);
            }
            let mut times = Vec::with_capacity(qs.len());
            let mut matches = 0u64;
            let mut fuzzy = 0;
            let mut slow: Vec<(f64, String, u32)> = Vec::new();
            // Each query twice, and its better time kept: the check is for
            // the index's own cost, not for a moment when the (shared)
            // machine took the processor away.
            for q in &qs {
                let mut ms = f64::MAX;
                let mut total = 0;
                let mut f = false;
                for _ in 0..2 {
                    let t = Instant::now();
                    let a = x.query(q, 50, &mut s);
                    ms = ms.min(t.elapsed().as_secs_f64() * 1e3);
                    total = a.total;
                    f = a.fuzzy;
                }
                fuzzy += f as usize;
                times.push(ms);
                matches += total as u64;
                slow.push((ms, q.clone(), total));
            }
            if o.verbose {
                slow.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
                for (ms, q, total) in slow.iter().take(4) {
                    println!("bench:   slow: {q:?} {ms:.3} ms, {total} matches");
                }
            }
            let (p50, p99, max) = (pct(&mut times.clone(), 0.5), pct(&mut times.clone(), 0.99), pct(&mut times, 1.0));
            let over = label == "compressed" && p99 > o.bound_ms;
            if label == "compressed" {
                worst = worst.max(p99);
            }
            ok &= !over;
            println!(
                "bench: {kind:>9} {label:>10}: {} queries, p50 {p50:.3} ms, p99 {p99:.3} ms, max {max:.3} ms, {:.0} matches on average, fuzzy pass in {fuzzy}{}",
                qs.len(),
                matches as f64 / qs.len().max(1) as f64,
                if over { format!("  ABOVE THE BOUND ({} ms)", o.bound_ms) } else { String::new() }
            );
        }
    }
    println!("bench: worst p99 {worst:.3} ms against a bound of {} ms: {}", o.bound_ms, if ok { "pass" } else { "FAIL" });
    if o.burst > 0 {
        ok &= burst(ix, o.burst, &mut r, o.bound_ms);
    }
    Ok(ok)
}

/// Applying a burst of changes to the table, as a catch-up does: in
/// slices of about 2 ms under the write lock, while another thread queries
/// all the time (the launcher being typed into during a catch-up). The
/// queries' latency during the burst counts against the bound. Then the
/// rebuild a save makes.
fn burst(ix: Index, n: usize, r: &mut Rng, bound_ms: f64) -> bool {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::RwLock;
    let folders: Vec<u32> = (1..ix.slots() as u32).filter(|&i| ix.is_dir(i)).collect();
    let files: Vec<u32> = (1..ix.slots() as u32).filter(|&i| !ix.is_dir(i)).collect();
    let (adds, removes, moves) = (n / 2, n * 3 / 10, n / 5);
    // The changes, drawn first.
    enum Op {
        Add(u32, Vec<u8>),
        Remove(u32),
        Move(u32, u32, Vec<u8>),
    }
    let mut ops = Vec::with_capacity(n);
    for k in 0..adds {
        ops.push(Op::Add(*r.pick(&folders), format!("burst file {k} {}.txt", word(r)).into_bytes()));
    }
    for _ in 0..removes {
        ops.push(Op::Remove(*r.pick(&files)));
    }
    for k in 0..moves {
        ops.push(Op::Move(*r.pick(&folders), *r.pick(&folders), format!("moved {k}").into_bytes()));
    }
    let lock = RwLock::new(ix);
    let done = AtomicBool::new(false);
    let mut moved = 0;
    let mut apply = 0.0;
    let mut times: Vec<f64> = Vec::new();
    std::thread::scope(|sc| {
        let reader = sc.spawn(|| {
            let mut s = Scratch::default();
            let mut times = Vec::new();
            let qs = ["burst", "moved", "report", "re", "pho", "invoice 2024", "a", "notes"];
            let mut i = 0;
            while !done.load(Ordering::Acquire) {
                let t = Instant::now();
                lock.read().unwrap().query(qs[i % qs.len()], 50, &mut s);
                times.push(t.elapsed().as_secs_f64() * 1e3);
                i += 1;
                std::thread::sleep(std::time::Duration::from_micros(500));
            }
            times
        });
        let t = Instant::now();
        let mut it = ops.into_iter().peekable();
        while it.peek().is_some() {
            let mut ix = lock.write().unwrap();
            let slice = Instant::now();
            while slice.elapsed().as_micros() < 2000 {
                let Some(op) = it.next() else { break };
                match op {
                    Op::Add(p, name) => {
                        if ix.alive(p) {
                            ix.add(p, &name, None);
                        }
                    }
                    Op::Remove(f) => ix.remove(f),
                    Op::Move(a, b, name) => {
                        if ix.alive(a) && ix.alive(b) && a != b && !below(&ix, b, a) {
                            ix.move_to(a, b, &name);
                            moved += 1;
                        }
                    }
                }
            }
            drop(ix);
            std::thread::sleep(crate::follow::GAP);
        }
        apply = t.elapsed().as_secs_f64();
        done.store(true, Ordering::Release);
        times = reader.join().unwrap();
    });
    let ix = lock.into_inner().unwrap();
    let (p50, p99, max) = (pct(&mut times.clone(), 0.5), pct(&mut times.clone(), 0.99), pct(&mut times, 1.0));
    let ok = p99 <= bound_ms;
    let t = Instant::now();
    let rebuilt = Index::build(ix.root.clone(), &ix.nodes(), HashMap::new(), false);
    println!(
        "bench: burst of {n} changes ({adds} adds, {removes} removals, {moved} folder moves): applied in 2 ms slices in {:.3} s; {} queries meanwhile, p50 {p50:.3} ms, p99 {p99:.3} ms, max {max:.3} ms{}; {} entries in plain lists; rebuild for the save {:.2} s ({} entries)",
        apply,
        times.len(),
        if ok { String::new() } else { format!("  ABOVE THE BOUND ({bound_ms} ms)") },
        ix.overlay_len(),
        t.elapsed().as_secs_f64(),
        rebuilt.len()
    );
    ok
}

fn below(ix: &Index, mut e: u32, x: u32) -> bool {
    while e != 0 && e != NONE {
        if e == x {
            return true;
        }
        e = ix.parent_of(e);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_generator_is_deterministic_and_leaves_out_what_the_rules_say() {
        let rules = Rules::parse(include_str!("../rules")).unwrap();
        let a = generate(20_000, 3, &rules);
        let b = generate(20_000, 3, &rules);
        assert_eq!(a.len(), b.len());
        assert!(a.len() > 20_000);
        assert!(a.iter().all(|n| !n.name.starts_with(b".") && n.name != b"node_modules"));
        for (i, n) in a.iter().enumerate().skip(1) {
            assert!((n.parent as usize) < i);
        }
    }
}
