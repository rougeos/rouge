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
use crate::open::note;
use crate::sources::Source;
use crate::wire::Or;
use std::ffi::OsString;
use std::path::Path;

/// The bytes of the account's configuration and of a source's keys.
const CONFIG_MAX: u64 = 256 << 10;
const KEYS_MAX: u64 = 1 << 20;

/// What tells one source of the account from another, and its catalogue.
pub struct Seen {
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

fn source(repo: &Path, config: &KeyFile, known: &Source) -> Or<(Seen, bool, String)> {
    let name = &known.name;
    let group = format!("remote \"{name}\"");
    let get = |key: &str| config.value(&group, key).unwrap_or_default();
    let url = get("url");
    if url.is_empty() {
        return Ok((Seen { mark: Err("not-known"), catalogue: Err("not-known") }, false, String::new()));
    }
    // The keys of the account's own. Those of the image are no part of it: a
    // new image may bring other ones for the same source.
    let keys = note(&repo.join(format!("{name}.trustedkeys.gpg")), KEYS_MAX)?.unwrap_or_default();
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
    Ok((Seen { mark: Ok(mark), catalogue }, is_on, get("xa.default-branch")))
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
    Ok(There { mark: digest(&[to.as_encoded_bytes()]), folder: to })
}

/// What is there of the sources that the image names, in the account.
pub fn look(account: &Path, known: &[Source]) -> Look {
    let repo = account.join("repo");
    let config = note(&repo.join("config"), CONFIG_MAX).and_then(|bytes| KeyFile::read(&bytes.unwrap_or_default()).map_err(|_| "not-known"));
    let mut parts = Vec::new();
    let (mut sources, mut is_known) = (Vec::new(), config.is_ok());
    for k in known {
        match config.as_ref().map_err(|why| *why).and_then(|config| source(&repo, config, k)) {
            Ok((seen, is_on, branch)) => {
                let or_none = |m: &Or<String>| m.clone().unwrap_or_default();
                parts.extend([k.name.clone(), k.title.clone(), branch, is_on.to_string(), or_none(&seen.mark), seen.catalogue.as_ref().map(|c| c.mark.clone()).unwrap_or_default()]);
                sources.push(seen);
            }
            Err(why) => {
                is_known = false;
                sources.push(Seen { mark: Err(why), catalogue: Err(why) });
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
