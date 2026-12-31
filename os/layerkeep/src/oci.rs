//! An OCI image layout with one image: read its manifest and config, write
//! blobs, and write the image back with new layers.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

use crate::tar;
use crate::Res;

pub const LAYER_TYPE: &str = "application/vnd.oci.image.layer.v1.tar";
pub const ANN_ID: &str = "dev.layerkeep.layer";
pub const ANN_TIER: &str = "dev.layerkeep.tier";
pub const ANN_COMPONENTS: &str = "dev.layerkeep.components";

pub struct Image {
    pub dir: PathBuf,
    pub index: Value,
    pub manifest: Value,
    pub config: Value,
}

pub fn blob_path(dir: &Path, digest: &str) -> Res<PathBuf> {
    let hex = digest.strip_prefix("sha256:").ok_or_else(|| format!("unsupported digest {digest}"))?;
    Ok(dir.join("blobs").join("sha256").join(hex))
}

fn read_json(p: &Path) -> Res<Value> {
    let b = fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(serde_json::from_slice(&b).map_err(|e| format!("{}: {e}", p.display()))?)
}

impl Image {
    pub fn open(dir: &Path) -> Res<Image> {
        let index = read_json(&dir.join("index.json"))?;
        let ms = index["manifests"].as_array().ok_or("index.json: no manifests")?;
        if ms.len() != 1 {
            return Err(format!("index.json: {} manifests, one expected", ms.len()).into());
        }
        let md = ms[0]["digest"].as_str().ok_or("index.json: no digest")?;
        let manifest = read_json(&blob_path(dir, md)?)?;
        let cd = manifest["config"]["digest"].as_str().ok_or("manifest: no config")?;
        let config = read_json(&blob_path(dir, cd)?)?;
        Ok(Image { dir: dir.to_path_buf(), index, manifest, config })
    }

    pub fn layers(&self) -> Res<Vec<Value>> {
        Ok(self.manifest["layers"].as_array().ok_or("manifest: no layers")?.clone())
    }

    pub fn layer_path(&self, layer: &Value) -> Res<PathBuf> {
        let mt = layer["mediaType"].as_str().unwrap_or("");
        if mt != LAYER_TYPE && mt != "application/vnd.docker.image.rootfs.diff.tar" {
            return Err(format!("layer media type {mt}: only uncompressed layers are read").into());
        }
        blob_path(&self.dir, layer["digest"].as_str().ok_or("layer without digest")?)
    }

    /// Write `blobs` (JSON documents) and replace the image: new layers
    /// (descriptors whose digests are their diff_ids, uncompressed), with
    /// one history entry each.
    pub fn write(&mut self, out: &Path, layers: Vec<Value>, history: Vec<Value>) -> Res<()> {
        let diff_ids: Vec<Value> = layers.iter().map(|l| l["digest"].clone()).collect();
        self.config["rootfs"] = json!({"type": "layers", "diff_ids": diff_ids});
        self.config["history"] = Value::Array(history);
        let (cd, cs) = write_blob(out, &serde_json::to_vec(&self.config)?)?;
        self.manifest["config"]["digest"] = json!(cd);
        self.manifest["config"]["size"] = json!(cs);
        self.manifest["layers"] = Value::Array(layers);
        let (md, ms) = write_blob(out, &serde_json::to_vec(&self.manifest)?)?;
        self.index["manifests"][0]["digest"] = json!(md);
        self.index["manifests"][0]["size"] = json!(ms);
        // A new file, renamed into place: the layout may share its files
        // with another (cp -al), which writing in place would change too.
        let tmp = out.join(".index.json.layerkeep");
        fs::write(&tmp, serde_json::to_vec(&self.index)?)?;
        fs::rename(&tmp, out.join("index.json"))?;
        if !out.join("oci-layout").exists() {
            fs::write(out.join("oci-layout"), b"{\"imageLayoutVersion\":\"1.0.0\"}")?;
        }
        Ok(())
    }
}

/// A hash as text, two digits a byte.
pub fn hex(hash: &[u8]) -> String {
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn write_blob(dir: &Path, data: &[u8]) -> Res<(String, u64)> {
    let d = format!("sha256:{}", hex(&Sha256::digest(data)));
    let p = blob_path(dir, &d)?;
    fs::create_dir_all(p.parent().unwrap())?;
    if !p.exists() {
        fs::write(&p, data)?;
    }
    Ok((d, data.len() as u64))
}

/// Drop blobs no longer named by the image.
pub fn prune(dir: &Path, img: &Image) -> Res<()> {
    let mut keep: HashSet<String> = HashSet::new();
    keep.insert(img.index["manifests"][0]["digest"].as_str().unwrap_or("").to_string());
    keep.insert(img.manifest["config"]["digest"].as_str().unwrap_or("").to_string());
    for l in img.manifest["layers"].as_array().into_iter().flatten() {
        keep.insert(l["digest"].as_str().unwrap_or("").to_string());
    }
    let bd = dir.join("blobs").join("sha256");
    for e in fs::read_dir(&bd)? {
        let e = e?;
        let name = e.file_name().to_string_lossy().to_string();
        if !keep.contains(&format!("sha256:{name}")) {
            fs::remove_file(e.path())?;
        }
    }
    Ok(())
}

/// One layer being written: a tar with its digest computed as it goes, and
/// the directories already written into it.
pub struct LayerWriter {
    f: BufWriter<File>,
    h: Sha256,
    n: u64,
    tmp: PathBuf,
    pub dirs: HashSet<String>,
}

impl LayerWriter {
    pub fn new(dir: &Path, i: usize) -> Res<LayerWriter> {
        let bd = dir.join("blobs").join("sha256");
        fs::create_dir_all(&bd)?;
        let tmp = bd.join(format!(".layerkeep-tmp-{i}"));
        Ok(LayerWriter { f: BufWriter::with_capacity(1 << 20, File::create(&tmp)?), h: Sha256::new(), n: 0, tmp, dirs: HashSet::new() })
    }

    pub fn finish(mut self, dir: &Path) -> Res<(String, u64)> {
        let end = vec![0u8; tar::end_bytes(self.n)];
        self.write_all(&end)?;
        self.f.flush()?;
        let d = format!("sha256:{}", hex(&self.h.finalize_reset()));
        fs::rename(&self.tmp, blob_path(dir, &d)?)?;
        Ok((d, self.n))
    }
}

impl Write for LayerWriter {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.f.write_all(b)?;
        self.h.update(b);
        self.n += b.len() as u64;
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.f.flush()
    }
}

pub fn layer_desc(digest: &str, size: u64, annotations: Value) -> Value {
    let mut d = json!({"mediaType": LAYER_TYPE, "digest": digest, "size": size});
    if annotations.as_object().is_some_and(|o| !o.is_empty()) {
        d["annotations"] = annotations;
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hash_is_written_with_every_byte_as_two_digits() {
        // SHA-256 of "abc", which has bytes under 16.
        assert_eq!(hex(&Sha256::digest(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
