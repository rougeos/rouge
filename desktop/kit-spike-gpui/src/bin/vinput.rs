//! Test helper: a persistent virtual pointer and keyboard for a headless compositor.
//!
//! A headless sway has no input devices, so clients get no wl_pointer or wl_keyboard.
//! This tool creates one virtual pointer (wlr-virtual-pointer) and one virtual keyboard
//! (virtual-keyboard-v1, US layout), keeps them alive, and reads commands from stdin:
//!
//!   move X Y          absolute position in output pixels (logical, output 0)
//!   click [left|right|middle]
//!   down / up         left button
//!   scroll DY         vertical scroll in pixels (positive scrolls down)
//!   key CODE [CODE]   press and release evdev key codes (first ones held as modifiers)
//!   sleep MS
//!
//! Text with arbitrary Unicode is better typed with `wtype`.
use std::io::BufRead;
use std::os::fd::AsFd;
use std::time::{Duration, Instant};

use wayland_client::protocol::{wl_output, wl_pointer, wl_registry, wl_seat};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1, zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
};
use wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1, zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1,
};

#[derive(Default)]
struct State {
    seat: Option<wl_seat::WlSeat>,
    pointer_mgr: Option<ZwlrVirtualPointerManagerV1>,
    keyboard_mgr: Option<ZwpVirtualKeyboardManagerV1>,
    output_size: (i32, i32),
    output_scale: i32,
}

impl Dispatch<wl_registry::WlRegistry, ()> for State {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global { name, interface, .. } = event {
            match interface.as_str() {
                "wl_seat" => state.seat = Some(registry.bind(name, 1, qh, ())),
                "zwlr_virtual_pointer_manager_v1" => state.pointer_mgr = Some(registry.bind(name, 1, qh, ())),
                "zwp_virtual_keyboard_manager_v1" => state.keyboard_mgr = Some(registry.bind(name, 1, qh, ())),
                "wl_output" => {
                    let _: wl_output::WlOutput = registry.bind(name, 2, qh, ());
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<wl_output::WlOutput, ()> for State {
    fn event(state: &mut Self, _: &wl_output::WlOutput, event: wl_output::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            wl_output::Event::Mode { width, height, .. } => state.output_size = (width, height),
            wl_output::Event::Scale { factor } => state.output_scale = factor,
            _ => {}
        }
    }
}

delegate_noop!(State: ignore wl_seat::WlSeat);
delegate_noop!(State: ZwlrVirtualPointerManagerV1);
delegate_noop!(State: ZwlrVirtualPointerV1);
delegate_noop!(State: ZwpVirtualKeyboardManagerV1);
delegate_noop!(State: ZwpVirtualKeyboardV1);

fn main() -> anyhow::Result<()> {
    let conn = Connection::connect_to_env()?;
    let mut queue = conn.new_event_queue();
    let qh = queue.handle();
    conn.display().get_registry(&qh, ());
    let mut state = State::default();
    queue.roundtrip(&mut state)?;
    queue.roundtrip(&mut state)?;
    let seat = state.seat.clone().expect("no wl_seat");
    let pointer = state.pointer_mgr.as_ref().expect("no virtual pointer manager").create_virtual_pointer(Some(&seat), &qh, ());
    let keyboard = state.keyboard_mgr.as_ref().expect("no virtual keyboard manager").create_virtual_keyboard(&seat, &qh, ());

    // US keymap from xkbcommon's tools, passed as a memfd.
    let keymap = std::process::Command::new("xkbcli").args(["compile-keymap", "--layout", "us"]).output()?.stdout;
    let fd = rustix_memfd(&keymap)?;
    keyboard.keymap(1, fd.as_fd(), keymap.len() as u32 + 1);
    queue.roundtrip(&mut state)?;
    eprintln!("vinput ready: output {:?} scale {}", state.output_size, state.output_scale);
    println!("ready");

    let start = Instant::now();
    let t = || start.elapsed().as_millis() as u32;
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = line?;
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["move", x, y] => {
                // Absolute motion in an extent equal to the logical output size.
                let scale = state.output_scale.max(1);
                let (w, h) = (state.output_size.0 / scale, state.output_size.1 / scale);
                pointer.motion_absolute(t(), x.parse()?, y.parse()?, w as u32, h as u32);
                pointer.frame();
            }
            ["click", rest @ ..] => {
                let button = match rest.first().copied().unwrap_or("left") {
                    "right" => 0x111,
                    "middle" => 0x112,
                    _ => 0x110,
                };
                pointer.button(t(), button, wl_pointer::ButtonState::Pressed);
                pointer.frame();
                conn.flush()?;
                std::thread::sleep(Duration::from_millis(30));
                pointer.button(t(), button, wl_pointer::ButtonState::Released);
                pointer.frame();
            }
            ["down"] => {
                pointer.button(t(), 0x110, wl_pointer::ButtonState::Pressed);
                pointer.frame();
            }
            ["up"] => {
                pointer.button(t(), 0x110, wl_pointer::ButtonState::Released);
                pointer.frame();
            }
            ["scroll", dy] => {
                // As a mouse wheel: source, then one discrete step per 15 px.
                let dy: f64 = dy.parse()?;
                pointer.axis_source(wl_pointer::AxisSource::Wheel);
                pointer.axis_discrete(t(), wl_pointer::Axis::VerticalScroll, dy, (dy / 15.0).round() as i32);
                pointer.frame();
            }
            ["key", codes @ ..] => {
                let codes: Vec<u32> = codes.iter().map(|c| c.parse()).collect::<Result<_, _>>()?;
                let mods = modifier_mask(&codes[..codes.len() - 1]);
                for c in &codes[..codes.len() - 1] {
                    keyboard.key(t(), *c, 1);
                }
                keyboard.modifiers(mods, 0, 0, 0);
                let last = *codes.last().unwrap();
                keyboard.key(t(), last, 1);
                conn.flush()?;
                std::thread::sleep(Duration::from_millis(20));
                keyboard.key(t(), last, 0);
                for c in codes[..codes.len() - 1].iter().rev() {
                    keyboard.key(t(), *c, 0);
                }
                keyboard.modifiers(0, 0, 0, 0);
            }
            ["sleep", ms] => std::thread::sleep(Duration::from_millis(ms.parse()?)),
            [] => {}
            other => eprintln!("vinput: unknown command {other:?}"),
        }
        conn.flush()?;
        queue.roundtrip(&mut state)?;
    }
    Ok(())
}

/// Modifier mask in the US keymap's order: Shift=1, Control=4, Mod1(Alt)=8, Mod4(Super)=64.
fn modifier_mask(codes: &[u32]) -> u32 {
    codes.iter().fold(0, |m, c| {
        m | match c {
            42 | 54 => 1,
            29 | 97 => 4,
            56 | 100 => 8,
            125 | 126 => 64,
            _ => 0,
        }
    })
}

fn rustix_memfd(data: &[u8]) -> anyhow::Result<std::fs::File> {
    use std::io::Write;
    let path = std::env::temp_dir().join(format!("vinput-keymap-{}", std::process::id()));
    let mut f = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&path)?;
    f.write_all(data)?;
    f.write_all(&[0])?;
    std::fs::remove_file(&path)?;
    Ok(f)
}
