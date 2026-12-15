//! Which component goes in which layer.
//!
//! A component is the set of files one owner (a BuildStream element, or a
//! group of generated files) put in the image. A plan is the list of layers,
//! each with an id, a tier and its components.
//!
//! The rules depend only on the component itself and on fixed parameters:
//! its own size against a fixed threshold (alone in a layer, or not), and
//! its tier (from its name) and a hash of its name, into a fixed number of
//! bins per tier. No statistic over the whole image is used, so one
//! component changing, appearing or going cannot move another. The one
//! exception is the layer budget: if more components pass the threshold
//! than there are layers for them, the smallest of them share bins; the
//! report lists them, and the parameters should be changed if it happens.
//!
//! The ideas come from chunkah (github.com/coreos/chunkah, src/packing.rs;
//! MIT OR Apache-2.0; no code taken): large components alone in a layer,
//! and grouping by how often things change. chunkah derives its thresholds
//! and bin counts from the whole image; this does not.
//!
//! A previous plan as an input (keep every component where it was, place
//! only new ones) would be one more function next to `fresh`, taking the
//! parsed previous plan; `parse_plan` and the plan written into the
//! manifest are already there for it. Not built (spec 29).

use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};


use crate::Res;

pub struct Tier {
    pub name: String,
    pub prefixes: Vec<String>,
    pub bins: usize,
}

pub struct Config {
    pub max_layers: usize,
    pub big: u64,
    /// Components at least this large are cut by directory (main.rs).
    pub split: Option<u64>,
    pub split_depth: usize,
    pub tiers: Vec<Tier>,
}

#[derive(Clone)]
pub struct Layer {
    pub id: String,
    pub tier: String,
    pub components: BTreeSet<String>,
}

pub const SINGLE: &str = "single:";

pub fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

impl Config {
    pub fn parse(v: &Value) -> Res<Config> {
        let max_layers = v["max_layers"].as_u64().ok_or("config: max_layers")? as usize;
        let big = v["big_component_bytes"].as_u64().ok_or("config: big_component_bytes")?;
        let mut tiers = Vec::new();
        for t in v["tiers"].as_array().ok_or("config: tiers")? {
            tiers.push(Tier {
                name: t["name"].as_str().ok_or("config: tier name")?.to_string(),
                prefixes: t["prefixes"]
                    .as_array()
                    .ok_or("config: tier prefixes")?
                    .iter()
                    .map(|p| p.as_str().unwrap_or("").to_string())
                    .collect(),
                bins: t["bins"].as_u64().ok_or("config: tier bins")? as usize,
            });
        }
        let pool: usize = tiers.iter().map(|t| t.bins).sum();
        if pool == 0 || pool > max_layers {
            return Err(format!("config: {pool} bins in all tiers, for at most {max_layers} layers").into());
        }
        let split = v["split_component_bytes"].as_u64();
        let split_depth = v["split_depth"].as_u64().unwrap_or(4) as usize;
        Ok(Config { max_layers, big, split, split_depth, tiers })
    }

    /// The tier with the longest prefix of the component's name (the
    /// first such tier if two have it).
    pub fn tier_of(&self, comp: &str) -> Res<&Tier> {
        let mut best: Option<(&Tier, usize)> = None;
        for t in &self.tiers {
            for p in &t.prefixes {
                if comp.starts_with(p.as_str()) && best.is_none_or(|(_, n)| p.len() > n) {
                    best = Some((t, p.len()));
                }
            }
        }
        best.map(|(t, _)| t).ok_or_else(|| format!("no tier matches component {comp}").into())
    }
}

/// Read a plan (kept for a previous-plan input; see the top of this file).
#[allow(dead_code)]
pub fn parse_plan(v: &Value) -> Res<Vec<Layer>> {
    if v["version"].as_u64() != Some(1) {
        return Err("plan: version 1 expected".into());
    }
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for l in v["layers"].as_array().ok_or("plan: layers")? {
        let comps: BTreeSet<String> =
            l["components"].as_array().ok_or("plan: components")?.iter().map(|c| c.as_str().unwrap_or("").to_string()).collect();
        for c in &comps {
            if !seen.insert(c.clone()) {
                return Err(format!("plan: {c} is in two layers").into());
            }
        }
        out.push(Layer {
            id: l["id"].as_str().ok_or("plan: id")?.to_string(),
            tier: l["tier"].as_str().ok_or("plan: tier")?.to_string(),
            components: comps,
        });
    }
    Ok(out)
}

pub fn plan_json(layers: &[Layer]) -> Value {
    json!({
        "version": 1,
        "layers": layers.iter().map(|l| json!({
            "id": l.id, "tier": l.tier, "components": l.components.iter().collect::<Vec<_>>()
        })).collect::<Vec<_>>()
    })
}

/// A layout from scratch: the largest components alone, while the budget
/// allows; every other component in one of its tier's bins, by a hash of
/// its name. Layers are ordered by tier (the config lists the tiers from the
/// one that changes least), singletons first within a tier.
pub fn fresh(cfg: &Config, comps: &BTreeMap<String, u64>) -> Res<(Vec<Layer>, Vec<String>)> {
    let pool: usize = cfg.tiers.iter().map(|t| t.bins).sum();
    let mut big: Vec<(&String, u64)> = comps.iter().filter(|(_, &s)| s >= cfg.big).map(|(n, &s)| (n, s)).collect();
    big.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    let shared: Vec<String> = big.iter().skip(cfg.max_layers - pool).map(|(n, _)| n.to_string()).collect();
    big.truncate(cfg.max_layers - pool);
    let big: BTreeSet<&String> = big.into_iter().map(|(n, _)| n).collect();
    let mut out = Vec::new();
    for t in &cfg.tiers {
        let mut bins: Vec<BTreeSet<String>> = vec![BTreeSet::new(); t.bins];
        for name in comps.keys() {
            if cfg.tier_of(name)?.name != t.name {
                continue;
            }
            if big.contains(name) {
                out.push(Layer { id: format!("{SINGLE}{name}"), tier: t.name.clone(), components: [name.clone()].into() });
            } else {
                bins[(fnv(name) % t.bins as u64) as usize].insert(name.clone());
            }
        }
        for (i, b) in bins.into_iter().enumerate() {
            if !b.is_empty() {
                out.push(Layer { id: format!("{}-{:02}", t.name, i), tier: t.name.clone(), components: b });
            }
        }
    }
    Ok((out, shared))
}
