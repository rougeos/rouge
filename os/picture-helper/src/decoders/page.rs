//! One page of a PDF, with Poppler's commands. This program starts `pdfinfo` for the facts, then
//! `pdftoppm` for the page, and reads what they print; it reads nothing of the file itself.
//! Poppler is started and never linked: it is GPL, and this program is not.

use std::io::{BufReader, PipeReader, PipeWriter, Read};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};

use picture_helper::answer::Status;
use picture_helper::confine::{filter, Allow};
use picture_helper::inside::{done, fail, pixels, Job};
use picture_helper::size::Plan;

fn main() {
    let job = Job::begin(Allow::Processes);
    let page = job.page.to_string();
    let only = ["-f", &page, "-l", &page];
    let mut text = said(&[&only[..], &["-"]].concat());
    let mut facts = Facts::read(&text, job.page);
    if facts.is_none() {
        // No such page, or no such file: only the whole file's facts tell.
        text = said(&["-"]);
        facts = Facts::read(&text, job.page);
    }
    let Some(facts) = facts else {
        if text.contains("Incorrect password") {
            fail(Status::Locked, "it needs a password");
        }
        fail(Status::Damaged, &text);
    };
    let plan = job.plan(facts.width, facts.height, facts.pages);
    draw(&plan, facts.turned, &only);
    done(plan, (facts.width, facts.height), facts.pages);
}

/// Starts one of Poppler's commands on the file, with the strict filter on.
fn start(program: &str, args: &[&str], out: PipeWriter, errors: Stdio) -> Child {
    let mut command = Command::new(program);
    command.args(args).stdin(Stdio::inherit()).stdout(out).stderr(errors);
    unsafe {
        // The command before this one has read the file to its end.
        libc::lseek(0, 0, libc::SEEK_SET);
        command.pre_exec(|| {
            // Poppler does not notice that nobody reads any more: this signal has to end it.
            libc::signal(libc::SIGPIPE, libc::SIG_DFL);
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
fn said(args: &[&str]) -> String {
    let (mut reader, writer) = pipe();
    let errors = writer.try_clone().map_or(Stdio::null(), Stdio::from);
    let mut child = start("/usr/bin/pdfinfo", args, writer, errors);
    let (mut text, mut some) = (Vec::new(), [0; 1 << 14]);
    while let Ok(n @ 1..) = reader.read(&mut some) {
        text.extend_from_slice(&some[..n]);
        text.drain(..text.len().saturating_sub(1 << 16));
    }
    let _ = child.wait();
    String::from_utf8_lossy(&text).into_owned()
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
fn draw(plan: &Plan, turned: bool, only: &[&str]) {
    let (w, h) = plan.out;
    let corner = ((plan.drawn.0 - w) / 2, (plan.drawn.1 - h) / 2);
    // Poppler takes the size of the page as it is written, and the part of it as it is seen.
    let written = if turned { (plan.drawn.1, plan.drawn.0) } else { plan.drawn };
    let numbers = [written.0, written.1, corner.0, corner.1, w, h].map(|n| n.to_string());
    let [dw, dh, x, y, ow, oh] = numbers.each_ref().map(String::as_str);
    let size = ["-cropbox", "-scale-to-x", dw, "-scale-to-y", dh, "-x", x, "-y", y, "-W", ow, "-H", oh, "-"];
    let (reader, writer) = pipe();
    let mut child = start("/usr/bin/pdftoppm", &[only, &size].concat(), writer, Stdio::inherit());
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

    #[test]
    fn facts_from_what_pdfinfo_says() {
        assert_eq!(Facts::read(SAID, 3), Some(Facts { pages: 12, width: 841.89, height: 595.276, turned: true }));
        assert_eq!(Facts::read(SAID, 40), Some(Facts { pages: 12, width: 0.0, height: 0.0, turned: false }));
        assert_eq!(Facts::read(SAID, 4), None);
        assert_eq!(Facts::read("Syntax Error: no trailer", 1), None);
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
