//! The saved index (spec 33 section 4.3): one file, `index`, in
//! `~/config/cache/rouge/file-index/`, inside the user's encrypted folder.
//! Written whole to a new file and renamed over the old one, so a save cut
//! short (a power cut) leaves the previous save. Labelled with the `user`
//! subvolume's UUID and the generation the next catch-up starts from.
//! Every length, offset and list is checked when it is read; a file that
//! fails a check is not used (the index is walked again).

use crate::index::{Dir, Index, OwnedParts};
use std::collections::HashMap;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::Path;

#[cfg(not(target_endian = "little"))]
compile_error!("the saved index is written in the machine's order, which is little-endian on every target");

const MAGIC: &[u8; 8] = b"RFIX\0\0\0\x01";

pub struct Label {
    pub uuid: [u8; 16],
    pub generation: u64,
}

fn bytes_of<T: Copy>(v: &[T]) -> &[u8] {
    // SAFETY: plain integers, viewed as their bytes.
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), std::mem::size_of_val(v)) }
}

fn put<T: Copy>(w: &mut impl Write, v: &[T]) -> io::Result<()> {
    w.write_all(&(v.len() as u64).to_le_bytes())?;
    w.write_all(bytes_of(v))
}

fn get<T: Copy + Default>(r: &mut impl Read, max: usize) -> io::Result<Vec<T>> {
    let mut b = [0u8; 8];
    r.read_exact(&mut b)?;
    let n = u64::from_le_bytes(b) as usize;
    if n > max {
        return Err(io::Error::other("a section is larger than the file"));
    }
    let mut v = vec![T::default(); n];
    // SAFETY: plain integers, filled from their bytes.
    let s = unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr().cast::<u8>(), n * std::mem::size_of::<T>()) };
    r.read_exact(s)?;
    Ok(v)
}

/// Writes the index (which must be freshly built: no removed entries, no
/// plain lists) to `dir/index`.
pub fn save(dir: &Path, ix: &Index, label: &Label) -> io::Result<u64> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join("index.new");
    let f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode_0600().open(&tmp)?;
    let mut w = BufWriter::with_capacity(1 << 20, f);
    w.write_all(MAGIC)?;
    w.write_all(&label.uuid)?;
    w.write_all(&label.generation.to_le_bytes())?;
    put(&mut w, &ix.root)?;
    let p = ix.parts();
    put(&mut w, p.folded)?;
    put(&mut w, p.raw)?;
    put(&mut w, p.f_at)?;
    put(&mut w, p.f_len)?;
    put(&mut w, p.r_at)?;
    put(&mut w, p.r_len)?;
    put(&mut w, p.parent)?;
    put(&mut w, p.flags)?;
    put(&mut w, p.depth)?;
    put(&mut w, p.mask)?;
    put(&mut w, p.keys)?;
    put(&mut w, p.at)?;
    put(&mut w, p.n)?;
    put(&mut w, p.blob)?;
    let mut ids = Vec::new();
    let mut inos = Vec::new();
    let mut secs = Vec::new();
    let mut nsecs = Vec::new();
    for (id, d) in ix.folders() {
        ids.push(id);
        inos.push(d.ino);
        secs.push(d.ctime.0);
        nsecs.push(d.ctime.1);
    }
    put(&mut w, &ids)?;
    put(&mut w, &inos)?;
    put(&mut w, &secs)?;
    put(&mut w, &nsecs)?;
    let mut picks = Vec::new();
    for (path, &c) in &ix.picks {
        picks.extend_from_slice(&c.to_le_bytes());
        picks.extend_from_slice(&(path.len() as u32).to_le_bytes());
        picks.extend_from_slice(path);
    }
    put(&mut w, &picks)?;
    w.write_all(MAGIC)?;
    let f = w.into_inner().map_err(|e| e.into_error())?;
    let size = f.metadata()?.len();
    drop(f);
    std::fs::rename(&tmp, dir.join("index"))?;
    Ok(size)
}

trait Mode0600 {
    fn mode_0600(&mut self) -> &mut Self;
}
impl Mode0600 for std::fs::OpenOptions {
    fn mode_0600(&mut self) -> &mut Self {
        use std::os::unix::fs::OpenOptionsExt;
        self.mode(0o600)
    }
}

/// Reads `dir/index`. Err if it is missing or fails any check.
pub fn load(dir: &Path) -> io::Result<(Index, Label)> {
    let f = std::fs::File::open(dir.join("index"))?;
    let max = f.metadata()?.len() as usize;
    let mut r = BufReader::with_capacity(1 << 20, f);
    let mut m = [0u8; 8];
    r.read_exact(&mut m)?;
    if &m != MAGIC {
        return Err(io::Error::other("not a saved index of this version"));
    }
    let mut uuid = [0u8; 16];
    r.read_exact(&mut uuid)?;
    let mut g = [0u8; 8];
    r.read_exact(&mut g)?;
    let root: Vec<u8> = get(&mut r, max)?;
    let p = OwnedParts {
        folded: get(&mut r, max)?,
        raw: get(&mut r, max)?,
        f_at: get(&mut r, max)?,
        f_len: get(&mut r, max)?,
        r_at: get(&mut r, max)?,
        r_len: get(&mut r, max)?,
        parent: get(&mut r, max)?,
        flags: get(&mut r, max)?,
        depth: get(&mut r, max)?,
        mask: get(&mut r, max)?,
        keys: get(&mut r, max)?,
        at: get(&mut r, max)?,
        n: get(&mut r, max)?,
        blob: get(&mut r, max)?,
    };
    let ids: Vec<u32> = get(&mut r, max)?;
    let inos: Vec<u64> = get(&mut r, max)?;
    let secs: Vec<i64> = get(&mut r, max)?;
    let nsecs: Vec<u32> = get(&mut r, max)?;
    if inos.len() != ids.len() || secs.len() != ids.len() || nsecs.len() != ids.len() {
        return Err(io::Error::other("folder records disagree"));
    }
    let dirs = (0..ids.len()).map(|i| (ids[i], Dir { ino: inos[i], ctime: (secs[i], nsecs[i]) })).collect();
    let pb: Vec<u8> = get(&mut r, max)?;
    let mut picks = HashMap::new();
    let mut off = 0;
    while off < pb.len() {
        if off + 8 > pb.len() {
            return Err(io::Error::other("picks damaged"));
        }
        let c = u32::from_le_bytes(pb[off..off + 4].try_into().unwrap());
        let l = u32::from_le_bytes(pb[off + 4..off + 8].try_into().unwrap()) as usize;
        if off + 8 + l > pb.len() {
            return Err(io::Error::other("picks damaged"));
        }
        picks.insert(pb[off + 8..off + 8 + l].to_vec(), c);
        off += 8 + l;
    }
    r.read_exact(&mut m)?;
    if &m != MAGIC {
        return Err(io::Error::other("the file ends early"));
    }
    let ix = Index::from_parts(root, p, dirs, picks).map_err(io::Error::other)?;
    Ok((ix, Label { uuid, generation: u64::from_le_bytes(g) }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::tests::{names, tree};

    #[test]
    fn saved_and_loaded_answers_the_same_and_damage_is_refused() {
        let d = std::env::temp_dir().join(format!("rfi-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let nodes = tree(&["Documents/Résumé.pdf", "Documents/taxes/receipt.pdf", "report.txt", "a/b/"]);
        let mut picks = HashMap::new();
        picks.insert(b"report.txt".to_vec(), 3);
        let ix = Index::build(b"/home/u/user".to_vec(), &nodes, picks, false);
        save(&d, &ix, &Label { uuid: [7; 16], generation: 42 }).unwrap();
        let (back, label) = load(&d).unwrap();
        assert_eq!(label.generation, 42);
        assert_eq!(label.uuid, [7; 16]);
        assert_eq!(back.len(), ix.len());
        assert_eq!(names(&back, "resume"), ["Documents/Résumé.pdf"]);
        assert_eq!(names(&back, "re")[0], "report.txt");
        assert_eq!(back.picks.get(&b"report.txt".to_vec()), Some(&3));
        // Every cut and every flipped byte is refused or loads something
        // whose checks passed; none may panic.
        let full = std::fs::read(d.join("index")).unwrap();
        for cut in [0, 7, 30, full.len() / 2, full.len() - 1] {
            std::fs::write(d.join("index"), &full[..cut]).unwrap();
            assert!(load(&d).is_err());
        }
        for i in (0..full.len()).step_by(7) {
            let mut b = full.clone();
            b[i] ^= 0xA5;
            std::fs::write(d.join("index"), &b).unwrap();
            if let Ok((ix, _)) = load(&d) {
                let _ = names(&ix, "re");
                let _ = names(&ix, "receipt");
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
