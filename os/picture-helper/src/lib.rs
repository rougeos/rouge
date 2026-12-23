//! What the helper and its decoders share. The helper (main.rs) uses `request`, `kind`, `sandbox`
//! and `answer`; the decoders use the rest, inside the sandbox. Nothing here links a library that
//! reads pictures: only the decoder that needs one does.

pub mod answer;
pub mod confine;
pub mod inside;
pub mod kind;
pub mod processors;
pub mod request;
pub mod resample;
pub mod sandbox;
pub mod size;
