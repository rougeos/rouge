//! A minimal tar reader and writer. Entries are copied with their header
//! blocks byte for byte, so that a file's metadata (owner, mode, time,
//! extended attributes) is exactly what the input said. Only POSIX (ustar
//! and PAX) archives are read: GNU long-name headers and global PAX headers
//! are refused rather than guessed at.

use std::io::{self, Read, Write};

pub const BLOCK: usize = 512;

pub fn padded(n: u64) -> u64 {
    n.div_ceil(BLOCK as u64) * BLOCK as u64
}

pub struct Entry {
    /// The header blocks as read: any PAX header and its records, then the
    /// ustar header. The data follows them in the archive.
    pub raw: Vec<u8>,
    pub path: String,
    pub link: String,
    pub kind: u8,
    pub size: u64,
    pub mode: u32,
    pub uid: u64,
    pub gid: u64,
    pub mtime: i64,
    /// The PAX records carry the size, which `set_size` cannot change.
    pub pax_size: bool,
}

impl Entry {
    pub fn is_dir(&self) -> bool {
        self.kind == b'5'
    }
    pub fn is_reg(&self) -> bool {
        self.kind == b'0' || self.kind == 0 || self.kind == b'7'
    }
    pub fn is_hardlink(&self) -> bool {
        self.kind == b'1'
    }
    pub fn is_symlink(&self) -> bool {
        self.kind == b'2'
    }
    /// Change the data size recorded in the ustar header.
    pub fn set_size(&mut self, size: u64) -> io::Result<()> {
        if self.pax_size {
            return Err(bad(format!("{}: size in PAX records, not supported", self.path)));
        }
        let n = self.raw.len();
        let h = &mut self.raw[n - BLOCK..];
        put_octal(&mut h[124..136], size)?;
        set_checksum(h);
        self.size = size;
        Ok(())
    }
}

fn bad(msg: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

/// Normalise a path from an archive: no leading "./" or "/", no trailing "/".
pub fn clean(p: &str) -> String {
    let mut s = p;
    loop {
        if let Some(r) = s.strip_prefix("./") {
            s = r;
        } else if let Some(r) = s.strip_prefix('/') {
            s = r;
        } else {
            break;
        }
    }
    s.trim_end_matches('/').to_string()
}

fn cstr(b: &[u8]) -> &[u8] {
    match b.iter().position(|&c| c == 0) {
        Some(i) => &b[..i],
        None => b,
    }
}

fn number(b: &[u8]) -> io::Result<u64> {
    if b[0] & 0x80 != 0 {
        // base-256
        let mut v: u64 = (b[0] & 0x7f) as u64;
        for &c in &b[1..] {
            v = v.checked_shl(8).ok_or_else(|| bad("number too large".into()))? | c as u64;
        }
        return Ok(v);
    }
    let s = std::str::from_utf8(cstr(b)).map_err(|_| bad("bad number".into()))?;
    let s = s.trim_matches(|c| c == ' ' || c == '\0');
    if s.is_empty() {
        return Ok(0);
    }
    u64::from_str_radix(s, 8).map_err(|_| bad(format!("bad octal number {s:?}")))
}

fn put_octal(field: &mut [u8], v: u64) -> io::Result<()> {
    let w = field.len() - 1;
    let s = format!("{:0w$o}", v, w = w);
    if s.len() > w {
        return Err(bad(format!("{v} does not fit a {w}-digit field")));
    }
    field[..w].copy_from_slice(s.as_bytes());
    field[w] = 0;
    Ok(())
}

fn set_checksum(h: &mut [u8]) {
    for b in &mut h[148..156] {
        *b = b' ';
    }
    let sum: u32 = h.iter().map(|&b| b as u32).sum();
    let s = format!("{:06o}\0 ", sum);
    h[148..156].copy_from_slice(s.as_bytes());
}

fn checksum_ok(h: &[u8]) -> bool {
    let stored = match number(&h[148..156]) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let sum: u64 = h
        .iter()
        .enumerate()
        .map(|(i, &b)| if (148..156).contains(&i) { b' ' as u64 } else { b as u64 })
        .sum();
    sum == stored
}

fn read_full<R: Read>(r: &mut R, buf: &mut [u8]) -> io::Result<bool> {
    let mut n = 0;
    while n < buf.len() {
        match r.read(&mut buf[n..])? {
            0 if n == 0 => return Ok(false),
            0 => return Err(bad("archive ends inside a block".into())),
            k => n += k,
        }
    }
    Ok(true)
}

fn parse_pax(d: &[u8]) -> io::Result<Vec<(String, Vec<u8>)>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < d.len() {
        let sp = d[i..].iter().position(|&c| c == b' ').ok_or_else(|| bad("bad PAX record".into()))? + i;
        let len: usize = std::str::from_utf8(&d[i..sp])
            .ok()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| bad("bad PAX record length".into()))?;
        if len == 0 || i + len > d.len() || d[i + len - 1] != b'\n' {
            return Err(bad("bad PAX record".into()));
        }
        let rec = &d[sp + 1..i + len - 1];
        let eq = rec.iter().position(|&c| c == b'=').ok_or_else(|| bad("bad PAX record".into()))?;
        let key = String::from_utf8(rec[..eq].to_vec()).map_err(|_| bad("bad PAX key".into()))?;
        out.push((key, rec[eq + 1..].to_vec()));
        i += len;
    }
    Ok(out)
}

pub struct Reader<R: Read> {
    r: R,
}

impl<R: Read> Reader<R> {
    pub fn new(r: R) -> Self {
        Reader { r }
    }

    /// The next entry's header, or None at the end-of-archive marker or at
    /// the end of the input (build-oci leaves the marker out). The caller
    /// must then consume the data with `data`, `skip` or `copy`.
    pub fn next(&mut self) -> io::Result<Option<Entry>> {
        let mut raw = Vec::new();
        let mut pax: Vec<(String, Vec<u8>)> = Vec::new();
        loop {
            let mut b = [0u8; BLOCK];
            if !read_full(&mut self.r, &mut b)? {
                if raw.is_empty() {
                    return Ok(None);
                }
                return Err(bad("archive ends after a PAX header".into()));
            }
            if b.iter().all(|&c| c == 0) {
                if raw.is_empty() {
                    return Ok(None);
                }
                return Err(bad("zero block after a PAX header".into()));
            }
            if !checksum_ok(&b) {
                return Err(bad("bad header checksum".into()));
            }
            let kind = b[156];
            match kind {
                b'x' => {
                    let n = number(&b[124..136])?;
                    raw.extend_from_slice(&b);
                    let mut d = vec![0u8; padded(n) as usize];
                    if !read_full(&mut self.r, &mut d)? {
                        return Err(bad("archive ends inside PAX records".into()));
                    }
                    pax.extend(parse_pax(&d[..n as usize])?);
                    raw.extend_from_slice(&d);
                    continue;
                }
                b'g' | b'L' | b'K' => {
                    return Err(bad(format!("unsupported header type {:?}", kind as char)));
                }
                _ => {}
            }
            raw.extend_from_slice(&b);
            let name = cstr(&b[0..100]);
            let mut path = if &b[257..262] == b"ustar" && b[345] != 0 {
                let mut p = cstr(&b[345..500]).to_vec();
                p.push(b'/');
                p.extend_from_slice(name);
                p
            } else {
                name.to_vec()
            };
            let mut link = cstr(&b[157..257]).to_vec();
            let mut size = number(&b[124..136])?;
            let mut mtime = number(&b[136..148])? as i64;
            let mut uid = number(&b[108..116])?;
            let mut gid = number(&b[116..124])?;
            let mut pax_size = false;
            for (k, v) in &pax {
                let num = || -> io::Result<u64> {
                    std::str::from_utf8(v).ok().and_then(|s| s.parse().ok()).ok_or_else(|| bad(format!("bad PAX {k}")))
                };
                match k.as_str() {
                    "path" => path = v.clone(),
                    "linkpath" => link = v.clone(),
                    "size" => {
                        size = num()?;
                        pax_size = true;
                    }
                    "uid" => uid = num()?,
                    "gid" => gid = num()?,
                    "mtime" => {
                        // Whole seconds: composefs keeps no more.
                        let s = std::str::from_utf8(v).map_err(|_| bad("bad PAX mtime".into()))?;
                        mtime = s.split('.').next().unwrap_or("0").parse().map_err(|_| bad("bad PAX mtime".into()))?;
                    }
                    _ => {}
                }
            }
            let path = String::from_utf8(path).map_err(|_| bad("path is not UTF-8".into()))?;
            let link = String::from_utf8(link).map_err(|_| bad("link is not UTF-8".into()))?;
            let mode = number(&b[100..108])? as u32;
            let size = if kind == b'1' || kind == b'2' || kind == b'5' { 0 } else { size };
            let link = if kind == b'1' { clean(&link) } else { link };
            return Ok(Some(Entry {
                raw,
                path: clean(&path),
                link,
                kind,
                size,
                mode,
                uid,
                gid,
                mtime,
                pax_size,
            }));
        }
    }

    /// Read the entry's data into `buf`.
    pub fn data(&mut self, e: &Entry, buf: &mut Vec<u8>) -> io::Result<()> {
        buf.resize(e.size as usize, 0);
        self.r.read_exact(buf)?;
        self.skip_bytes(padded(e.size) - e.size)
    }

    pub fn skip(&mut self, e: &Entry) -> io::Result<()> {
        self.skip_bytes(padded(e.size))
    }

    fn skip_bytes(&mut self, n: u64) -> io::Result<()> {
        let got = io::copy(&mut (&mut self.r).take(n), &mut io::sink())?;
        if got != n {
            return Err(bad("archive ends inside data".into()));
        }
        Ok(())
    }
}

/// Write data padded to whole blocks.
pub fn write_data<W: Write>(w: &mut W, data: &[u8]) -> io::Result<()> {
    w.write_all(data)?;
    let pad = (padded(data.len() as u64) - data.len() as u64) as usize;
    w.write_all(&[0u8; BLOCK][..pad])
}

/// Header blocks for a new entry. Names that do not fit the ustar fields go
/// into a PAX header, as Python's tarfile writes them.
#[allow(clippy::too_many_arguments)]
pub fn header(path: &str, kind: u8, link: &str, size: u64, mode: u32, uid: u64, gid: u64, mtime: i64) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut records = Vec::new();
    let mut name = path.to_string();
    if kind == b'5' {
        name.push('/');
    }
    if name.len() > 100 || !name.is_ascii() {
        records.push(("path", name.clone()));
    }
    if link.len() > 100 || !link.is_ascii() {
        records.push(("linkpath", link.to_string()));
    }
    if !records.is_empty() {
        let mut d = Vec::new();
        for (k, v) in records {
            let body = format!(" {k}={v}\n");
            let mut len = body.len() + 1;
            loop {
                let l = format!("{len}").len() + body.len();
                if l == len {
                    break;
                }
                len = l;
            }
            d.extend_from_slice(format!("{len}{body}").as_bytes());
        }
        let mut h = [0u8; BLOCK];
        fill(&mut h, "././@PaxHeader", b'x', "", d.len() as u64, 0o644, 0, 0, mtime.max(0) as u64)?;
        out.extend_from_slice(&h);
        out.extend_from_slice(&d);
        out.resize(out.len() + (padded(d.len() as u64) as usize - d.len()), 0);
    }
    let mut h = [0u8; BLOCK];
    let short = |s: &str| -> String { s.chars().take(100).filter(|c| c.is_ascii()).collect() };
    fill(&mut h, &short(&name), kind, &short(link), size, mode, uid, gid, mtime.max(0) as u64)?;
    out.extend_from_slice(&h);
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn fill(h: &mut [u8; BLOCK], name: &str, kind: u8, link: &str, size: u64, mode: u32, uid: u64, gid: u64, mtime: u64) -> io::Result<()> {
    let n = name.as_bytes();
    h[..n.len().min(100)].copy_from_slice(&n[..n.len().min(100)]);
    put_octal(&mut h[100..108], mode as u64 & 0o7777)?;
    put_octal(&mut h[108..116], uid)?;
    put_octal(&mut h[116..124], gid)?;
    put_octal(&mut h[124..136], size)?;
    put_octal(&mut h[136..148], mtime)?;
    h[156] = kind;
    let l = link.as_bytes();
    h[157..157 + l.len().min(100)].copy_from_slice(&l[..l.len().min(100)]);
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    put_octal(&mut h[329..337], 0)?;
    put_octal(&mut h[337..345], 0)?;
    set_checksum(h);
    Ok(())
}

/// The end of an archive: two zero blocks, then zeros to a multiple of
/// 10,240 bytes (the record size tar and Python's tarfile use).
pub fn end_bytes(written: u64) -> usize {
    let n = written + 2 * BLOCK as u64;
    (n.div_ceil(10240) * 10240 - written) as usize
}
