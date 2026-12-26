//! TRIAL ONLY (T1594), never landed: an emoji typed to the app with the
//! keyboard as if a keyboard had it on a key. Reached only by the test word
//! `test_type`. The seat's own keyboard state is not touched, and nothing is
//! sent to any client but the focused one.

use smithay::{
    backend::input::InputTime,
    input::keyboard::{xkb, KeymapFile},
    reexports::wayland_server::{protocol::wl_keyboard::KeyState, Resource},
    utils::SERIAL_COUNTER,
};

use crate::state::Comp;

/// A keymap that holds nothing but the keys asked for.
fn own(keys: &[(u32, u32)]) -> String {
    let codes: String = keys.iter().map(|(code, _)| format!("<E{code}> = {};\n", code + 8)).collect();
    let syms: String = keys.iter().map(|(code, c)| format!("key <E{code}> {{ [ U{c:04X} ] }};\n")).collect();
    format!(
        "xkb_keymap {{\nxkb_keycodes \"typed\" {{\nminimum = 8;\nmaximum = 255;\n{codes}}};\n\
         xkb_types \"typed\" {{ include \"complete\" }};\nxkb_compatibility \"typed\" {{ include \"complete\" }};\n\
         xkb_symbols \"typed\" {{\n{syms}}};\n}};\n"
    )
}

/// The seat's keymap with those keys' meanings replaced, everything else as
/// it was.
fn added(seat: &str, keys: &[(u32, u32)]) -> Result<String, String> {
    let mut lines: Vec<String> = seat.lines().map(str::to_string).collect();
    for (code, c) in keys {
        let value = format!("= {};", code + 8);
        let start = lines.iter().position(|l| l.starts_with("xkb_keycodes")).ok_or("no keycodes")?;
        let end = start + lines[start..].iter().position(|l| l == "};").ok_or("no end of keycodes")?;
        let named = lines[start..end]
            .iter()
            .find(|l| l.trim_start().starts_with('<') && l.trim_end().ends_with(&value))
            .and_then(|l| l.trim_start().split_once('>').map(|(n, _)| format!("{n}>")));
        let name = match named {
            Some(n) => n,
            None => {
                let n = format!("<E{code}>");
                lines.insert(end, format!("\t{n} = {};", code + 8));
                n
            }
        };
        let symbols = lines.iter().position(|l| l.starts_with("xkb_symbols")).ok_or("no symbols")?;
        let head = format!("key {name}");
        if let Some(at) = lines[symbols..].iter().position(|l| l.trim_start().starts_with(&head)) {
            let at = symbols + at;
            let last = at + lines[at..].iter().position(|l| l.trim_end().ends_with("};")).ok_or("no end of a key")?;
            lines.drain(at..=last);
        }
        let end = symbols + lines[symbols..].iter().position(|l| l == "};").ok_or("no end of symbols")?;
        lines.insert(end, format!("\tkey {name} {{ [ U{c:04X} ] }};"));
    }
    Ok(lines.join("\n") + "\n")
}

/// Types `text` on `codes` (evdev), one code for each different character.
/// With `send` false nothing is sent: the control.
pub fn type_text(state: &mut Comp, text: &str, kind: &str, codes: &[u32], send: bool) -> Result<serde_json::Value, String> {
    let started = std::time::Instant::now();
    let keyboard = state.seat.get_keyboard().ok_or("no keyboard")?;
    let client = keyboard.current_focus().and_then(|f| f.client()).ok_or("nobody has the keyboard")?;
    let mut keys: Vec<(u32, u32)> = Vec::new();
    let mut strokes = Vec::new();
    for c in text.chars().map(u32::from) {
        let code = match keys.iter().find(|k| k.1 == c) {
            Some(k) => k.0,
            None => {
                let code = *codes.get(keys.len()).ok_or("not enough codes")?;
                keys.push((code, c));
                code
            }
        };
        strokes.push(code);
    }
    let map = match kind {
        "own" => own(&keys),
        "added" => added(&keyboard.with_xkb_state(state, |c| c.xkb().lock().unwrap().keymap_as_string()), &keys)?,
        _ => return Err("keymap is own or added".into()),
    };
    let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
    let compiled = xkb::Keymap::new_from_string(&context, map, xkb::KEYMAP_FORMAT_TEXT_V1, xkb::KEYMAP_COMPILE_NO_FLAGS)
        .ok_or("the keymap does not compile")?;
    // What a client reads back from it for each key.
    let read = xkb::State::new(&compiled);
    let back: String = strokes.iter().map(|s| read.key_get_utf8(xkb::Keycode::new(s + 8))).collect();
    let file = KeymapFile::new(&compiled);
    let seat_file = keyboard.keymap_file();
    let mods = keyboard.modifier_state().serialized;
    let mut serials = Vec::new();
    // Faults for the checks, to see each one go red.
    let fault = std::env::var("ROUGE_TRIAL_FAULT").unwrap_or_default();
    let boards: Vec<_> = keyboard.client_keyboards(&client).collect();
    if send && fault == "all" {
        for other in state.space.elements().filter_map(|w| w.toplevel()?.wl_surface().client()).filter(|c| c.id() != client.id()) {
            for board in keyboard.client_keyboards(&other) {
                file.send(&board).map_err(|e| e.to_string())?;
                seat_file.send(&board).map_err(|e| e.to_string())?;
            }
        }
    }
    if send {
        let time = InputTime::now().millis();
        for board in &boards {
            file.send(board).map_err(|e| e.to_string())?;
            board.modifiers(SERIAL_COUNTER.next_serial().into(), 0, 0, 0, 0);
            for &code in &strokes {
                for pressed in [KeyState::Pressed, KeyState::Released] {
                    let serial = SERIAL_COUNTER.next_serial();
                    serials.push(serial);
                    board.key(serial.into(), time, code, pressed);
                }
            }
            seat_file.send(board).map_err(|e| e.to_string())?;
            if fault != "nomods" {
                board.modifiers(SERIAL_COUNTER.next_serial().into(), mods.depressed, mods.latched, mods.locked, mods.layout_effective);
            }
        }
    }
    if fault == "remember" {
        state.recent_input.extend(serials.iter().map(|s| (*s, client.id())));
    }
    // How many of the typed keys' serials would open a menu or a token.
    let remembered = state.recent_input.iter().filter(|(s, _)| serials.contains(s)).count();
    Ok(serde_json::json!({"ok": true, "reads_as": back, "keyboards": boards.iter().filter(|b| b.is_alive()).count(),
        "keys": strokes.len(), "remembered": remembered, "us": started.elapsed().as_micros() as u64}))
}

/// The other ways, for a program that cannot be typed to: the text put on the
/// clipboard by the compositor and Control-V sent; or, where text input is
/// offered, the text committed to the field that asked.
pub fn paste(state: &mut Comp, text: String) -> serde_json::Value {
    use smithay::{backend::input::KeyState as Key, input::keyboard::Keycode, wayland::selection::data_device::set_data_device_selection};
    state.trial_clipboard = text;
    let types = ["text/plain;charset=utf-8", "text/plain", "UTF8_STRING"].map(String::from).to_vec();
    set_data_device_selection::<Comp>(&state.dh.clone(), &state.seat.clone(), types, ());
    for (code, pressed) in [(29u32, Key::Pressed), (47, Key::Pressed), (47, Key::Released), (29, Key::Released)] {
        state.key_input(Keycode::new(code + 8), pressed, InputTime::now());
    }
    serde_json::json!({"ok": true})
}

pub fn insert(state: &mut Comp, text: String) -> serde_json::Value {
    use smithay::wayland::text_input::TextInputSeat;
    let input = state.seat.text_input().clone();
    let mut to = 0;
    input.with_active_text_input(|i, _| {
        i.commit_string(Some(text.clone()));
        to += 1;
    });
    input.done(false);
    serde_json::json!({"ok": true, "to": to})
}
