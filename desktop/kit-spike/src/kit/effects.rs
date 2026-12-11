//! Visual capability check: rounded rectangles, a large soft drop shadow, a blurred
//! translucent ("frosted") panel, and a spring-animated card. A custom Masonry widget, plus a
//! Xilem view so apps can use it declaratively: `showcase(expanded, looping)`.

use accesskit::{Node, Role};
use masonry::core::{
    AccessCtx, ChildrenIds, LayoutCtx, MeasureCtx, NoAction, PaintCtx, PropertiesMut,
    PropertiesRef, RegisterCtx, UpdateCtx, Widget, WidgetMut,
};
use masonry::imaging::{BlurredRoundedRect, Composite, Filter, GroupRef, Painter};
use masonry::kurbo::{Affine, Axis, Circle, Point, Rect, RoundedRect, Size, Stroke};
use masonry::layout::{LenReq, Length};
use masonry::peniko::{BlendMode, Color, Gradient};
use xilem_core::{MessageCtx, MessageResult, View, ViewMarker};
use xilem_masonry::core::Mut;
use xilem_masonry::{Pod, ViewCtx};

use super::anim::Spring;

pub struct Showcase {
    spring: Spring,
    looping: bool,
}

impl Showcase {
    pub fn new(expanded: bool, looping: bool) -> Self {
        Self { spring: Spring::new(if expanded { 1.0 } else { 0.0 }), looping }
    }

    pub fn set_state(this: &mut WidgetMut<'_, Self>, expanded: bool, looping: bool) {
        this.widget.spring.set_target(if expanded { 1.0 } else { 0.0 });
        this.widget.looping = looping;
        if looping && this.widget.spring.is_settled() {
            let t = 1.0 - this.widget.spring.target;
            this.widget.spring.set_target(t);
        }
        this.ctx.request_anim_frame();
    }

    fn paint_backdrop<S: masonry::imaging::PaintSink + ?Sized>(painter: &mut Painter<'_, S>, size: Size) {
        let bg = Gradient::new_linear(Point::new(0.0, 0.0), Point::new(size.width, size.height))
            .with_stops([Color::from_rgb8(0x1e, 0x3a, 0x8a), Color::from_rgb8(0x7c, 0x3a, 0xed)]);
        painter.fill(Rect::from_origin_size(Point::ORIGIN, size), &bg).draw();
        let blobs = [
            (0.18, 0.30, 70.0, Color::from_rgb8(0xf9, 0x73, 0x16)),
            (0.42, 0.72, 90.0, Color::from_rgb8(0x22, 0xd3, 0xee)),
            (0.62, 0.25, 60.0, Color::from_rgb8(0xfa, 0xcc, 0x15)),
            (0.86, 0.70, 80.0, Color::from_rgb8(0xec, 0x48, 0x99)),
        ];
        for (x, y, r, c) in blobs {
            painter.fill(Circle::new((x * size.width, y * size.height), r), c).draw();
        }
        // Thin stripes, so the blur is easy to see.
        let mut x = 0.0;
        while x < size.width {
            painter
                .fill(Rect::new(x, 0.0, x + 3.0, size.height), Color::from_rgba8(255, 255, 255, 60))
                .draw();
            x += 18.0;
        }
    }
}

impl Widget for Showcase {
    type Action = NoAction;

    fn register_children(&mut self, _: &mut RegisterCtx<'_>) {}

    fn on_anim_frame(&mut self, ctx: &mut UpdateCtx<'_>, _: &mut PropertiesMut<'_>, interval: u64) {
        let moving = self.spring.step(interval as f64 * 1e-9);
        ctx.request_paint_only();
        if moving {
            ctx.request_anim_frame();
        } else if self.looping {
            let t = 1.0 - self.spring.target;
            self.spring.set_target(t);
            ctx.request_anim_frame();
        }
    }

    fn measure(&mut self, _: &mut MeasureCtx<'_>, _: &PropertiesRef<'_>, axis: Axis, req: LenReq, _: Option<Length>) -> Length {
        match axis {
            Axis::Vertical => Length::px(300.0),
            Axis::Horizontal => match req {
                LenReq::MinContent => Length::px(480.0),
                LenReq::MaxContent => Length::px(1200.0),
                LenReq::FitContent(space) => space,
            },
        }
    }

    fn layout(&mut self, _: &mut LayoutCtx<'_>, _: &PropertiesRef<'_>, _: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let size = ctx.content_box().size();
        let area = RoundedRect::from_rect(Rect::from_origin_size(Point::ORIGIN, size), 16.0);
        painter.with_fill_clip(area, |p| {
            Self::paint_backdrop(p, size);

            // 1. Card with a large soft drop shadow.
            let card = Rect::new(32.0, 48.0, 32.0 + 200.0, 48.0 + 200.0);
            p.blurred_rounded_rect(BlurredRoundedRect {
                transform: Affine::translate((0.0, 18.0)),
                rect: card,
                color: Color::from_rgba8(0, 0, 0, 140),
                radius: 24.0,
                std_dev: 22.0,
                composite: Composite::default(),
            });
            p.fill(RoundedRect::from_rect(card, 24.0), Color::from_rgb8(0xf8, 0xfa, 0xfc)).draw();
            p.fill(RoundedRect::from_rect(card.inset(-24.0).with_size((152.0, 18.0)), 9.0), Color::from_rgb8(0xcb, 0xd5, 0xe1)).draw();
            p.fill(RoundedRect::from_rect(Rect::new(56.0, 108.0, 160.0, 120.0), 6.0), Color::from_rgb8(0xe2, 0xe8, 0xf0)).draw();

            // 2. Frosted panel: re-draw the backdrop blurred, clipped to the panel, then tint.
            let panel = RoundedRect::from_rect(Rect::new(268.0, 36.0, 268.0 + 240.0, 36.0 + 228.0), 28.0);
            p.with_fill_clip(panel, |p| {
                let filters = [Filter::blur(14.0)];
                p.with_group(GroupRef::new().with_filters(&filters), |p| {
                    Self::paint_backdrop(p, size);
                });
                p.fill(panel, Color::from_rgba8(255, 255, 255, 64)).draw();
            });
            p.stroke(panel, &Stroke::new(1.5), Color::from_rgba8(255, 255, 255, 150)).draw();

            // 3. Spring-animated card: width and opacity follow the spring.
            let t = self.spring.value;
            let x0 = 548.0;
            let w = 120.0 + 220.0 * t;
            let h = 140.0 + 60.0 * t;
            let anim = Rect::new(x0, 150.0 - h / 2.0, x0 + w, 150.0 + h / 2.0);
            let alpha = (0.35 + 0.65 * t).clamp(0.0, 1.0) as f32;
            p.with_group(GroupRef::new().with_composite(Composite::new(BlendMode::default(), alpha)), |p| {
                p.blurred_rounded_rect(BlurredRoundedRect {
                    transform: Affine::translate((0.0, 12.0)),
                    rect: anim,
                    color: Color::from_rgba8(0, 0, 0, 120),
                    radius: 20.0,
                    std_dev: 16.0,
                    composite: Composite::default(),
                });
                p.fill(RoundedRect::from_rect(anim, 20.0), Color::from_rgb8(0x10, 0xb9, 0x81)).draw();
            });
        });
    }

    fn accessibility_role(&self) -> Role {
        Role::Image
    }

    fn accessibility(&mut self, _: &mut AccessCtx<'_>, _: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label("Effects showcase: shadowed card, frosted panel, animated card");
        node.set_numeric_value(self.spring.value);
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}

// --- Xilem view

pub struct ShowcaseView {
    expanded: bool,
    looping: bool,
}

/// `showcase(expanded, looping)`: the animated card springs toward the `expanded` state;
/// `looping` keeps it bouncing (used for the 60 fps measurement).
pub fn showcase(expanded: bool, looping: bool) -> ShowcaseView {
    ShowcaseView { expanded, looping }
}

impl ViewMarker for ShowcaseView {}
impl<State: 'static, Action: 'static> View<State, Action, ViewCtx> for ShowcaseView {
    type Element = Pod<Showcase>;
    type ViewState = ();

    fn build(&self, ctx: &mut ViewCtx, _: &mut State) -> (Self::Element, ()) {
        (ctx.create_pod(Showcase::new(self.expanded, self.looping)), ())
    }

    fn rebuild(&self, prev: &Self, _: &mut (), _: &mut ViewCtx, mut element: Mut<'_, Self::Element>, _: &mut State) {
        if self.expanded != prev.expanded || self.looping != prev.looping {
            Showcase::set_state(&mut element, self.expanded, self.looping);
        }
    }

    fn teardown(&self, _: &mut (), _: &mut ViewCtx, _: Mut<'_, Self::Element>) {}

    fn message(&self, _: &mut (), _: &mut MessageCtx, _: Mut<'_, Self::Element>, _: &mut State) -> MessageResult<Action> {
        MessageResult::Stale
    }
}
