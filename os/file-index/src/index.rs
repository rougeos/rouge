//! The index: one flat table of names in memory, with lists of entries by
//! key beside it (spec 33 section 3).
//!
//! Entries are numbered in breadth-first order when the table is built, so
//! a lower number is a shallower entry; the lists are sorted by number. A
//! key is either a trigram (three bytes of a folded name) or a word start
//! (0xFF followed by the first one or two bytes of a word; 0xFF never occurs
//! in UTF-8, so the two kinds cannot meet). A query term of three bytes or
//! more is found through its trigrams and checked against the name; a term
//! of one or two bytes is found through the word-start key: the names with
//! a word that starts with it (D175: one or two typed characters show files
//! whose name, or a word in it, starts with them).
//!
//! The lists of a built table are kept compressed (delta varints, one byte
//! for most steps); entries added since are kept in plain lists beside them
//! (`overlay`), and a removed entry is only marked, until the table is built
//! again (at each save).

use crate::fold;
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const NONE: u32 = u32::MAX;
const F_DIR: u8 = 1;
const F_DEAD: u8 = 2;

/// Results a query returns at most.
pub const MAX_ROWS: usize = 200;
/// A query of only one- or two-byte terms scores this many of its
/// shallowest candidates, not all (nearly half of all names can match one
/// letter; ranking alone decides, and the shallow ones are the likely ones).
const SHORT_CAP: usize = 2000;
/// Above this many candidates, a query of longer terms looks first at the
/// names in which every term starts a word.
const LARGE: usize = 8192;
/// Fuzzy matching (the query's letters in order, with gaps) over every name
/// runs only when fewer than this many names match otherwise (D175, answer 5)...
pub const FUZZY_BELOW: u32 = 5;
/// ...and stops at this budget, so that the answer stays within the promise.
const FUZZY_BUDGET: Duration = Duration::from_millis(4);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Dir {
    pub ino: u64,
    pub ctime: (i64, u32),
}

/// One node of a walked tree, before it becomes an entry. `parent` is the
/// index of the parent node; node 0 is the root (`~/user` itself).
#[derive(Clone, Debug)]
pub struct Node {
    pub parent: u32,
    pub name: Vec<u8>,
    pub dir: Option<Dir>,
}

#[derive(Default)]
struct Postings {
    keys: Vec<u32>,
    at: Vec<u32>,
    n: Vec<u32>,
    blob: Vec<u8>,
    /// Plain lists instead of the blob (only to measure the difference).
    plain: Option<Vec<u32>>,
}

impl Postings {
    fn find(&self, key: u32) -> Option<usize> {
        self.keys.binary_search(&key).ok()
    }
    fn len_of(&self, key: u32) -> u32 {
        self.find(key).map(|i| self.n[i]).unwrap_or(0)
    }
    fn decode(&self, key: u32, out: &mut Vec<u32>) {
        let Some(i) = self.find(key) else { return };
        if let Some(p) = &self.plain {
            out.extend_from_slice(&p[self.at[i] as usize..self.at[i] as usize + self.n[i] as usize]);
            return;
        }
        let mut pos = self.at[i] as usize;
        let mut prev = 0u32;
        out.reserve(self.n[i] as usize);
        for _ in 0..self.n[i] {
            let mut v = 0u32;
            let mut shift = 0;
            loop {
                // A damaged saved list ends where the blob ends.
                let Some(&b) = self.blob.get(pos) else { return };
                pos += 1;
                if shift < 32 {
                    v |= ((b & 0x7F) as u32) << shift;
                }
                if b < 0x80 {
                    break;
                }
                shift += 7;
            }
            prev = prev.wrapping_add(v);
            out.push(prev);
        }
    }
    fn bytes(&self) -> usize {
        self.keys.len() * 12 + self.blob.len() + self.plain.as_ref().map(|p| p.len() * 4).unwrap_or(0)
    }
}

struct DirState {
    dir: Dir,
    children: Vec<u32>,
}

pub struct Index {
    /// The absolute path of the indexed folder (`~/user`).
    pub root: Vec<u8>,
    folded: Vec<u8>,
    raw: Vec<u8>,
    f_at: Vec<u32>,
    f_len: Vec<u16>,
    r_at: Vec<u32>,
    r_len: Vec<u16>,
    parent: Vec<u32>,
    flags: Vec<u8>,
    depth: Vec<u8>,
    mask: Vec<u32>,
    dirs: HashMap<u64, u32>,
    dir: HashMap<u32, DirState>,
    post: Postings,
    overlay: HashMap<u32, Vec<u32>>,
    /// Times each entry was opened from the launcher, by path below the root.
    pub picks: HashMap<Vec<u8>, u32>,
    pick_of: HashMap<u32, u32>,
    live: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    Exact = 0,
    NamePrefix = 1,
    WordPrefix = 2,
    Substring = 3,
    Fuzzy = 4,
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub id: u32,
    pub kind: Kind,
    pub score: i32,
}

#[derive(Debug, Default)]
pub struct Answer {
    pub rows: Vec<Hit>,
    /// How many names matched (for a query of short terms only, how many
    /// had the word start; the rows are the best of the shallowest).
    pub total: u32,
    pub fuzzy: bool,
    /// Fuzzy matching stopped at its budget before the end of the table.
    pub cut: bool,
    /// `total` counts the names that hold every trigram of the query, not
    /// the names checked (many matched; the rows are still the best).
    pub estimate: bool,
}

struct Term {
    text: Vec<u8>,
    finder: memchr::memmem::Finder<'static>,
}

#[derive(Default)]
pub struct Scratch {
    a: Vec<u32>,
    b: Vec<u32>,
    c: Vec<u32>,
}

#[inline]
fn key3(a: u8, b: u8, c: u8) -> u32 {
    ((a as u32) << 16) | ((b as u32) << 8) | c as u32
}

/// The word-start key of a term of one or two bytes.
#[inline]
fn word_key(t: &[u8]) -> u32 {
    if t.len() == 1 {
        key3(0xFF, 0xFF, t[0])
    } else {
        key3(0xFF, t[0], t[1])
    }
}

fn keys_of(raw: &[u8], f: &[u8], out: &mut Vec<u32>) {
    out.clear();
    for w in f.windows(3) {
        out.push(key3(w[0], w[1], w[2]));
    }
    fold::word_starts(raw, f, |i| {
        out.push(key3(0xFF, 0xFF, f[i]));
        if i + 1 < f.len() {
            out.push(key3(0xFF, f[i], f[i + 1]));
        }
    });
    out.sort_unstable();
    out.dedup();
}

pub fn mask_of(f: &[u8]) -> u32 {
    let mut m = 0u32;
    for &b in f {
        m |= 1 << match b {
            b'a'..=b'z' => (b - b'a') as u32,
            b'0'..=b'9' => 26,
            0..=0x7F => 27,
            _ => 28 + (b & 3) as u32,
        };
    }
    m
}

/// Whether `q` is a subsequence of `s`.
fn subsequence(q: &[u8], s: &[u8]) -> bool {
    let mut at = 0;
    for &c in q {
        match memchr::memchr(c, &s[at..]) {
            Some(i) => at += i + 1,
            None => return false,
        }
    }
    true
}

fn intersect(a: &[u32], b: &[u32], out: &mut Vec<u32>) {
    out.clear();
    let (mut i, mut j) = (0, 0);
    // Gallop through the longer list when the two differ a lot in length.
    if a.len() * 16 < b.len() {
        for &x in a {
            match b[j..].binary_search(&x) {
                Ok(k) => {
                    out.push(x);
                    j += k + 1;
                }
                Err(k) => j += k,
            }
            if j >= b.len() {
                break;
            }
        }
        return;
    }
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                out.push(a[i]);
                i += 1;
                j += 1;
            }
        }
    }
}

impl Index {
    /// Builds the table from a walked tree. `plain` keeps the lists
    /// uncompressed (for the measurement only).
    pub fn build(root: Vec<u8>, nodes: &[Node], picks: HashMap<Vec<u8>, u32>, plain: bool) -> Index {
        let n = nodes.len();
        // Children of each node, by counting (no vector per node).
        let mut count = vec![0u32; n + 1];
        for nd in &nodes[1..] {
            count[nd.parent as usize] += 1;
        }
        let mut start = vec![0u32; n + 1];
        for i in 0..n {
            start[i + 1] = start[i] + count[i];
        }
        let mut fill = start.clone();
        let mut kids = vec![0u32; n.saturating_sub(1)];
        for (i, nd) in nodes.iter().enumerate().skip(1) {
            let p = nd.parent as usize;
            kids[fill[p] as usize] = i as u32;
            fill[p] += 1;
        }
        let mut ix = Index::empty(root);
        ix.picks = picks;
        let cap = n;
        ix.f_at.reserve(cap);
        ix.parent.reserve(cap);
        // Breadth first: node -> entry.
        let mut entry_of = vec![NONE; n];
        let mut queue = Vec::with_capacity(n);
        queue.push(0u32);
        let mut acc: HashMap<u32, (u32, u32, Vec<u8>)> = HashMap::new();
        let mut keys = Vec::new();
        let mut head = 0;
        while head < queue.len() {
            let ni = queue[head] as usize;
            head += 1;
            let nd = &nodes[ni];
            let parent = if ni == 0 { NONE } else { entry_of[nd.parent as usize] };
            let id = ix.push_entry(parent, &nd.name, nd.dir);
            entry_of[ni] = id;
            if id != 0 {
                let f = ix.folded_name(id).to_vec();
                keys_of(&nd.name, &f, &mut keys);
                for &k in &keys {
                    let e = acc.entry(k).or_insert((0, 0, Vec::new()));
                    let mut d = id - e.0;
                    e.0 = id;
                    e.1 += 1;
                    while d >= 0x80 {
                        e.2.push((d as u8 & 0x7F) | 0x80);
                        d >>= 7;
                    }
                    e.2.push(d as u8);
                }
            }
            for &c in &kids[start[ni] as usize..start[ni + 1] as usize] {
                queue.push(c);
            }
        }
        let mut ks: Vec<u32> = acc.keys().copied().collect();
        ks.sort_unstable();
        let mut p = Postings::default();
        let mut plain_ids = Vec::new();
        for k in ks {
            let (_, cnt, bytes) = acc.remove(&k).unwrap();
            p.keys.push(k);
            p.n.push(cnt);
            if plain {
                p.at.push(plain_ids.len() as u32);
                let mut prev = 0u32;
                let mut pos = 0;
                for _ in 0..cnt {
                    let mut v = 0u32;
                    let mut shift = 0;
                    loop {
                        let b = bytes[pos];
                        pos += 1;
                        v |= ((b & 0x7F) as u32) << shift;
                        if b < 0x80 {
                            break;
                        }
                        shift += 7;
                    }
                    prev += v;
                    plain_ids.push(prev);
                }
            } else {
                p.at.push(p.blob.len() as u32);
                p.blob.extend_from_slice(&bytes);
            }
        }
        if plain {
            p.plain = Some(plain_ids);
        }
        p.blob.shrink_to_fit();
        ix.post = p;
        ix.shrink();
        ix.resolve_picks();
        ix
    }

    fn empty(root: Vec<u8>) -> Index {
        Index {
            root,
            folded: Vec::new(),
            raw: Vec::new(),
            f_at: Vec::new(),
            f_len: Vec::new(),
            r_at: Vec::new(),
            r_len: Vec::new(),
            parent: Vec::new(),
            flags: Vec::new(),
            depth: Vec::new(),
            mask: Vec::new(),
            dirs: HashMap::new(),
            dir: HashMap::new(),
            post: Postings::default(),
            overlay: HashMap::new(),
            picks: HashMap::new(),
            pick_of: HashMap::new(),
            live: 0,
        }
    }

    fn push_entry(&mut self, parent: u32, name: &[u8], dir: Option<Dir>) -> u32 {
        let id = self.parent.len() as u32;
        self.f_at.push(self.folded.len() as u32);
        let before = self.folded.len();
        fold::fold(name, &mut self.folded);
        let flen = (self.folded.len() - before).min(u16::MAX as usize);
        self.folded.truncate(before + flen);
        self.f_len.push(flen as u16);
        self.r_at.push(self.raw.len() as u32);
        self.raw.extend_from_slice(name);
        self.r_len.push(name.len() as u16);
        self.parent.push(parent);
        self.flags.push(if dir.is_some() { F_DIR } else { 0 });
        self.depth.push(if parent == NONE { 0 } else { self.depth[parent as usize].saturating_add(1) });
        self.mask.push(mask_of(&self.folded[before..]));
        if let Some(d) = dir {
            self.dirs.insert(d.ino, id);
            self.dir.insert(id, DirState { dir: d, children: Vec::new() });
        }
        if parent != NONE {
            if let Some(ps) = self.dir.get_mut(&parent) {
                ps.children.push(id);
            }
        }
        if id != 0 {
            self.live += 1;
        }
        id
    }

    fn shrink(&mut self) {
        self.folded.shrink_to_fit();
        self.raw.shrink_to_fit();
        self.f_at.shrink_to_fit();
        self.f_len.shrink_to_fit();
        self.r_at.shrink_to_fit();
        self.r_len.shrink_to_fit();
        self.parent.shrink_to_fit();
        self.flags.shrink_to_fit();
        self.depth.shrink_to_fit();
        self.mask.shrink_to_fit();
    }

    /// Bytes in memory: names, per-entry arrays, folders, lists.
    pub fn memory_parts(&self) -> (usize, usize, usize, usize) {
        (
            self.folded.capacity() + self.raw.capacity(),
            self.parent.capacity() * (4 + 2 + 4 + 2 + 4 + 1 + 1 + 4),
            self.dir.len() * 72 + self.dirs.len() * 24,
            self.post.bytes() + self.overlay.values().map(|v| v.capacity() * 4 + 40).sum::<usize>(),
        )
    }

    fn resolve_picks(&mut self) {
        self.pick_of.clear();
        if self.picks.is_empty() {
            return;
        }
        // Walk the table once and look each path up.
        let ids: Vec<u32> = (1..self.parent.len() as u32).filter(|&i| self.alive(i)).collect();
        for id in ids {
            if let Some(&c) = self.picks.get(&self.rel_path(id)) {
                self.pick_of.insert(id, c);
            }
        }
    }

    // ---- reading ----

    pub fn len(&self) -> usize {
        self.live as usize
    }
    pub fn slots(&self) -> usize {
        self.parent.len()
    }
    pub fn alive(&self, id: u32) -> bool {
        (id as usize) < self.flags.len() && self.flags[id as usize] & F_DEAD == 0
    }
    pub fn is_dir(&self, id: u32) -> bool {
        self.flags[id as usize] & F_DIR != 0
    }
    pub fn folded_name(&self, id: u32) -> &[u8] {
        let a = self.f_at[id as usize] as usize;
        &self.folded[a..a + self.f_len[id as usize] as usize]
    }
    pub fn raw_name(&self, id: u32) -> &[u8] {
        let a = self.r_at[id as usize] as usize;
        &self.raw[a..a + self.r_len[id as usize] as usize]
    }
    pub fn parent_of(&self, id: u32) -> u32 {
        self.parent[id as usize]
    }
    pub fn dir_entry(&self, ino: u64) -> Option<u32> {
        self.dirs.get(&ino).copied()
    }
    pub fn dir_info(&self, id: u32) -> Option<Dir> {
        self.dir.get(&id).map(|d| d.dir)
    }
    pub fn children(&self, id: u32) -> &[u32] {
        self.dir.get(&id).map(|d| d.children.as_slice()).unwrap_or(&[])
    }
    pub fn folders(&self) -> impl Iterator<Item = (u32, Dir)> + '_ {
        self.dir.iter().map(|(&id, d)| (id, d.dir))
    }

    /// The path of an entry below the root, without a leading slash.
    pub fn rel_path(&self, mut id: u32) -> Vec<u8> {
        let mut parts = Vec::new();
        while id != 0 && id != NONE {
            parts.push(id);
            id = self.parent[id as usize];
        }
        let mut out = Vec::new();
        for (i, &p) in parts.iter().rev().enumerate() {
            if i > 0 {
                out.push(b'/');
            }
            out.extend_from_slice(self.raw_name(p));
        }
        out
    }

    /// The live table as a tree of nodes (for a rebuild).
    pub fn nodes(&self) -> Vec<Node> {
        let mut node_of = vec![NONE; self.parent.len()];
        let mut out = Vec::with_capacity(self.live as usize + 1);
        let mut stack = vec![0u32];
        while let Some(id) = stack.pop() {
            let parent = if id == 0 { NONE } else { node_of[self.parent[id as usize] as usize] };
            node_of[id as usize] = out.len() as u32;
            out.push(Node { parent, name: self.raw_name(id).to_vec(), dir: self.dir_info(id) });
            for &c in self.children(id).iter().rev() {
                if self.alive(c) {
                    stack.push(c);
                }
            }
        }
        out
    }

    pub fn memory_bytes(&self) -> usize {
        let (a, b, c, d) = self.memory_parts();
        a + b + c + d
    }

    /// Entries in the compressed lists.
    pub fn list_len(&self) -> usize {
        self.post.n.iter().map(|&n| n as usize).sum()
    }

    pub fn overlay_len(&self) -> usize {
        self.overlay.values().map(|v| v.len()).sum()
    }

    fn list(&self, key: u32, out: &mut Vec<u32>, tmp: &mut Vec<u32>) {
        out.clear();
        self.post.decode(key, out);
        if let Some(extra) = self.overlay.get(&key) {
            tmp.clear();
            tmp.extend_from_slice(out);
            out.clear();
            let (mut i, mut j) = (0, 0);
            while i < tmp.len() || j < extra.len() {
                let x = if j >= extra.len() || (i < tmp.len() && tmp[i] <= extra[j]) {
                    i += 1;
                    tmp[i - 1]
                } else {
                    j += 1;
                    extra[j - 1]
                };
                if out.last() != Some(&x) {
                    out.push(x);
                }
            }
        }
    }

    fn key_len(&self, key: u32) -> u32 {
        self.post.len_of(key) + self.overlay.get(&key).map(|v| v.len() as u32).unwrap_or(0)
    }

    /// How a term matches a folded name (None: it does not): the first
    /// occurrence that starts a word, else the first occurrence.
    fn term_kind(raw: &[u8], f: &[u8], t: &Term) -> Option<Kind> {
        let mut first = None;
        for pos in t.finder.find_iter(f) {
            if pos == 0 {
                return Some(Kind::NamePrefix);
            }
            if fold::is_word_start(raw, f, pos) {
                return Some(Kind::WordPrefix);
            }
            if first.is_none() {
                first = Some(pos);
                if t.text.len() < 3 {
                    continue;
                }
            }
        }
        // A term of one or two bytes matches word starts only.
        first.filter(|_| t.text.len() >= 3).map(|_| Kind::Substring)
    }

    fn score(&self, id: u32, kind: Kind, exact: bool) -> i32 {
        let base = match kind {
            Kind::Exact => 1000,
            Kind::NamePrefix => 800,
            Kind::WordPrefix => 600,
            Kind::Substring => 300,
            Kind::Fuzzy => 100,
        };
        let picks = if self.pick_of.is_empty() { 0 } else { self.pick_of.get(&id).copied().unwrap_or(0).min(20) as i32 };
        base + if exact { 300 } else { 0 } + picks * 40 - self.depth[id as usize] as i32 * 4
            - (self.f_len[id as usize] as i32).min(120) / 4
            + if self.is_dir(id) { 10 } else { 0 }
    }

    fn check(&self, id: u32, terms: &[Term]) -> Option<(Kind, bool)> {
        if id == 0 || id as usize >= self.flags.len() || self.flags[id as usize] & F_DEAD != 0 {
            return None;
        }
        let f = self.folded_name(id);
        let raw = self.raw_name(id);
        let mut worst = Kind::Exact;
        for t in terms {
            let k = Self::term_kind(raw, f, t)?;
            if k as u8 > worst as u8 {
                worst = k;
            }
        }
        // An exact name: the whole name, or the name without its extension.
        let exact = terms.len() == 1 && worst == Kind::NamePrefix && {
            let t = &terms[0].text;
            f.len() == t.len() || (f[t.len()] == b'.' && !f[t.len() + 1..].contains(&b'.'))
        };
        Some((worst, exact))
    }

    /// Answers a query: the best `limit` entries (at most MAX_ROWS).
    pub fn query(&self, text: &str, limit: usize, s: &mut Scratch) -> Answer {
        let limit = limit.clamp(1, MAX_ROWS);
        let f = fold::folded(text.as_bytes());
        let texts: Vec<Vec<u8>> = f.split(|b| b.is_ascii_whitespace()).filter(|t| !t.is_empty()).map(|t| t.to_vec()).collect();
        let mut ans = Answer::default();
        if texts.is_empty() {
            return ans;
        }
        let terms: Vec<Term> = texts.iter().map(|t| Term { text: t.clone(), finder: memchr::memmem::Finder::new(t).into_owned() }).collect();
        // The keys: per term, its rarest key; then the next two rarest of all.
        let mut all: Vec<(u32, u32, usize)> = Vec::new();
        for (ti, t) in texts.iter().enumerate() {
            if t.len() < 3 {
                let k = word_key(t);
                all.push((self.key_len(k), k, ti));
            } else {
                let mut ks: Vec<u32> = t.windows(3).map(|w| key3(w[0], w[1], w[2])).collect();
                ks.sort_unstable();
                ks.dedup();
                for k in ks {
                    all.push((self.key_len(k), k, ti));
                }
            }
        }
        all.sort_unstable();
        let mut chosen: Vec<u32> = Vec::new();
        for ti in 0..terms.len() {
            if let Some(&(_, k, _)) = all.iter().find(|x| x.2 == ti) {
                if !chosen.contains(&k) {
                    chosen.push(k);
                }
            }
        }
        for &(_, k, _) in all.iter() {
            if chosen.len() >= terms.len() + 2 {
                break;
            }
            if !chosen.contains(&k) {
                chosen.push(k);
            }
        }
        let short_only = texts.iter().all(|t| t.len() < 3);
        let mut hits: Vec<Hit> = Vec::new();
        if all.first().map(|x| x.0).unwrap_or(0) > 0 {
            chosen.sort_by_key(|&k| self.key_len(k));
            let Scratch { a, b, c } = s;
            self.list(chosen[0], a, c);
            for &k in &chosen[1..] {
                if a.is_empty() {
                    break;
                }
                self.list(k, b, c);
                intersect(a, b, c);
                std::mem::swap(a, c);
            }
            let cands: &[u32] = a;
            if short_only {
                ans.total = cands.len() as u32;
                for &id in cands.iter().take(SHORT_CAP) {
                    if let Some((k, ex)) = self.check(id, &terms) {
                        hits.push(Hit { id, kind: if ex { Kind::Exact } else { k }, score: self.score(id, k, ex) });
                    }
                }
                // Entries the user picked before compete whatever their depth.
                for (&id, _) in self.pick_of.iter() {
                    if cands.len() > SHORT_CAP && cands[SHORT_CAP..].binary_search(&id).is_ok() {
                        if let Some((k, ex)) = self.check(id, &terms) {
                            hits.push(Hit { id, kind: if ex { Kind::Exact } else { k }, score: self.score(id, k, ex) });
                        }
                    }
                }
            } else {
                let mut done = false;
                if cands.len() > LARGE {
                    // Many names hold the text: like a short query, look at
                    // the shallowest only (entries are numbered breadth
                    // first). First the names in which every term starts a
                    // word, which always rank above the others (picks aside,
                    // checked one by one); then, if they do not fill the
                    // answer, the names that hold it anywhere.
                    let mut pre: Vec<u32> = cands.to_vec();
                    let mut tmp = Vec::new();
                    let mut l = Vec::new();
                    for t in &texts {
                        self.list(word_key(&t[..t.len().min(2)]), b, &mut tmp);
                        intersect(&pre, b, &mut l);
                        std::mem::swap(&mut pre, &mut l);
                    }
                    let pre = &pre[..pre.len().min(LARGE)];
                    for &id in pre {
                        if let Some((k, ex)) = self.check(id, &terms) {
                            hits.push(Hit { id, kind: if ex { Kind::Exact } else { k }, score: self.score(id, k, ex) });
                        }
                    }
                    if hits.len() < limit {
                        for &id in &cands[..LARGE] {
                            if pre.binary_search(&id).is_err() {
                                if let Some((k, ex)) = self.check(id, &terms) {
                                    hits.push(Hit { id, kind: if ex { Kind::Exact } else { k }, score: self.score(id, k, ex) });
                                }
                            }
                        }
                    }
                    for (&id, _) in self.pick_of.iter() {
                        if cands.binary_search(&id).is_ok() && !hits.iter().any(|h| h.id == id) {
                            if let Some((k, ex)) = self.check(id, &terms) {
                                hits.push(Hit { id, kind: if ex { Kind::Exact } else { k }, score: self.score(id, k, ex) });
                            }
                        }
                    }
                    ans.total = cands.len() as u32;
                    ans.estimate = true;
                    done = true;
                }
                if !done {
                    for &id in cands {
                        if let Some((k, ex)) = self.check(id, &terms) {
                            hits.push(Hit { id, kind: if ex { Kind::Exact } else { k }, score: self.score(id, k, ex) });
                        }
                    }
                    ans.total = hits.len() as u32;
                }
            }
        }
        // Fuzzy, over everything, only when little else matched.
        let joined: Vec<u8> = texts.concat();
        if ans.total < FUZZY_BELOW && joined.len() >= 3 {
            ans.fuzzy = true;
            let qm = mask_of(&joined);
            let t0 = Instant::now();
            let before = hits.len();
            let n = self.mask.len();
            let mut start = 1;
            'outer: while start < n {
                let end = (start + 16384).min(n);
                if t0.elapsed() > FUZZY_BUDGET {
                    ans.cut = true;
                    break;
                }
                for i in start..end {
                    if self.mask[i] & qm != qm {
                        continue;
                    }
                    let id = i as u32;
                    if self.flags[i] & F_DEAD == 0 && subsequence(&joined, self.folded_name(id)) && !hits[..before].iter().any(|h| h.id == id) {
                        hits.push(Hit { id, kind: Kind::Fuzzy, score: self.score(id, Kind::Fuzzy, false) });
                        ans.total += 1;
                        if hits.len() > 20_000 {
                            ans.cut = true;
                            break 'outer;
                        }
                    }
                }
                start = end;
            }
        }
        // The best `limit`, best first; ties to the shallower (lower) entry.
        let cmp = |x: &Hit, y: &Hit| y.score.cmp(&x.score).then(x.id.cmp(&y.id));
        if hits.len() > limit {
            hits.select_nth_unstable_by(limit - 1, cmp);
            hits.truncate(limit);
        }
        hits.sort_unstable_by(cmp);
        ans.rows = hits;
        ans
    }

    // ---- changes ----

    /// Adds an entry under `parent` (a live folder). Its keys go to the
    /// plain lists until the next build.
    pub fn add(&mut self, parent: u32, name: &[u8], dir: Option<Dir>) -> u32 {
        let id = self.push_entry(parent, name, dir);
        self.add_keys(id);
        id
    }

    fn add_keys(&mut self, id: u32) {
        let f = self.folded_name(id).to_vec();
        let raw = self.raw_name(id).to_vec();
        let mut keys = Vec::new();
        keys_of(&raw, &f, &mut keys);
        for k in keys {
            let v = self.overlay.entry(k).or_default();
            match v.binary_search(&id) {
                Ok(_) => {}
                Err(at) => v.insert(at, id),
            }
        }
    }

    /// Removes an entry and everything below it.
    pub fn remove(&mut self, id: u32) {
        if id == 0 || !self.alive(id) {
            return;
        }
        let p = self.parent[id as usize];
        if let Some(ps) = self.dir.get_mut(&p) {
            ps.children.retain(|&c| c != id);
        }
        let mut stack = vec![id];
        while let Some(x) = stack.pop() {
            if !self.alive(x) {
                continue;
            }
            self.flags[x as usize] |= F_DEAD;
            self.live -= 1;
            self.pick_of.remove(&x);
            if let Some(ds) = self.dir.remove(&x) {
                if self.dirs.get(&ds.dir.ino) == Some(&x) {
                    self.dirs.remove(&ds.dir.ino);
                }
                stack.extend(ds.children);
            }
        }
    }

    /// Moves a folder (with what it holds) under another folder, or gives
    /// it another name: one entry changes, not one per entry below it.
    pub fn move_to(&mut self, id: u32, new_parent: u32, name: &[u8]) {
        let old = self.parent[id as usize];
        if old != new_parent {
            if let Some(ps) = self.dir.get_mut(&old) {
                ps.children.retain(|&c| c != id);
            }
            if let Some(ps) = self.dir.get_mut(&new_parent) {
                ps.children.push(id);
            }
            self.parent[id as usize] = new_parent;
            // Depth is for ranking only; set it again below the moved folder.
            let mut stack = vec![id];
            while let Some(x) = stack.pop() {
                let p = self.parent[x as usize];
                self.depth[x as usize] = self.depth[p as usize].saturating_add(1);
                stack.extend_from_slice(self.children(x));
            }
        }
        if self.raw_name(id) != name {
            self.f_at[id as usize] = self.folded.len() as u32;
            let before = self.folded.len();
            fold::fold(name, &mut self.folded);
            self.f_len[id as usize] = (self.folded.len() - before) as u16;
            self.r_at[id as usize] = self.raw.len() as u32;
            self.raw.extend_from_slice(name);
            self.r_len[id as usize] = name.len() as u16;
            self.mask[id as usize] = mask_of(&self.folded[before..]);
            self.add_keys(id);
        }
    }

    pub fn set_dir(&mut self, id: u32, d: Dir) {
        if let Some(ds) = self.dir.get_mut(&id) {
            if ds.dir.ino != d.ino {
                if self.dirs.get(&ds.dir.ino) == Some(&id) {
                    self.dirs.remove(&ds.dir.ino);
                }
                self.dirs.insert(d.ino, id);
            }
            ds.dir = d;
        }
    }

    /// Records that an entry was opened from the launcher.
    pub fn pick(&mut self, id: u32) {
        if !self.alive(id) {
            return;
        }
        let c = self.picks.entry(self.rel_path(id)).or_insert(0);
        *c = c.saturating_add(1);
        let c = *c;
        self.pick_of.insert(id, c);
    }

    // ---- storage (store.rs) ----

    pub(crate) fn parts(&self) -> Parts<'_> {
        Parts {
            folded: &self.folded,
            raw: &self.raw,
            f_at: &self.f_at,
            f_len: &self.f_len,
            r_at: &self.r_at,
            r_len: &self.r_len,
            parent: &self.parent,
            flags: &self.flags,
            depth: &self.depth,
            mask: &self.mask,
            keys: &self.post.keys,
            at: &self.post.at,
            n: &self.post.n,
            blob: &self.post.blob,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_parts(root: Vec<u8>, p: OwnedParts, dirs: Vec<(u32, Dir)>, picks: HashMap<Vec<u8>, u32>) -> Result<Index, String> {
        let n = p.parent.len();
        let same = [p.f_at.len(), p.f_len.len(), p.r_at.len(), p.r_len.len(), p.flags.len(), p.depth.len(), p.mask.len()];
        if n == 0 || same.iter().any(|&l| l != n) || p.keys.len() != p.at.len() || p.keys.len() != p.n.len() {
            return Err("lengths disagree".into());
        }
        for i in 0..n {
            if p.f_at[i] as usize + p.f_len[i] as usize > p.folded.len() || p.r_at[i] as usize + p.r_len[i] as usize > p.raw.len() {
                return Err(format!("entry {i}: name out of bounds"));
            }
            let par = p.parent[i];
            if (i == 0) != (par == NONE) || (par != NONE && par as usize >= i) {
                return Err(format!("entry {i}: bad parent"));
            }
        }
        if p.keys.windows(2).any(|w| w[0] >= w[1]) || p.at.iter().any(|&a| a as usize > p.blob.len()) {
            return Err("keys out of order".into());
        }
        let mut ix = Index::empty(root);
        ix.folded = p.folded;
        ix.raw = p.raw;
        ix.f_at = p.f_at;
        ix.f_len = p.f_len;
        ix.r_at = p.r_at;
        ix.r_len = p.r_len;
        ix.parent = p.parent;
        ix.flags = p.flags;
        ix.depth = p.depth;
        ix.mask = p.mask;
        ix.post = Postings { keys: p.keys, at: p.at, n: p.n, blob: p.blob, plain: None };
        // The lists are not decoded here (that would cost most of the load):
        // decoding stops at the end of the blob, and every entry number a
        // list gives is checked where it is used (`check`).
        if ix.post.at.windows(2).any(|w| w[0] > w[1]) {
            return Err("lists out of order".into());
        }
        for (id, d) in dirs {
            if id as usize >= n || ix.flags[id as usize] & F_DIR == 0 {
                return Err(format!("folder {id} is not a folder"));
            }
            ix.dirs.insert(d.ino, id);
            ix.dir.insert(id, DirState { dir: d, children: Vec::new() });
        }
        if !ix.dir.contains_key(&0) {
            return Err("no root folder".into());
        }
        for i in 1..n as u32 {
            if ix.flags[i as usize] & F_DEAD == 0 {
                let par = ix.parent[i as usize];
                match ix.dir.get_mut(&par) {
                    Some(ds) => ds.children.push(i),
                    None => return Err(format!("entry {i}: its parent is not a folder")),
                }
                ix.live += 1;
            }
        }
        ix.picks = picks;
        ix.resolve_picks();
        Ok(ix)
    }
}

pub(crate) struct Parts<'a> {
    pub folded: &'a [u8],
    pub raw: &'a [u8],
    pub f_at: &'a [u32],
    pub f_len: &'a [u16],
    pub r_at: &'a [u32],
    pub r_len: &'a [u16],
    pub parent: &'a [u32],
    pub flags: &'a [u8],
    pub depth: &'a [u8],
    pub mask: &'a [u32],
    pub keys: &'a [u32],
    pub at: &'a [u32],
    pub n: &'a [u32],
    pub blob: &'a [u8],
}

#[derive(Default)]
pub(crate) struct OwnedParts {
    pub folded: Vec<u8>,
    pub raw: Vec<u8>,
    pub f_at: Vec<u32>,
    pub f_len: Vec<u16>,
    pub r_at: Vec<u32>,
    pub r_len: Vec<u16>,
    pub parent: Vec<u32>,
    pub flags: Vec<u8>,
    pub depth: Vec<u8>,
    pub mask: Vec<u32>,
    pub keys: Vec<u32>,
    pub at: Vec<u32>,
    pub n: Vec<u32>,
    pub blob: Vec<u8>,
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A tree from paths ("a/b/c.txt"); a path ending in '/' is a folder.
    pub fn tree(paths: &[&str]) -> Vec<Node> {
        let mut nodes = vec![Node { parent: NONE, name: Vec::new(), dir: Some(Dir { ino: 256, ctime: (1, 0) }) }];
        let mut at: HashMap<String, u32> = HashMap::new();
        let mut ino = 1000;
        for p in paths {
            let is_dir = p.ends_with('/');
            let parts: Vec<&str> = p.trim_end_matches('/').split('/').collect();
            let mut parent = 0u32;
            let mut sofar = String::new();
            for (i, part) in parts.iter().enumerate() {
                sofar.push('/');
                sofar.push_str(part);
                let last = i + 1 == parts.len();
                if let Some(&x) = at.get(&sofar) {
                    parent = x;
                    continue;
                }
                ino += 1;
                let d = if !last || is_dir { Some(Dir { ino, ctime: (1, 0) }) } else { None };
                nodes.push(Node { parent, name: part.as_bytes().to_vec(), dir: d });
                parent = nodes.len() as u32 - 1;
                at.insert(sofar.clone(), parent);
            }
        }
        nodes
    }

    pub fn names(ix: &Index, q: &str) -> Vec<String> {
        let mut s = Scratch::default();
        ix.query(q, 50, &mut s).rows.iter().map(|h| String::from_utf8_lossy(&ix.rel_path(h.id)).into_owned()).collect()
    }

    fn sample(plain: bool) -> Index {
        let nodes = tree(&[
            "Documents/Project Proposal 2023 v2.pdf",
            "Documents/Résumé.pdf",
            "Documents/taxes/receipt.pdf",
            "Pictures/2024/IMG_20240312_154233.jpg",
            "Projects/rouge/src/main.rs",
            "Projects/rouge/src/ProjectPlan.md",
            "Music/Artist/01 Song.flac",
            "東京の写真.jpg",
            "report.txt",
            "deep/a/b/c/d/report.txt",
        ]);
        Index::build(b"/home/u/user".to_vec(), &nodes, HashMap::new(), plain)
    }

    #[test]
    fn substring_word_start_and_accents() {
        for plain in [false, true] {
            let ix = sample(plain);
            assert_eq!(names(&ix, "resume"), ["Documents/Résumé.pdf"]);
            assert_eq!(names(&ix, "RÉSU"), ["Documents/Résumé.pdf"]);
            let r = names(&ix, "report");
            assert_eq!(r[0], "report.txt");
            assert_eq!(r[1], "deep/a/b/c/d/report.txt");
            assert_eq!(names(&ix, "東京"), ["東京の写真.jpg"]);
            assert_eq!(names(&ix, "写真"), ["東京の写真.jpg"]);
            assert_eq!(names(&ix, "proj prop"), ["Documents/Project Proposal 2023 v2.pdf"]);
            assert!(names(&ix, "plan").contains(&"Projects/rouge/src/ProjectPlan.md".to_string()));
        }
    }

    #[test]
    fn one_or_two_characters_match_word_starts_only() {
        let ix = sample(false);
        let r = names(&ix, "re");
        assert!(r.contains(&"report.txt".to_string()));
        assert!(r.contains(&"Documents/taxes/receipt.pdf".to_string()));
        assert!(r.contains(&"Documents/Résumé.pdf".to_string()));
        // "Project Proposal" has no word starting with "re"; "ProjectPlan" neither.
        assert!(!r.iter().any(|x| x.contains("Proposal")));
        let p = names(&ix, "pl");
        assert!(p.contains(&"Projects/rouge/src/ProjectPlan.md".to_string()));
        let s = names(&ix, "2");
        assert!(s.contains(&"Pictures/2024".to_string()));
        assert!(s.contains(&"Documents/Project Proposal 2023 v2.pdf".to_string()));
        let one = names(&ix, "東");
        assert_eq!(one, ["東京の写真.jpg"]);
    }

    #[test]
    fn fuzzy_only_when_little_else_matches() {
        let ix = sample(false);
        let mut s = Scratch::default();
        let a = ix.query("prjprop", 50, &mut s);
        assert!(a.fuzzy);
        assert_eq!(ix.rel_path(a.rows[0].id), b"Documents/Project Proposal 2023 v2.pdf");
        assert_eq!(a.rows[0].kind, Kind::Fuzzy);
        // Two names hold "report": fewer than FUZZY_BELOW, so the fuzzy pass
        // runs too, and its rows come after the substring ones.
        let b = ix.query("report", 50, &mut s);
        assert!(b.fuzzy);
        assert!(b.rows.iter().take(2).all(|h| h.kind != Kind::Fuzzy));
        assert!(b.rows.iter().skip(2).all(|h| h.kind == Kind::Fuzzy));
    }

    #[test]
    fn exact_names_come_first() {
        let ix = sample(false);
        let r = names(&ix, "main");
        assert_eq!(r[0], "Projects/rouge/src/main.rs");
        let mut s = Scratch::default();
        assert_eq!(ix.query("main", 5, &mut s).rows[0].kind, Kind::Exact);
    }

    #[test]
    fn changes_apply_and_a_rebuild_keeps_them() {
        let mut ix = sample(false);
        let d = (1..ix.slots() as u32).find(|&i| ix.raw_name(i) == b"Documents").unwrap();
        let n = ix.add(d, b"Quarterly Budget.xlsx", None);
        assert_eq!(names(&ix, "budget"), ["Documents/Quarterly Budget.xlsx"]);
        assert!(names(&ix, "qu").contains(&"Documents/Quarterly Budget.xlsx".to_string()));
        ix.remove(n);
        assert!(names(&ix, "budget").is_empty());
        // Move a folder: everything below it follows, one entry changed.
        let taxes = (1..ix.slots() as u32).find(|&i| ix.raw_name(i) == b"taxes").unwrap();
        let pics = (1..ix.slots() as u32).find(|&i| ix.raw_name(i) == b"Pictures").unwrap();
        ix.move_to(taxes, pics, b"Impots");
        assert_eq!(names(&ix, "receipt"), ["Pictures/Impots/receipt.pdf"]);
        assert_eq!(names(&ix, "impots"), ["Pictures/Impots"]);
        assert!(names(&ix, "taxes").is_empty());
        assert!(!names(&ix, "ta").iter().any(|x| x.ends_with("Impots")));
        // A rebuild from the live table answers the same.
        let before = ix.len();
        let rebuilt = Index::build(ix.root.clone(), &ix.nodes(), HashMap::new(), false);
        assert_eq!(rebuilt.len(), before);
        assert_eq!(names(&rebuilt, "receipt"), ["Pictures/Impots/receipt.pdf"]);
        assert_eq!(rebuilt.overlay_len(), 0);
    }

    #[test]
    fn picks_raise_an_entry() {
        let mut ix = sample(false);
        let deep = (1..ix.slots() as u32).find(|&i| ix.rel_path(i) == b"deep/a/b/c/d/report.txt").unwrap();
        assert_eq!(names(&ix, "report")[0], "report.txt");
        ix.pick(deep);
        ix.pick(deep);
        assert_eq!(names(&ix, "report")[0], "deep/a/b/c/d/report.txt");
        // Picks are kept by path, so they survive a rebuild.
        let rebuilt = Index::build(ix.root.clone(), &ix.nodes(), ix.picks.clone(), false);
        assert_eq!(names(&rebuilt, "report")[0], "deep/a/b/c/d/report.txt");
    }
}
