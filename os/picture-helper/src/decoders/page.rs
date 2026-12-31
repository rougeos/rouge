//! One page of a PDF, with Poppler's commands. This program starts `pdfinfo` for the facts, then
//! `pdftoppm` for the page, and reads what they print; it reads nothing of the file itself.
//! Poppler is started and never linked: it is GPL, and this program is not.

use std::io::{BufReader, PipeReader, PipeWriter, Read};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};

use picture_helper::answer::{Record, Status, MAX_SIZES};
use picture_helper::confine::{filter, Allow};
use picture_helper::inside::{done, end, fail, pixels, Job, Poppler};
use picture_helper::sandbox::NAME;
use picture_helper::size::{Ask, Plan};

/// How much of what `pdfinfo` says about all pages is kept: a page takes two lines, under 100
/// bytes, and the count of pages comes before them.
const ALL_KEPT: usize = 2 << 20;

fn main() {
    let job = Job::begin(Allow::Processes);
    let poppler = job.poppler();
    // There when the helper mounted the file; else it comes as standard input.
    let file = if std::path::Path::new(NAME).exists() { NAME } else { "-" };
    if job.ask == Ask::Sizes {
        all_sizes(&poppler, file);
    }
    let page = job.page.to_string();
    let only = ["-f", &page, "-l", &page];
    let mut text = said(&poppler, &[&only[..], &[file]].concat());
    let mut facts = Facts::read(&text, job.page);
    if facts.is_none() {
        // No such page, or no such file: only the whole file's facts tell.
        text = said(&poppler, &[file]);
        facts = Facts::read(&text, job.page);
    }
    let Some(facts) = facts else { no_facts(&text) };
    let plan = job.plan(facts.width, facts.height, facts.pages);
    draw(&poppler, &plan, facts.turned, &only, file);
    done(plan, (facts.width, facts.height), facts.pages);
}

/// The file said nothing that can be used.
fn no_facts(text: &str) -> ! {
    if text.contains("Incorrect password") {
        fail(Status::Locked, "it needs a password");
    }
    fail(Status::Damaged, text);
}

/// The sizes of the pages, up to `MAX_SIZES` of them, into the room of the pixels.
fn all_sizes(poppler: &Poppler, file: &str) -> ! {
    let last = MAX_SIZES.to_string();
    // Without the errors, which would break into the lines of a long answer.
    let (text, ended) = heard(poppler, &["-f", "1", "-l", &last, file], ALL_KEPT, false);
    if !ended {
        fail(Status::Failed, "pdfinfo did not end by itself");
    }
    let Some((pages, list)) = sizes(&text) else {
        no_facts(&said(poppler, &[file]));
    };
    if pages == 0 {
        fail(Status::Damaged, "it has no page");
    }
    let place = pixels((list.len() as u32, 2));
    for (to, (w, h)) in place.as_chunks_mut::<8>().0.iter_mut().zip(&list) {
        to[..4].copy_from_slice(&w.to_le_bytes());
        to[4..].copy_from_slice(&h.to_le_bytes());
    }
    end(Record { width: list.len() as u32, pages, ..Record::error(Status::Ok) });
}

/// The pages and their sizes from `pdfinfo`'s lines, upright, in points: 0 by 0 for a page it
/// says nothing usable of. Only lines after the last count of pages are its own: a title, which
/// comes before, can hold anything.
fn sizes(text: &str) -> Option<(u32, Vec<(f32, f32)>)> {
    let lines: Vec<&str> = text.lines().collect();
    let count = lines.iter().rposition(|l| l.starts_with("Pages:"))?;
    let pages: u32 = lines[count]["Pages:".len()..].trim().parse().ok()?;
    let mut list = vec![((0.0, 0.0), false); pages.min(MAX_SIZES) as usize];
    for line in &lines[count + 1..] {
        let Some((number, rest)) = line.strip_prefix("Page ").and_then(|l| l.trim_start().split_once(' ')) else { continue };
        let Some(page) = number.parse::<usize>().ok().and_then(|n| list.get_mut(n.checked_sub(1)?)) else { continue };
        let rest = rest.trim_start();
        if let Some(size) = rest.strip_prefix("size:") {
            let words: Vec<&str> = size.split_whitespace().take(4).collect();
            let side = |word: &str| word.parse::<f64>().ok().filter(|v| (1.0..=1e9).contains(v));
            page.0 = match words[..] {
                [w, "x", h, "pts"] => side(w).zip(side(h)).map_or((0.0, 0.0), |(w, h)| (w as f32, h as f32)),
                _ => (0.0, 0.0),
            };
        } else if let Some(turn) = rest.strip_prefix("rot:") {
            page.1 = matches!(turn.trim(), "90" | "270");
        }
    }
    let upright = |((w, h), turned): ((f32, f32), bool)| if turned { (h, w) } else { (w, h) };
    Some((pages, list.into_iter().map(upright).collect()))
}

/// Starts one of Poppler's commands on the file, with the strict filter on. The command ends when this
/// program does, however that comes: in a Flatpak nothing else would end it, and it would draw on for
/// nobody until its processor limit. The kernel's signal for that comes when the thread that started
/// the command ends, so this program has one thread and no more.
fn start(program: &str, libraries: Option<&str>, args: &[&str], out: PipeWriter, errors: Stdio) -> Child {
    let page = std::process::id();
    let mut command = Command::new(program);
    command.args(args).stdin(Stdio::inherit()).stdout(out).stderr(errors);
    if let Some(path) = libraries {
        command.env("LD_LIBRARY_PATH", path);
    }
    unsafe {
        // The command before this one has read the file to its end.
        libc::lseek(0, 0, libc::SEEK_SET);
        command.pre_exec(move || {
            // Poppler does not notice that nobody reads any more: this signal has to end it.
            libc::signal(libc::SIGPIPE, libc::SIG_DFL);
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL as usize, 0usize, 0usize, 0usize) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            // It may have ended before the line above.
            if libc::getppid() as u32 != page {
                libc::_exit(1);
            }
            filter(Allow::Nothing)
        });
    }
    command.spawn().unwrap_or_else(|e| fail(Status::Failed, &format!("{program}: {e}")))
}

fn pipe() -> (PipeReader, PipeWriter) {
    std::io::pipe().unwrap_or_else(|e| fail(Status::Failed, &format!("a pipe: {e}")))
}

/// The last 64 KiB of what `pdfinfo` prints, its errors with it: a file can say a lot about itself
/// before the facts.
fn said(poppler: &Poppler, args: &[&str]) -> String {
    heard(poppler, args, 1 << 16, true).0
}

/// The last `kept` bytes of what `pdfinfo` prints, and whether it ended by itself.
fn heard(poppler: &Poppler, args: &[&str], kept: usize, with_errors: bool) -> (String, bool) {
    let (mut reader, writer) = pipe();
    let errors = if with_errors { writer.try_clone().map_or(Stdio::null(), Stdio::from) } else { Stdio::null() };
    let mut child = start(&poppler.pdfinfo, poppler.libraries.as_deref(), args, writer, errors);
    let (mut text, mut some) = (Vec::new(), [0; 1 << 14]);
    while let Ok(n @ 1..) = reader.read(&mut some) {
        text.extend_from_slice(&some[..n]);
        // Not at every piece: moving 2 MiB along each time costs more than holding twice as much.
        if text.len() > 2 * kept {
            text.drain(..text.len() - kept);
        }
    }
    text.drain(..text.len().saturating_sub(kept));
    let ended = child.wait().is_ok_and(|s| s.code().is_some());
    (String::from_utf8_lossy(&text).into_owned(), ended)
}

#[derive(PartialEq, Debug)]
struct Facts {
    pages: u32,
    /// The page's crop box, upright, in points. 0 when the file has no such page.
    width: f64,
    height: f64,
    /// The page is written lying on its side.
    turned: bool,
}

impl Facts {
    /// From `pdfinfo`'s lines. A title can hold anything, a line of this form too, but it comes
    /// before them: the last of each counts.
    fn read(text: &str, page: u32) -> Option<Facts> {
        let last = |name: &str| text.lines().rev().find_map(|l| l.strip_prefix(name)).map(str::trim);
        let mut facts = Facts { pages: last("Pages:")?.parse().ok()?, width: 0.0, height: 0.0, turned: false };
        if page > facts.pages {
            return Some(facts);
        }
        let of_page = |what: &str| {
            text.lines().rev().find_map(|l| {
                let l = l.strip_prefix("Page")?.trim_start().strip_prefix(&page.to_string())?;
                l.trim_start().strip_prefix(what).map(str::trim)
            })
        };
        let mut size = of_page("size:")?.split_whitespace();
        facts.width = size.next()?.parse().ok()?;
        facts.height = size.nth(1)?.parse().ok()?;
        facts.turned = matches!(of_page("rot:"), Some("90" | "270"));
        if facts.turned {
            (facts.width, facts.height) = (facts.height, facts.width);
        }
        Some(facts)
    }
}

/// Has the page drawn at the plan's size and copies it, on white, into the answer's pixels.
fn draw(poppler: &Poppler, plan: &Plan, turned: bool, only: &[&str], file: &str) {
    let (w, h) = plan.out;
    let corner = ((plan.drawn.0 - w) / 2, (plan.drawn.1 - h) / 2);
    // Poppler takes the size of the page as it is written, and the part of it as it is seen.
    let written = if turned { (plan.drawn.1, plan.drawn.0) } else { plan.drawn };
    let numbers = [written.0, written.1, corner.0, corner.1, w, h].map(|n| n.to_string());
    let [dw, dh, x, y, ow, oh] = numbers.each_ref().map(String::as_str);
    let size = ["-cropbox", "-scale-to-x", dw, "-scale-to-y", dh, "-x", x, "-y", y, "-W", ow, "-H", oh, file];
    let (reader, writer) = pipe();
    let mut child = start(&poppler.pdftoppm, poppler.libraries.as_deref(), &[only, &size].concat(), writer, Stdio::inherit());
    let mut out = BufReader::with_capacity(1 << 16, reader);
    let place = pixels(plan.out);
    let drawn = header(&mut out).is_some_and(|size| size == plan.out) && copy(&mut out, place, w as usize).is_ok();
    drop(out);
    if !drawn {
        let end = child.wait();
        let by_itself = end.as_ref().is_ok_and(|s| s.code().is_some());
        let status = if by_itself { Status::Damaged } else { Status::Failed };
        let end = end.map_or_else(|e| e.to_string(), |s| s.to_string());
        fail(status, &format!("the page could not be drawn: {end}"));
    }
}

/// `P6 <width> <height> 255` and one white space: the size.
fn header(out: &mut impl Read) -> Option<(u32, u32)> {
    let mut words = [String::new(), String::new(), String::new(), String::new()];
    for word in &mut words {
        loop {
            let mut byte = [0];
            out.read_exact(&mut byte).ok()?;
            if byte[0].is_ascii_whitespace() {
                break;
            }
            word.push(byte[0] as char);
            if word.len() > 8 {
                return None;
            }
        }
    }
    (words[0] == "P6" && words[3] == "255").then_some((words[1].parse().ok()?, words[2].parse().ok()?))
}

fn copy(out: &mut impl Read, place: &mut [u8], width: usize) -> std::io::Result<()> {
    let mut row = vec![0; width * 3];
    for to in place.chunks_exact_mut(width * 4) {
        out.read_exact(&mut row)?;
        for (to, from) in to.chunks_exact_mut(4).zip(row.chunks_exact(3)) {
            to.copy_from_slice(&[from[0], from[1], from[2], 255]);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAID: &str = "Title:           Pages: 9\nPages:           12\nEncrypted:       no\n\
        Page    3 size:  595.276 x 841.89 pts (A4)\nPage    3 rot:   90\nFile size:       1234 bytes\n";

    /// `page` ended from outside takes Poppler's command with it: here `cat`, which would wait for
    /// its input for ever, in the command's place, and a process of its own, with `page`'s filter, in
    /// `page`'s.
    #[test]
    fn popplers_command_ends_with_page() {
        use std::io::Write;
        use std::os::fd::AsRawFd;
        let (input, mut ask) = pipe();
        let (mut said, out) = pipe();
        let page = unsafe { libc::fork() };
        assert!(page >= 0);
        if page == 0 {
            // The two ends this side does not use, so that only the test keeps the input open.
            drop((ask, said));
            unsafe { libc::dup2(input.as_raw_fd(), 0) };
            // As `page` is when it starts one: what the command needs before its own start has to pass.
            if filter(Allow::Processes).is_err() {
                unsafe { libc::_exit(1) };
            }
            let _child = start("/usr/bin/cat", None, &[], out, Stdio::null());
            loop {
                unsafe { libc::poll(std::ptr::null_mut(), 0, -1) };
            }
        }
        drop((input, out));
        ask.write_all(b"x").unwrap();
        let mut byte = [0];
        said.read_exact(&mut byte).unwrap();
        unsafe {
            libc::kill(page, libc::SIGKILL);
            libc::waitpid(page, std::ptr::null_mut(), 0);
        }
        // The end of its output: nothing is left of it.
        let mut wait = libc::pollfd { fd: said.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        assert_eq!(unsafe { libc::poll(&mut wait, 1, 1000) }, 1, "the command runs on");
        assert_eq!(said.read(&mut byte).unwrap(), 0);
    }

    #[test]
    fn facts_from_what_pdfinfo_says() {
        assert_eq!(Facts::read(SAID, 3), Some(Facts { pages: 12, width: 841.89, height: 595.276, turned: true }));
        assert_eq!(Facts::read(SAID, 40), Some(Facts { pages: 12, width: 0.0, height: 0.0, turned: false }));
        assert_eq!(Facts::read(SAID, 4), None);
        assert_eq!(Facts::read("Syntax Error: no trailer", 1), None);
    }

    fn page(n: u32, w: &str, h: &str, turn: u32) -> String {
        format!("Page {n:4} size:  {w} x {h} pts\nPage {n:4} rot:   {turn}\n")
    }

    #[test]
    fn the_sizes_of_all_pages() {
        let text = format!("Title:  x\nPage    1 size:  5 x 5 pts\nPages: 9\nPages:           3\n{}{}{}File size: 1 bytes\n",
            page(1, "595.32", "841.92", 0), page(2, "595.32", "841.92", 90), page(3, "200", "200", 180));
        assert_eq!(sizes(&text), Some((3, vec![(595.32, 841.92), (841.92, 595.32), (200.0, 200.0)])));
    }

    #[test]
    fn sizes_from_odd_words() {
        // No count of pages, or one that is none.
        assert_eq!(sizes(""), None);
        assert_eq!(sizes("Syntax Error: no trailer\n"), None);
        assert_eq!(sizes(&page(1, "5", "5", 0)), None);
        for count in ["-1", "many", "99999999999999999999"] {
            assert_eq!(sizes(&format!("Pages: {count}\n")), None, "{count}");
        }
        assert_eq!(sizes("Pages: 0\n"), Some((0, vec![])));
        // Pages of which nothing, or nothing usable, is said.
        let odd = [("-5", "5"), ("5", "1e300"), ("0.5", "5"), ("nan", "5"), ("inf", "5"), ("five", "5"), ("5", "")];
        for (w, h) in odd {
            assert_eq!(sizes(&format!("Pages: 1\n{}", page(1, w, h, 90))), Some((1, vec![(0.0, 0.0)])), "{w} {h}");
        }
        assert_eq!(sizes("Pages: 2\n"), Some((2, vec![(0.0, 0.0); 2])));
        // Numbers of pages that are none of the file's.
        let strays = format!("Pages: 1\n{}{}Page x size: 5 x 5 pts\nPage", page(0, "5", "5", 0), page(2, "5", "5", 0));
        assert_eq!(sizes(&strays), Some((1, vec![(0.0, 0.0)])));
        // Cut off in the middle of a line.
        let cut = format!("Pages: 3\n{}Page    2 size:  200 x 1", page(1, "200", "100", 0));
        assert_eq!(sizes(&cut), Some((3, vec![(200.0, 100.0), (0.0, 0.0), (0.0, 0.0)])));
    }

    #[test]
    fn no_more_sizes_than_the_answer_holds() {
        let pages = MAX_SIZES + 5;
        let lines: String = (1..=pages).map(|n| page(n, "200", "100", 0)).collect();
        let (count, list) = sizes(&format!("Pages: {pages}\n{lines}")).unwrap();
        assert_eq!((count, list.len()), (pages, MAX_SIZES as usize));
        assert_eq!(list.last(), Some(&(200.0, 100.0)));
        assert!(lines.len() < ALL_KEPT);
        assert_eq!(sizes("Pages: 4294967295\n").unwrap().1.len(), MAX_SIZES as usize);
    }

    #[test]
    fn a_page_in_ppm() {
        let mut ppm: &[u8] = b"P6\n2 1\n255\nabcdef";
        assert_eq!(header(&mut ppm), Some((2, 1)));
        let mut place = [0; 8];
        copy(&mut ppm, &mut place, 2).unwrap();
        assert_eq!(&place, b"abc\xffdef\xff");
        assert_eq!(header(&mut b"P5\n2 1\n255\n".as_slice()), None);
        assert_eq!(header(&mut b"P6\n2222222222222 1\n255\n".as_slice()), None);
        assert!(copy(&mut b"ab".as_slice(), &mut place, 2).is_err());
    }
}
