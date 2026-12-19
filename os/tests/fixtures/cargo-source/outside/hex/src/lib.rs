//! Stands in for crates.io's `hex`, as the renderer's patched crates do.
pub const PATCHED: &str = "patched";

pub fn encode(data: &[u8]) -> String {
    data.iter().map(|b| format!("{:02x}", b)).collect()
}
