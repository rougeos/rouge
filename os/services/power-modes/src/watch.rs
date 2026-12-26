//! The kernel says when a file of its own changes, to whoever waits for it
//! with `poll` (POLLPRI), after having read it. No clock is involved.

use std::fs::File;
use std::io::{Read, Seek};
use std::path::PathBuf;

use tokio::io::Interest;
use tokio::io::unix::AsyncFd;

/// One file of the kernel's, which need not be there.
pub struct Watched {
    path: PathBuf,
    file: Option<AsyncFd<File>>,
}

impl Watched {
    pub fn new(path: PathBuf) -> Watched {
        Watched { path, file: None }
    }

    /// Reads the file, which the kernel wants before it says the next change,
    /// opening it first where needed. One that cannot be read is let go (a
    /// file whose node is gone says so for ever) and tried again at the next
    /// call. An ordinary file cannot be waited for, and is never watched.
    pub fn arm(&mut self) {
        let file = self.file.take().or_else(|| {
            let file = File::open(&self.path).ok()?;
            // Deprecated for a type whose descriptor could change while it
            // is registered; a `File` owns one for as long as it lives. The
            // constructor in its place is `unsafe`.
            #[expect(deprecated)]
            AsyncFd::with_interest(file, Interest::PRIORITY).ok()
        });
        self.file = file.filter(|f| {
            let mut file = f.get_ref();
            file.rewind()
                .and_then(|()| file.read_to_string(&mut String::new()))
                .is_ok()
        });
    }

    /// Returns at the next change; never, where the file is not watched.
    pub async fn changed(&self) {
        if let Some(file) = &self.file
            && let Ok(mut ready) = file.ready(Interest::PRIORITY).await
        {
            ready.clear_ready();
            return;
        }
        std::future::pending().await
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    async fn says_something(watched: &Watched) -> bool {
        tokio::time::timeout(Duration::from_millis(200), watched.changed())
            .await
            .is_ok()
    }

    #[tokio::test]
    async fn a_file_that_cannot_be_read_is_tried_again() {
        let link = std::env::temp_dir().join(format!("rouge-power-modes-watch-{}", std::process::id()));
        let _ = std::fs::remove_file(&link);
        let mut watched = Watched::new(link.clone());
        watched.arm();
        assert!(watched.file.is_none());
        // A file of the kernel's that can be waited for, and is everywhere.
        std::os::unix::fs::symlink("/proc/self/mounts", &link).unwrap();
        watched.arm();
        assert!(watched.file.is_some());
        std::fs::remove_file(&link).unwrap();
    }

    /// By hand, as root, on a kernel with control groups: `cgroup.events` is
    /// a file of the same kind as the platform profile's, and can be changed.
    #[tokio::test]
    #[ignore = "needs root and control groups"]
    async fn each_change_of_a_kernel_file_is_said_once() {
        let group = PathBuf::from("/sys/fs/cgroup/rouge-power-modes-test");
        std::fs::create_dir(&group).unwrap();
        let mut watched = Watched::new(group.join("cgroup.events"));
        watched.arm();
        assert!(!says_something(&watched).await, "nothing changed yet");
        for _ in 0..2 {
            // `populated` goes to 1 and back.
            let mut child = std::process::Command::new("sleep").arg("30").spawn().unwrap();
            std::fs::write(group.join("cgroup.procs"), child.id().to_string()).unwrap();
            assert!(says_something(&watched).await, "a process came in");
            watched.arm();
            assert!(!says_something(&watched).await, "said once");
            child.kill().unwrap();
            child.wait().unwrap();
            assert!(says_something(&watched).await, "the process left");
            watched.arm();
        }
        std::fs::remove_dir(&group).unwrap();
        // The file is gone: said once at most, then let go, with no spin.
        says_something(&watched).await;
        watched.arm();
        assert!(watched.file.is_none());
        assert!(!says_something(&watched).await);
    }
}
