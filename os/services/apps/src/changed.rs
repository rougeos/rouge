//! Marks by which a reader that kept what `List` said of the sources, also
//! over a restart or a new image, tells without the network whether a source
//! is still the one that supplied it and its catalogue still the same
//! (os/docs/apps-service.md). Compared, never read.
//!
//! They are SHA-256 of what is there, so that they stay as they are for as
//! long as that does, whatever is built of this program. Read by our own
//! code, as what is open is (open.rs): the service looks while someone
//! watches.

use crate::flatpak::{self, KeyFile};
use crate::lock;
use crate::open::note;
use crate::sources::Source;
use crate::wire::Or;
use rouge_peer::state;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

/// The bytes of the account's configuration and of a source's keys.
const CONFIG_MAX: u64 = 256 << 10;
pub const KEYS_MAX: u64 = 1 << 20;

/// What tells one source of the account from another, and its catalogue.
pub struct Seen {
    /// Why the catalogue is missing or old (refresh.rs), by the one reading
    /// that the mark of all is made of.
    pub fetch: Option<String>,
    /// Not turned off or removed in this account.
    pub is_on: bool,
    /// Missing when the account does not have the source.
    pub mark: Or<String>,
    /// Missing when there is no catalogue that says which it is.
    pub catalogue: Or<There>,
}

/// The catalogue that is there, by one reading of the link to it.
#[derive(Clone)]
pub struct There {
    pub mark: String,
    /// The name of its folder, beside the link.
    pub folder: OsString,
    /// The mark of the source that supplied it, as noted at the fetch. Missing
    /// when this service did not fetch it.
    pub from: Or<String>,
}

pub struct Look {
    /// As `known`, in its order.
    pub sources: Vec<Seen>,
    /// Over all of them: another one means that `List` says something else of
    /// its sources.
    pub all: Or<String>,
}

/// One digest of texts, each of which is told from its neighbours.
fn digest(parts: &[&[u8]]) -> String {
    let mut all = Vec::new();
    for part in parts {
        all.extend((part.len() as u64).to_le_bytes());
        all.extend(*part);
    }
    flatpak::sha256(&all)[..32].into()
}

/// An address without what may be private in it: who signs in, and what is
/// asked after `?` or `#`.
fn public(url: &str) -> String {
    let url = url.split(['?', '#']).next().unwrap_or_default();
    let Some((scheme, rest)) = url.split_once("://") else { return url.into() };
    let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    format!("{scheme}://{}{path}", host.rsplit('@').next().unwrap_or_default())
}

fn source(repo: &Path, config: &KeyFile, known: &Source) -> Or<(Seen, String)> {
    let name = &known.name;
    let group = format!("remote \"{name}\"");
    let get = |key: &str| config.value(&group, key).unwrap_or_default();
    let url = get("url");
    if url.is_empty() {
        return Ok((Seen { fetch: None, is_on: false, mark: Err("not-known"), catalogue: Err("not-known") }, String::new()));
    }
    // The keys of the account's own. Those of the image are no part of it: a
    // new image may bring other ones for the same source. Until the account
    // has these, at the next sign-in, it cannot be told which source it is.
    let keys = note(&repo.join(format!("{name}.trustedkeys.gpg")), KEYS_MAX)?;
    let of_image = known.kept.as_ref().filter(|k| k.keys.is_some());
    let is_told = of_image.is_none_or(|k| k.has(keys.as_deref()));
    let keys = if of_image.is_some() { Vec::new() } else { keys.unwrap_or_default() };
    let mark = digest(&[
        name.as_bytes(),
        public(&url).as_bytes(),
        get("collection-id").as_bytes(),
        get("gpg-verify").as_bytes(),
        get("gpg-verify-summary").as_bytes(),
        get("gpgkeypath").as_bytes(),
        &keys,
    ]);
    let catalogue = there(&repo.with_file_name("appstream").join(name).join(flatpak::arch()).join("active"));
    let is_on = !matches!(get("xa.disable").trim(), "true" | "1");
    Ok((Seen { fetch: None, is_on, mark: if is_told { Ok(mark) } else { Err("not-known") }, catalogue }, get("xa.default-branch")))
}

/// Flatpak's own word for the catalogue that is there: where `active` leads,
/// a folder with the commit's name. Flatpak puts such a folder in place whole
/// and never changes it, so its path is of one catalogue. A link that leads
/// anywhere else than to a folder beside it says nothing.
fn there(active: &Path) -> Or<There> {
    let to = std::fs::read_link(active).map_err(|_| "not-known")?.into_os_string();
    let is_name = !to.as_encoded_bytes().contains(&b'/') && to != "." && to != "..";
    let folder = active.with_file_name(&to);
    if !is_name || !std::fs::symlink_metadata(folder).is_ok_and(|m| m.is_dir()) {
        return Err("not-known");
    }
    Ok(There { mark: digest(&[to.as_encoded_bytes()]), folder: to, from: Err("not-known") })
}

/// Which source supplied which catalogue: by the source's name, in the
/// service's own state folder.
const NOTES: &str = "catalogues";
const NOTES_MAX: usize = 16 << 10;
/// Held while the notes are read and written again, and how long it is waited
/// for. Each refresh is by itself: without it, two that end together would
/// each write what it had read, and one's note would be lost.
const NOTES_LOCK: &str = "catalogues.lock";
const NOTES_WAIT: Duration = Duration::from_secs(10);

#[derive(Debug, Serialize, Deserialize)]
struct Note {
    source: String,
    catalogue: String,
}

/// The notes of the fetches. One that cannot be read is no note at all.
fn notes(state: &Path) -> BTreeMap<String, Note> {
    // No folder: a process that fetches nothing and is asked nothing.
    if state.as_os_str().is_empty() {
        return BTreeMap::new();
    }
    let read = state::load(state, NOTES, NOTES_MAX).map_err(|e| e.to_string());
    let notes = read.and_then(|bytes| bytes.map_or(Ok(BTreeMap::new()), |b| serde_json::from_slice(&b).map_err(|e| e.to_string())));
    notes.unwrap_or_else(|e| {
        rouge_peer::log!("rouge-apps: which source supplied each catalogue cannot be read: {e}");
        BTreeMap::new()
    })
}

/// Whether the catalogue that is there is this source's.
pub fn is_its(seen: &Seen) -> bool {
    seen.catalogue.as_ref().is_ok_and(|there| there.from.as_ref().is_ok_and(|from| Ok(from) == seen.mark.as_ref()))
}

/// Notes that a fetch of `known` worked, which began when the source had the
/// mark `before`. Nothing is noted if it has another one now: who supplied
/// the catalogue cannot be told then.
pub fn fetched(account: &Path, state: &Path, known: &Source, before: Or<String>) {
    let Some(seen) = look(account, state, std::slice::from_ref(known)).sources.pop() else { return };
    let (Ok(before), Ok(source), Ok(there)) = (before, seen.mark, seen.catalogue) else { return };
    if before != source || state.as_os_str().is_empty() {
        return;
    }
    let _held = match lock::take(&state.join(NOTES_LOCK), true, NOTES_WAIT) {
        Ok(held) => held,
        Err(e) => return rouge_peer::log!("rouge-apps: which source supplied the catalogue of {} is not noted: {e}", known.name),
    };
    let mut all = notes(state);
    all.insert(known.name.clone(), Note { source, catalogue: there.mark });
    let saved = serde_json::to_vec(&all).map_err(|e| e.to_string()).and_then(|b| state::save(state, NOTES, &b, NOTES_MAX).map_err(|e| e.to_string()));
    if let Err(e) = saved {
        rouge_peer::log!("rouge-apps: which source supplied the catalogue of {} is not noted: {e}", known.name);
    }
}

/// What is there of the sources that the image names, in the account.
pub fn look(account: &Path, state: &Path, known: &[Source]) -> Look {
    let repo = account.join("repo");
    let config = note(&repo.join("config"), CONFIG_MAX).and_then(|bytes| KeyFile::read(&bytes.unwrap_or_default()).map_err(|_| "not-known"));
    let notes = notes(state);
    let fetches = crate::refresh::words(state);
    let mut parts = Vec::new();
    let (mut sources, mut is_known) = (Vec::new(), config.is_ok());
    for k in known {
        match config.as_ref().map_err(|why| *why).and_then(|config| source(&repo, config, k)) {
            Ok((mut seen, branch)) => {
                seen.fetch = fetches.get(&k.name).cloned();
                if let Ok(there) = &mut seen.catalogue {
                    // A note of another catalogue says nothing of this one.
                    there.from = notes.get(&k.name).filter(|n| n.catalogue == there.mark).map(|n| n.source.clone()).ok_or("not-known");
                }
                let or_none = |m: &Or<String>| m.clone().unwrap_or_default();
                parts.extend([k.name.clone(), k.title.clone(), branch, seen.is_on.to_string(), or_none(&seen.mark), seen.catalogue.as_ref().map(|c| c.mark.clone()).unwrap_or_default()]);
                parts.push(seen.catalogue.as_ref().ok().and_then(|c| c.from.clone().ok()).unwrap_or_default());
                // Only while there is one, so that a mark that was kept stays.
                parts.extend(seen.fetch.clone());
                sources.push(seen);
            }
            Err(why) => {
                is_known = false;
                sources.push(Seen { fetch: fetches.get(&k.name).cloned(), is_on: false, mark: Err(why), catalogue: Err(why) });
            }
        }
    }
    let all = if is_known { Ok(digest(&parts.iter().map(|p| p.as_bytes()).collect::<Vec<_>>())) } else { Err("not-known") };
    Look { sources, all }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Kept by readers over restarts and new images: what it is made of does
    // not change in silence.
    #[test]
    fn a_digest_is_of_its_texts_alone() {
        assert_eq!(digest(&[b"a", b"bc"]), "9a8acca1b6c6c0befd3fbc756aed625d");
        assert_ne!(digest(&[b"a", b"bc"]), digest(&[b"ab", b"c"]));
    }

    #[test]
    fn fetches_that_end_together_each_keep_their_note() {
        let root = std::env::temp_dir().join(format!("rouge-apps-notes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (account, state) = (root.join("account"), root.join("state"));
        std::fs::create_dir_all(account.join("repo")).unwrap();
        std::fs::create_dir_all(&state).unwrap();
        let one = |n| Source { name: format!("s{n}"), title: String::new(), is_ours: false, is_confirmed: false, is_apps_only: false, kept: None };
        let known: Vec<Source> = (0..8).map(one).collect();
        let mut config = String::new();
        for k in &known {
            config += &format!("[remote \"{0}\"]\nurl=https://example.org/{0}\n", k.name);
            let dir = account.join("appstream").join(&k.name).join(flatpak::arch());
            std::fs::create_dir_all(dir.join("c1")).unwrap();
            std::os::unix::fs::symlink("c1", dir.join("active")).unwrap();
        }
        std::fs::write(account.join("repo/config"), config).unwrap();
        for _ in 0..50 {
            let _ = std::fs::remove_file(state.join(NOTES));
            std::thread::scope(|all| {
                for k in &known {
                    let (account, state) = (&account, &state);
                    all.spawn(move || {
                        let before = look(account, state, std::slice::from_ref(k)).sources.pop().unwrap().mark;
                        fetched(account, state, k, before);
                    });
                }
            });
            assert_eq!(notes(&state).len(), known.len());
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn what_may_be_private_in_an_address_is_left_out() {
        for (url, kept) in [
            ("https://ana:secret@example.org:8443/repo/?token=x#y", "https://example.org:8443/repo/"),
            ("https://example.org/a@b", "https://example.org/a@b"),
            ("oci+https://ana@example.org", "oci+https://example.org"),
            ("file:///srv/repo", "file:///srv/repo"),
        ] {
            assert_eq!(public(url), kept);
        }
    }
}
