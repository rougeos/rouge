use super::*;

fn kept(chunks: &[&[u8]]) -> Vec<u8> {
    let mut screen = Screen::new(HISTORY, FULL);
    for chunk in chunks {
        screen.push(chunk);
    }
    screen.replay()
}

#[test]
fn colours_wide_letters_long_lines_and_history_come_back_as_they_were() {
    let mut out = Vec::new();
    for i in 0..500 {
        out.extend(format!("\x1b[1;31;4:3mline {i}\x1b[0m 漢字 {}\r\n", "x".repeat(300)).bytes());
    }
    out.extend(b"\x1b(0lqqk\x1b(B\r\n\x1b]8;;http://x\x1b\\link\x1b]8;;\x07\x1b[1;5r\x1b]2;title\x07$ ");
    assert_eq!(kept(&[&out]), out);
    // However the output was cut into reads.
    let mut screen = Screen::new(HISTORY, FULL);
    for piece in out.chunks(7) {
        screen.push(piece);
    }
    assert_eq!(screen.replay(), out);
}

#[test]
fn a_sequence_that_is_half_there_is_given_so_that_the_rest_completes_it() {
    assert_eq!(kept(&[b"a\x1b[3"]), b"a\x1b[3");
    assert_eq!(kept(&[b"a\x1b[3", b"1mb"]), b"a\x1b[31mb");
    assert_eq!(kept(&[b"a\xe6\xbc"]), b"a\xe6\xbc");
}

#[test]
fn what_would_make_a_terminal_answer_or_act_again_is_not_repeated() {
    let asked: &[&[u8]] = &[
        b"\x1b[c", b"\x1b[>c", b"\x1b[6n", b"\x1b[?6n", b"\x1b[?2026$p", b"\x1b[?u", b"\x1b[>q", b"\x1b[18t",
        b"\x1b]10;?\x07", b"\x1b]4;1;?\x1b\\", b"\x1b]52;c;c2VjcmV0\x07", b"\x1b]52;c;?\x07", b"\x1b]9;done\x07",
        b"\x1b]777;notify;a;b\x07", b"\x1bP$qm\x1b\\", b"\x1bP+q544e\x1b\\", b"\x1bZ", b"\x05", b"\x07",
    ];
    for sequence in asked {
        assert_eq!(kept(&[b"a", sequence, b"b"]), b"ab", "{:?}", String::from_utf8_lossy(sequence));
    }
}

#[test]
fn output_without_end_is_held_in_bounded_memory_and_the_latest_is_kept() {
    let mut screen = Screen::new(10_000, 1_000);
    for i in 0..100_000 {
        screen.push(format!("row {i:07}\r\n").as_bytes());
    }
    let replay = screen.replay();
    assert!(replay.len() <= 12_000, "{}", replay.len());
    assert!(replay.ends_with(b"row 0099999\r\n"));
    // It begins at the start of a line.
    let text = String::from_utf8(replay).unwrap();
    let first = text.find("row ").unwrap();
    assert!(text[first..].starts_with("row 00") && text[..first].is_empty(), "{:?}", &text[..40]);
    // One sequence that never ends takes no memory either.
    screen.push(b"\x1b]0;");
    for _ in 0..1000 {
        screen.push(&[b'z'; 1000]);
    }
    screen.push(b"\x07after\r\n");
    let replay = screen.replay();
    assert!(replay.len() <= 12_000 && replay.ends_with(b"after\r\n"), "{}", replay.len());
}

#[test]
fn what_was_in_force_where_the_history_was_cut_is_set_again() {
    let mut screen = Screen::new(1_000, 1_000);
    screen.push(b"\x1b[?25l\x1b[?2004h\x1b[2;20r\x1b[32m\x1b(0");
    for _ in 0..500 {
        screen.push(b"qqqqqqqq\r\n");
    }
    let replay = String::from_utf8(screen.replay()).unwrap();
    let head = &replay[..replay.find('q').unwrap()];
    for set in ["\x1b[?25l", "\x1b[?2004h", "\x1b[2;20r", "\x1b[32m", "\x1b(0"] {
        assert!(head.contains(set), "{set:?} in {head:?}");
    }
}

#[test]
fn a_full_screen_program_takes_no_history_from_the_normal_screen() {
    let mut screen = Screen::new(10_000, 1_000);
    screen.push(b"$ edit\r\n\x1b[?1049h\x1b[?1h");
    for i in 0..10_000 {
        screen.push(format!("\x1b[Hframe {i}").as_bytes());
    }
    let replay = String::from_utf8(screen.replay()).unwrap();
    assert!(replay.starts_with("$ edit\r\n"), "{:?}", &replay[..20]);
    let entered = replay.find("\x1b[?1049h").unwrap();
    assert!(replay[entered..].ends_with("frame 9999"));
    assert!(replay.len() < 12_000);
    assert!(screen.needs_redraw());
    // Left again: its drawing is gone, the mode it set is not.
    screen.push(b"\x1b[?1049l$ ");
    let replay = String::from_utf8(screen.replay()).unwrap();
    assert_eq!(replay, "$ edit\r\n\x1b[?1h\x1b[?1049h\x1b[?1049l$ ");
    assert!(!screen.needs_redraw());
}

#[test]
fn a_full_screen_that_was_left_leaves_the_cursor_it_saved() {
    // As dialog does: in and out, draws on the normal screen, and leaves once
    // more at its end, which puts the cursor back where the first entry saved
    // it.
    let replay = kept(&[b"$ box\r\n\x1b[?1049h\x1b[Hgone\x1b[?1049l\x1b[H\x1b[2Jbox"]);
    assert_eq!(replay, b"$ box\r\n\x1b[?1049h\x1b[?1049l\x1b[H\x1b[2Jbox");
    assert_eq!(kept(&[&replay, b"\x1b[24;1H\x1b[?1049l"]), [&replay[..], b"\x1b[24;1H\x1b[?1049l"].concat());
    // Where the history is cut, no screen is entered or left again.
    let mut screen = Screen::new(1_000, 1_000);
    screen.push(b"\x1b[?1049h\x1b[?1049l");
    for _ in 0..500 {
        screen.push(b"qqqqqqqq\r\n");
    }
    assert!(!String::from_utf8(screen.replay()).unwrap().contains("1049"));
}

#[test]
fn text_with_no_line_or_sequence_in_it_is_cut_and_not_thrown_away() {
    let mut screen = Screen::new(10_000, 1_000);
    for _ in 0..100 {
        screen.push("漢".repeat(500).as_bytes());
    }
    let replay = String::from_utf8(screen.replay()).expect("cut between letters");
    assert!((9_000..=12_000).contains(&replay.len()), "{}", replay.len());
}

#[test]
fn a_control_or_a_leading_zero_inside_a_sequence_does_not_change_what_it_is() {
    for sequence in [&b"\x1b[6\x00n"[..], b"\x1b[\rc", b"\x1b]5\x002;c;eA==\x07", b"\x1b]052;c;eA==\x07"] {
        assert_eq!(kept(&[b"a", sequence, b"b"]).iter().filter(|&&c| c >= 0x20).count(), 2, "{sequence:?}");
    }
}
