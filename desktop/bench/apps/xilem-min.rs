//! Benchmark minimal app for the Xilem spike: one window, one text label, one button.
//! Built as an extra binary (`kit-min`) inside a copy of `desktop/kit-spike` (branch
//! `spike/kit-xilem`) by `desktop/bench/build-xilem-min.sh`. Same host, renderer selection
//! (`KIT_RENDERER`) and AT-SPI bridge as the spike's demo.

use kit_spike::host::driver::XilemApp;
use kit_spike::host::{self, HostConfig, SurfaceSpec};
use masonry::layout::AsUnit;
use masonry::peniko::Color;
use xilem_masonry::WidgetView;
use xilem_masonry::style::Style as _;
use xilem_masonry::view::{CrossAxisAlignment, flex_col, label, text_button};

struct State {
    clicks: u32,
}

fn app(state: &mut State) -> impl WidgetView<State> + use<> {
    flex_col((
        label("Hello from Xilem").text_size(18.0),
        text_button(format!("Clicked {} times", state.clicks), |s: &mut State| s.clicks += 1),
    ))
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .padding(24.px())
}

fn main() {
    let app = XilemApp::new(State { clicks: 0 }, app, |_| false);
    let config = HostConfig {
        surface: SurfaceSpec::Toplevel {
            title: "bench-min".into(),
            app_id: "bench.xilem.min".into(),
            width: 800,
            height: 600,
        },
        base_color: Color::from_rgb8(0xf4, 0xf4, 0xf5),
        agent_name: format!("min-{}", std::process::id()),
    };
    if let Err(e) = host::run(config, Box::new(app)) {
        eprintln!("kit-min: {e}");
        std::process::exit(1);
    }
}
