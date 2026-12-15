//! Step 7: a layer-shell panel anchored to the top edge with an exclusive zone, and a popup
//! from it. The app has no window of its own (`windowless`); the panel and the popup are
//! Rune overlays, which are `zwlr_layer_shell_v1` surfaces on Wayland.

use rune::tok::{self, type_};
use rune::{
    App, AppSpec, Cx, El, ExclusiveZone, KeyPolicy, OverlayHandle, OverlayOptions, OverlayPlacement, OverlaySpec,
    ScreenEdge, Tx, col, el, row, text,
};

struct Host;

struct Panel {
    popup: Option<OverlayHandle<Popup>>,
    open: bool,
    clicks: u32,
}

struct Popup {
    picked: Option<&'static str>,
}

fn host_view(_: &Host, _: &mut Cx<Host>) -> El { el() }

fn panel_view(s: &Panel, cx: &mut Cx<Panel>) -> El {
    let t = tok::theme(true);
    let accent = tok::accent(0, cx.system_dark());
    row().w_full().h_full().px(12.0).gap(10.0).center_y().fill(t.bg.alpha(0.92))
        .child(text("Rouge").font(type_::TITLE).color(t.text))
        .child(el().grow(1.0))
        .child(text(format!("clicks {}", s.clicks)).key("clicks").font(type_::LABEL).color(t.text_secondary))
        .child(
            el().key("menu-button").role("button").label("Menu").focusable(true)
                .px(12.0).py(4.0).radius(8.0).fill(if s.open { accent } else { t.card }).hover_fill(t.hover)
                .on_press(|s: &mut Panel, _tx: &mut Tx| {
                    s.clicks += 1;
                    s.open = !s.open;
                    if let Some(p) = &s.popup {
                        if s.open { p.show() } else { p.hide() }
                    }
                })
                .child(text("Menu").font(type_::LABEL).color(t.text)),
        )
}

fn popup_view(s: &Popup, _: &mut Cx<Popup>) -> El {
    let t = tok::theme(true);
    let item = |k: &'static str| {
        el().key(format!("item-{k}")).role("menuitem").label(k).focusable(true).w_full().px(10.0).py(6.0).radius(6.0)
            .hover_fill(t.hover).on_press(move |s: &mut Popup| s.picked = Some(k))
            .child(text(k).font(type_::BODY).color(t.text))
    };
    col().w_full().h_full().padding(8.0).gap(2.0).radius(12.0).fill(t.card)
        .shadow(12.0, 30.0, rune::Color::srgb(0).alpha(0.4))
        .child(item("Settings")).child(item("Sleep")).child(item("Log out"))
        .child(text(format!("picked: {}", s.picked.unwrap_or("-"))).key("picked").font(type_::LABEL).color(t.text_secondary))
}

fn main() {
    let mut app = App::new(AppSpec::new("Rune panel host", (1.0, 1.0), || Host, host_view)).keep_running().windowless();
    let panel = app.overlay(
        OverlaySpec::new("rouge-panel", (1920.0, 36.0), panel_view)
            .interactive(true)
            .span_edge(true)
            .exclusive_zone(ExclusiveZone::Reserve(36))
            .options(OverlayOptions { placement: Some(OverlayPlacement::Edge { edge: ScreenEdge::Top, margin: 0.0, align: rune::Align::Center, inset: 0.0 }), keys: KeyPolicy::OnDemand, ..OverlayOptions::default() }),
        Panel { popup: None, open: false, clicks: 0 },
    );
    let popup = app.overlay(
        OverlaySpec::new("rouge-panel-popup", (220.0, 170.0), popup_view)
            .interactive(true)
            .options(OverlayOptions { placement: Some(OverlayPlacement::Edge { edge: ScreenEdge::Top, margin: 42.0, align: rune::Align::End, inset: 8.0 }), keys: KeyPolicy::OnDemand, ..OverlayOptions::default() }),
        Popup { picked: None },
    );
    popup.hide();
    panel.update(move |p, _| p.popup = Some(popup));
    panel.show();
    app.run();
}
