//! Trial only (T1123): what a frame costs with a window of 1,200 by 800 points at scale 2 on a
//! desktop of 1,440 by 900, off screen. No window is opened.
//!
//!   through_cost [ROUNDS]
//!
//! The window is a blurred sheet with a white content over most of it. `plain`: without its blur.
//! `rest`: at rest. `fade`: in a group at half opacity. `tilt`: in a group turned by 2 degrees. For each, in a process of
//! its own, one JSON line: the first frame (its pipelines made in it), the later ones on the CPU
//! (prepare and encode), on the GPU (24 frames in one submission, from submit to done), the draws and
//! passes of a frame, and the bytes the renderer holds.
use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
use rune::{Color, Cx, El, Env, Runtime, col, el, oklch, row};

const DESKTOP: (f32, f32) = (1440.0, 900.0);
const SCALE: f32 = 2.0;
const BATCH: usize = 24;

struct Desk { how: &'static str, tick: usize }

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let square = |i: usize| el().size(60.0, 60.0).radius(12.0).fill(oklch(0.65, 0.2, (i * 67 % 360) as f32));
    let wallpaper = col().w_full().h_full().px(20.0).py(20.0).gap(30.0)
        .children((0..10).map(|r| row().w_full().gap(30.0).children((0..15).map(move |c| square(r * 15 + c)))));
    let lines = (0..24).map(|i| el().size(300.0 + ((i * 53 + s.tick) % 400) as f32, 12.0).radius(4.0).fill(oklch(0.6, 0.0, 0.0)));
    let content = col().pin(Some(220.0), Some(8.0), Some(8.0), Some(8.0)).radius(10.0).fill(Color::WHITE).px(16.0).py(16.0).gap(18.0).children(lines);
    let mut sheet = el().size(1200.0, 800.0).radius(16.0).fill(Color::WHITE.alpha(0.55)).child(content);
    if s.how != "plain" {
        sheet = sheet.backdrop_blur(rune::BackdropBlur::new(30.0).saturate(2.4));
    }
    // Around the sheet, as a window's motion is: a sheet that fades itself was always blurred.
    let around = el().pin(Some(120.0), Some(50.0), None, None).size(1200.0, 800.0).child(sheet);
    let sheet = match s.how {
        "fade" => around.opacity(0.5),
        "tilt" => around.rotate_x(-0.035).perspective(2400.0),
        _ => around,
    };
    el().w_full().h_full().fill(oklch(0.8, 0.08, 250.0)).child(wallpaper).child(sheet)
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn one(how: &'static str, rounds: usize) {
    let gpu = Gpu::headless();
    let info = gpu.adapter.get_info();
    let size = ((DESKTOP.0 * SCALE) as u32, (DESKTOP.1 * SCALE) as u32);
    let target = Offscreen::new(&gpu.device, size.0, size.1);
    let mut rt = Runtime::new(Desk { how, tick: 0 }, view, DESKTOP, Env::new(false, SCALE));
    let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    let wait = || { gpu.device.poll(rune_gpu::PollType::wait_indefinitely()).expect("the GPU answers"); };
    let mut encode = |rt: &mut Runtime<Desk>, renderer: &mut Renderer, encoder: &mut rune_gpu::CommandEncoder, tick: usize| {
        rt.update(|s, _| s.tick = tick);
        rt.frame(tick as f64 / 60.0);
        let start = std::time::Instant::now();
        renderer.set_fade_stops(rt.fade_stops());
        let paint = rt.paint_buffers_mut();
        renderer.upload_images(&gpu.device, &gpu.queue, paint.images);
        renderer.prepare(&gpu.device, &gpu.queue, paint.atlas, paint.instances, size);
        renderer.draw(encoder, &target.view, rt.clear_color());
        start.elapsed().as_secs_f64() * 1e3
    };
    // Settles first: a value given at the first frame may still spring.
    for tick in 0..4 { rt.frame(tick as f64 / 60.0); }
    let mut frame = |rt: &mut Runtime<Desk>, renderer: &mut Renderer, tick: usize| {
        let start = std::time::Instant::now();
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let cpu = encode(rt, renderer, &mut encoder, tick);
        renderer.submit(&gpu.queue, encoder);
        wait();
        (start.elapsed().as_secs_f64() * 1e3, cpu)
    };
    let first = frame(&mut rt, &mut renderer, 1).0;
    let (mut whole, mut cpu) = (Vec::new(), Vec::new());
    for tick in 2..2 + rounds * 8 {
        let (w, c) = frame(&mut rt, &mut renderer, tick);
        whole.push(w);
        cpu.push(c);
    }
    renderer.reset_frame_draw_stats();
    frame(&mut rt, &mut renderer, 9000);
    let drawn = renderer.take_frame_draw_stats();
    // The same frame, many times in one submission, so that the GPU is busy and at its speed.
    let mut busy = Vec::new();
    for _ in 0..rounds {
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        for _ in 0..BATCH { renderer.draw(&mut encoder, &target.view, rt.clear_color()); }
        let commands = encoder.finish();
        wait();
        let start = std::time::Instant::now();
        gpu.queue.submit([commands]);
        wait();
        busy.push(start.elapsed().as_secs_f64() * 1e3 / BATCH as f64);
    }
    let held = renderer.residency().gpu_logical_totals();
    println!(
        "{{\"window\": \"{how}\", \"first_ms\": {first:.2}, \"cpu_ms\": {:.3}, \"frame_ms\": {:.3}, \"gpu_ms\": {:.3}, \"draws\": {}, \"passes\": {}, \"bytes\": {}, \"allocations\": {}, \"on\": \"{} {:?}\"}}",
        median(cpu), median(whole), median(busy), drawn.draw_calls, drawn.render_passes, held.allocated_bytes, held.allocations, info.name, info.backend,
    );
}

/// How long the first frames of a window's motion take, after some at rest: what is compiled when
/// the motion starts shows here. Nothing is warmed at rest, as in our apps.
fn start() {
    let gpu = Gpu::headless();
    let size = ((DESKTOP.0 * SCALE) as u32, (DESKTOP.1 * SCALE) as u32);
    let target = Offscreen::new(&gpu.device, size.0, size.1);
    let mut rt = Runtime::new(Desk { how: "plain", tick: 0 }, view, DESKTOP, Env::new(false, SCALE));
    let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    let mut took = Vec::new();
    for tick in 0..40 {
        rt.update(|s, _| { s.tick = tick; s.how = if tick < 10 { "plain" } else if tick < 30 { "rest" } else { "fade" }; });
        rt.frame(tick as f64 / 60.0);
        let begun = std::time::Instant::now();
        renderer.set_fade_stops(rt.fade_stops());
        let paint = rt.paint_buffers_mut();
        renderer.upload_images(&gpu.device, &gpu.queue, paint.images);
        renderer.prepare(&gpu.device, &gpu.queue, paint.atlas, paint.instances, size);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        renderer.draw(&mut encoder, &target.view, rt.clear_color());
        let cpu = begun.elapsed().as_secs_f64() * 1e3;
        renderer.submit(&gpu.queue, encoder);
        gpu.device.poll(rune_gpu::PollType::wait_indefinitely()).expect("the GPU answers");
        took.push((cpu, begun.elapsed().as_secs_f64() * 1e3));
    }
    let ms = |r: std::ops::Range<usize>| took[r].iter().map(|(c, w)| format!("{c:.1}/{w:.1}")).collect::<Vec<_>>().join(" ");
    println!("start: no blur {} | first blur {} | at rest {} | moving {}", ms(8..10), ms(10..13), ms(28..30), ms(30..33));
}

fn main() {
    // As an app's start does.
    rune_render_core::register_wgsl_compiler();
    let args: Vec<String> = std::env::args().collect();
    let rounds: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(12);
    if args.get(1).is_some_and(|a| a == "start") {
        return start();
    }
    let all = ["plain", "rest", "fade", "tilt"];
    if let Some(how) = args.get(2).and_then(|a| all.into_iter().find(|h| h == a)) {
        return one(how, rounds);
    }
    let me = std::env::current_exe().expect("this program's path");
    for how in all {
        let status = std::process::Command::new(&me).args([rounds.to_string().as_str(), how]).status().expect("starts itself");
        if !status.success() { println!("{{\"window\": \"{how}\", \"failed\": \"{status}\"}}"); }
    }
}
