//! What the renderer's own maker of its Metal libraries (`scripts/precompile-metal-shaders.sh`)
//! needs told by a program that has the renderer in it, without that script's two test runs
//! (metal-libraries beside this file puts it in the checkout as an example of `rune-light`, the
//! crate whose dependencies hold every pipeline).
//!
//! `uber`: the uber shader's Metal source and digests, both variants, on standard output.
//! `pipelines`: makes every built-in pipeline once and prints what each step took. Under
//! `RUNE_METAL_CAPTURE` the renderer writes each one's Metal source into that folder, and the
//! list of which shader goes in which library is written beside them.
#![cfg(target_os = "macos")]

// `builtin_shader_inventory()`, cut from the renderer's list of its shaders.
include!("kit_metal_inventory.rs");

use rune::render::{metallib, variant};
use rune_core::blake3;

/// What the renderer's Metal backend is asked for, and what the script compiles (its
/// `NATIVE_MSL_VERSION`, which only its tests can name).
const MSL: (u8, u8) = (3, 0);

fn block(tag: &str, text: &str) {
    println!("---BEGIN_{tag}---\n{text}\n---END_{tag}---");
}

fn uber(flags: &str) {
    let wgsl = metallib::uber_wgsl();
    block("WGSL_BLAKE3", blake3::hash(wgsl.as_bytes()).to_hex().as_str());
    block("ABI_FNV64", &format!("{:016x}", metallib::uber_abi_hash()));
    let (vs, fs) = rune_gpu::metal::render_msl(wgsl, &[&metallib::uber_bind_entries()], MSL).expect("the uber shader");
    // As the renderer's `native_uber_msl_hash`.
    let mut hasher = blake3::Hasher::new();
    for part in [flags, &vs, &fs] {
        hasher.update(part.as_bytes());
        hasher.update(&[0]);
    }
    block("NATIVE_MSL_BLAKE3", hasher.finalize().to_hex().as_str());
    block("NATIVE_METAL_FLAGS", flags);
    block("NATIVE_VS_MSL", &vs);
    block("NATIVE_FS_MSL", &fs);
    let wgsl = variant::windfoil_wgsl();
    block("WINDFOIL_WGSL_BLAKE3", blake3::hash(wgsl.as_bytes()).to_hex().as_str());
    block("WINDFOIL_ABI_FNV64", &format!("{:016x}", variant::windfoil_abi_hash()));
    let (vs, fs) = rune_gpu::metal::render_msl(wgsl, &[&variant::windfoil_bind_entries()], MSL).expect("the Windfoil shader");
    block("WINDFOIL_NATIVE_VS_MSL", &vs);
    block("WINDFOIL_NATIVE_FS_MSL", &fs);
}

fn ms<T>(name: &str, make: impl FnOnce() -> T) -> T {
    let start = std::time::Instant::now();
    let made = make();
    println!("{name}: {:.1} ms", start.elapsed().as_secs_f64() * 1e3);
    made
}

fn pipelines() {
    let gpu = rune::render::Gpu::headless();
    let format = rune_gpu::TextureFormat::Bgra8UnormSrgb;
    let renderer = ms("renderer", || rune::render::Renderer::new(&gpu.device, format));
    for (name, t) in renderer.first_use_ms(&gpu.device) {
        println!("{name}: {t:.1} ms");
    }
    ms("fx", || {
        let mut fx = rune_fx::FxRenderer::new(&gpu.device, format, Default::default());
        fx.add_format(&gpu.device, rune_gpu::TextureFormat::Rgba16Float);
        fx.build_every_pipeline();
        fx.set_fire_sim(&gpu.device, true);
    });
    ms("light", || {
        drop(rune_light::LightRenderer::new(&gpu.device, &gpu.queue, 256, 256, format));
        drop(rune_light::GlassRenderer::new(&gpu.device, 256, 256, format));
    });
    println!("compiled at run time: {:?}", rune::render::precompiled_misses(&gpu.device));
    if let Some(dir) = std::env::var_os("RUNE_METAL_CAPTURE") {
        let list: String = builtin_shader_inventory()
            .into_iter()
            .map(|(group, name, wgsl)| format!("{}\t{group}\t{name}\n", rune::render::builtin_wgsl_hash(&wgsl)))
            .collect();
        std::fs::write(std::path::Path::new(&dir).join("groups.tsv"), list).expect("groups.tsv");
    }
}

fn main() {
    rune::gpu::register_wgsl_compiler();
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("uber") => uber(&args.next().expect("the compiler's flags")),
        Some("pipelines") => pipelines(),
        _ => std::process::exit(2),
    }
}
