//! rouge-apps-names: the name and the developer that a source's catalogue
//! gives an app, whose id is in the environment (ID): arguments are open to
//! every account of the machine. The catalogue (appstream.xml.gz) comes on the
//! standard input, one line of JSON goes out:
//! `{"name": …, "developer": …}`, null for what it does not say.
//!
//! Strangers wrote the catalogue, and rouge-apps runs outside any sandbox
//! as the person (D203): so it is read here, in a process that can only read
//! its input, write its output and take a bounded amount of memory. The
//! service trusts nothing of the answer.

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use std::io::{BufRead, BufReader, Read, Write};

/// The most it unpacks: Flathub's catalogue is some 60 MB unpacked.
const UNPACKED_MAX: u64 = 1 << 30;
const MEMORY_MAX: u64 = 256 << 20;
const TIME_MAX: u64 = 20;

#[derive(Debug, Default, PartialEq, Eq)]
struct Found {
    name: Option<String>,
    developer: Option<String>,
}

/// One `<component>` as far as it matters here.
#[derive(Default)]
struct Component {
    is_wanted: bool,
    found: Found,
}

/// Its fields that are read: which one an element inside a component is.
#[derive(Clone, Copy, PartialEq)]
enum Field {
    Id,
    Bundle,
    Name,
    Developer,
}

fn field(path: &[Vec<u8>], element: &BytesStart) -> Option<Field> {
    let path: Vec<&[u8]> = path.iter().map(Vec::as_slice).collect();
    let has = |key: &str, value: Option<&[u8]>| {
        element.attributes().flatten().any(|a| a.key.as_ref() == key.as_bytes() && value.is_none_or(|v| a.value.as_ref() == v))
    };
    // A translated text says its language.
    let is_plain = !has("xml:lang", None);
    match path.as_slice() {
        [b"id"] => Some(Field::Id),
        [b"bundle"] if has("type", Some(b"flatpak")) => Some(Field::Bundle),
        [b"name"] if is_plain => Some(Field::Name),
        // The newer form, and the older one.
        [b"developer", b"name"] | [b"developer_name"] if is_plain => Some(Field::Developer),
        _ => None,
    }
}

fn find(catalogue: impl BufRead, id: &str) -> Result<Found, quick_xml::Error> {
    let mut xml = Reader::from_reader(catalogue);
    let (mut buffer, mut path) = (Vec::new(), Vec::<Vec<u8>>::new());
    let mut component: Option<Component> = None;
    let (mut at, mut text) = (None, String::new());
    loop {
        buffer.clear();
        match xml.read_event_into(&mut buffer)? {
            Event::Start(e) if component.is_none() => {
                if e.local_name().as_ref() == b"component" {
                    component = Some(Component::default());
                    path.clear();
                }
            }
            Event::Start(e) => {
                path.push(e.name().as_ref().to_vec());
                at = field(&path, &e);
                text.clear();
            }
            Event::Text(e) if at.is_some() => text.push_str(&e.decode()?),
            Event::CData(e) if at.is_some() => text.push_str(&e.decode()?),
            Event::GeneralRef(e) if at.is_some() => {
                if let Some(c) = e.resolve_char_ref()? {
                    text.push(c);
                } else if let Some(s) = quick_xml::escape::resolve_predefined_entity(&e.decode()?) {
                    text.push_str(s);
                }
            }
            Event::End(_) => {
                let Some(c) = component.as_mut() else { continue };
                let value = text.trim();
                match at.take() {
                    // Older catalogues end the id with the menu entry's name.
                    Some(Field::Id) => c.is_wanted |= value == id || value.strip_suffix(".desktop") == Some(id),
                    Some(Field::Bundle) => c.is_wanted |= value.strip_prefix("app/").and_then(|v| v.strip_prefix(id)).is_some_and(|v| v.starts_with('/')),
                    Some(Field::Name) if !value.is_empty() => c.found.name = Some(value.into()),
                    Some(Field::Developer) if !value.is_empty() => c.found.developer = Some(value.into()),
                    _ => {}
                }
                if path.pop().is_none() {
                    // The end of the component itself.
                    if c.is_wanted {
                        return Ok(std::mem::take(&mut c.found));
                    }
                    component = None;
                }
            }
            Event::Eof => return Ok(Found::default()),
            _ => {}
        }
    }
}

/// From here on: read and write what is open, take memory, end. Anything
/// else ends the process.
fn lock_in() -> std::io::Result<()> {
    use libc::*;
    #[cfg(target_arch = "x86_64")]
    const ARCH: u32 = 0xc000_003e;
    #[cfg(target_arch = "aarch64")]
    const ARCH: u32 = 0xc000_00b7;
    const ALLOWED: &[c_long] = &[
        SYS_read,
        SYS_write,
        SYS_mmap,
        SYS_munmap,
        SYS_mremap,
        SYS_mprotect,
        SYS_madvise,
        SYS_brk,
        SYS_futex,
        SYS_getrandom,
        SYS_rt_sigprocmask,
        SYS_rt_sigreturn,
        SYS_sigaltstack,
        SYS_exit,
        SYS_exit_group,
    ];
    let step = |code: u32, k: u32, jt: u8, jf: u8| sock_filter { code: code as u16, jt, jf, k };
    let (load, equal, answer) = (BPF_LD | BPF_W | BPF_ABS, BPF_JMP | BPF_JEQ | BPF_K, BPF_RET | BPF_K);
    // struct seccomp_data: the call's number at 0, the machine's kind at 4.
    // Another kind's calls have other numbers; x86-64's x32 calls have the
    // same kind and none of the numbers below.
    let mut program = vec![step(load, 4, 0, 0), step(equal, ARCH, 1, 0), step(answer, SECCOMP_RET_KILL_PROCESS, 0, 0), step(load, 0, 0, 0)];
    for call in ALLOWED {
        program.push(step(equal, *call as u32, 0, 1));
        program.push(step(answer, SECCOMP_RET_ALLOW, 0, 0));
    }
    program.push(step(answer, SECCOMP_RET_KILL_PROCESS, 0, 0));
    let filter = sock_fprog { len: program.len() as u16, filter: program.as_mut_ptr() };
    let ok = |r: c_long| if r == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) };
    let bound = |max| rlimit { rlim_cur: max, rlim_max: max };
    // SAFETY: plain calls on this process alone; the filter and its program
    // live through the call that reads them.
    unsafe {
        ok(syscall(SYS_close_range, 3 as c_uint, c_uint::MAX, 0 as c_uint))?;
        ok(setrlimit(RLIMIT_AS, &bound(MEMORY_MAX)).into())?;
        ok(setrlimit(RLIMIT_CPU, &bound(TIME_MAX)).into())?;
        ok(prctl(PR_SET_NO_NEW_PRIVS, 1 as c_ulong, 0 as c_ulong, 0 as c_ulong, 0 as c_ulong).into())?;
        ok(syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER, 0 as c_uint, &filter))
    }
}

fn main() -> std::process::ExitCode {
    let Ok(id) = std::env::var("ID") else { return 2.into() };
    // Without its limits it reads nothing.
    if lock_in().is_err() {
        return 3.into();
    }
    let unpacked = flate2::read::MultiGzDecoder::new(std::io::stdin().lock()).take(UNPACKED_MAX);
    let Ok(found) = find(BufReader::with_capacity(64 << 10, unpacked), &id) else { return 4.into() };
    let line = serde_json::json!({ "name": found.name, "developer": found.developer }).to_string();
    match std::io::stdout().write_all(line.as_bytes()) {
        Ok(()) => 0.into(),
        Err(_) => 5.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CATALOGUE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<components version="0.8" origin="flatpak">
  <component type="desktop-application">
    <id>org.example.First</id>
    <name>First</name>
    <developer_name>One &amp; Co</developer_name>
    <bundle type="flatpak" runtime="r">app/org.example.First/x86_64/stable</bundle>
  </component>
  <component type="desktop-application">
    <id>org.example.Second.desktop</id>
    <name xml:lang="fr">Deuxième</name>
    <name>Second &#233; &lt;b&gt;</name>
    <developer id="x"><name xml:lang="fr">Non</name><name>Two</name></developer>
    <releases><release><description><p>text<name>Not this</name></p></description></release></releases>
  </component>
  <component><id>other</id><name>By its bundle</name><bundle type="flatpak">app/org.example.Third/x86_64/stable</bundle></component>
  <component><id>org.example.Bare</id><name/><empty/></component>
</components>"#;

    fn of(id: &str) -> (Option<String>, Option<String>) {
        let f = find(CATALOGUE.as_bytes(), id).unwrap();
        (f.name, f.developer)
    }

    #[test]
    fn a_name_and_a_developer() {
        let some = |s: &str| Some(s.to_string());
        assert_eq!(of("org.example.First"), (some("First"), some("One & Co")));
        assert_eq!(of("org.example.Second"), (some("Second é <b>"), some("Two")));
        assert_eq!(of("org.example.Third"), (some("By its bundle"), None));
        assert_eq!(of("org.example.Bare"), (None, None));
        for none in ["org.example.Thir", "org.example", "org.example.Fourth"] {
            assert_eq!(of(none), (None, None), "{none}");
        }
    }

    #[test]
    fn what_is_no_catalogue_is_an_error_or_nothing() {
        assert_eq!(find(&b""[..], "org.example.First").unwrap(), Found::default());
        assert!(find(&b"<components><component><id>org.example.First</name>"[..], "org.example.First").is_err());
        // No entity is ever looked up.
        let bomb = br#"<!DOCTYPE x [<!ENTITY a "aaaa"><!ENTITY b "&a;&a;">]><c><component><id>org.example.X</id><name>&b;!</name></component></c>"#;
        assert_eq!(find(&bomb[..], "org.example.X").unwrap().name.as_deref(), Some("!"));
    }
}
