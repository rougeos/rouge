//! Benchmark minimal app: one window, one heading, one button, the same screen as
//! desktop/bench/apps/{xilem,dioxus}-min.rs.

use rune::tok::{self, type_};
use rune::{AppSpec, Cx, El, col, el, text};

#[derive(Default)]
struct State {
    clicks: u32,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(cx.system_dark());
    col().w_full().h_full().padding(24.0).gap(12.0).fill(t.bg)
        .child(text("Hello from Rune").font(type_::TITLE).color(t.text))
        .child(
            el().key("button").role("button").focusable(true).self_start()
                .padding(10.0).radius(10.0).fill(t.card).hover_fill(t.hover).press_fill(t.press)
                .on_press(|s: &mut State| s.clicks += 1)
                .child(text(format!("Clicked {} times", s.clicks)).font(type_::BODY).color(t.text)),
        )
}

/// macOS spike addition: DEMO_FRAMES=FILE logs the first frames with the process CPU time, so
/// start-up can be measured without changing what the app draws. DEMO_SIZE=WxH sets the size.
fn main() {
    let size = std::env::var("DEMO_SIZE").ok().and_then(|v| { let (w, h) = v.split_once('x')?; Some((w.parse().ok()?, h.parse().ok()?)) }).unwrap_or((800.0, 600.0));
    let app = rune::App::new(AppSpec::new("Rune minimal", size, State::default, view));
    let app = match std::env::var_os("DEMO_FRAMES") {
        Some(path) => {
            let mut f = std::fs::File::create(path).ok();
            app.on_frame_encoded(move |fe| {
                use std::io::Write;
                let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
                unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut ru) };
                let cpu = (ru.ru_utime.tv_sec as u64 + ru.ru_stime.tv_sec as u64) * 1_000_000 + ru.ru_utime.tv_usec as u64 + ru.ru_stime.tv_usec as u64;
                let epoch = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
                if let Some(f) = f.as_mut() {
                    let _ = writeln!(f, "{{\"seq\":{},\"outcome\":\"{:?}\",\"epoch\":{},\"cpu_us\":{},\"update_ms\":null,\"encode_ms\":null,\"hz\":null}}", fe.seq(), fe.outcome(), epoch, cpu);
                }
            })
        }
        None => app,
    };
    app.run();
}
