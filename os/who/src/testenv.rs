//! For the unit tests only: what the machine they run on lets them do.
//!
//! The image's build runs these tests in BuildStream's sandbox, which may
//! have no root, no sysfs, no other users' processes and a root folder on a
//! FUSE file system. A test (or a part of one) that cannot run there says so
//! with `skip`, which prints "skipped: needs ..." and, when
//! `WHO_TEST_SKIPS` names a file, adds a line to it, so that the build can
//! count what ran and fail if too little did (`test-count`). A skip is never
//! a silent pass.

use std::io::Write;

/// Say that `test` (or one of its parts, `part`) did not run, and why.
pub fn skip(test: &str, part: Option<&str>, needs: &str) {
    let line = match part {
        Some(p) => format!("skipped part: {test} ({p}): needs {needs}"),
        None => format!("skipped: {test}: needs {needs}"),
    };
    eprintln!("{line}");
    if let Ok(path) = std::env::var("WHO_TEST_SKIPS") {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{line}");
        }
    }
}

pub fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

/// A folder for temporary files on a local file system (by this process's
/// own mount table), so that paths in it are looked at: the build's own
/// folder may be on FUSE. None if there is no such folder.
pub fn local_temp() -> Option<std::path::PathBuf> {
    let d = crate::sys::Deadline::after(std::time::Duration::from_secs(60));
    let mut mounts = std::collections::HashMap::new();
    crate::sys::each_mount("/proc/self/mountinfo", &d, |m| {
        mounts.insert(m.id, m);
        Ok(true)
    })
    .ok()?;
    let candidates = [std::env::temp_dir(), "/tmp".into(), "/dev/shm".into(), "/var/tmp".into()];
    candidates.into_iter().find(|p| {
        let probe = p.join(format!(".who-probe-{}", std::process::id()));
        let ok = std::fs::create_dir(&probe).is_ok()
            && crate::sys::statx(libc::AT_FDCWD, probe.to_str().unwrap_or(""), 0)
                .ok()
                .and_then(|st| mounts.get(&st.mnt_id).map(|m| crate::sys::local_fs(&m.fstype)))
                .unwrap_or(false);
        let _ = std::fs::remove_dir(&probe);
        ok
    })
}
