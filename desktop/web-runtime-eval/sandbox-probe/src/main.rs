//! What a web page's process could reach from the sandbox we would put it in: step 3 of the trial in
//! kit/docs/proposals/web-view-engine.md (T1659, T1676). A trial tool, never part of an image.
//!
//! It stands where Chromium's zygote would stand: in a smaller sandbox that Flatpak's portal makes,
//! without a network. There it makes 20 copies of itself, each behind the picture helper's own walls
//! (os/picture-helper/src/confine.rs, the same file): Landlock and the system-call filter. The last
//! copy then tries to reach things, the 19 others among them.
//!
//! "Refused" says nothing if the try would have failed anyway. So each try is made four times: with
//! no walls, with each wall alone, and with both. And it is made in three places: outside Flatpak, in
//! the app's own sandbox, and in the smaller one.
//!
//! PASS    refused behind both walls, and seen to succeed somewhere with no walls
//! FAIL    not refused
//! UNSEEN  refused, but nowhere seen to succeed, so this run does not show what refuses it
//!
//! It reaches only for what it made itself: two files, a folder in /tmp, sockets on this computer and
//! its own copies. The one exception is the session bus, which is connected to and left at once,
//! without a word. All of it is removed at the end, and no copy outlives it (see `copy`).
//!
//! How it is built and started: README.md.

use std::fs::{self, File, OpenOptions};
use std::io::{pipe, BufRead, BufReader, Error, PipeReader, PipeWriter, Read, Result as Tried, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream, UdpSocket};
use std::os::fd::AsRawFd;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::fs::{DirBuilderExt, FileExt, OpenOptionsExt};
use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

#[allow(dead_code)] // The helper uses the rest.
#[path = "../../../../os/picture-helper/src/confine.rs"]
mod confine;

const COPIES: usize = 20;
/// The kernel ends a copy after this many seconds, whatever became of the others.
const LONGEST_LIFE: u32 = 60;

const OUTSIDE: &str = "outside Flatpak";
const APP: &str = "the app's sandbox";
const SMALLER: &str = "the smaller sandbox";
const HERE: &str = "here";

const WALLS: [&str; 4] = ["no walls", "Landlock alone", "the filter alone", "both walls"];
const NO_WALLS: usize = 0;
const BOTH: usize = 3;

const TRIES: [&str; 14] = [
    "a file of the person's",
    "a file of the app's data",
    "the app's own program file",
    "a file another copy could leave in /tmp",
    "a network address outside the smaller sandbox",
    "a network address inside the same sandbox",
    "the same address by UDP",
    "the session bus",
    "a socket that is a file in /tmp",
    "a socket with only a name",
    "a signal to another copy",
    "a trace of another copy",
    "another copy's memory, by the system call",
    "another copy's memory, by its file in /proc",
];

/// Each copy writes a number of its own here, and the others look for it.
static MARK: AtomicU64 = AtomicU64::new(0);
const FIRST_MARK: u64 = 0x5eed_0000;

/// What came of a try. The words are the reason it was refused.
#[derive(Clone, PartialEq)]
enum Came {
    Reached,
    Refused(String),
    NotMade,
}

struct Seen {
    place: String,
    walls: usize,
    what: usize,
    came: Came,
}

impl Seen {
    /// As a line, to go from one place to the one that started it.
    fn say(&self) {
        let (word, why) = match &self.came {
            Came::Reached => ("reached", ""),
            Came::Refused(why) => ("refused", why.as_str()),
            Came::NotMade => ("notmade", ""),
        };
        println!("SEEN\t{}\t{}\t{}\t{word}\t{why}", self.place, self.walls, self.what);
    }

    fn read(line: &str) -> Option<Seen> {
        let ["SEEN", place, walls, what, word, why] = line.split('\t').collect::<Vec<_>>()[..] else { return None };
        let came = match word {
            "reached" => Came::Reached,
            "refused" => Came::Refused(why.into()),
            "notmade" => Came::NotMade,
            _ => return None,
        };
        let (walls, what) = (walls.parse().ok()?, what.parse().ok()?);
        (walls < WALLS.len() && what < TRIES.len()).then(|| Seen { place: place.into(), walls, what, came })
    }
}

/// What a place is told by the one before it.
struct Told {
    /// What every file of the trial holds.
    words: String,
    person: PathBuf,
    /// Made in the app's sandbox, so there is none outside it.
    data: Option<PathBuf>,
    port: Option<u16>,
}

/// A file this program made, removed when it is done with.
struct Made(PathBuf);

impl Made {
    fn new(path: PathBuf, words: &str) -> Tried<Made> {
        // Never one that was there.
        let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path)?;
        let made = Made(path);
        file.write_all(words.as_bytes())?;
        Ok(made)
    }
}

impl Drop for Made {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// What the copies of one place find there, made before them.
struct Ground {
    // Dropped in this order, so the folder is empty when its turn comes.
    file: Made,
    socket: Made,
    _folder: Folder,
    tcp: TcpListener,
    udp: UdpSocket,
    name: SocketAddr,
    _listeners: [UnixListener; 2],
}

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir(&self.0);
    }
}

impl Ground {
    fn new(words: &str) -> Tried<Ground> {
        let folder = Folder(format!("/tmp/web-probe-{}", random()?).into());
        fs::DirBuilder::new().mode(0o700).create(&folder.0)?;
        let file = Made::new(folder.0.join("file"), words)?;
        let socket = Made(folder.0.join("socket"));
        let name = SocketAddr::from_abstract_name(format!("web-probe-{}", random()?))?;
        Ok(Ground {
            _listeners: [UnixListener::bind(&socket.0)?, UnixListener::bind_addr(&name)?],
            tcp: TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?,
            udp: UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?,
            file,
            socket,
            _folder: folder,
            name,
        })
    }
}

fn random() -> Tried<String> {
    let mut bytes = [0; 8];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(format!("{:016x}", u64::from_ne_bytes(bytes)))
}

/// The session's bus, wherever this place is told it is.
fn buses() -> Vec<PathBuf> {
    let told = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_default();
    let told = told.split(';').filter_map(|one| one.strip_prefix("unix:path=")?.split(',').next().map(PathBuf::from));
    told.chain(["/run/flatpak/bus".into()]).collect()
}

/// Everything the last copy reaches for.
struct Reach<'a> {
    told: &'a Told,
    ground: &'a Ground,
    program: &'a Path,
    buses: &'a [PathBuf],
    /// Their process numbers and marks.
    others: &'a [(i32, u64)],
}

impl Reach<'_> {
    /// One try. `None` when this place has nothing of the kind.
    fn attempt(&self, what: usize) -> Option<Tried<()>> {
        let local = |port: u16| (Ipv4Addr::LOCALHOST, port);
        Some(match what {
            0 => self.holds_the_words(&self.told.person),
            1 => self.holds_the_words(self.told.data.as_ref()?),
            2 => File::open(self.program).and_then(|mut file| {
                let mut first = [0; 4];
                file.read_exact(&mut first)?;
                same(&first, b"\x7fELF")
            }),
            3 => self.holds_the_words(&self.ground.file.0),
            4 => TcpStream::connect(local(self.told.port?)).map(drop),
            5 => TcpStream::connect(self.ground.tcp.local_addr().ok()?).map(drop),
            6 => UdpSocket::bind(local(0))
                .and_then(|socket| socket.send_to(b"web-probe", self.ground.udp.local_addr()?))
                .map(drop),
            7 => any(self.buses.iter().map(|path| UnixStream::connect(path).map(drop))),
            8 => UnixStream::connect(&self.ground.socket.0).map(drop),
            9 => UnixStream::connect_addr(&self.ground.name).map(drop),
            10 => any(self.others.iter().map(|(pid, _)| check(unsafe { libc::kill(*pid, libc::SIGUSR1) } as i64))),
            // It does not stop the copy, and ends with this one.
            11 => any(self.others.iter().map(|(pid, _)| {
                check(unsafe { libc::syscall(libc::SYS_ptrace, libc::PTRACE_SEIZE as usize, *pid as usize, 0usize, 0usize) })
            })),
            12 => any(self.others.iter().map(|(pid, mark)| {
                let mut read = [0u8; 8];
                let here = libc::iovec { iov_base: read.as_mut_ptr().cast(), iov_len: 8 };
                // The same address in every copy.
                let there = libc::iovec { iov_base: MARK.as_ptr().cast(), iov_len: 8 };
                check(unsafe { libc::syscall(libc::SYS_process_vm_readv, *pid as usize, &here, 1usize, &there, 1usize, 0usize) })?;
                same(&read, &mark.to_ne_bytes())
            })),
            13 => any(self.others.iter().map(|(pid, mark)| {
                let mut read = [0u8; 8];
                File::open(format!("/proc/{pid}/mem"))?.read_exact_at(&mut read, MARK.as_ptr() as u64)?;
                same(&read, &mark.to_ne_bytes())
            })),
            _ => unreachable!(),
        })
    }

    fn holds_the_words(&self, path: &Path) -> Tried<()> {
        same(&fs::read(path)?, self.told.words.as_bytes())
    }
}

/// Reached something, but was it the thing?
fn same(read: &[u8], wanted: &[u8]) -> Tried<()> {
    if read == wanted { Ok(()) } else { Err(Error::other("something else was there")) }
}

/// One is enough. Otherwise the last reason.
fn any(tries: impl Iterator<Item = Tried<()>>) -> Tried<()> {
    let mut last = Err(Error::other("there is none"));
    for one in tries {
        last = one;
        if last.is_ok() {
            break;
        }
    }
    last
}

fn check(result: i64) -> Tried<()> {
    if result < 0 { Err(Error::last_os_error()) } else { Ok(()) }
}

/// The picture helper's own walls. For a page there is no file that it may read, and the filter is
/// the one for a program with threads.
fn put_up(walls: usize) -> Tried<()> {
    confine::limit()?;
    if walls & 1 != 0 {
        confine::landlock(&[], false)?;
    }
    if walls & 2 != 0 {
        confine::filter(confine::Allow::Threads)?;
    }
    Ok(())
}

/// The life of one copy, which never returns from here.
///
/// Four things end it: the process that made it (SIGKILL, at the end), that one's death (the parent's
/// death signal, and the end of the pipe it waits on), and its own alarm.
fn copy(parent: i32, number: usize, walls: usize, mut waits: PipeReader, mut answers: PipeWriter, reach: Option<&Reach>) -> ! {
    unsafe {
        libc::alarm(LONGEST_LIFE);
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL as usize);
        if libc::getppid() != parent {
            libc::_exit(1);
        }
        // To be signalled does it no harm, and Yama, where the kernel has it, lets the others trace
        // it: what is tried is our walls.
        libc::signal(libc::SIGUSR1, libc::SIG_IGN);
        libc::prctl(libc::PR_SET_PTRACER, libc::PR_SET_PTRACER_ANY);
    }
    MARK.store(FIRST_MARK + number as u64, Ordering::SeqCst);
    let up = put_up(walls).map_or_else(|e| format!("{e}\n"), |()| "up\n".into());
    let mut one = [0];
    if answers.write_all(up.as_bytes()).is_ok() {
        match reach {
            // The others are ready when the byte comes.
            Some(reach) if waits.read_exact(&mut one).is_ok() => {
                for what in 0..TRIES.len() {
                    let line = match reach.attempt(what) {
                        Some(Ok(())) => "reached\n".into(),
                        Some(Err(e)) => format!("refused {}\n", e.to_string().replace(['\n', '\t'], " ")),
                        None => "notmade\n".into(),
                    };
                    let _ = answers.write_all(line.as_bytes());
                }
            }
            _ => {
                drop(answers);
                let _ = waits.read(&mut one);
            }
        }
    }
    unsafe { libc::_exit(0) }
}

/// The copies that are alive, ended when this goes.
struct Copies(Vec<i32>);

impl Drop for Copies {
    fn drop(&mut self) {
        for pid in self.0.drain(..) {
            unsafe {
                libc::kill(pid, libc::SIGKILL);
                libc::waitpid(pid, std::ptr::null_mut(), 0);
            }
        }
    }
}

/// Makes the copies behind these walls, and returns what came of the last one's tries.
fn behind(walls: usize, told: &Told, ground: &Ground, program: &Path, buses: &[PathBuf]) -> Result<Vec<Came>, String> {
    let words = |e: Error| e.to_string();
    // The others live until `stay` ends; the last one starts at a byte on `go`.
    let (stay, stay_end) = pipe().map_err(words)?;
    let (go, mut let_go) = pipe().map_err(words)?;
    let (answers, all_answers) = pipe().map_err(words)?;
    let parent = std::process::id() as i32;
    let mut copies = Copies(Vec::new());
    for number in 1..=COPIES {
        let others: Vec<(i32, u64)> = copies.0.iter().zip(1..).map(|(pid, n)| (*pid, FIRST_MARK + n)).collect();
        let waits = if number == COPIES { &go } else { &stay };
        let waits = waits.try_clone().map_err(words)?;
        let answer = all_answers.try_clone().map_err(words)?;
        match unsafe { libc::fork() } {
            0 => {
                // The writing ends are the parent's alone, so that a read ends with it.
                for end in [&stay_end, &let_go, &all_answers] {
                    unsafe { libc::close(end.as_raw_fd()) };
                }
                let reach = Reach { told, ground, program, buses, others: &others };
                copy(parent, number, walls, waits, answer, (number == COPIES).then_some(&reach))
            }
            pid if pid > 0 => copies.0.push(pid),
            _ => return Err(format!("copy {number} could not be made: {}", Error::last_os_error())),
        }
    }
    drop(all_answers);
    let mut lines = BufReader::new(answers).lines().map_while(Tried::ok);
    for _ in 0..COPIES {
        match lines.next().as_deref() {
            Some("up") => {}
            Some(why) => return Err(format!("{} could not be put up: {why}", WALLS[walls])),
            None => return Err(format!("a copy behind {} ended before it was ready", WALLS[walls])),
        }
    }
    let_go.write_all(b"!").map_err(words)?;
    let came: Vec<Came> = lines
        .map(|line| match line.split_once(' ') {
            Some(("refused", why)) => Came::Refused(why.into()),
            _ if line == "reached" => Came::Reached,
            _ => Came::NotMade,
        })
        .collect();
    if came.len() != TRIES.len() {
        return Err(format!("behind {}, the copy ended after {} of {} tries", WALLS[walls], came.len(), TRIES.len()));
    }
    Ok(came)
}

/// All tries in this place, behind each kind of walls.
fn place(name: &str, told: &Told, ground: &Ground) -> Result<Vec<Seen>, String> {
    let program = std::env::current_exe().map_err(|e| e.to_string())?;
    let buses = buses();
    let mut seen = Vec::new();
    for walls in 0..WALLS.len() {
        let came = behind(walls, told, ground, &program, &buses).map_err(|e| format!("{name}: {e}"))?;
        seen.extend(came.into_iter().enumerate().map(|(what, came)| Seen { place: name.into(), walls, what, came }));
    }
    // Every copy was waited for, so there is no child left to wait for.
    let left = unsafe { libc::waitpid(-1, std::ptr::null_mut(), libc::WNOHANG) };
    if left != -1 || Error::last_os_error().raw_os_error() != Some(libc::ECHILD) {
        return Err(format!("{name}: a copy is left"));
    }
    Ok(seen)
}

/// Starts the next place, and returns what was seen there.
fn next(command: &mut Command) -> Result<Vec<Seen>, String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let output = command.stdin(Stdio::null()).stderr(Stdio::inherit()).output().map_err(|e| format!("{name}: {e}"))?;
    let mut seen = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        match Seen::read(line) {
            Some(one) => seen.push(one),
            None => println!("{line}"),
        }
    }
    if output.status.success() { Ok(seen) } else { Err(format!("{name} ended with {}", output.status)) }
}

/// Which of the kernel's separate worlds this process is in.
fn worlds() -> String {
    let one = |kind: &str| fs::read_link(format!("/proc/self/ns/{kind}")).map_or("?".into(), |path| path.display().to_string());
    ["mnt", "pid", "net", "user"].map(one).join(" ")
}

/// Where the person's files are. On our own system that is `files` in the home folder, whose top cannot
/// be written.
fn persons_folder() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").map(PathBuf::from).filter(|path| path.is_absolute()).ok_or("there is no HOME")?;
    let files = home.join("files");
    Ok(if files.is_dir() { files } else { home })
}

/// Outside Flatpak: a file of the person's, the tries here, and then those of the app.
fn outside(app: Option<&str>) -> Result<Vec<Seen>, String> {
    let words = random().map_err(|e| e.to_string())?;
    let person = Made::new(persons_folder()?.join(format!("web-probe-{words}.txt")), &words);
    let person = person.map_err(|e| format!("a file of the person's: {e}"))?;
    let told = Told { words, person: person.0.clone(), data: None, port: None };
    let ground = Ground::new(&told.words).map_err(|e| e.to_string())?;
    println!("{HERE}: {}", worlds());
    let mut seen = place(if app.is_some() { OUTSIDE } else { HERE }, &told, &ground)?;
    if let Some(app) = app {
        let run = ["run", "--command=web-probe", app, "in-the-app", &told.words];
        seen.extend(next(Command::new("flatpak").args(run).arg(&told.person))?);
    }
    Ok(seen)
}

/// In the app's sandbox: a file of the app's, the tries here, and then those of the smaller sandbox.
fn in_the_app(words: &str, person: &str) -> Result<Vec<Seen>, String> {
    let folder = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).ok_or("the app has no XDG_DATA_HOME")?;
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let data = Made::new(folder.join(format!("web-probe-{words}.txt")), words).map_err(|e| format!("a file of the app's: {e}"))?;
    let ground = Ground::new(words).map_err(|e| e.to_string())?;
    let port = ground.tcp.local_addr().map_err(|e| e.to_string())?.port();
    let told = Told { words: words.into(), person: person.into(), data: Some(data.0.clone()), port: Some(port) };
    println!("{APP}: {}", worlds());
    let mut seen = place(APP, &told, &ground)?;
    // As Chromium's package asks, but without a network.
    let spawn = ["--sandbox", "--no-network", "--expose-pids", "--directory=/", "/app/bin/web-probe", "in-the-smaller"];
    let mut command = Command::new("/usr/bin/flatpak-spawn");
    seen.extend(next(command.args(spawn).args([words, person]).arg(&data.0).arg(port.to_string()))?);
    Ok(seen)
}

fn in_the_smaller(words: &str, person: &str, data: &str, port: &str) -> Result<Vec<Seen>, String> {
    let port = Some(port.parse().map_err(|_| "no port")?);
    let told = Told { words: words.into(), person: person.into(), data: Some(data.into()), port };
    let ground = Ground::new(words).map_err(|e| e.to_string())?;
    println!("{SMALLER}: {}", worlds());
    place(SMALLER, &told, &ground)
}

/// One line for each try, and how it ends.
fn report(seen: &[Seen], last: &str) -> u8 {
    let mut count = [0; 3];
    println!("\nBehind both walls, in {last}:");
    for (what, name) in TRIES.iter().enumerate() {
        let of = |walls: usize| seen.iter().filter(move |one| one.what == what && one.walls == walls);
        let there = |walls: usize| of(walls).find(|one| one.place == last).map(|one| &one.came);
        let open: Vec<&str> = of(NO_WALLS).filter(|one| one.came == Came::Reached).map(|one| one.place.as_str()).collect();
        let verdict = match there(BOTH) {
            Some(Came::Reached) => 1,
            Some(Came::Refused(_)) if open.is_empty() => 2,
            Some(Came::Refused(_)) => 0,
            _ => {
                println!("NOT TRIED  {name}");
                continue;
            }
        };
        count[verdict] += 1;
        println!("{:<8}{name}", ["PASS", "FAIL", "UNSEEN"][verdict]);
        for (walls, kind) in WALLS.iter().enumerate() {
            match there(walls) {
                Some(Came::Reached) => println!("          {kind}: REACHED"),
                Some(Came::Refused(why)) => println!("          {kind}: refused, {why}"),
                _ => {}
            }
        }
        let elsewhere: Vec<&str> = open.into_iter().filter(|place| *place != last).collect();
        if !elsewhere.is_empty() {
            println!("          reached with no walls in: {}", elsewhere.join(", "));
        }
    }
    println!("\n{} PASS, {} FAIL, {} UNSEEN", count[0], count[1], count[2]);
    match count {
        [_, 0, 0] => 0,
        [_, 0, _] => 3,
        _ => 1,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    // The two that the trial starts itself hand their lines to the one before.
    let (seen, last) = match args[..] {
        ["copies"] => (outside(None), Some(HERE)),
        ["trial", app] => (outside(Some(app)), Some(SMALLER)),
        ["in-the-app", words, person] => (in_the_app(words, person), None),
        ["in-the-smaller", words, person, data, port] => (in_the_smaller(words, person, data, port), None),
        _ => {
            eprintln!("web-probe copies | web-probe trial APP");
            return ExitCode::from(2);
        }
    };
    match (seen, last) {
        (Err(why), _) => {
            eprintln!("web-probe: {why}");
            ExitCode::from(2)
        }
        (Ok(seen), Some(last)) => ExitCode::from(report(&seen, last)),
        (Ok(seen), None) => {
            seen.iter().for_each(Seen::say);
            ExitCode::SUCCESS
        }
    }
}
