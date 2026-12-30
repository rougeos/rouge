//! Is a sandboxed caller one of the image's own apps? For a service that
//! answers one such app (os/docs/service.md, "An app of ours, by its id").
//!
//! The image's app of a name is an app with that id which runs the image's
//! build of it. The id says which app: it comes from the caller's scope, the
//! image names it in a file of its own, and it is one kept for the image's apps,
//! so that Flatpak starts what has it from the image and from nowhere else
//! (T527). The mounts say the same of this one caller, so that the answer does
//! not rest on that alone: what is mounted at and under `/app` and `/usr` in its
//! sandbox is out of the image's installation, which is signed with the image. Whatever cannot
//! be read says no.
//!
//! This is not enough any more once our apps are updated from a source of their
//! own (T2312): which build the caller runs, and who signed it, has to be read
//! then.

use crate::session::{Peer, Real};
use crate::{Kind, Sandbox, MOUNTS_MAX};
use std::io::Read;
use std::os::fd::AsFd;
use std::path::Path;

/// Where the image lists the ids kept for its own apps.
pub const RESERVED_IDS: &str = "/usr/share/rouge/flatpak/reserved-ids";
const HEADER: &str = "rouge-reserved-ids 1";
/// The image's own app installation, which Flatpak starts the image's apps from.
pub const IMAGE_APPS: &str = "/usr/share/rouge/flatpak/core";

/// Whether `kind` is the app that `named` (its `header`, then that one id)
/// names, with an id that `reserved` keeps, running its build in the
/// installation at `core`. `mounts`: the caller's mount list and our own
/// ([`mounts_of`]), asked for a sandboxed app with that id alone.
pub fn is_image_app(kind: &Kind, named: &Path, header: &str, reserved: &Path, core: &Path, mounts: &dyn Fn() -> Option<(String, String)>) -> bool {
    let Kind::User { sandbox: Sandbox::Flatpak { app_id } } = kind else { return false };
    read_list(named, header).is_some_and(|names| names == [app_id.as_str()])
        && reserved_ids(reserved).is_some_and(|names| is_under(app_id, &names))
        && core.to_str().zip(mounts()).is_some_and(|(core, (theirs, ours))| runs_the_image(&theirs, &ours, core, app_id))
}

/// The names of the list of the ids kept. None: it cannot be read.
pub fn reserved_ids(list: &Path) -> Option<Vec<String>> {
    read_list(list, HEADER)
}

/// A name stands for itself and for every name under it.
pub fn is_under(id: &str, names: &[String]) -> bool {
    names.iter().any(|n| id.strip_prefix(n.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with('.')))
}

/// The names of a list of the image's, one a line after its header. None for one
/// that is not there or has a fault.
pub fn read_list(list: &Path, header: &str) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(list).ok()?;
    let mut lines = text.lines();
    if lines.next() != Some(header) {
        return None;
    }
    let names: Vec<String> = lines.filter(|l| !l.is_empty() && !l.starts_with('#')).map(String::from).collect();
    let is_name = |n: &String| n.contains('.') && n.split('.').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')));
    (!names.is_empty() && names.iter().all(is_name)).then_some(names)
}

/// The mount list of the process that connected, and our own. None when either
/// cannot be read, or that process is not there any more.
pub fn mounts_of(sock: &impl AsFd) -> Option<(String, String)> {
    let read = |path: String| {
        let mut list = String::new();
        std::fs::File::open(path).ok()?.take(MOUNTS_MAX as u64 + 1).read_to_string(&mut list).ok()?;
        (list.len() <= MOUNTS_MAX).then_some(list)
    };
    // The process by the kernel's own descriptor of it, and asked for again
    // after the reading, so that the number is not another's by then.
    let peer = Real::of(sock);
    let pid = peer.pid()?;
    let theirs = read(format!("/proc/{pid}/mountinfo"))?;
    let ours = read("/proc/self/mountinfo".into())?;
    (peer.pid() == Some(pid)).then_some((theirs, ours))
}

/// The filesystem and the folder in it that each line mounts, where, and the
/// filesystem's kind. The kernel's escapes are left as they are: both sides
/// have them.
fn lines_of(list: &str) -> impl Iterator<Item = (&str, &str, &str, &str)> {
    list.lines().filter_map(line_of)
}

fn line_of(line: &str) -> Option<(&str, &str, &str, &str)> {
    let (mount, filesystem) = line.split_once(" - ")?;
    let mut fields = mount.split(' ').skip(2);
    Some((fields.next()?, fields.next()?, fields.next()?, filesystem.split(' ').next()?))
}

/// Whether `path` is `folder` or in it.
fn is_within(path: &str, folder: &str) -> bool {
    folder == "/" || path.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Where a path of ours is, as a filesystem and a folder in it: by the mount
/// that holds it, the deepest, and of those the last. A deeper one that a later
/// mount above it hides is still taken: the lists are not followed as a tree,
/// and only root mounts over the system's own folders.
fn located<'a>(ours: &'a str, path: &str) -> Option<(&'a str, String)> {
    let (device, root, at, _) = lines_of(ours).filter(|m| is_within(path, m.2)).max_by_key(|m| m.2.len())?;
    // Nothing within when the path is a mount of its own.
    let folder = format!("{}/{}", root.trim_end_matches('/'), path[at.trim_end_matches('/').len()..].trim_start_matches('/'));
    Some((device, folder.trim_end_matches('/').into()))
}

/// Whether everything mounted at and under `/app` and `/usr` is the files of
/// this app, of a runtime or of an extension in the installation at `core`, or
/// one of the two things that Flatpak itself puts there (seen in a sandbox of
/// the image):
///
/// - the computer's own time zones, at `/usr/share/zoneinfo`;
/// - an empty folder in memory where the graphics drivers' extensions go, each
///   of which is looked at like any other.
fn runs_the_image(theirs: &str, ours: &str, core: &str, id: &str) -> bool {
    const ZONES: &str = "/usr/share/zoneinfo";
    let drivers = format!("/usr/lib/{}-linux-gnu/GL", std::env::consts::ARCH);
    // A line that cannot be read may be the one that says no.
    if theirs.lines().chain(ours.lines()).any(|line| line_of(line).is_none()) {
        return false;
    }
    let Some((device, folder)) = located(ours, core) else { return false };
    let zones = located(ours, ZONES);
    let (app, runtimes) = (format!("{folder}/app/{id}/"), format!("{folder}/runtime/"));
    let of = |root: &str, under: &str| root.strip_prefix(under).is_some_and(|rest| rest.ends_with("/files"));
    let is_there = |point| lines_of(theirs).any(|m| m.2 == point);
    is_there("/app")
        && is_there("/usr")
        && lines_of(theirs).filter(|m| is_within(m.2, "/app") || is_within(m.2, "/usr")).all(|(its, root, at, kind)| match at {
            "/app" => its == device && of(root, &app),
            ZONES => zones.as_ref().is_some_and(|(device, folder)| its == *device && root == folder),
            _ if at == drivers && kind == "tmpfs" => root == "/",
            _ => its == device && of(root, &runtimes),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_app_that_the_image_names_and_keeps() {
        let dir = std::env::temp_dir().join(format!("rouge-peer-image-app-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (named, reserved) = (dir.join("named"), dir.join("reserved-ids"));
        let core = Path::new("/usr/share/core");
        let of = |id: &str| Some((sandbox(&format!("/usr/share/core/app/{id}/a/b/c/files"), "/usr/share/core/runtime/r/a/1/c/files"), OURS.to_owned()));
        let is = |id: &str| is_image_app(&Kind::User { sandbox: Sandbox::Flatpak { app_id: id.into() } }, &named, "rouge-x 1", &reserved, core, &|| of(id));
        let name = |text: &str| std::fs::write(&named, text).unwrap();
        let keep = |text: &str| std::fs::write(&reserved, text).unwrap();
        const APP: &str = "com.rougeos.Terminal";

        assert!(!is(APP), "neither file");
        name("rouge-x 1\n# x\ncom.rougeos.Terminal\n");
        assert!(!is(APP), "no list");
        keep("rouge-reserved-ids 1\ncom.rougeos\n");
        assert!(is(APP));
        for id in ["com.rougeos.Store", "com.rougeos.Terminal.Extra", "com.rougeos.terminal", "org.example.Terminal", ""] {
            assert!(!is(id), "{id}");
        }
        for kind in [Kind::Root, Kind::User { sandbox: Sandbox::None }, Kind::System { unit: "x.service".into() }] {
            assert!(!is_image_app(&kind, &named, "rouge-x 1", &reserved, core, &|| of(APP)), "{kind:?}");
        }
        // Its name, and not the image's build of it.
        let kind = Kind::User { sandbox: Sandbox::Flatpak { app_id: APP.into() } };
        let elsewhere = sandbox("/home/u/build/files", "/usr/share/core/runtime/r/a/1/c/files");
        for mounts in [None, Some((elsewhere, OURS.to_owned()))] {
            assert!(!is_image_app(&kind, &named, "rouge-x 1", &reserved, core, &|| mounts.clone()), "{mounts:?}");
        }
        for text in ["rouge-reserved-ids 1\norg.example\n", "rouge-reserved-ids 1\ncom.rougeos\nx y\n", ""] {
            keep(text);
            assert!(!is(APP), "{text:?}");
        }
        keep("rouge-reserved-ids 1\ncom.rougeos\n");
        for text in ["", "com.rougeos.Terminal\n", "rouge-x 2\ncom.rougeos.Terminal\n", "rouge-x 1\n", "rouge-x 1\ncom.rougeos.Terminal\ncom.rougeos.Files\n"] {
            name(text);
            assert!(!is(APP), "{text:?}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Our own list: /usr is a mount of its own, of the folder /os/usr.
    const OURS: &str = "20 1 0:30 / / rw - btrfs d rw\n21 20 0:40 /os/usr /usr ro shared:1 - overlay o ro\n";

    /// A sandbox's list with these at /app and /usr, of the filesystem of ours.
    fn sandbox(app: &str, usr: &str) -> String {
        format!("50 1 0:50 / / rw - tmpfs t rw\n51 50 0:40 /os{usr} /usr ro - overlay o ro\n52 50 0:40 /os{app} /app ro - overlay o ro\n")
    }

    // The image's app is the one that runs the image's build: not one that only has its
    // name. Each of these is a sandbox in a scope with that name.
    #[test]
    fn software_runs_the_images_build() {
        const CORE: &str = "/usr/share/core";
        const APP: &str = "/usr/share/core/app/com.rougeos.Store/x86_64/stable/abc/files";
        const USR: &str = "/usr/share/core/runtime/org.a.Platform/x86_64/1/abc/files";
        let is = |theirs: &str| runs_the_image(theirs, OURS, CORE, "com.rougeos.Store");
        assert!(is(&sandbox(APP, USR)));
        // The person's copy, a developer's folder, another app of the image,
        // another runtime folder, and a folder beside the files.
        for (app, usr) in [
            ("/home/u/config/flatpak/app/com.rougeos.Store/x86_64/stable/abc/files", USR),
            ("/home/u/build/files", USR),
            ("/usr/share/core/app/com.rougeos.Files/x86_64/stable/abc/files", USR),
            (APP, "/var/lib/flatpak/runtime/org.a.Platform/x86_64/1/abc/files"),
            ("/usr/share/core/app/com.rougeos.Store/x86_64/stable/abc/export", USR),
        ] {
            assert!(!is(&sandbox(app, usr)), "{app} {usr}");
        }
        // Another filesystem with the same folders.
        assert!(!is(&sandbox(APP, USR).replace("0:40", "0:41")));
        // Something mounted over it, and nothing there at all.
        assert!(!is(&format!("{}53 52 0:60 / /app rw - tmpfs t rw\n", sandbox(APP, USR))));
        assert!(!is("50 1 0:50 / / rw - tmpfs t rw\n"));
        // The installation is a mount of its own.
        let ours = format!("{OURS}22 21 0:40 /os{CORE} {CORE} ro - overlay o ro\n");
        assert!(runs_the_image(&sandbox(APP, USR), &ours, CORE, "com.rougeos.Store"));
        // From the top of its filesystem, or from a folder of it.
        let sandbox_of = |root: &str| {
            let at = |path: &str| path.replace(CORE, root);
            format!("50 1 0:50 / / rw - tmpfs t rw\n51 50 0:40 {} /usr ro - erofs d ro\n52 50 0:40 {} /app ro - erofs d ro\n", at(USR), at(APP))
        };
        for (root, within) in [("/", ""), ("/os/core", "/os/core")] {
            let ours = format!("20 1 0:40 {root} {CORE} ro - erofs d ro\n");
            assert!(runs_the_image(&sandbox_of(within), &ours, CORE, "com.rougeos.Store"), "{root}");
        }
        // A line that cannot be read, in either list.
        assert!(!runs_the_image(&format!("{}x\n", sandbox(APP, USR)), OURS, CORE, "com.rougeos.Store"));
        assert!(!runs_the_image(&sandbox(APP, USR), &format!("x\n{OURS}"), CORE, "com.rougeos.Store"));
        // As a sandbox of the image has it: the framework and the other
        // extensions, Flatpak's folder for the drivers, the time zones.
        let extension = |point: &str, from: &str| format!("60 52 0:40 /os{CORE}/runtime/{from}/a/b/c/files {point} ro - overlay o ro\n");
        let gl = format!("/usr/lib/{}-linux-gnu/GL", std::env::consts::ARCH);
        let true_list = format!(
            "{}{}{}{}61 51 0:70 / {gl} rw - tmpfs t rw\n62 51 0:40 /os/usr/share/zoneinfo /usr/share/zoneinfo ro - overlay o ro\n",
            sandbox(APP, USR),
            extension("/app/lib/kit", "com.rougeos.Platform.Kit"),
            extension(&format!("{gl}/default"), "org.a.Platform.GL.default"),
            extension("/usr/share/runtime/locale", "org.a.Platform.Locale"),
        );
        assert!(is(&true_list));
        // Anything else at or under the two.
        for other in [
            "63 52 0:40 /os/home/u/build /app/lib/kit ro - overlay o ro",
            "63 52 0:60 / /app/bin rw - tmpfs t rw",
            "63 51 0:40 /os/usr/share/other /usr/share/zoneinfo ro - overlay o ro",
            "63 51 0:40 /os/home/u/zones /usr/lib/zones ro - overlay o ro",
        ] {
            assert!(!is(&format!("{true_list}{other}\n")), "{other}");
        }
        assert!(!is(&true_list.replace("rw - tmpfs t rw\n62", "rw - btrfs d rw\n62")), "the drivers' folder is in memory");
        // As on a computer: the service's own list and Software's sandbox.
        let core = "/usr/share/rouge/flatpak/core";
        let real = |at: &str, from: &str| format!("1526 1522 0:41 {core}/{from}/x86_64/b/c/files {at} ro,nosuid,nodev,relatime master:1 - overlay composefs:x ro,verity=require\n");
        let gl = format!("/usr/lib/{}-linux-gnu/GL", std::env::consts::ARCH);
        let software = [
            real("/usr", "runtime/org.freedesktop.Platform"),
            real("/app", "app/com.rougeos.Store"),
            real("/app/lib/kit", "runtime/com.rougeos.Platform.Kit"),
            format!("1529 1525 0:150 / {gl} rw,nosuid,nodev,relatime - tmpfs tmpfs rw,mode=755\n"),
            real(&format!("{gl}/default"), "runtime/org.freedesktop.Platform.GL.default"),
            real("/usr/share/runtime/locale", "runtime/org.freedesktop.Platform.Locale"),
            "1574 1525 0:41 /usr/share/zoneinfo /usr/share/zoneinfo ro,relatime master:1 - overlay composefs:x ro\n".into(),
        ]
        .concat();
        let service = "1662 252 0:41 / / ro,nosuid,relatime shared:411 master:1 - overlay composefs:x ro,verity=require\n";
        assert!(runs_the_image(&software, service, core, "com.rougeos.Store"));
        // A mount that a later one above it hides is still taken for ours, and
        // refuses, until something is mounted there again (a test's stand-in).
        let hidden = format!("{service}2090 1662 0:30 /empty {core} rw - tmpfs t rw\n2092 1662 0:30 /share /usr/share/rouge/flatpak ro - tmpfs t rw\n");
        let standin = sandbox_of("/share/core").replace("0:40", "0:30");
        assert!(!runs_the_image(&standin, &hidden, core, "com.rougeos.Store"));
        let again = format!("{hidden}2093 2092 0:30 /share/core {core} ro - tmpfs t rw\n");
        assert!(runs_the_image(&standin, &again, core, "com.rougeos.Store"));
        // The root itself holds it.
        let ours = "20 1 0:40 /os / rw - btrfs d rw\n";
        assert!(runs_the_image(&sandbox(APP, USR), ours, CORE, "com.rougeos.Store"));
    }
}
