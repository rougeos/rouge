use super::*;

fn kept(chunks: &[&[u8]]) -> Vec<u8> {
    let mut screen = Screen::new(HISTORY, FULL, (24, 80));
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
    out.extend(b"\x1b(0lqqk\x1b(B\r\n\x1b]8;;http://x?a=1\x1b\\link\x1b]8;;\x1b\\\x1b[1;5r\x1b]2;title?\x1b\\$ ");
    assert_eq!(kept(&[&out]), out);
    // However the output was cut into reads.
    let mut screen = Screen::new(HISTORY, FULL, (24, 80));
    for piece in out.chunks(7) {
        screen.push(piece);
    }
    assert_eq!(screen.replay(), out);
}

#[test]
fn of_what_is_not_all_there_only_the_start_of_a_letter_is_given() {
    assert_eq!(kept(&[b"a\xe6\xbc"]), b"a\xe6\xbc");
    assert_eq!(kept(&[b"a\xe6", b"\xbc", b"\xa2b"]), "a漢b".as_bytes());
    for half in [&b"\x1b"[..], b"\x1b[3", b"\x1b[6", b"\x1b]52;c;c2VjcmV0", b"\x1b]0;title", b"\x1bP$q", b"\x1b(", b"\xc2"] {
        assert_eq!(kept(&[b"a", half]), b"a", "{:?}", String::from_utf8_lossy(half));
    }
    // The rest of it completes it all the same.
    assert_eq!(kept(&[b"a\x1b[3", b"1mb"]), b"a\x1b[31mb");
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
    let mut screen = Screen::new(10_000, 1_000, (24, 80));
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
    let mut screen = Screen::new(1_000, 1_000, (24, 80));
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
    let mut screen = Screen::new(10_000, 1_000, (24, 80));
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
    let mut screen = Screen::new(1_000, 1_000, (24, 80));
    screen.push(b"\x1b[?1049h\x1b[?1049l");
    for _ in 0..500 {
        screen.push(b"qqqqqqqq\r\n");
    }
    assert!(!String::from_utf8(screen.replay()).unwrap().contains("1049"));
}

#[test]
fn text_with_no_line_or_sequence_in_it_is_cut_and_not_thrown_away() {
    let mut screen = Screen::new(10_000, 1_000, (24, 80));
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

#[test]
fn what_is_left_out_joins_nothing_into_something_new() {
    for output in [
        &b"\x1b[\x1b[c6n"[..],
        b"\x1b]5\x1b[c2;c;SGVsbG8=\x1b\\",
        b"\x1b]1\x1b[c1;?\x1b\\",
        b"\x1b]9\x1b[c9;;hi\x1b\\",
        b"\x1bP\x1b[c$q\"p\x1b\\",
        b"\x1b\x1bZZ",
        b"\x1b\x07[6n",
        b"\xc2\x1b[c\x9b6n",
    ] {
        let replay = kept(&[output]);
        strict(&replay);
        assert!(!replay.contains(&0x1b), "{:?} gave {:?}", String::from_utf8_lossy(output), String::from_utf8_lossy(&replay));
    }
    // A title that another sequence broke off does not swallow what follows.
    assert_eq!(kept(&[b"\x1b]0;title\x1b[chello"]), b"hello");
}

#[test]
fn a_sequence_is_read_as_a_terminal_reads_it() {
    // Each of these is a question, or a clipboard written, to a terminal.
    for output in [
        &b"\x1b\x00[6n"[..],
        b"\x1b\x7f[6n",
        b"\x1b\x00]52;c;eA==\x1b\\",
        b"\x1b \x1b[6n",
        b"\x1b \x1b]52;c;eA==\x1b\\",
        b"\x1b[6\x7fn",
        b"\x1b[\x7fc",
        b"\x1bP\x7f$q\"p\x1b\\",
        b"\x1bP\x00$q\"p\x1b\\",
        b"\x1b[18\x07t",
        b"\x1b[\x07?u",
        b"\x1b[?1$\x07p",
        b"\x1b[18:0t",
    ] {
        assert_eq!(kept(&[b"a", output, b"b"]), b"ab", "{:?}", String::from_utf8_lossy(output));
    }
    // A control inside a sequence is carried out, and the sequence goes on; the
    // bell and ENQ are not repeated.
    assert_eq!(kept(&[b"\x1b[3\r1m\x1b[\x05m\x1b[\x07m"]), b"\r\x1b[31m\x1b[m\x1b[m");
    assert_eq!(kept(&[b"\x1b\n7"]), b"\n\x1b7");
    // DEL counts for nothing; CAN and SUB end what has begun.
    assert_eq!(kept(&[b"a\x7f\x1b[3\x181m\x1b]0;t\x1ab"]), b"a1mb");
}

#[test]
fn only_what_is_known_is_given_again() {
    for output in [
        &b"\x1b[?1;1;0S"[..],
        b"\x1b[1;1;1;1;1;1*y",
        b"\x1b[1$w",
        b"\x1b[?4m",
        b"\x1b['|",
        b"\x1b[1$u",
        b"\x1b[1t",
        b"\x1b[3;0;0t",
        b"\x1b[8;50;200t",
        b"\x1b[9;1t",
        b"\x1b[5i",
        b"\x1b[?3h",
        b"\x1b[?40h",
        b"\x1b[?2048h",
        b"\x1b[?5522h",
        b"\x1b[12l",
        b"\x1b[61\"p",
        b"\x1b G",
        b"\x1b%@",
        b"\x1b]21;foreground=?\x1b\\",
        b"\x1b]4;1;?\x07",
        b"\x1b]1337;RequestAttention=yes\x07",
        b"\x1b]1337;CopyToClipboard=\x07",
        b"\x1b]60\x07",
        b"\x1b]22;pointer\x07",
        b"\x1b]52;c;eA==\x07",
        b"\x1b_Ga=q,i=1;AAAA\x1b\\",
        b"\x1bPq#0;2;0;0;0\x07~~\x1b\\",
        b"\x1b^private\x07\x1b\\",
        b"\x1bXstring\x1b\\",
    ] {
        assert_eq!(kept(&[b"a", output, b"b"]), b"ab", "{:?}", String::from_utf8_lossy(output));
    }
    // C1 controls as UTF-8, with all that is theirs; as single bytes they are
    // no letter, and what follows is text.
    let c1 = "a\u{9b}6n\u{9d}52;c;eA==\u{9c}\u{90}$qm\u{9c}\u{9f}G\u{1b}\\\u{85}b";
    assert_eq!(kept(&[c1.as_bytes()]), b"ab");
    assert_eq!(kept(&[b"a\x9b6nb"]), "a\u{fffd}6nb".as_bytes());
    // Of modes set together, the known ones.
    assert_eq!(kept(&[b"\x1b[?1006;2048;1000h"]), b"\x1b[?1006h\x1b[?1000h");
    // A title and a link that end in a bell end as the others do.
    assert_eq!(kept(&[b"\x1b]2;t\x07"]), b"\x1b]2;t\x1b\\");
}

#[test]
fn a_long_string_is_left_out_to_its_own_end() {
    let long = vec![b'z'; 70_000];
    for (start, end) in [(&b"\x1bPq"[..], &b"\x1b\\"[..]), (b"\x1b_G", b"\x1b\\"), (b"\x1b]0;", b"\x07")] {
        // A bell ends only an operating system command.
        let inside: &[u8] = if start[1] == b']' { b"" } else { b"\x07\x1b7" };
        let replay = kept(&[b"a", start, &long, inside, end, b"b"]);
        assert_eq!(replay.len(), 2 + inside.len().saturating_sub(1), "{:?}", String::from_utf8_lossy(start));
    }
    // A sequence with no end in sight takes the text after it for its own, as
    // a terminal does, up to the letter that ends it.
    let digits = vec![b'1'; 70_000];
    assert_eq!(kept(&[b"a\x1b[", &digits, b"mb"]), b"ab");
}

#[test]
fn a_full_screen_entered_twice_is_not_begun_again() {
    let output = b"\x1b[?1049hfirst\x1b[?1049h second";
    assert_eq!(kept(&[output]), output);
}

/// What vim wrote: its start, some lines, and its end.
const VIM: &[u8] = b"\
vim -n -u NONE -i NONE -c 'syntax on' -c 'set nu' /tmp/f.py\r\n\x1b[?2004l\r\x1b[?1049h\x1b[22;0;0t\x1b[\
>4;2m\x1b[?1h\x1b=\x1b[?2004h\x1b[1;24r\x1b[?12h\x1b[?12l\x1b[22;2t\x1b[22;1t\x1b[27m\x1b[23m\x1b[29m\
\x1b[m\x1b[H\x1b[2J\x1b[?25l\x1b[24;1H\"/tmp/f.py\" 24 lines, 580 bytes\x1b[1;1H\x1b[38;5;130m      1 de\
f\x1b[m \x1b[36mf0\x1b[m(x):\r\n\x1b[38;5;130m      2 \x1b[m    \x1b[38;5;130mreturn\x1b[m \x1b[31m'text\
\x200'\x1b[m + \x1b[36mstr\x1b[m(x)  \x1b[34m# note\x1b[m\r\n\x1b[38;5;130m      3 def\x1b[m \x1b[36mf1\x1b\
[m(x):\r\n\x1b[38;5;130m      4 \x1b[m    \x1b[38;5;130mreturn\x1b[m \x1b[31m'text 1'\x1b[m + \x1b[36mst\
r\x1b[m(x)  \x1b[34m# note\x1b[m\r\n\x1b[38;5;130m     23 def\x1b[m \x1b[36mf11\x1b[m(x):\x1b[?25h\x1b[1\
;9H\x1b[?4m\x1b[7;9H\x1b[?25l\x1b[24;1H\x1b[K\x1b[24;1H:q!\r\x1b[23;2t\x1b[23;1t\x1b[24;1H\x1b[K\x1b[24;\
1H\x1b[?2004l\x1b[?1l\x1b>\x1b[?1049l\x1b[23;0;0t\x1b[?25h\x1b[>4;m\x1b[?2004h$ ";

/// What dialog wrote for a box.
const DIALOG: &[u8] = b"\
dialog --title T --msgbox 'a box' 6 30\r\n\x1b[?2004l\r\x1b[?1049h\x1b[22;0;0t\x1b[1;24r\x1b(B\x1b[m\x1b\
[4l\x1b[?7h\x1b[H\x1b[2J\x1b[?1049l\x1b[23;0;0t\x1b[H\x1b[2J\x1b[?1h\x1b=\x1b[?1006;1000h\x1b[39;49m\x1b\
[?1h\x1b=\x1b[16d\x1b(B\x1b[0;1m\x1b[36m\x1b[44m\x1b[J\x1b[H\x1b[K\x1b[2d\x1b[K\x1b[3d\x1b[K\x1b[4d\x1b[\
K\x1b[5d\x1b[K\x1b[6d\x1b[K\x1b[7d\x1b[K\x1b[8d\x1b[K\x1b[9;24H\x1b[1K\t\x1b(0\x1b[0;1m\x1b[37m\x1b[47ml\
qqqqqqqqqqqq\x1b(B\x1b[0;1m\x1b[34m\x1b[47mT\x1b(0\x1b[0;1m\x1b[37m\x1b[47mqqqqqqqqqqqqqqq\x1b(0\x1b[0m\
\x1b[30m\x1b[47mk\x1b(B\x1b[0;1m\x1b[36m\x1b[44m\x1b[K\x1b[10;24H\x1b[1K\t\x1b(0\x1b[0;1m\x1b[37m\x1b[47\
mx\x1b(B\x1b[0m\x1b[30m\x1b[47m\x1b[28X\x1b[10;54H\x1b(0\x1b[0m\x1b[30m\x1b[47mx\x1b(B\x1b[0;1m\x1b[30m\
\x1b[40m  \x1b[36m\x1b[44m\x1b[K\x1b[11;24H\x1b[1K\t\x1b(0\x1b[0;1m\x1b[37m\x1b[47mx\x1b(B\x1b[0m\x1b[30\
m\x1b[47m\x1b[28X\x1b[11;54H\x1b(0\x1b[0m\x1b[30m\x1b[47mx\x1b(B\x1b[0;1m\x1b[30m\x1b[40m  \x1b[36m\x1b[\
44m\x1b[K\x1b[12;24H\x1b[1K\t\x1b(0\x1b[0;1m\x1b[37m\x1b[47mtqqqqqqqqqqqqqqqqqqqqqqqqqqqq\x1b(0\x1b[0m\
\x1b[30m\x1b[47mu\x1b(B\x1b[0;1m\x1b[30m\x1b[40m  \x1b[36m\x1b[44m\x1b[K\x1b[13;24H\x1b[1K\t\x1b(0\x1b[0\
;1m\x1b[37m\x1b[47mx\x1b(B\x1b[0m\x1b[30m\x1b[47m         \x1b(B\x1b[0;1m\x1b[37m\x1b[44m<\x1b[33m\x1b[4\
4m  \x1b[37m\x1b[44mO\x1b[33m\x1b[44mK  \x1b[37m\x1b[44m>\x1b(B\x1b[0m\x1b[30m\x1b[47m           \x1b(0\
\x1b[0m\x1b[30m\x1b[47mx\x1b(B\x1b[0;1m\x1b[30m\x1b[40m  \x1b[36m\x1b[44m\x1b[K\x1b[14;24H\x1b[1K\t\x1b(\
0\x1b[0;1m\x1b[37m\x1b[47mm\x1b(0\x1b[0m\x1b[30m\x1b[47mqqqqqqqqqqqqqqqqqqqqqqqqqqqqj\x1b(B\x1b[0;1m\x1b\
[30m\x1b[40m  \x1b[36m\x1b[44m\x1b[K\x1b[15;26H\x1b[1K \x1b[30m\x1b[40m\x1b[30X\x1b[15;57H\x1b[36m\x1b[4\
4m\x1b[K\x1b[13;38H\x1b[39;49m\x1b(B\x1b[m\x1b[10;27H\x1b[30m\x1b[47ma box\x1b[13;38H\x1b[39;49m\x1b(B\
\x1b[m\x1b[15;56H\x1b[?1006;1000l\x1b[24;1H\x1b[?1049l\x1b[23;0;0t\r\x1b[?1l\x1b>\x1b[?2004h$ ";

/// Reads a replay as strictly as can be, and fails at anything that is not
/// allowed. Only its very end may be half a letter.
fn strict(replay: &[u8]) {
    let text = match std::str::from_utf8(replay) {
        Ok(text) => text,
        Err(e) => {
            assert_eq!(e.error_len(), None, "bytes that are no letter");
            std::str::from_utf8(&replay[..e.valid_up_to()]).unwrap()
        }
    };
    let mut rest = text.chars().peekable();
    while let Some(c) = rest.next() {
        match c {
            '\x08'..='\x0f' => {}
            '\x1b' => match rest.next().expect("half a sequence") {
                '[' => {
                    let mut body = String::new();
                    loop {
                        let c = rest.next().expect("half a CSI");
                        body.push(c);
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                        assert!((' '..='?').contains(&c), "{c:?} in a CSI");
                    }
                    let last = body.pop().unwrap();
                    let plain = body.chars().all(|c| c.is_ascii_digit() || c == ';');
                    let allowed = match (body.chars().next(), last) {
                        (Some('?'), 'h' | 'l') => [
                            1, 5, 6, 7, 9, 12, 25, 45, 47, 66, 67, 69, 1000, 1002, 1003, 1004, 1005, 1006, 1007, 1015,
                            1016, 1035, 1036, 1039, 1045, 1047, 1048, 1049, 2004, 2026, 2027, 2031,
                        ]
                        .contains(&body[1..].parse::<u32>().expect("one mode")),
                        (Some('?'), 'J' | 'K') => true,
                        (Some('>'), 'm' | 'n' | 'u') | (Some('<' | '='), 'u') => {
                            body[1..].chars().all(|c| c.is_ascii_digit() || c == ';')
                        }
                        (_, 'h' | 'l') => body == "4" || body == "20",
                        (_, 'm') => body.chars().all(|c| c.is_ascii_digit() || c == ';' || c == ':'),
                        (_, 'q') => body.ends_with(' '),
                        (_, 'p') => body == "!",
                        (_, 'u') => body.is_empty(),
                        (_, 't') => plain && matches!(body.split(';').next(), Some("22" | "23")),
                        (_, 'T') => body.chars().all(|c| c.is_ascii_digit()),
                        (_, last) => plain && "@ABCDEFGHIJKLMPSXZ`abdefgjkrs".contains(last),
                    };
                    assert!(allowed, "CSI {body}{last}");
                }
                ']' => {
                    let mut body = String::new();
                    loop {
                        match rest.next().expect("half an OSC") {
                            '\x1b' => break,
                            c => {
                                assert!(!c.is_control(), "{c:?} in an OSC");
                                body.push(c);
                            }
                        }
                    }
                    assert_eq!(rest.next(), Some('\\'));
                    let number: u32 = body.split(';').next().unwrap().parse().expect("a number");
                    let allowed = [0, 1, 2, 4, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 104, 133, 7501];
                    assert!(allowed.contains(&number) || (110..=119).contains(&number), "OSC {number}");
                    if number == 9 {
                        assert!(body.starts_with("9;4;"), "a notification: {body}");
                    }
                    if number == 7501 {
                        assert!(body.starts_with("7501;state="), "a question: {body}");
                    }
                    if (4..=19).contains(&number) && !(7..=9).contains(&number) {
                        assert!(!body.contains('?'), "a colour asked: {body}");
                    }
                }
                '#' => assert!("34568".contains(rest.next().unwrap())),
                '(' | ')' | '*' | '+' => assert!(rest.next().unwrap().is_ascii_graphic()),
                c => assert!("78=>DEHMcno".contains(c), "ESC {c:?}"),
            },
            c => assert!(!c.is_control(), "control {c:?}"),
        }
    }
}

/// Numbers that look random, the same at every run.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }
}

/// Holds for any output, however it is cut into reads.
fn check(output: &[u8], random: &mut Random) {
    let whole = kept(&[output]);
    strict(&whole);
    let mut screen = Screen::new(HISTORY, FULL, (24, 80));
    let mut rest = output;
    while !rest.is_empty() {
        let (piece, after) = rest.split_at(1 + random.below(rest.len().min(40)));
        screen.push(piece);
        rest = after;
    }
    assert_eq!(screen.replay(), whole, "{:?}", String::from_utf8_lossy(output));
    assert_eq!(kept(&[&whole]), whole, "read again: {:?}", String::from_utf8_lossy(output));
    // With little room, where the oldest is cut off.
    let mut small = Screen::new(100, 100, (24, 80));
    small.push(output);
    strict(&small.replay());
}

#[test]
fn any_output_gives_a_replay_of_allowed_things_only() {
    let mut random = Random(0x2354);
    let parts: &[&[u8]] = &[
        b"\x1b", b"\x1b", b"\x1b", b"[", b"[", b"]", b"P", b"_", b"\\", b"?", b">", b"<", b"=", b" ", b"!", b"$", b"#",
        b"(", b";", b";", b":", b"0", b"1", b"2", b"4", b"5", b"6", b"9", b"10", b"52", b"1049", b"2048", b"h", b"h", b"l",
        b"m", b"n", b"c", b"t", b"q", b"p", b"r", b"u", b"7", b"8", b"B", b"Z", b"a", b"z", b"\x07", b"\x18", b"\x1a",
        b"\x00", b"\x05", b"\r", b"\n", b"\x7f", b"\xc2", b"\x9b", b"\x9d", b"\x9c", b"\xe6", b"\xbc", b"\xff",
        b"\x1b[?1049h", b"\x1b[?1049l", b"\x1b]0;", b"\x1b]9;4;", b"\x1b]7501;state=", b"working", b"clear", b"=", b":id=", b"\x1b]133;A\x07", b"\x1b[?2004l", b"\x1b]8;;", b"\x1b[?25", b"\x1bc",
    ];
    for _ in 0..20_000 {
        let output: Vec<u8> = (0..random.below(60)).flat_map(|_| parts[random.below(parts.len())].to_vec()).collect();
        check(&output, &mut random);
    }
    for _ in 0..2_000 {
        let output: Vec<u8> = (0..random.below(200)).map(|_| random.below(256) as u8).collect();
        check(&output, &mut random);
    }
}

#[test]
fn what_real_programs_write_cut_anywhere_gives_the_same() {
    let mut random = Random(0x826);
    for output in [VIM, DIALOG] {
        for _ in 0..500 {
            let (a, b) = (random.below(output.len()), random.below(output.len()));
            check(&output[a.min(b)..a.max(b)], &mut random);
        }
        check(output, &mut random);
    }
}

#[test]
fn a_saved_cursor_is_not_saved_or_restored_again_where_output_was_cut() {
    let mut screen = Screen::new(1_000, 1_000, (24, 80));
    screen.push(b"\x1b[?1048h\x1b[?1048l");
    for _ in 0..500 {
        screen.push(b"qqqqqqqq\r\n");
    }
    assert!(!String::from_utf8(screen.replay()).unwrap().contains("1048"));
}

#[test]
fn what_a_soft_reset_cleared_is_not_set_again() {
    let mut screen = Screen::new(1_000, 1_000, (24, 80));
    screen.push(b"\x1b[?25l\x1b[?1h\x1b[?2004h\x1b[2;20r\x1b[32m\x1b(0\x1b=\x1b[!p");
    for _ in 0..500 {
        screen.push(b"qqqqqqqq\r\n");
    }
    let replay = String::from_utf8(screen.replay()).unwrap();
    let head = &replay[..replay.find('q').unwrap()];
    // Bracketed paste is none of what it clears.
    assert_eq!(head, "\x1b[?2004h");
}

#[test]
fn a_sequence_has_one_longest_length_however_it_is_read() {
    // Of 256 bytes all told, and of one more.
    for (zeros, is_kept) in [(252, true), (253, false)] {
        let sequence = format!("\x1b[{}1m", "0".repeat(zeros));
        let whole = kept(&[sequence.as_bytes()]);
        let (first, rest) = sequence.as_bytes().split_at(3);
        assert_eq!(whole, kept(&[first, rest]), "{zeros}");
        assert_eq!(!whole.is_empty(), is_kept, "{zeros}");
    }
    // A string at its limit takes no letter that would go past it.
    for (before, is_kept) in [(STRING - 5, true), (STRING - 4, false)] {
        let title = format!("\x1b]0;{}漢\x07", "z".repeat(before));
        assert_eq!(!kept(&[title.as_bytes()]).is_empty(), is_kept, "{before}");
    }
}

/// The replay as a window that asks for the sizes is given it.
fn sized(screen: &Screen) -> Vec<(Size, String)> {
    let (bytes, sizes) = screen.sized_replay();
    let end = |i: usize| sizes.get(i + 1).map_or(bytes.len(), |next| next.0);
    let part = |(i, &(from, size)): (usize, &(usize, Size))| (size, String::from_utf8_lossy(&bytes[from..end(i)]).into_owned());
    sizes.iter().enumerate().map(part).collect()
}

fn parts(expected: &[(u16, &str)]) -> Vec<(Size, String)> {
    expected.iter().map(|&(columns, text)| ((24, columns), text.to_owned())).collect()
}

/// A screen that was given each text, and between them the widths.
fn at(steps: &[(u16, &str)]) -> Screen {
    let mut screen = Screen::new(HISTORY, FULL, (24, 80));
    for &(columns, text) in steps {
        screen.resize((24, columns));
        screen.push(text.as_bytes());
    }
    screen
}

#[test]
fn each_size_is_kept_at_its_place_and_the_bytes_are_as_without() {
    let screen = at(&[(110, "one "), (87, "two "), (90, "three")]);
    assert_eq!(sized(&screen), parts(&[(110, "one "), (87, "two "), (90, "three")]));
    assert_eq!(screen.replay(), b"one two three");
    // The size in force is the last one, with nothing written at it.
    let screen = at(&[(110, "one"), (87, "")]);
    assert_eq!(sized(&screen), parts(&[(110, "one"), (87, "")]));
}

#[test]
fn sizes_with_no_output_between_them_are_one() {
    let screen = at(&[(100, ""), (110, "one"), (90, ""), (95, ""), (87, "two")]);
    assert_eq!(sized(&screen), parts(&[(110, "one"), (87, "two")]));
    // Back to what it was: no change at all.
    let screen = at(&[(110, "one"), (90, ""), (110, "two")]);
    assert_eq!(sized(&screen), parts(&[(110, "onetwo")]));
    assert!(screen.history.marks.is_empty());
}

#[test]
fn what_is_cut_leaves_the_size_of_the_first_byte_that_is_kept() {
    let mut screen = Screen::new(1_000, 1_000, (24, 80));
    for columns in [90, 100, 110] {
        screen.resize((24, columns));
        for i in 0..50 {
            screen.push(format!("{columns} row {i:03}\r\n").as_bytes());
        }
    }
    let kept = sized(&screen);
    assert_eq!(kept.iter().map(|p| p.0.1).collect::<Vec<_>>(), [100, 110]);
    for (size, text) in &kept {
        assert!(text.starts_with(&format!("{} row ", size.1)), "{size:?} {text}");
    }
    // Cut to where a size begins, and beyond all marks.
    for i in 0..100 {
        screen.push(format!("110 more {i:03}\r\n").as_bytes());
    }
    assert_eq!(sized(&screen).len(), 1);
    assert_eq!(sized(&screen)[0].0, (24, 110));
    assert!(screen.history.marks.is_empty());
}

#[test]
fn a_size_taken_while_the_full_screen_is_up_is_kept_with_it() {
    let mut screen = at(&[(110, "shell "), (110, "\x1b[?1049h"), (110, "wide "), (87, "narrow")]);
    // The normal screen is read at its own size, and resized with the full one.
    assert_eq!(sized(&screen), parts(&[(110, "shell \x1b[?1049hwide "), (87, "narrow")]));
    screen.resize((24, 95));
    screen.push(b"\x1b[?1049l after");
    // Left: what was drawn is gone, the size it came to comes before the leave.
    assert_eq!(sized(&screen), parts(&[(110, "shell \x1b[?1049h"), (95, "\x1b[?1049l after")]));
    // Resized before anything was drawn on it: after the entry.
    let screen = at(&[(110, "shell \x1b[?1049h"), (87, "drawn")]);
    assert_eq!(sized(&screen), parts(&[(110, "shell \x1b[?1049h"), (87, "drawn")]));
    // A reset ends it too.
    let screen = at(&[(110, "shell \x1b[?1049h"), (87, "drawn\x1bcnew")]);
    assert_eq!(sized(&screen), parts(&[(110, "shell "), (87, "\x1bcnew")]));
}

#[test]
fn the_full_screen_cut_off_begins_at_the_size_of_what_is_left_of_it() {
    let mut screen = Screen::new(1_000, 100, (24, 110));
    screen.push(b"shell\x1b[?1049h");
    screen.push(&[b'a'; 90]);
    screen.resize((24, 87));
    screen.push(&[b'b'; 200]);
    let kept = sized(&screen);
    assert_eq!(kept.iter().map(|p| p.0.1).collect::<Vec<_>>(), [110, 87]);
    assert_eq!(kept[0].1, "shell\x1b[?1049h");
    assert!(!kept[1].1.is_empty() && kept[1].1.bytes().all(|b| b == b'b'));
    assert!(screen.needs_redraw());
}

#[test]
fn of_too_many_sizes_the_oldest_go() {
    let mut screen = Screen::new(100_000, 1_000, (24, 80));
    let long = "a long stretch at one size\r\n".repeat(200);
    screen.push(long.as_bytes());
    let mut plain = long.clone();
    let mut written = vec![];
    for i in 0..5_000 {
        let size = (24, 80 + i % 40 + 1);
        // What a shell writes at a size is little, and no size is worth less for it.
        let prompt = format!("\r{}$ ", "x".repeat(i as usize % 7));
        screen.resize(size);
        screen.push(prompt.as_bytes());
        plain.push_str(&prompt);
        written.push((size, prompt));
    }
    screen.resize((24, 87));
    // Not a byte of the output has gone to the marks.
    assert_eq!(screen.replay(), plain.as_bytes());
    assert_eq!(screen.history.marks.len(), MARKS);
    let kept = sized(&screen);
    assert_eq!(kept.last().unwrap(), &((24, 87), String::new()));
    // The newest are all there, each with what was written at it.
    let newest = &kept[1..kept.len() - 1];
    assert_eq!(newest, &written[written.len() - newest.len()..]);
    assert_eq!(newest.len(), MARKS - 1);
    // All before is read at the size of the oldest that is left.
    assert!(kept[0].1.starts_with(&long));
    assert_eq!(kept[0].0, written[written.len() - MARKS].0);
}

/// A status as a window's terminal comes to it, by the rules Terminal reads it
/// with (T3159): the records by id, and the progress.
#[derive(Default, Debug, PartialEq)]
struct Heard {
    records: BTreeMap<String, (String, bool)>,
    progress: Option<(String, bool)>,
    is_running: bool,
}

/// Reads well formed output, whole or cut at its end.
fn heard(output: &[u8]) -> Heard {
    let (mut heard, mut is_full, mut has_paste) = (Heard::default(), false, false);
    let text = String::from_utf8_lossy(output);
    for sequence in text.split('\x1b').skip(1) {
        let over = |heard: &mut Heard| *heard = Heard::default();
        if let Some(osc) = sequence.strip_prefix(']') {
            // Ended by BEL, or by the ESC that the next piece begins with.
            let (body, is_ended) = match osc.split_once('\x07') {
                Some((body, _)) => (body, true),
                None => (osc, text.contains(&format!("]{osc}\x1b\\"))),
            };
            if !is_ended {
                continue;
            }
            if body.starts_with("133;A") || body.starts_with("133;C") || body.starts_with("133;D") {
                over(&mut heard);
                heard.is_running = body.starts_with("133;C");
            } else if let Some(progress) = body.strip_prefix("9;4;") {
                let state = progress.split(';').next().unwrap().to_owned();
                heard.progress = (state != "0").then_some((state, is_full));
            } else if let Some(report) = body.strip_prefix("7501;") {
                let part = |key: &str| report.split(':').find_map(|p| p.strip_prefix(key));
                let (Some(state), id) = (part("state="), part("id=").unwrap_or("")) else { continue };
                if state != "clear" {
                    heard.records.insert(id.to_owned(), (state.to_owned(), is_full));
                } else if id.is_empty() {
                    heard.records.clear();
                } else {
                    heard.records.retain(|old, _| old != id && !old.starts_with(&format!("{id}/")));
                }
            }
        } else if sequence.starts_with('c') {
            over(&mut heard);
        } else if sequence.starts_with("[?1049h") {
            is_full = true;
        } else if sequence.starts_with("[?1049l") {
            is_full = false;
            heard.records.retain(|_, record| !record.1);
            heard.progress.take_if(|p| p.1);
        } else if sequence.starts_with("[?2004h") {
            (has_paste, heard.is_running) = (true, false);
        } else if sequence.starts_with("[?2004l") && std::mem::take(&mut has_paste) {
            over(&mut heard);
            heard.is_running = true;
        }
    }
    heard
}

const W: &str = "\x1b]7501;state=working:app=codex\x07";
const P: &str = "\x1b]9;4;3;\x07";

#[test]
fn a_window_that_attaches_hears_the_status_of_one_that_was_there() {
    let rows = "a row of output\r\n".repeat(100);
    let cases = [
        W.into(),
        format!("{P}text"),
        // Blocked, then done; a second record; one cleared with what is under it.
        format!("{W}\x1b]7501;state=blocked:kind=permission\x07\x1b]7501;state=done\x07"),
        "\x1b]7501;state=working:id=a\x07\x1b]7501;state=idle:id=a/b\x07\x1b]7501;state=done:id=c\x07x\x1b]7501;state=clear:id=a\x07".into(),
        format!("{W}{P}\x1b]9;4;0\x07"),
        // A later prompt, a command's end, the next command, a reset.
        format!("{W}{P}\x1b]133;A\x07$ "),
        format!("{W}\x1b]133;D;0\x07"),
        format!("\x1b]133;A\x07$ \x1b]133;B\x07ls{W}\x1b]133;C\x07out"),
        format!("\x1b]133;C\x07{W}{P}"),
        format!("\x1b[?2004h$ \x1b[?2004l{W}\x1b[?2004h$ \x1b[?2004l"),
        format!("\x1b[?2004h$ \x1b[?2004lrun{W}{P}"),
        format!("{W}{P}\x1bcnew"),
        format!("{W}\x1b[H\x1b[2J\x1b[3Jcleared"),
        format!("{W}\x1b[!p"),
        // The full screen: said on it, said before and cleared or replaced on
        // it, and before a prompt on it.
        format!("\x1b[?1049h{W}{P}drawn"),
        format!("\x1b[?1049h{W}{P}drawn\x1b[?1049l$ "),
        format!("{W}\x1b[?1049h\x1b]7501;state=clear\x07\x1b[?1049l"),
        format!("\x1b]7501;state=working:id=a\x07{W}\x1b[?1049h\x1b]7501;state=clear:id=a\x07\x1b[?1049l"),
        format!("{W}{P}\x1b[?1049h\x1b]133;A\x07\x1b[?1049l"),
        format!("\x1b[?2004h{W}\x1b[?1049h\x1b[?2004l\x1b[?2004h\x1b[?1049l"),
        format!("{W}\x1b[?1049h{P}"),
    ];
    for case in &cases {
        // As it is, with the start of the history cut off, and with the full
        // screen's too.
        for output in [case.clone(), format!("{case}{rows}"), format!("{rows}{case}{rows}")] {
            let mut screen = Screen::new(300, 300, (24, 80));
            screen.push(output.as_bytes());
            assert_eq!(heard(&screen.replay()), heard(output.as_bytes()), "{output:?}");
        }
        // Cut at every byte: attached there, and the output in two reads.
        for at in 0..=case.len() {
            let (first, rest) = case.as_bytes().split_at(at);
            let mut screen = Screen::new(HISTORY, FULL, (24, 80));
            screen.push(first);
            assert_eq!(heard(&screen.replay()), heard(first), "{case:?} at {at}");
            screen.push(rest);
            assert_eq!(heard(&screen.replay()), heard(case.as_bytes()), "{case:?} at {at}");
        }
    }
}

#[test]
fn a_status_is_written_again_from_its_parts() {
    for (said, again) in [
        ("7501; state = working :x=1:progress=007:kind=auth:app=a b", "7501;state=working:progress=7"),
        ("7501;msg=aGk=:state=blocked:kind=auth:id=a/b:app=cc:title=aGk", "7501;state=blocked:id=a/b:kind=auth:app=cc:title=aGk:msg=aGk="),
        ("7501;state=clear:msg=:progress=1", "7501;state=clear"),
        ("9;4;1;400", "9;4;1;100"),
        ("9;4;0;", "9;4;0"),
        ("9;4;3;50", "9;4;3"),
    ] {
        assert_eq!(kept(&[format!("\x1b]{said}\x07").as_bytes()]), format!("\x1b]{again}\x1b\\").into_bytes());
    }
    let long = |key: &str, n: usize| format!("7501;state=idle:{key}={}", "a".repeat(n));
    for left_out in [
        "7501;?".into(),
        "7501;state=busy".into(),
        "7501;app=a".into(),
        "07501;state=idle".into(),
        "7501;state=idle:id=a//b".into(),
        "7501;state=idle:id=a b".into(),
        "7501;state=idle:msg=a".into(),
        "7501;state=idle:msg=Bw==".into(),
        "7501;state=idle:msg=/w==".into(),
        long("id", 33),
        long("app", 33),
        long("title", 260),
        long("msg", 2736),
        long("kkkkkkkkkkkkkkkkk", 1),
        "9;4".into(),
        "9;4;5".into(),
        "9;4;1;x".into(),
        "9;4;1;1;1".into(),
        "9;4 done".into(),
        "9;2;box".into(),
    ] {
        assert_eq!(kept(&[format!("\x1b]{left_out}\x07").as_bytes()]), b"", "{left_out}");
    }
}

#[test]
fn of_many_records_the_newest_are_said_again() {
    let mut screen = Screen::new(100, 100, (24, 80));
    for i in 0..1000 {
        screen.push(format!("\x1b]7501;state=working:id=n{i}\x07").as_bytes());
        screen.push(b"row\r\n");
    }
    screen.push("x\r\n".repeat(100).as_bytes());
    let replay = screen.replay();
    let records = heard(&replay).records;
    assert_eq!(records.len(), RECORDS);
    assert!(records.contains_key("n999") && records.contains_key("n984"), "{records:?}");
    // The longest record there can be, of each, is what a cut adds at most.
    assert!(replay.len() < 100 + 100 / 8 + RECORDS * 4096);
}

#[test]
fn progress_without_end_takes_no_history() {
    let mut screen = Screen::new(HISTORY, FULL, (24, 80));
    screen.push(b"before\r\n");
    let start = std::time::Instant::now();
    for i in 0..100_000 {
        screen.push(format!("\x1b]9;4;1;{}\x07{W}\x1b]7501;state=idle:id=b\x07", i % 101).as_bytes());
    }
    let replay = screen.replay();
    // 300,000 commands, unoptimized: a few seconds.
    assert!(start.elapsed().as_secs() < 60, "{:?}", start.elapsed());
    assert!(replay.starts_with(b"before\r\n") && replay.len() < 200, "{}", replay.len());
    assert_eq!(heard(&replay).progress, Some(("1".into(), false)));
    // A size between two is kept where it was.
    screen.resize((24, 90));
    screen.push(P.as_bytes());
    assert_eq!(sized(&screen).len(), 2);
    assert!(sized(&screen)[1].1.starts_with("\x1b]9;4;3"));
}

#[test]
fn a_full_screen_that_was_left_is_cut_whole() {
    // Output with no line to cut at, so that the oldest goes byte by byte.
    let output = format!("$ \x1b[?1049h{W}{P}drawn\x1b[?1049l");
    let mut screen = Screen::new(300, 300, (24, 80));
    screen.push(output.as_bytes());
    for i in 0..400 {
        screen.push(b"ab\x1b[H");
        assert_eq!(heard(&screen.replay()), Heard::default(), "after {i}");
    }
}

#[test]
fn a_command_that_began_before_the_cut_still_runs() {
    let rows = "a row of output\r\n".repeat(700_000);
    for (start, is_running) in [
        ("\x1b[?2004h$ make\r\n\x1b[?2004l", true),
        ("\x1b]133;A\x07$ \x1b]133;B\x07make\x1b]133;C\x07", true),
        ("\x1b[?2004h$ make\x1b[?2004l\x1b]133;D\x07", false),
        ("\x1b[?2004h$ \x1b[?2004l\x1b[?2004h$ ", false),
        // Never on: nothing began.
        ("\x1b[?2004l", false),
    ] {
        let output = format!("{start}{W}{rows}");
        let mut screen = Screen::new(HISTORY, FULL, (24, 80));
        screen.push(output.as_bytes());
        let replayed = heard(&screen.replay());
        assert_eq!(replayed.is_running, is_running, "{start:?}");
        assert_eq!(replayed, heard(output.as_bytes()), "{start:?}");
    }
}

#[test]
fn a_full_screen_entered_again_on_itself_is_cut_as_ever() {
    let mut screen = Screen::new(1_000, 100, (24, 80));
    screen.push(b"\x1b[?1049h\x1b[?1049h");
    for _ in 0..200 {
        screen.push(b"ab\x1b[H");
    }
    let replay = screen.replay();
    assert!(replay.len() > 100 && replay.ends_with(b"ab\x1b[H"), "{:?}", String::from_utf8_lossy(&replay));
}
