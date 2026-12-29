//! The document portal: what an app has through it is a file in the portal's own view, and only the
//! portal says where that file is.

use std::collections::HashMap;
use std::os::unix::ffi::OsStringExt;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;
use zbus::proxy::{Builder, CacheProperties, MethodFlags};

/// The document that a path in the portal's view is of: `.../doc/ID/name`, or the host's
/// `.../doc/by-app/APP/ID/name`.
pub fn id(path: &Path) -> Option<String> {
    let mut parts = path.components().skip_while(|part| part.as_os_str() != "doc").skip(1).map(Component::as_os_str);
    let mut id = parts.next()?;
    if id == "by-app" {
        id = parts.nth(1)?;
    }
    id.to_str().map(str::to_string)
}

/// Where each document is, or None if the portal did not say in time. On a thread of its own, so that
/// a caller inside a runtime is not ended by ours.
pub fn list(within: Duration) -> Option<HashMap<String, PathBuf>> {
    std::thread::scope(|scope| scope.spawn(|| ask(within)).join().ok().flatten())
}

fn ask(within: Duration) -> Option<HashMap<String, PathBuf>> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().ok()?;
    let answer = runtime.block_on(async {
        tokio::time::timeout(within, async {
            let bus = zbus::Connection::session().await?;
            let portal: zbus::Proxy = Builder::new(&bus)
                .destination("org.freedesktop.portal.Documents")?
                .path("/org/freedesktop/portal/documents")?
                .interface("org.freedesktop.portal.Documents")?
                .cache_properties(CacheProperties::No)
                .build()
                .await?;
            // A portal that does not run has given nothing, and is not started for this.
            portal.call_with_flags::<_, _, HashMap<String, Vec<u8>>>("List", MethodFlags::NoAutoStart.into(), &"").await
        })
        .await
    });
    let files = answer.ok()?.ok()??;
    Some(files.into_iter().map(|(id, mut path)| {
        path.pop_if(|b| *b == 0);
        (id, std::ffi::OsString::from_vec(path).into())
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_document_of_a_path() {
        assert_eq!(id(Path::new("/run/user/1000/doc/ab12/letter.txt")).as_deref(), Some("ab12"));
        assert_eq!(id(Path::new("/run/user/1000/doc/by-app/a.b/ab12/letter.txt")).as_deref(), Some("ab12"));
        assert_eq!(id(Path::new("/run/user/1000/doc")), None);
        assert_eq!(id(Path::new("/home/x/letter.txt")), None);
    }
}
