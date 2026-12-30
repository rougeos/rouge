// SPDX-License-Identifier: GPL-3.0-only
//! Asks the small program for a second person's folder on a volume that is open, and for its end
//! (os/disk-views/README.md), and to have what is written to a volume written out every few
//! seconds. It is told numbers, looks for itself whether that can be, and says no if not. The
//! calls for a folder wait for their answer: these are for a thread of their own.

use std::collections::BTreeSet;
use std::ffi::CString;
use std::io::{Read, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::time::Duration;

use tokio::sync::oneshot;

use crate::base::Fault;
use crate::device::Device;

pub const SOCKET: &str = "/run/rouge-disk-views/views";
/// It makes one at once. (With the end of one, the volume's last can be written out, for as long
/// as that takes.)
const TO_MAKE: Duration = Duration::from_secs(20);

/// What the name of a view's folder says: `/run/media/bob/0123abcd-41-p1-v7`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub person: String,
    pub seq: u64,
    pub place: u32,
    pub number: u64,
}

impl View {
    /// None: that is no view's.
    pub fn of(folder: &str) -> Option<View> {
        let (person, name) = folder.strip_prefix("/run/media/")?.split_once('/')?;
        let (_, name) = name.split_once('-')?;
        let (seq, name) = name.split_once("-p")?;
        let (place, number) = name.split_once("-v")?;
        Some(View { person: person.to_owned(), seq: seq.parse().ok()?, place: place.parse().ok()?, number: number.parse().ok()? })
    }

    pub fn make(&self) -> Result<(), Fault> {
        let person = number_of(&self.person).ok_or_else(|| Fault::Refused("no such person".into()))?;
        self.ask("make", Some(person), SOCKET, Some(TO_MAKE))
    }

    /// Also if there is no such person any more: the number is one view's alone.
    pub fn take_away(&self) -> Result<(), Fault> {
        self.ask("take-away", None, SOCKET, None)
    }

    fn ask(&self, what: &str, person: Option<u32>, socket: &str, limit: Option<Duration>) -> Result<(), Fault> {
        let person = person.map(|p| format!("{p} ")).unwrap_or_default();
        let line = format!("{what} {} {} {person}{}\n", self.seq, self.place, self.number);
        // Until all of that is on its way, it does nothing.
        let mut call = UnixStream::connect(socket).map_err(|e| Fault::Refused(format!("not reached: {e}")))?;
        call.set_read_timeout(limit).map_err(|e| Fault::Refused(e.to_string()))?;
        let sent = call.write_all(line.as_bytes()).and_then(|()| call.shutdown(Shutdown::Write));
        let mut answer = String::new();
        let end = sent.and_then(|()| call.take(64).read_to_string(&mut answer));
        match (answer.strip_suffix('\n'), end) {
            (Some("done"), _) => Ok(()),
            (Some("busy"), _) => Err(Fault::Busy),
            (Some(no), _) if no.starts_with("refused ") => Err(Fault::Refused(no.to_owned())),
            // Then it is not there. At its end nobody knows.
            (Some("failed"), _) if what == "make" => Err(Fault::Refused("failed".into())),
            (Some("failed"), _) => Err(Fault::Lost("failed".into())),
            (_, Err(e)) => Err(Fault::Lost(e.to_string())),
            _ => Err(Fault::Lost("no answer".into())),
        }
    }
}

/// The call for the writing out lasts as long as that goes on: the program does round after
/// round until this end says that it has said everything (`stop`), and answers then. Before each
/// round it says `round` and waits: `round(true)` puts on record that one is under way, and only
/// then is it told to begin. `round(false)`: it has ended well. So what is `Lost` is a round
/// that was begun and did not end so, and nothing else was done. Nothing here waits in the way
/// of anything else, however long the disk takes.
pub async fn keep_written(socket: &str, seq: u64, place: u32, mut stop: oneshot::Receiver<()>, round: impl Fn(bool)) -> Result<(), Fault> {
    let not = |e: std::io::Error| Fault::Refused(format!("not reached: {e}"));
    let call = tokio::net::UnixStream::connect(socket).await.map_err(not)?.into_std().map_err(not)?;
    let end = call.try_clone().map_err(not)?;
    let call = tokio::net::UnixStream::from_std(call).map_err(not)?;
    send(&call, format!("write-out {seq} {place}\n").as_bytes()).await.map_err(not)?;
    let (mut said, mut part) = (Vec::new(), [0; 64]);
    let (mut is_stopped, mut is_under_way) = (false, false);
    // The last line: what it says besides `begun`, `round` and `ok`. Or nothing, if the call
    // ended without one.
    let last = 'call: loop {
        while let Some(at) = said.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = said.drain(..=at).collect();
            match &line[..at] {
                b"begun" => {}
                // Not once it was told that everything is said: it could not be answered.
                b"round" if !is_stopped => {
                    round(true);
                    is_under_way = send(&call, b"\n").await.is_ok();
                }
                b"round" => {}
                b"ok" => {
                    is_under_way = false;
                    round(false);
                }
                _ => break 'call line,
            }
        }
        if said.len() > 64 {
            break said;
        }
        tokio::select! {
            ready = call.readable() => match ready.and_then(|()| call.try_read(&mut part)) {
                Ok(0) => break said,
                Ok(n) => said.extend_from_slice(&part[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(_) => break said,
            },
            _ = &mut stop, if !is_stopped => {
                is_stopped = true;
                let _ = end.shutdown(Shutdown::Write);
            }
        }
    };
    let text = || String::from_utf8_lossy(&last).trim_end().to_owned();
    match &last[..] {
        _ if is_under_way => Err(Fault::Lost(format!("a round of the writing out failed, or its end is not known: {}", text()))),
        b"done\n" => Ok(()),
        _ => Err(Fault::Refused(format!("nothing is being written out: {}", text()))),
    }
}

async fn send(call: &tokio::net::UnixStream, mut bytes: &[u8]) -> std::io::Result<()> {
    while !bytes.is_empty() {
        call.writable().await?;
        match call.try_write(bytes) {
            Ok(n) => bytes = &bytes[n..],
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// Has the views of disks that are not there any more taken away. The kernel keeps them, and
/// nobody can write to them. False: one is left, or it cannot be told. One of a disk that the
/// kernel has still counts too, once udisks (`listed`) has it no more: it is about to go.
pub async fn clear(device: &Device, listed: &BTreeSet<u64>, take_away: impl AsyncFn(View) -> Result<(), Fault>) -> bool {
    let Ok(mounts) = device.mounts() else { return false };
    let mut is_over = true;
    for view in mounts.iter().filter_map(|m| View::of(&m.folder)) {
        is_over &= match device.has(view.seq) {
            Some(false) => take_away(view).await.is_ok(),
            Some(true) => listed.contains(&view.seq),
            None => false,
        };
    }
    is_over
}

/// The user's number, from the name of the account.
fn number_of(name: &str) -> Option<u32> {
    let name = CString::new(name).ok()?;
    // SAFETY: a record of plain numbers and pointers, for which zeros are allowed.
    let mut of: libc::passwd = unsafe { std::mem::zeroed() };
    let (mut text, mut found) = (vec![0; 16384], std::ptr::null_mut());
    // SAFETY: each pointer is to something of ours that outlives the call, with its length.
    let end = unsafe { libc::getpwnam_r(name.as_ptr(), &mut of, text.as_mut_ptr(), text.len(), &mut found) };
    (end == 0 && !found.is_null()).then_some(of.pw_uid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    #[test]
    fn what_a_folder_says() {
        let of = |folder: &str| View::of(folder).map(|v| (v.person, v.seq, v.place, v.number));
        assert_eq!(of("/run/media/bob/0123abcd-41-p1-v7"), Some(("bob".into(), 41, 1, 7)));
        assert_eq!(of("/run/media/ann.lee-x/0123abcd-41-p0-v18446744073709551615"), Some(("ann.lee-x".into(), 41, 0, u64::MAX)));
        for other in ["/run/media/bob/0123abcd-41-p1-7", "/run/media/bob/0123abcd-41-v7", "/run/media/bob/x-p1-v7", "/run/media/0123abcd-41-p1-v7", "/mnt/bob/0123abcd-41-p1-v7", "/run/media/bob/0123abcd-41-p1-v7/x", "/run/media/bob/0123abcd-41-p1-v"] {
            assert_eq!(of(other), None, "{other}");
        }
    }

    /// As the kernel has it: a disk with this number, or none, and these folders.
    #[test]
    fn views_of_a_disk_that_has_gone() {
        let root = std::env::temp_dir().join(format!("rouge-disks-clear-{}", std::process::id()));
        let clear = |seq: Option<&str>, folders: &[&str], listed: &[u64], is_taken: bool| {
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(root.join("block/sda")).unwrap();
            if let Some(seq) = seq {
                std::fs::write(root.join("block/sda/diskseq"), format!("{seq}\n")).unwrap();
            }
            let lines: String = folders.iter().map(|f| format!("512 35 8:1 / /run/media/{f} rw - vfat /dev/sda1 rw\n")).collect();
            std::fs::write(root.join("mounts"), lines).unwrap();
            let device = Device { sys: root.clone(), udev: root.clone(), mounts: root.join("mounts") };
            let (asked, listed) = (std::cell::RefCell::new(Vec::new()), listed.iter().copied().collect());
            let ask = async |view: View| {
                asked.borrow_mut().push(view.person);
                if is_taken { Ok(()) } else { Err(Fault::Busy) }
            };
            let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
            let is_over = runtime.block_on(super::clear(&device, &listed, ask));
            (is_over, asked.into_inner().join(" "))
        };
        const ALL: &[&str] = &["ann/0123abcd-41-p1-417", "bob/0123abcd-41-p1-v7", "eve/0123abcd-41-p1-v8"];
        // What udisks made is its own.
        assert_eq!(clear(None, ALL, &[], true), (true, "bob eve".into()));
        assert_eq!(clear(Some("42"), ALL, &[42], true), (true, "bob eve".into()), "another card is in the reader");
        assert_eq!(clear(None, ALL, &[], false), (false, "bob eve".into()), "somebody holds them");
        // udisks has told that it went, and the kernel is not that far yet.
        assert_eq!(clear(Some("41"), ALL, &[], true), (false, String::new()));
        assert_eq!(clear(Some("41"), ALL, &[41], true), (true, String::new()), "it is there");
        assert_eq!(clear(Some("?"), ALL, &[], true), (false, String::new()), "it cannot be told");
        assert_eq!(clear(Some("?"), &ALL[..1], &[], true), (true, String::new()), "there is no view");
        let nothing = Device { sys: root.clone(), udev: root.clone(), mounts: root.join("none") };
        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
        assert!(!runtime.block_on(super::clear(&nothing, &BTreeSet::new(), async |_| Ok(()))), "no list");
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// What the program says and hears, step by step.
    enum Says {
        Text(&'static [u8]),
        /// The word to begin a round, which it waits for.
        Go,
        /// Until the service says that it has said everything.
        End,
    }

    fn both(last: &[Says]) -> Vec<Says> {
        let copy = |step: &Says| match step {
            Says::Text(text) => Says::Text(text),
            Says::Go => Says::Go,
            Says::End => Says::End,
        };
        [Says::Text(b"begun\nround\n"), Says::Go].into_iter().chain(last.iter().map(copy)).collect()
    }

    #[test]
    fn the_writing_out_lasts_until_it_is_told_to_end() {
        use Says::*;
        let socket = std::env::temp_dir().join(format!("rouge-disks-written-{}", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).unwrap();
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        // The end of the call, and what was put on record on the way.
        let call = |steps: &[Says], is_stopped: bool| {
            std::thread::scope(|s| {
                let program = s.spawn(|| {
                    let mut call = listener.accept().unwrap().0;
                    let mut line = [0; 15];
                    call.read_exact(&mut line).unwrap();
                    assert_eq!(&line, b"write-out 41 1\n");
                    for step in steps {
                        match step {
                            Text(text) => call.write_all(text).unwrap(),
                            Go => {
                                let mut go = [0];
                                call.read_exact(&mut go).unwrap();
                                assert_eq!(go, *b"\n");
                            }
                            End => {
                                let mut more = Vec::new();
                                call.read_to_end(&mut more).unwrap();
                                assert_eq!(more, b"", "it says that it has said everything, and nothing else");
                            }
                        }
                    }
                });
                let record = std::cell::RefCell::new(Vec::new());
                let end = runtime.block_on(async {
                    let (stop, stopped) = oneshot::channel();
                    let stopper = async {
                        tokio::time::sleep(Duration::from_millis(if is_stopped { 100 } else { 5000 })).await;
                        let _ = stop.send(());
                    };
                    let asked = keep_written(socket.to_str().unwrap(), 41, 1, stopped, |is_on| record.borrow_mut().push(is_on));
                    let (mut asked, mut stopper) = (std::pin::pin!(asked), std::pin::pin!(stopper));
                    tokio::select! {
                        end = &mut asked => end,
                        () = &mut stopper => asked.await,
                    }
                });
                program.join().unwrap();
                (end, record.into_inner())
            })
        };
        let (end, record) = call(&[Text(b"begun\nround\n"), Go, Text(b"ok\n"), Text(b"round\n"), Go, Text(b"ok\n"), End, Text(b"done\n")], true);
        assert_eq!((end, record), (Ok(()), vec![true, false, true, false]));
        // Told to end in the middle of a round: it is waited for.
        let (end, record) = call(&[Text(b"begun\nround\n"), Go, End, Text(b"ok\ndone\n")], true);
        assert_eq!((end, record), (Ok(()), vec![true, false]));
        // A round that did not end well.
        for last in [&[Text(b"failed\n")][..], &[], &[Text(b"done\n")]] {
            let (end, record) = call(&both(last), false);
            assert!(matches!(end, Err(Fault::Lost(_))), "{end:?}");
            assert_eq!(record, [true]);
        }
        // No round was begun, or the last one had ended: nothing can have been lost.
        for said in [&b""[..], b"begun\n", b"begun\nrefused closed\n", b"begun\nfailed\n"] {
            let (end, record) = call(&[Text(said)], false);
            assert!(matches!(end, Err(Fault::Refused(_))), "{said:?}: {end:?}");
            assert_eq!(record, [false; 0]);
        }
        let (end, _) = call(&[Text(b"begun\nround\n"), Go, Text(b"ok\nrefused closed\n")], false);
        assert!(matches!(end, Err(Fault::Refused(_))), "{end:?}");
        std::fs::remove_file(&socket).unwrap();
    }

    #[test]
    fn what_is_asked_and_what_the_answer_means() {
        let socket = std::env::temp_dir().join(format!("rouge-disks-views-{}", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let at = socket.to_str().unwrap();
        let root = View { person: "root".into(), seq: 41, place: 1, number: 7 };
        assert!(matches!(root.ask("make", Some(0), at, None), Err(Fault::Refused(_))), "nobody is there");
        let listener = UnixListener::bind(&socket).unwrap();
        let ask = |what: &str, answer: &'static [u8]| {
            std::thread::scope(|s| {
                let asked = s.spawn(|| {
                    let (mut call, mut line) = (listener.accept().unwrap().0, String::new());
                    call.read_to_string(&mut line).unwrap();
                    call.write_all(answer).unwrap();
                    line
                });
                let person = (what == "make").then_some(1002);
                let end = root.ask(what, person, at, Some(Duration::from_secs(5)));
                assert_eq!(asked.join().unwrap(), if person.is_some() { "make 41 1 1002 7\n" } else { "take-away 41 1 7\n" });
                end
            })
        };
        assert!(ask("make", b"done\n").is_ok());
        assert!(matches!(ask("take-away", b"busy\n"), Err(Fault::Busy)));
        assert!(matches!(ask("make", b"refused behind\n"), Err(Fault::Refused(why)) if why == "refused behind"));
        assert!(matches!(ask("make", b"failed\n"), Err(Fault::Refused(_))));
        assert!(matches!(ask("take-away", b"failed\n"), Err(Fault::Lost(why)) if why == "failed"));
        for (what, answer) in [("make", &b""[..]), ("make", b"done"), ("make", b"done\nmore"), ("make", b"yes\n"), ("make", b"\xff\n")] {
            assert!(matches!(ask(what, answer), Err(Fault::Lost(_))), "{what} {answer:?}");
        }
        // One that never answers (the kernel lets the call in all the same).
        let began = std::time::Instant::now();
        assert!(matches!(root.ask("make", Some(1002), at, Some(Duration::from_secs(1))), Err(Fault::Lost(_))));
        assert!((1.0..4.0).contains(&began.elapsed().as_secs_f32()), "{:?}", began.elapsed());
        std::fs::remove_file(&socket).unwrap();
        let nobody = View { person: "no-such-person".into(), ..root };
        assert!(matches!(nobody.make(), Err(Fault::Refused(why)) if why == "no such person"));
        // (The end is asked for all the same, of a socket that is not there.)
        assert!(matches!(nobody.take_away(), Err(Fault::Refused(why)) if why.starts_with("not reached")));
    }
}
