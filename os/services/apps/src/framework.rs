//! Whether an app of ours and the framework that will be there fit each other
//! (T427). An app names the step of the framework's interface it was built
//! for, `needs=1.4`; the framework's extension names those it serves,
//! `serves=1.0-1.7`; both in the metadata's group `[Rouge Framework]`.

use crate::flatpak::{Error, KeyFile, Piece};
use serde::{Deserialize, Serialize};

const GROUP: &str = "Rouge Framework";
const EXTENSION: &str = "Extension ";

/// Which of the two has to be made anew.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TooOld {
    /// Its maker has to build it again.
    App,
    /// A later try can help.
    Framework,
}

/// A step: whole numbers, so 1.10 is later than 1.9.
fn step(text: &str) -> Option<(u32, u32)> {
    let (major, minor) = text.trim().split_once('.')?;
    let number = |n: &str| if n.bytes().all(|b| b.is_ascii_digit()) { n.parse().ok() } else { None };
    Some((number(major)?, number(minor)?))
}

/// A value that cannot be read does not fit.
pub fn fits(needs: &str, serves: &str) -> Result<(), TooOld> {
    let needs = step(needs).ok_or(TooOld::App)?;
    let (from, to) = serves.split_once('-').and_then(|(from, to)| Some((step(from)?, step(to)?))).ok_or(TooOld::Framework)?;
    if needs > to {
        Err(TooOld::Framework)
    } else if needs < from {
        Err(TooOld::App)
    } else {
        Ok(())
    }
}

pub fn serves(framework: &KeyFile) -> Option<String> {
    framework.value(GROUP, "serves").ok()
}

/// What an app of the framework says of itself: the step it needs, and the
/// extensions it declares, of which one is the framework, each in the branch
/// that the app names. None for an app that is not of the framework.
pub fn of_app(metadata: &KeyFile, arch: &str) -> Option<(String, Vec<Piece>)> {
    let needs = metadata.value(GROUP, "needs").ok()?;
    Some((needs, declared(metadata, arch)?))
}

/// The names of all extensions that something declares. Flatpak takes one more
/// than once, told apart after an `@`.
pub fn extensions(metadata: &KeyFile) -> Result<Vec<String>, Error> {
    let keys = metadata.keys()?;
    let mut names: Vec<String> = keys.iter().filter_map(|(group, _)| group.strip_prefix(EXTENSION)).map(|n| n.split('@').next().unwrap_or(n).to_string()).collect();
    names.dedup();
    Ok(names)
}

/// The extensions that an app declares with a branch of their own, of the
/// framework or not.
pub fn declared(metadata: &KeyFile, arch: &str) -> Option<Vec<Piece>> {
    let mut groups: Vec<String> = metadata.keys().ok()?.into_iter().map(|(group, _)| group).filter(|g| g.starts_with(EXTENSION)).collect();
    groups.dedup();
    let extensions = groups.iter().filter_map(|g| Piece::runtime(&format!("{}/{arch}/{}", &g[EXTENSION.len()..], metadata.value(g, "version").ok()?)));
    Some(extensions.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_whole_numbers() {
        for (needs, serves, is) in [
            ("1.4", "1.0-1.7", Ok(())),
            ("1.0", "1.0-1.0", Ok(())),
            ("1.10", "1.0-1.9", Err(TooOld::Framework)),
            ("1.9", "1.0-1.10", Ok(())),
            ("2.0", "1.0-1.7", Err(TooOld::Framework)),
            ("1.4", "1.5-1.7", Err(TooOld::App)),
            ("1.4", "2.0-2.1", Err(TooOld::App)),
            ("", "1.0-1.7", Err(TooOld::App)),
            ("1", "1.0-1.7", Err(TooOld::App)),
            ("+1.4", "1.0-1.7", Err(TooOld::App)),
            ("1.4", "1.7", Err(TooOld::Framework)),
            ("1.4", "", Err(TooOld::Framework)),
        ] {
            assert_eq!(fits(needs, serves), is, "{needs} in {serves}");
        }
    }

    #[test]
    fn an_app_names_its_framework() {
        let read = |text: &str| KeyFile::read(text.as_bytes()).unwrap();
        let app = read("[Application]\nname=a.b.C\n\n[Extension org.example.Fw]\ndirectory=fw\nversion=1\n\n[Extension org.example.Any]\ndirectory=x\n\n[Rouge Framework]\nneeds=1.4\n");
        assert_eq!(of_app(&app, "x86_64"), Some(("1.4".into(), vec![Piece::read("runtime/org.example.Fw/x86_64/1").unwrap()])));
        assert_eq!(of_app(&read("[Application]\nname=a.b.C\n"), "x86_64"), None);
        assert_eq!(serves(&read("[Rouge Framework]\nserves=1.0-1.7\n")).as_deref(), Some("1.0-1.7"));
    }
}
