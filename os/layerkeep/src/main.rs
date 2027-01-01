//! layerkeep: cut a one-layer OCI image into layers by file owner, so that
//! an update downloads only the layers whose files changed.
//!
//!   layerkeep cut --layout DIR --owners FILE --config FILE
//!                 [--plan-out FILE] [--report FILE]
//!       Replace the image's one layer by layers, in place. Each file goes
//!       to the layer of its component: the element that installed it (from
//!       --owners), or, for a file no element installed or whose content
//!       differs from what its element installed (made or changed by an
//!       integration command), a "generated" component named after its
//!       directory. Which layer a component goes to depends only on the
//!       component and on --config (src/plan.rs). The plan is written to
//!       --plan-out and into the manifest, as annotations on each layer.
//!
//!   layerkeep reseal --layout DIR --root DIR --changes FILE --out DIR
//!                    --clamp-mtime SECONDS [--top-id ID]
//!       After sealing has changed a mounted copy of the image (--root),
//!       write the image again: the files listed as changed ("C path") are
//!       rewritten in the layer that holds them, the deleted ones ("D path")
//!       dropped from it, and the added ones ("A path") written into one new
//!       top layer. --changes is `podman diff` output. Layers with no change
//!       are kept as they are.
//!
//!   layerkeep plan --layout DIR
//!       Print the plan recorded in an image's manifest.
//!
//! Every output is a function of the inputs: the same image, owners, config
//! and plan give the same layers, byte for byte. The merged tree is the
//! input tree: each file is in exactly one layer, a hardlink goes with its
//! target, and a directory is written, with its original header, into every
//! layer that holds something under it.

mod oci;
mod plan;
mod tar;

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufReader, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

fn main() {
    if let Err(e) = run() {
        eprintln!("layerkeep: {e}");
        std::process::exit(1);
    }
}

struct Args {
    named: HashMap<String, String>,
}

impl Args {
    fn parse(v: &[String]) -> Res<Args> {
        let mut named = HashMap::new();
        let mut i = 0;
        while i < v.len() {
            let k = v[i].strip_prefix("--").ok_or_else(|| format!("unexpected argument {}", v[i]))?;
            let val = v.get(i + 1).ok_or_else(|| format!("--{k} needs a value"))?;
            named.insert(k.to_string(), val.clone());
            i += 2;
        }
        Ok(Args { named })
    }
    fn get(&self, k: &str) -> Res<&str> {
        Ok(self.named.get(k).ok_or_else(|| format!("--{k} is required"))?)
    }
    fn opt(&self, k: &str) -> Option<&str> {
        self.named.get(k).map(|s| s.as_str())
    }
}

fn run() -> Res<()> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let cmd = argv.first().map(|s| s.as_str()).unwrap_or("");
    let rest = if argv.is_empty() { &argv[..] } else { &argv[1..] };
    match cmd {
        "cut" => cut(&Args::parse(rest)?),
        "reseal" => reseal(&Args::parse(rest)?),
        "plan" => {
            let a = Args::parse(rest)?;
            let img = oci::Image::open(Path::new(a.get("layout")?))?;
            println!("{}", serde_json::to_string_pretty(&plan::plan_json(&plan_of(&img)?))?);
            Ok(())
        }
        _ => Err("usage: layerkeep cut|reseal|plan ... (see the source)".into()),
    }
}

fn read_json(p: &str) -> Res<Value> {
    let b = fs::read(p).map_err(|e| format!("{p}: {e}"))?;
    Ok(serde_json::from_slice(&b).map_err(|e| format!("{p}: {e}"))?)
}

/// The "generated" component for a path: its directory, at most three
/// levels deep (so usr/lib/modules/<version>/modules.dep is in
/// gen:usr/lib/modules whatever the kernel version).
fn generated(path: &str) -> String {
    let dir = path.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    if dir.is_empty() {
        return "gen:/".into();
    }
    let parts: Vec<&str> = dir.split('/').take(3).collect();
    format!("gen:{}", parts.join("/"))
}

const EMPTY_DIRS: &str = "gen:empty-directories";

fn ancestors(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/').map(move |(i, _)| &path[..i])
}

fn plan_of(img: &oci::Image) -> Res<Vec<plan::Layer>> {
    let mut out = Vec::new();
    for l in img.layers()? {
        let a = &l["annotations"];
        let (Some(id), Some(tier)) = (a[oci::ANN_ID].as_str(), a[oci::ANN_TIER].as_str()) else {
            return Err("a layer has no plan annotations".into());
        };
        if tier == "seal" {
            continue;
        }
        let comps = a[oci::ANN_COMPONENTS].as_str().unwrap_or("");
        out.push(plan::Layer {
            id: id.into(),
            tier: tier.into(),
            components: comps.split(',').filter(|c| !c.is_empty()).map(String::from).collect(),
        });
    }
    Ok(out)
}

fn ensure_dirs(w: &mut oci::LayerWriter, path: &str, dirs: &HashMap<String, Vec<u8>>) -> Res<()> {
    for a in ancestors(path) {
        if w.dirs.contains(a) {
            continue;
        }
        let raw = dirs.get(a).ok_or_else(|| format!("{path}: parent {a} has no directory entry before it"))?;
        w.write_all(raw)?;
        w.dirs.insert(a.to_string());
    }
    Ok(())
}

fn cut(a: &Args) -> Res<()> {
    let layout = PathBuf::from(a.get("layout")?);
    let cfg = plan::Config::parse(&read_json(a.get("config")?)?)?;
    let mut img = oci::Image::open(&layout)?;
    let layers = img.layers()?;
    if layers.len() != 1 {
        return Err(format!("the image has {} layers; cut takes a one-layer image", layers.len()).into());
    }
    let input = img.layer_path(&layers[0])?;

    // Owners: path -> (element, signature of what the element installed).
    let ov = read_json(a.get("owners")?)?;
    if ov["version"].as_u64() != Some(1) {
        return Err("owners: version 1 expected".into());
    }
    let elements: Vec<String> =
        ov["elements"].as_array().ok_or("owners: elements")?.iter().map(|e| e.as_str().unwrap_or("").to_string()).collect();
    let mut owners: HashMap<String, (usize, String)> = HashMap::new();
    for f in ov["files"].as_array().ok_or("owners: files")? {
        let p = f[0].as_str().ok_or("owners: path")?;
        let e = f[1].as_u64().ok_or("owners: element")? as usize;
        if e >= elements.len() {
            return Err("owners: element index out of range".into());
        }
        owners.insert(tar::clean(p), (e, f[2].as_str().unwrap_or("").to_string()));
    }

    // Pass 1: the component of every entry, and component sizes.
    let mut names: Vec<String> = Vec::new();
    let mut ids: HashMap<String, u32> = HashMap::new();
    let mut intern = |n: String, names: &mut Vec<String>| -> u32 {
        if let Some(&i) = ids.get(&n) {
            return i;
        }
        names.push(n.clone());
        ids.insert(n, (names.len() - 1) as u32);
        (names.len() - 1) as u32
    };
    let mut sizes: Vec<u64> = Vec::new();
    let mut assign: Vec<u32> = Vec::new();
    // For each entry: the path that decides its part of a split component
    // (a hardlink's target), and its size in the archive.
    let mut keys: Vec<String> = Vec::new();
    let mut esize: Vec<u64> = Vec::new();
    let mut dir_entries: Vec<(usize, String, u64)> = Vec::new();
    let mut nonempty: HashSet<String> = HashSet::new();
    let mut file_comp: HashMap<String, u32> = HashMap::new();
    let (mut owned_n, mut gen_n, mut changed_n) = (0u64, 0u64, 0u64);
    let mut buf = Vec::new();
    {
        let mut r = tar::Reader::new(BufReader::with_capacity(1 << 20, File::open(&input)?));
        while let Some(e) = r.next()? {
            let i = assign.len();
            if e.path.is_empty() {
                return Err("an entry for the root directory: normalise the layer first".into());
            }
            if e.is_dir() {
                dir_entries.push((i, e.path.clone(), e.raw.len() as u64));
                assign.push(u32::MAX);
                keys.push(e.path.clone());
                esize.push(e.raw.len() as u64);
                r.skip(&e)?;
                continue;
            }
            let comp = if e.is_hardlink() {
                *file_comp.get(&e.link).ok_or_else(|| format!("{}: hardlink to {}, not seen before", e.path, e.link))?
            } else {
                let name = match owners.get(&e.path) {
                    Some((el, sig)) => {
                        let same = if e.is_reg() {
                            r.data(&e, &mut buf)?;
                            *sig == format!("f:{}", oci::hex(&Sha256::digest(&buf)))
                        } else {
                            r.skip(&e)?;
                            if e.is_symlink() {
                                *sig == format!("l:{}", e.link)
                            } else {
                                sig == "o"
                            }
                        };
                        if same {
                            owned_n += 1;
                            elements[*el].clone()
                        } else {
                            changed_n += 1;
                            generated(&e.path)
                        }
                    }
                    None => {
                        r.skip(&e)?;
                        gen_n += 1;
                        generated(&e.path)
                    }
                };
                intern(name, &mut names)
            };
            if e.is_hardlink() {
                r.skip(&e)?;
            }
            if sizes.len() < names.len() {
                sizes.resize(names.len(), 0);
            }
            sizes[comp as usize] += e.raw.len() as u64 + tar::padded(e.size);
            if !e.is_hardlink() {
                file_comp.insert(e.path.clone(), comp);
            }
            for an in ancestors(&e.path) {
                nonempty.insert(an.to_string());
            }
            assign.push(comp);
            keys.push(if e.is_hardlink() { e.link.clone() } else { e.path.clone() });
            esize.push(e.raw.len() as u64 + tar::padded(e.size));
        }
    }
    // Directories with nothing but directories under them.
    for (i, p, n) in &dir_entries {
        if !nonempty.contains(p) {
            let c = intern(EMPTY_DIRS.into(), &mut names);
            if sizes.len() < names.len() {
                sizes.resize(names.len(), 0);
            }
            sizes[c as usize] += n;
            assign[*i] = c;
        }
    }
    // A component larger than the split size is cut by directory: its
    // files under one directory, split_depth levels deep, are a component
    // of their own (linux-firmware: one per vendor directory). The rule
    // depends on the component's own size only.
    if let Some(limit) = cfg.split {
        let big: HashSet<u32> = (0..names.len() as u32).filter(|&c| sizes[c as usize] >= limit && !names[c as usize].starts_with("gen:")).collect();
        for i in 0..assign.len() {
            let c = assign[i];
            if c == u32::MAX || !big.contains(&c) {
                continue;
            }
            let k = &keys[i];
            let dir = k.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
            let part: Vec<&str> = dir.split('/').take(cfg.split_depth).collect();
            let sub = format!("{}#{}", names[c as usize], part.join("/"));
            let n = intern(sub, &mut names);
            if sizes.len() < names.len() {
                sizes.resize(names.len(), 0);
            }
            sizes[c as usize] -= esize[i];
            sizes[n as usize] += esize[i];
            assign[i] = n;
        }
    }
    let comps: BTreeMap<String, u64> =
        names.iter().cloned().zip(sizes.iter().copied()).filter(|(_, s)| *s > 0).collect();

    // The plan.
    let (layout_plan, shared) = plan::fresh(&cfg, &comps)?;
    let mut report = json!({});
    report["big_but_shared"] = json!(shared);
    let mut layer_of: HashMap<u32, usize> = HashMap::new();
    for (li, l) in layout_plan.iter().enumerate() {
        for c in &l.components {
            layer_of.insert(ids[c], li);
        }
    }

    // Pass 2: write the layers.
    let mut writers: Vec<oci::LayerWriter> =
        (0..layout_plan.len()).map(|i| oci::LayerWriter::new(&layout, i)).collect::<Res<_>>()?;
    let mut dirs: HashMap<String, Vec<u8>> = HashMap::new();
    {
        let mut r = tar::Reader::new(BufReader::with_capacity(1 << 20, File::open(&input)?));
        let mut i = 0;
        while let Some(e) = r.next()? {
            let c = assign[i];
            i += 1;
            if e.is_dir() {
                dirs.insert(e.path.clone(), e.raw.clone());
            }
            if c == u32::MAX {
                r.skip(&e)?;
                continue;
            }
            let w = &mut writers[layer_of[&c]];
            ensure_dirs(w, &e.path, &dirs)?;
            w.write_all(&e.raw)?;
            if e.is_dir() {
                w.dirs.insert(e.path.clone());
                r.skip(&e)?;
            } else {
                r.data(&e, &mut buf)?;
                tar::write_data(w, &buf)?;
            }
        }
        if i != assign.len() {
            return Err("the layer changed between the two passes".into());
        }
    }
    let mut descs = Vec::new();
    let mut history = Vec::new();
    let created = img.config["created"].clone();
    let mut rl = Vec::new();
    for (w, l) in writers.into_iter().zip(&layout_plan) {
        let (d, s) = w.finish(&layout)?;
        let comps_s: Vec<&str> = l.components.iter().map(|s| s.as_str()).collect();
        descs.push(oci::layer_desc(
            &d,
            s,
            json!({oci::ANN_ID: l.id, oci::ANN_TIER: l.tier, oci::ANN_COMPONENTS: comps_s.join(",")}),
        ));
        history.push(json!({"created": created, "created_by": format!("layerkeep cut: {}", l.id)}));
        rl.push(json!({"id": l.id, "tier": l.tier, "components": l.components.len(), "bytes": s, "digest": d}));
        eprintln!("{:>12} {:>4} {} {}", s, l.components.len(), &d[7..19], l.id);
    }
    img.write(&layout, descs, history)?;
    fs::remove_file(&input)?;
    oci::prune(&layout, &img)?;

    let gens: BTreeMap<&String, u64> = comps.iter().filter(|(n, _)| n.starts_with("gen:")).map(|(n, &s)| (n, s)).collect();
    report["layers"] = json!(rl);
    report["files"] = json!({"owned": owned_n, "unowned": gen_n, "changed_by_integration": changed_n});
    report["generated_components"] = json!(gens);
    report["components"] = json!(comps.len());
    eprintln!(
        "layerkeep: {} layers, {} components; files owned {owned_n}, unowned {gen_n}, changed after install {changed_n}",
        layout_plan.len(),
        comps.len()
    );
    if let Some(p) = a.opt("plan-out") {
        fs::write(p, serde_json::to_string_pretty(&plan::plan_json(&layout_plan))? + "\n")?;
    }
    if let Some(p) = a.opt("report") {
        fs::write(p, serde_json::to_string_pretty(&report)? + "\n")?;
    }
    Ok(())
}

fn reseal(a: &Args) -> Res<()> {
    let src = PathBuf::from(a.get("layout")?);
    let root = PathBuf::from(a.get("root")?);
    let out = PathBuf::from(a.get("out")?);
    let clamp: i64 = a.get("clamp-mtime")?.parse()?;
    let top_id = a.opt("top-id").unwrap_or("seal").to_string();
    let mut img = oci::Image::open(&src)?;
    let layers = img.layers()?;

    let (mut changed, mut deleted, mut added) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for line in fs::read_to_string(a.get("changes")?)?.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (op, p) = line.split_once(' ').ok_or_else(|| format!("bad change line {line:?}"))?;
        let p = tar::clean(p.trim());
        match op {
            "C" => changed.insert(p),
            "D" => deleted.insert(p),
            "A" => added.insert(p),
            _ => return Err(format!("bad change line {line:?}").into()),
        };
    }

    // Pass A: which layers hold a changed or deleted file; every directory's
    // header; check that changed directories kept their metadata.
    let mut dirs: HashMap<String, Vec<u8>> = HashMap::new();
    let mut present: HashSet<String> = HashSet::new();
    let mut touched = vec![false; layers.len()];
    for (li, l) in layers.iter().enumerate() {
        let mut r = tar::Reader::new(BufReader::with_capacity(1 << 20, File::open(img.layer_path(l)?)?));
        while let Some(e) = r.next()? {
            r.skip(&e)?;
            if e.path.starts_with(".wh.") || e.path.contains("/.wh.") {
                return Err(format!("{}: whiteouts are not handled", e.path).into());
            }
            if e.is_dir() {
                dirs.entry(e.path.clone()).or_insert_with(|| e.raw.clone());
                if changed.contains(&e.path) {
                    let m = fs::symlink_metadata(root.join(&e.path))?;
                    if m.mtime() != e.mtime || m.mode() & 0o7777 != e.mode & 0o7777 || m.uid() as u64 != e.uid || m.gid() as u64 != e.gid {
                        return Err(format!("{}: directory metadata changed by sealing", e.path).into());
                    }
                }
            } else if deleted.contains(&e.path) || changed.contains(&e.path) {
                touched[li] = true;
            }
            present.insert(e.path);
        }
    }
    for p in deleted.iter().chain(changed.iter()) {
        if !present.contains(p) {
            return Err(format!("{p}: changed or deleted, but in no layer").into());
        }
    }
    let new: Vec<&String> = added.iter().filter(|p| !present.contains(*p)).collect();
    if added.len() != new.len() {
        return Err("a path listed as added is already in the image".into());
    }

    fs::create_dir_all(out.join("blobs").join("sha256"))?;
    let mut descs = Vec::new();
    let mut buf = Vec::new();
    let (mut n_changed, mut n_deleted) = (0, 0);
    for (li, l) in layers.iter().enumerate() {
        let path = img.layer_path(l)?;
        if !touched[li] {
            let dst = oci::blob_path(&out, l["digest"].as_str().unwrap())?;
            if !dst.exists() && fs::hard_link(&path, &dst).is_err() {
                fs::copy(&path, &dst)?;
            }
            descs.push(l.clone());
            continue;
        }
        let mut w = oci::LayerWriter::new(&out, li)?;
        let mut r = tar::Reader::new(BufReader::with_capacity(1 << 20, File::open(&path)?));
        while let Some(mut e) = r.next()? {
            if deleted.contains(&e.path) && !e.is_dir() {
                r.skip(&e)?;
                n_deleted += 1;
                continue;
            }
            if changed.contains(&e.path) && !e.is_dir() {
                let full = root.join(&e.path);
                let m = fs::symlink_metadata(&full)?;
                if m.mtime() != e.mtime || m.mode() & 0o7777 != e.mode & 0o7777 || m.uid() as u64 != e.uid || m.gid() as u64 != e.gid {
                    return Err(format!("{}: metadata changed by sealing; only content may change", e.path).into());
                }
                if e.is_reg() {
                    let data = fs::read(&full)?;
                    r.skip(&e)?;
                    e.set_size(data.len() as u64)?;
                    w.write_all(&e.raw)?;
                    tar::write_data(&mut w, &data)?;
                    n_changed += 1;
                    continue;
                }
                if e.is_symlink() && fs::read_link(&full)?.to_string_lossy() == e.link {
                    // Unchanged after all: copied below.
                } else {
                    return Err(format!("{}: only regular files may change", e.path).into());
                }
            }
            w.write_all(&e.raw)?;
            r.data(&e, &mut buf)?;
            tar::write_data(&mut w, &buf)?;
        }
        let (d, s) = w.finish(&out)?;
        let mut desc = l.clone();
        desc["digest"] = json!(d);
        desc["size"] = json!(s);
        descs.push(desc);
    }

    // The new files, in one top layer.
    let mut w = oci::LayerWriter::new(&out, layers.len())?;
    for p in &new {
        for an in ancestors(p) {
            if w.dirs.contains(an) {
                continue;
            }
            let raw = dirs.get(an).ok_or_else(|| format!("{p}: parent {an} neither in the image nor added before it"))?;
            w.write_all(raw)?;
            w.dirs.insert(an.to_string());
        }
        let full = root.join(p);
        let m = fs::symlink_metadata(&full)?;
        let mtime = m.mtime().min(clamp);
        let ft = m.file_type();
        if ft.is_dir() {
            w.write_all(&tar::header(p, b'5', "", 0, m.mode(), m.uid() as u64, m.gid() as u64, mtime)?)?;
            w.dirs.insert(p.to_string());
            dirs.insert(p.to_string(), Vec::new());
        } else if ft.is_file() {
            let data = fs::read(&full)?;
            w.write_all(&tar::header(p, b'0', "", data.len() as u64, m.mode(), m.uid() as u64, m.gid() as u64, mtime)?)?;
            tar::write_data(&mut w, &data)?;
        } else if ft.is_symlink() {
            let t = fs::read_link(&full)?.to_string_lossy().to_string();
            w.write_all(&tar::header(p, b'2', &t, 0, m.mode(), m.uid() as u64, m.gid() as u64, mtime)?)?;
        } else {
            return Err(format!("{p}: added, and not a file, directory or link").into());
        }
    }
    // A directory added before its files is written there; the map entry
    // for it is empty, which is never written twice in one layer.
    let top_n = new.len();
    let (d, s) = w.finish(&out)?;
    descs.push(oci::layer_desc(&d, s, json!({oci::ANN_ID: top_id, oci::ANN_TIER: "seal", oci::ANN_COMPONENTS: ""})));
    let mut history = img.config["history"].as_array().cloned().unwrap_or_default();
    history.push(json!({"created": img.config["created"].clone(), "created_by": format!("layerkeep reseal: {top_id}")}));
    img.write(&out, descs, history)?;
    eprintln!(
        "layerkeep: layers rewritten {}, files changed {n_changed}, deleted {n_deleted}, added {top_n} in a top layer of {s} bytes",
        touched.iter().filter(|&&t| t).count()
    );
    Ok(())
}
