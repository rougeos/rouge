//! The window and its loop on winit: events in, frames out. Runs on the thread that calls `run`.

use std::sync::Arc;
use std::time::Instant;

use serde_json::{Value, json};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::{ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{Window, WindowId};

use crate::doc::{Doc, Drag};
use crate::paint::{CpuPainter, CpuSurface};
use crate::proto::{self, Kind};
use crate::{STATS, UserEvent, emit_all, now_ms, semantics, shared};

enum Surface {
    Cpu(CpuPainter, CpuSurface),
    #[cfg(feature = "gpu")]
    Gpu(crate::paint::GpuPainter, crate::paint::GpuSurface),
}

pub struct App {
    title: String,
    size: (f64, f64),
    window: Option<Arc<Window>>,
    surface: Option<Surface>,
    adapter: Option<accesskit_winit::Adapter>,
    clipboard: Option<smithay_clipboard::Clipboard>,
    doc: Doc,
    scale: f64,
    pointer: (f64, f64),
    mods: ModifiersState,
    last: Instant,
    pub frame: u64,
    notify: Vec<u64>,
    want_gpu: bool,
    last_click: (u32, f64),
    selecting: Option<u32>,
    a11y_dirty: bool,
    full_damage_next: bool,
}

impl App {
    pub fn new(title: &str, w: f64, h: f64) -> App {
        let cpu_only = std::env::var("RUNE_CPU_FIRST").ok().as_deref() == Some("only") || std::env::var("OWNHOST_PAINTER").ok().as_deref() == Some("cpu");
        App {
            title: title.to_string(),
            size: (w, h),
            window: None,
            surface: None,
            adapter: None,
            clipboard: None,
            doc: Doc::new(w as f32, h as f32),
            scale: 1.0,
            pointer: (-1.0, -1.0),
            mods: ModifiersState::empty(),
            last: Instant::now(),
            frame: 0,
            notify: vec![],
            want_gpu: !cpu_only,
            last_click: (0, 0.0),
            selecting: None,
            a11y_dirty: true,
            full_damage_next: true,
        }
    }

    fn redraw(&self) {
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn take_batches(&mut self) {
        let batches = std::mem::take(&mut *crate::QUEUE.lock().unwrap());
        if batches.is_empty() {
            return;
        }
        for b in batches {
            let t0 = Instant::now();
            let n = b.ops.len() as u64;
            for op in b.ops {
                if let Err(e) = self.doc.apply(op) {
                    self.doc.emit(json!({"t": "error", "message": e}));
                }
            }
            if b.notify {
                self.notify.push(b.seq);
            }
            let us = t0.elapsed().as_secs_f64() * 1e6;
            let mut s = STATS.lock().unwrap();
            s.batches += 1;
            s.ops += n;
            s.apply_us += us;
            s.last_apply_us = us;
            s.last_ops = n;
        }
        self.a11y_dirty = true;
        self.flush_events();
        self.redraw();
    }

    fn flush_events(&mut self) {
        let out = std::mem::take(&mut self.doc.out);
        emit_all(out);
    }

    fn frame(&mut self) {
        let Some(window) = self.window.clone() else { return };
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(0.05);
        self.last = now;
        self.doc.step(dt);
        let layout = self.doc.layout_dirty;
        if layout {
            self.doc.layout();
            self.doc.check_ranges();
            self.a11y_dirty = true;
        }
        let (pw, ph) = (window.inner_size().width, window.inner_size().height);
        // Damage: layout moves things, so it repaints the window; paint-only changes (hover,
        // press, focus, colour and transform animation, caret) repaint only what they touch.
        let full = layout || self.full_damage_next || self.doc.looping || matches!(self.surface, Some(Surface::Gpu(..)));
        self.full_damage_next = false;
        let damage = if full { None } else { self.doc.damage.take() };
        self.doc.damage = None;
        let t0 = Instant::now();
        let scale = self.scale;
        let mut raster_us = 0.0;
        match &mut self.surface {
            Some(Surface::Cpu(p, s)) => {
                s.resize(pw, ph);
                let px = match damage {
                    Some(d) => {
                        let r = vello_cpu::kurbo::Rect::new((d.x0 * scale).floor().max(0.0), (d.y0 * scale).floor().max(0.0), (d.x1 * scale).ceil().min(pw as f64), (d.y1 * scale).ceil().min(ph as f64));
                        [r.x0 as u32, r.y0 as u32, r.width().max(0.0) as u32, r.height().max(0.0) as u32]
                    }
                    None => [0, 0, pw, ph],
                };
                if px[2] == 0 || px[3] == 0 {
                    // Nothing to draw.
                } else {
                    if p.ctx.width() as u32 != px[2] || p.ctx.height() as u32 != px[3] {
                        *p = CpuPainter::new(px[2] as u16, px[3] as u16);
                    } else {
                        p.ctx.reset();
                    }
                    let base = vello_cpu::kurbo::Affine::translate((-(px[0] as f64), -(px[1] as f64)));
                    self.doc.paint_with_base(p, scale, base, damage);
                    let t1 = Instant::now();
                    window.pre_present_notify();
                    s.present(p, px);
                    raster_us = t1.elapsed().as_secs_f64() * 1e6;
                }
            }
            #[cfg(feature = "gpu")]
            Some(Surface::Gpu(p, s)) => {
                s.resize(pw, ph);
                p.scene.reset();
                self.doc.paint(p, scale);
                let t1 = Instant::now();
                window.pre_present_notify();
                let bg = if self.doc.env.dark { crate::style::Rgba::hex(0x16171b) } else { crate::style::Rgba::hex(0xf4f5f8) };
                s.present(p, bg);
                raster_us = t1.elapsed().as_secs_f64() * 1e6;
            }
            None => {}
        }
        let paint_all_us = t0.elapsed().as_secs_f64() * 1e6;
        self.frame += 1;
        {
            let mut st = STATS.lock().unwrap();
            st.frames += 1;
            st.raster_us += raster_us;
            st.encode_us += paint_all_us - raster_us;
            if layout {
                st.views += 1;
            }
            st.view_us = self.doc.times.style_us + self.doc.times.layout_us;
            st.style_us = self.doc.times.style_us;
            st.layout_us = self.doc.times.layout_us;
            st.frame = self.frame;
        }
        // IME cursor area follows the caret.
        if let Some(c) = self.doc.caret_rect.take() {
            window.set_ime_cursor_area(LogicalPosition::new(c.x0, c.y0), LogicalSize::new(c.width().max(1.0), c.height()));
        }
        let ms = now_ms();
        for seq in self.notify.drain(..) {
            self.doc.out.push(json!({"t": "presented", "seq": seq, "ms": ms}));
        }
        self.publish();
        self.flush_events();
        if self.a11y_dirty {
            self.a11y_dirty = false;
            if let Some(a) = &mut self.adapter {
                let (doc, title, scale) = (&self.doc, &self.title, self.scale);
                a.update_if_active(|| semantics::tree_update(doc, scale, title));
            }
        }
        if self.doc.animating || self.doc.looping || self.doc.layout_dirty {
            window.request_redraw();
        }
    }

    /// Values other threads read synchronously (request: rect, scroll, value).
    fn publish(&self) {
        let mut sh = shared();
        sh.values.clone_from(&self.doc.shared);
        sh.scrolls.clear();
        sh.rects.clear();
        for (id, n) in &self.doc.nodes {
            if matches!(n.kind, Kind::Scroll | Kind::VList) {
                sh.scrolls.insert(*id, n.scroll);
            }
            if n.props.measure == Some(true) {
                sh.rects.insert(*id, [n.win.x0 as f32, n.win.y0 as f32, n.win.width() as f32, n.win.height() as f32]);
            }
        }
    }

    fn press_target(&self, chain: &[u32]) -> Option<u32> {
        chain.iter().copied().find(|id| self.doc.nodes.get(id).is_some_and(|n| n.props.ev & proto::EV_PRESS != 0 && !n.props.disabled))
    }

    fn press(&mut self, id: u32) {
        self.doc.emit(json!({"t": "press", "id": id}));
    }

    fn pointer_down(&mut self) {
        let (x, y) = self.pointer;
        let chain = self.doc.hit(x, y);
        self.doc.pressed = chain.clone();
        for id in &chain {
            if self.doc.nodes.get(id).is_some_and(|n| n.st.press.is_some()) {
                let r = self.doc.nodes[id].win;
                self.doc.damage(r.inflate(4.0, 4.0));
            }
        }
        // Drag
        if let Some(&d) = chain.iter().find(|id| self.doc.nodes.get(id).is_some_and(|n| n.props.drag.is_some())) {
            self.doc.drag = Some(Drag { id: d, start: (x as f32, y as f32) });
        }
        // Focus follows the press; a press elsewhere blurs.
        let focus = chain.iter().copied().find(|id| self.doc.nodes.get(id).is_some_and(|n| n.focusable()));
        self.doc.set_focus(focus, false);
        if let Some(f) = focus
            && self.doc.nodes.get(&f).is_some_and(|n| n.kind == Kind::Input)
        {
            let (ox, oy) = self.doc.input_origin(f).unwrap_or((0.0, 0.0));
            let (lx, ly) = ((x - ox) as f32, (y - oy) as f32);
            let t = now_ms();
            let double = self.last_click.0 == f && t - self.last_click.1 < 400.0;
            self.last_click = (f, t);
            let doc = &mut self.doc;
            if let Some(i) = doc.nodes.get_mut(&f).and_then(|n| n.input.as_mut()) {
                let mut d = i.editor.driver(&mut doc.fonts.fcx, &mut doc.fonts.lcx);
                if double {
                    d.select_word_at_point(lx, ly);
                } else if self.mods.shift_key() {
                    d.shift_click_extension(lx, ly);
                } else {
                    d.move_to_point(lx, ly);
                }
            }
            self.selecting = Some(f);
            if let Some(w) = &self.window {
                w.set_ime_allowed(true);
            }
        } else if let Some(w) = &self.window {
            w.set_ime_allowed(false);
        }
        self.redraw();
    }

    fn pointer_up(&mut self) {
        let (x, y) = self.pointer;
        let chain = self.doc.hit(x, y);
        let pressed = std::mem::take(&mut self.doc.pressed);
        for id in &pressed {
            if self.doc.nodes.get(id).is_some_and(|n| n.st.press.is_some()) {
                let r = self.doc.nodes[id].win;
                self.doc.damage(r.inflate(4.0, 4.0));
            }
        }
        self.selecting = None;
        if let Some(d) = self.doc.drag.take() {
            let spec = self.doc.nodes.get(&d.id).and_then(|n| n.props.drag.as_ref()).and_then(|s| s.spring).unwrap_or([0.5, 0.35]);
            let name = self.doc.nodes.get(&d.id).and_then(|n| n.props.drag.as_ref()).and_then(|s| s.value.clone());
            if let Some(n) = self.doc.nodes.get_mut(&d.id) {
                n.anim.spec = Some(crate::anim::SpringSpec::new(spec[0], spec[1]));
                n.anim.dx.target = 0.0;
                n.anim.dy.target = 0.0;
                self.doc.animating = true;
            }
            if let Some(nm) = name {
                self.doc.shared.insert(nm, 0.0);
            }
        }
        if let Some(t) = self.press_target(&pressed)
            && chain.contains(&t)
        {
            let now = now_ms();
            let dbl = self.doc.nodes.get(&t).is_some_and(|n| n.props.ev & proto::EV_DPRESS != 0) && self.last_click.0 == t && now - self.last_click.1 < 400.0;
            self.last_click = (t, now);
            self.press(t);
            if dbl {
                self.doc.emit(json!({"t": "dpress", "id": t}));
            }
        }
        self.flush_events();
        self.redraw();
    }

    fn pointer_move(&mut self, x: f64, y: f64) {
        self.pointer = (x, y);
        if let Some(d) = &self.doc.drag {
            let id = d.id;
            let (dx, dy) = (x as f32 - d.start.0, y as f32 - d.start.1);
            if let Some(n) = self.doc.nodes.get_mut(&id) {
                let spec = n.props.drag.clone().unwrap();
                let (dx, dy) = (if spec.axis == "y" { 0.0 } else { dx }, if spec.axis == "x" { 0.0 } else { dy });
                n.anim.on = true;
                if n.anim.w.v == 0.0 {
                    n.anim.x.snap(n.local[0]);
                    n.anim.y.snap(n.local[1]);
                    n.anim.w.snap(n.local[2]);
                    n.anim.h.snap(n.local[3]);
                }
                n.anim.dx.snap(dx);
                n.anim.dy.snap(dy);
                if let Some(nm) = spec.value {
                    self.doc.shared.insert(nm, if spec.axis == "y" { dy } else { dx });
                }
            }
            self.doc.full_damage_hint();
            self.redraw();
            return;
        }
        if let Some(f) = self.selecting {
            let (ox, oy) = self.doc.input_origin(f).unwrap_or((0.0, 0.0));
            let doc = &mut self.doc;
            if let Some(i) = doc.nodes.get_mut(&f).and_then(|n| n.input.as_mut()) {
                i.editor.driver(&mut doc.fonts.fcx, &mut doc.fonts.lcx).extend_selection_to_point((x - ox) as f32, (y - oy) as f32);
            }
            let r = self.doc.nodes[&f].win;
            self.doc.damage(r);
            self.redraw();
            return;
        }
        let chain = self.doc.hit(x, y);
        if chain != self.doc.hover {
            self.doc.set_hover(chain);
            self.flush_events();
            self.redraw();
        }
    }

    fn key(&mut self, ev: &KeyEvent) {
        if ev.state != ElementState::Pressed {
            return;
        }
        let ctrl = self.mods.control_key();
        let shift = self.mods.shift_key();
        if let Key::Named(NamedKey::Tab) = ev.logical_key {
            self.doc.tab(shift);
            self.flush_events();
            self.redraw();
            return;
        }
        let Some(f) = self.doc.focus else { return };
        let is_input = self.doc.nodes.get(&f).is_some_and(|n| n.kind == Kind::Input);
        if !is_input {
            if matches!(ev.logical_key, Key::Named(NamedKey::Enter) | Key::Named(NamedKey::Space)) && self.doc.nodes.get(&f).is_some_and(|n| n.props.ev & proto::EV_PRESS != 0) {
                self.press(f);
                self.flush_events();
            }
            return;
        }
        let multiline = self.doc.nodes[&f].props.multiline;
        let submit = self.doc.nodes[&f].props.ev & proto::EV_SUBMIT != 0;
        let mut changed = false;
        let mut copy: Option<String> = None;
        let mut paste = false;
        let doc = &mut self.doc;
        let Some(i) = doc.nodes.get_mut(&f).and_then(|n| n.input.as_mut()) else { return };
        if i.editor.is_composing() {
            return;
        }
        let before = i.editor.raw_text().to_string();
        let mut d = i.editor.driver(&mut doc.fonts.fcx, &mut doc.fonts.lcx);
        let mut do_submit = false;
        match &ev.logical_key {
            Key::Named(NamedKey::Backspace) => {
                if ctrl { d.backdelete_word() } else { d.backdelete() }
            }
            Key::Named(NamedKey::Delete) => {
                if ctrl { d.delete_word() } else { d.delete() }
            }
            Key::Named(NamedKey::ArrowLeft) => match (ctrl, shift) {
                (true, true) => d.select_word_left(),
                (true, false) => d.move_word_left(),
                (false, true) => d.select_left(),
                _ => d.move_left(),
            },
            Key::Named(NamedKey::ArrowRight) => match (ctrl, shift) {
                (true, true) => d.select_word_right(),
                (true, false) => d.move_word_right(),
                (false, true) => d.select_right(),
                _ => d.move_right(),
            },
            Key::Named(NamedKey::ArrowUp) => {
                if shift { d.select_up() } else { d.move_up() }
            }
            Key::Named(NamedKey::ArrowDown) => {
                if shift { d.select_down() } else { d.move_down() }
            }
            Key::Named(NamedKey::Home) => match (ctrl, shift) {
                (true, true) => d.select_to_text_start(),
                (true, false) => d.move_to_text_start(),
                (false, true) => d.select_to_line_start(),
                _ => d.move_to_line_start(),
            },
            Key::Named(NamedKey::End) => match (ctrl, shift) {
                (true, true) => d.select_to_text_end(),
                (true, false) => d.move_to_text_end(),
                (false, true) => d.select_to_line_end(),
                _ => d.move_to_line_end(),
            },
            Key::Named(NamedKey::Enter) => {
                if multiline {
                    d.insert_or_replace_selection("\n");
                } else if submit {
                    do_submit = true;
                }
            }
            Key::Character(c) if ctrl => match c.as_str() {
                "a" => d.select_all(),
                "c" => copy = d.editor.selected_text().map(str::to_string),
                "x" => {
                    copy = d.editor.selected_text().map(str::to_string);
                    if copy.is_some() {
                        d.delete_selection();
                    }
                }
                "v" => paste = true,
                _ => {}
            },
            _ => {
                if let Some(t) = &ev.text
                    && !ctrl
                    && !t.chars().any(|c| c.is_control())
                {
                    d.insert_or_replace_selection(t);
                }
            }
        }
        if i.editor.raw_text() != before {
            changed = true;
        }
        if let Some(c) = copy
            && let Some(cb) = &self.clipboard
        {
            cb.store(c);
        }
        if paste
            && let Some(cb) = &self.clipboard
            && let Ok(t) = cb.load()
        {
            let doc = &mut self.doc;
            if let Some(i) = doc.nodes.get_mut(&f).and_then(|n| n.input.as_mut()) {
                let t = if multiline { t } else { t.replace('\n', " ") };
                i.editor.driver(&mut doc.fonts.fcx, &mut doc.fonts.lcx).insert_or_replace_selection(&t);
                changed = true;
            }
        }
        if changed {
            self.doc.input_changed(f);
        }
        if do_submit
            && let Some(i) = self.doc.nodes.get(&f).and_then(|n| n.input.as_ref())
        {
            let (v, seq) = (i.editor.raw_text().to_string(), i.seq);
            self.doc.emit(json!({"t": "submit", "id": f, "v": v, "seq": seq}));
        }
        let r = self.doc.nodes[&f].win;
        self.doc.damage(r.inflate(2.0, 2.0));
        self.flush_events();
        self.redraw();
    }

    fn ime(&mut self, ime: Ime) {
        let Some(f) = self.doc.focus else { return };
        let doc = &mut self.doc;
        let Some(i) = doc.nodes.get_mut(&f).and_then(|n| n.input.as_mut()) else { return };
        let mut d = i.editor.driver(&mut doc.fonts.fcx, &mut doc.fonts.lcx);
        let mut changed = false;
        match ime {
            Ime::Preedit(text, cursor) => {
                if text.is_empty() {
                    d.clear_compose();
                } else {
                    d.set_compose(&text, cursor);
                }
            }
            Ime::Commit(text) => {
                d.clear_compose();
                d.insert_or_replace_selection(&text);
                changed = true;
            }
            Ime::Disabled => d.clear_compose(),
            Ime::Enabled => {}
        }
        if changed {
            self.doc.input_changed(f);
        }
        let r = self.doc.nodes[&f].win;
        self.doc.damage(r.inflate(2.0, 2.0));
        self.flush_events();
        self.redraw();
    }

    fn wheel(&mut self, delta: MouseScrollDelta) {
        let (dx, dy) = match delta {
            MouseScrollDelta::LineDelta(x, y) => (-x * 40.0, -y * 40.0),
            MouseScrollDelta::PixelDelta(p) => (-(p.x / self.scale) as f32, -(p.y / self.scale) as f32),
        };
        let (x, y) = self.pointer;
        if let Some(id) = self.doc.scroll_target(x, y, dx, dy) {
            self.doc.scroll_by(id, dx, dy);
            self.doc.layout_dirty = true; // a scroll moves the children (full repaint for now)
            self.flush_events();
            self.redraw();
            // Hover follows content under a still pointer.
            let chain = self.doc.hit(x, y);
            self.doc.set_hover(chain);
        }
    }

    /// The four inspect methods the bench scripts use (Rune's inspect protocol, version 2 shapes).
    fn inspect(&mut self, method: &str, params: &Value) -> Value {
        match method {
            "hello" => json!({"protocol": "ownhost-inspect", "frame": self.frame, "methods": ["hello", "tree", "action", "quit"],
                "windows": [{"key": "main", "frame": self.frame, "revision": self.doc.rev, "idle": !(self.doc.animating || self.doc.looping)}]}),
            "tree" => semantics::inspect_tree(&self.doc, self.frame),
            "action" => {
                let key = params.get("key").and_then(|k| k.as_str()).unwrap_or("");
                let action = params.get("action").and_then(|k| k.as_str()).unwrap_or("click");
                let sems = semantics::build(&self.doc);
                let Some(id) = semantics::find(&sems, key) else { return json!({"error": {"code": -32004, "message": format!("no node with key {key}")}}) };
                self.action(id, action, params.get("value").and_then(|v| v.as_str()).map(str::to_string));
                json!({"ok": true, "frame": self.frame})
            }
            "quit" => {
                crate::embed::quit();
                json!(true)
            }
            m => json!({"error": {"code": -32601, "message": format!("unknown method {m}")}}),
        }
    }

    fn action(&mut self, id: u32, action: &str, value: Option<String>) {
        match action {
            "click" | "press" => {
                if self.doc.nodes.get(&id).is_some_and(|n| n.kind == Kind::Input) {
                    self.doc.set_focus(Some(id), false);
                } else if let Some(t) = self.press_target(&self.doc.chain(id)) {
                    self.press(t);
                }
            }
            "focus" => {
                self.doc.set_focus(Some(id), false);
                if let Some(w) = &self.window {
                    w.set_ime_allowed(self.doc.nodes.get(&id).is_some_and(|n| n.kind == Kind::Input));
                }
            }
            "set-value" => {
                let doc = &mut self.doc;
                if let Some(i) = doc.nodes.get_mut(&id).and_then(|n| n.input.as_mut()) {
                    i.editor.set_text(value.as_deref().unwrap_or(""));
                    i.editor.driver(&mut doc.fonts.fcx, &mut doc.fonts.lcx).move_to_text_end();
                    self.doc.input_changed(id);
                }
            }
            _ => {}
        }
        self.a11y_dirty = true;
        self.full_damage_next = true;
        self.flush_events();
        self.redraw();
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let mut attrs = Window::default_attributes().with_title(self.title.clone()).with_inner_size(LogicalSize::new(self.size.0, self.size.1)).with_visible(false);
        {
            use winit::platform::wayland::WindowAttributesExtWayland;
            attrs = WindowAttributesExtWayland::with_name(attrs, "ownhost", "ownhost");
        }
        let window = Arc::new(el.create_window(attrs).expect("window"));
        let proxy = crate::PROXY.get().unwrap().lock().unwrap().clone();
        self.adapter = Some(accesskit_winit::Adapter::with_event_loop_proxy(el, &window, proxy));
        window.set_visible(true);
        self.scale = window.scale_factor();
        let ps = window.inner_size();
        self.doc.resize((ps.width as f64 / self.scale) as f32, (ps.height as f64 / self.scale) as f32);
        // Clipboard (Wayland): smithay-clipboard on winit's display connection.
        {
            use raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
            if let Ok(h) = window.display_handle()
                && let RawDisplayHandle::Wayland(w) = h.as_raw()
            {
                // SAFETY: the display outlives the clipboard (both live until the loop ends).
                self.clipboard = Some(unsafe { smithay_clipboard::Clipboard::new(w.display.as_ptr()) });
            }
        }
        let mut surface = None;
        #[cfg(feature = "gpu")]
        if self.want_gpu {
            match crate::paint::GpuSurface::new(window.clone(), ps.width, ps.height) {
                Ok(s) => surface = Some(Surface::Gpu(crate::paint::GpuPainter::new(), s)),
                Err(e) => eprintln!("ownhost: GPU path unavailable ({e}); using the CPU painter"),
            }
        }
        if surface.is_none() {
            surface = Some(Surface::Cpu(CpuPainter::new(ps.width as u16, ps.height as u16), CpuSurface::new(window.clone())));
        }
        self.surface = surface;
        self.window = Some(window);
        el.set_control_flow(ControlFlow::Wait);
        crate::set_ready();
        self.take_batches();
        self.redraw();
    }

    fn user_event(&mut self, el: &ActiveEventLoop, ev: UserEvent) {
        match ev {
            UserEvent::Wake => self.take_batches(),
            UserEvent::Inspect(method, params, reply) => {
                self.take_batches();
                if self.doc.layout_dirty {
                    self.frame();
                }
                let r = self.inspect(&method, &params);
                let _ = reply.send(r);
            }
            UserEvent::Appearance(d) => {
                self.doc.set_dark(d.unwrap_or(false));
                self.redraw();
            }
            UserEvent::Quit => el.exit(),
            UserEvent::Ak(e) => {
                use accesskit_winit::WindowEvent as W;
                match e.window_event {
                    W::InitialTreeRequested => {
                        if let Some(a) = &mut self.adapter {
                            let (doc, title, scale) = (&self.doc, &self.title, self.scale);
                            a.update_if_active(|| semantics::tree_update(doc, scale, title));
                        }
                    }
                    W::ActionRequested(req) => {
                        let id = req.target_node.0 as u32;
                        let value = match &req.data {
                            Some(accesskit::ActionData::Value(v)) => Some(v.to_string()),
                            _ => None,
                        };
                        let a = match req.action {
                            accesskit::Action::Click => "click",
                            accesskit::Action::Focus => "focus",
                            accesskit::Action::SetValue => "set-value",
                            _ => "",
                        };
                        self.action(id, a, value);
                    }
                    W::AccessibilityDeactivated => {}
                }
            }
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if let (Some(a), Some(w)) = (&mut self.adapter, &self.window) {
            a.process_event(w, &event);
        }
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::RedrawRequested => self.frame(),
            WindowEvent::Resized(ps) => {
                self.doc.resize((ps.width as f64 / self.scale) as f32, (ps.height as f64 / self.scale) as f32);
                self.full_damage_next = true;
                self.redraw();
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.scale = scale_factor;
                self.full_damage_next = true;
                self.redraw();
            }
            WindowEvent::ThemeChanged(t) => {
                self.doc.set_dark(t == winit::window::Theme::Dark);
                self.redraw();
            }
            WindowEvent::ModifiersChanged(m) => self.mods = m.state(),
            WindowEvent::CursorMoved { position, .. } => self.pointer_move(position.x / self.scale, position.y / self.scale),
            WindowEvent::CursorLeft { .. } => {
                self.pointer = (-1.0, -1.0);
                self.doc.set_hover(vec![]);
                self.flush_events();
                self.redraw();
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => match state {
                ElementState::Pressed => self.pointer_down(),
                ElementState::Released => self.pointer_up(),
            },
            WindowEvent::MouseWheel { delta, .. } => self.wheel(delta),
            WindowEvent::KeyboardInput { event, .. } => self.key(&event),
            WindowEvent::Ime(ime) => self.ime(ime),
            WindowEvent::Focused(_) => {}
            _ => {}
        }
    }

    fn exiting(&mut self, _el: &ActiveEventLoop) {
        self.surface = None;
        self.clipboard = None;
    }
}

pub fn run(title: &str, w: f64, h: f64) {
    let mut b = EventLoop::<UserEvent>::with_user_event();
    if std::env::var("OWNHOST_ANY_THREAD").is_ok() {
        use winit::platform::wayland::EventLoopBuilderExtWayland;
        b.with_any_thread(true);
    }
    let el = b.build().expect("event loop");
    let _ = crate::PROXY.set(std::sync::Mutex::new(el.create_proxy()));
    let mut app = App::new(title, w, h);
    let _ = el.run_app(&mut app);
}
