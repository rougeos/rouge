//! What is installed, and what an app of a source is.

use crate::flatpak::{self, Error, Installation, Installed, KeyFile, Kind, Offered, Piece, Remote};
use crate::failure::{is_offline, reason};
use crate::names::{self, Listed, Names};
use crate::rules;
use crate::sources::{self, Folders, Source};
use crate::wire::{AccessAnswer, App, Brought, Can, Catalogue, ListAnswer, LookAnswer, Or, Place, Reason, SourceState};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::time::UNIX_EPOCH;

/// Our own apps' ids: from our own source, or not at all.
const RESERVED: &str = "com.rougeos.";
/// The installation that comes with the system (T515), the only one read beside
/// the account's. Flatpak's own list of them is not asked (T1142): a setting
/// can change it, and /var/lib/flatpak is always in it, where we install
/// nothing. Flatpak makes that one or writes to it by opening it, and this
/// service can do neither.
const IMAGE: &str = "/usr/share/rouge/flatpak/core";

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Apps {
    /// The account's installation.
    pub account: PathBuf,
    /// The image's.
    pub image: PathBuf,
    pub folders: Folders,
    /// The socket of rouge-apps-rules.
    pub rules: PathBuf,
    /// rouge-apps-names.
    pub helper: PathBuf,
}

impl Apps {
    pub fn of_account(account: PathBuf, rules: PathBuf) -> Apps {
        Apps {
            account,
            image: IMAGE.into(),
            folders: Folders::of_image(),
            rules,
            helper: "/usr/libexec/rouge-apps/rouge-apps-names".into(),
        }
    }

    fn open(&self) -> Result<Installation, Reason> {
        Installation::at(&self.account).map_err(|e| failed("the account's apps", &e))
    }

    fn in_account(&self) -> Result<Vec<Installed>, Reason> {
        self.open()?.installed().map_err(|e| failed("the account's apps", &e))
    }

    /// Not known when they are there and cannot be read, which the log says:
    /// the account's own apps are an answer without them, and what depends on
    /// the image's is then not known either (T1158).
    fn in_image(&self) -> Or<Vec<Installed>> {
        let installed = match self.image.join("repo").try_exists() {
            // Not opened: Flatpak would make it.
            Ok(false) => return Ok(Vec::new()),
            Ok(true) => Installation::at(&self.image).and_then(|i| i.installed()).map_err(|e| plain(&e)),
            Err(e) => Err(e.to_string()),
        };
        installed.map_err(|why| {
            eprintln!("rouge-apps: the image's apps are left out: {why}");
            "not-known"
        })
    }

    /// A source that may be asked: one of the image's, on in this account,
    /// and still checked as the image has it.
    fn source(&self, name: &str) -> Result<(Source, Remote), Reason> {
        let source = sources::of_image(&self.folders).into_iter().find(|s| s.name == name).ok_or(Reason::UnknownSource)?;
        let remotes = self.open()?.remotes().map_err(|e| failed("the account's sources", &e))?;
        let remote = remotes.into_iter().find(|r| r.name == name && !r.is_disabled).ok_or(Reason::SourceOff)?;
        sources::check(&source, &self.account).map_err(|why| {
            eprintln!("rouge-apps: the source {name} is not used: {why}");
            Reason::BadSignature
        })?;
        Ok((source, remote))
    }

    pub fn list(&self) -> Result<ListAnswer, Reason> {
        let (account, image) = (self.in_account()?, self.in_image());
        let known = sources::of_image(&self.folders);
        let installation = self.open()?;
        let remotes = installation.remotes().map_err(|e| failed("the account's sources", &e))?;
        let on = |name: &str| remotes.iter().find(|r| r.name == name && !r.is_disabled);

        // What each source offered the last time it was asked.
        let offers: HashMap<&str, Or<HashMap<Piece, String>>> = known
            .iter()
            .map(|s| {
                let offered = match on(&s.name) {
                    None => Err("source-off"),
                    Some(_) => match installation.offered(&s.name, false) {
                        Ok(all) => Ok(all.into_iter().map(|o| (o.piece, o.commit)).collect()),
                        Err(e) if is_never_asked(&e) => Err("never-asked"),
                        Err(e) => {
                            eprintln!("rouge-apps: what {} offered cannot be read: {}", s.name, plain(&e));
                            Err("not-known")
                        }
                    },
                };
                (s.name.as_str(), offered)
            })
            .collect();
        let update = |app: &Installed, in_image: bool| -> Or<bool> {
            let offers = offers.get(app.source.as_str()).ok_or("unknown-source")?;
            let commit = offers.as_ref().map_err(|why| *why)?.get(&app.piece).ok_or("not-offered")?;
            match (*commit == app.commit, in_image || image.is_err()) {
                (true, _) => Ok(false),
                (false, false) => Ok(true),
                // Another build, and nothing yet that says which is newer.
                (false, true) => Err("not-known"),
            }
        };

        let running: HashSet<String> = flatpak::running().into_iter().collect();
        let (ours, theirs) = (current(&account), current(image.as_deref().unwrap_or_default()));
        let ids: std::collections::BTreeSet<&str> = ours.keys().chain(theirs.keys()).copied().collect();
        let apps = ids
            .into_iter()
            .map(|id| {
                let (app, place) = match ours.get(id) {
                    Some(app) => (*app, Place::Account),
                    None => (theirs[id], Place::Image),
                };
                let in_image = theirs.contains_key(id);
                let given = |text: &Option<String>| text.as_deref().and_then(names::clean).ok_or("not-given");
                App {
                    id: id.into(),
                    name: given(&app.name),
                    version: given(&app.version),
                    source: app.source.clone(),
                    commit: app.commit.clone(),
                    disk: app.disk,
                    place,
                    in_image,
                    running: running.contains(id),
                    update: update(app, in_image),
                }
            })
            .collect();

        let shared = account.iter().filter(|i| i.piece.kind == Kind::Runtime).try_fold(0u64, |sum, i| sum.checked_add(i.disk).filter(|s| *s <= flatpak::SIZE_MAX));
        let sources = known
            .iter()
            .map(|s| SourceState {
                name: s.name.clone(),
                title: s.title.clone(),
                ours: s.our_url.is_some(),
                is_on: on(&s.name).is_some(),
                branch: remotes.iter().find(|r| r.name == s.name).and_then(|r| r.default_branch.clone()).ok_or("not-given"),
                catalogue: remotes.iter().find(|r| r.name == s.name).and_then(catalogue).ok_or("never-fetched"),
            })
            .collect();
        Ok(ListAnswer { apps, image_apps: image.map_or_else(|why| why, |_| "known"), shared_disk: shared.ok_or("not-measured"), sources })
    }

    pub fn look(&self, id: &str, source: &str) -> Result<LookAnswer, Reason> {
        let (source, remote) = self.source(source)?;
        let (account, image) = (self.in_account()?, self.in_image());
        if current(image.as_deref().unwrap_or_default()).contains_key(id) {
            return Err(Reason::InImage);
        }
        std::thread::scope(|s| {
            let names = s.spawn(|| names::ask(&self.helper, &remote.catalogue, id));
            let result = self.ask(id, &source, &remote, &account, &image);
            let listed = names.join().unwrap_or(Listed::none("not-listed"));
            match result {
                Ok(Ok(answer)) => {
                    let Names { name, developer, version } = listed.of(&format!("app/{id}/{}/{}", flatpak::arch(), answer.branch));
                    Ok(LookAnswer { name, developer, version, ..answer })
                }
                Ok(Err(reason)) => Err(reason),
                Err(e) => Err(unanswered(&format!("Look {id} from {}", source.name), &e)),
            }
        })
    }

    /// Look's part that waits for the network. The outer failure is the
    /// library's, the inner one ours.
    fn ask(&self, id: &str, source: &Source, remote: &Remote, account: &[Installed], image: &Or<Vec<Installed>>) -> Result<Result<LookAnswer, Reason>, Error> {
        let installation = Installation::at(&self.account)?;
        let offered = installation.offered(&source.name, true)?;
        let Some(app) = pick(&offered, id, remote.default_branch.as_deref()) else { return Ok(Err(Reason::UnknownApp)) };

        // The runtime, here already, from this source, or from another one.
        let is_here = |p: &Piece| account.iter().chain(image.iter().flatten()).any(|i| i.piece == *p);
        let metadata = app.metadata();
        let runtime = KeyFile::read(&metadata)?.value("Application", "runtime").ok().and_then(|r| Piece::runtime(&r));
        let mut brings = Vec::new();
        let mut has_runtime = runtime.as_ref().is_some_and(is_here);
        if let (Some(runtime), false) = (&runtime, has_runtime) {
            has_runtime = bring(&installation, &source.name, &offered, runtime, true, &is_here, &mut brings)?
                || self.bring_from_another(&installation, &source.name, runtime, &is_here, &mut brings)?;
        }
        bring(&installation, &source.name, &offered, &app.piece, false, &is_here, &mut brings)?;

        let installed = current(account).get(id).map(|i| i.source == source.name);
        let can = match (installed, image) {
            (Some(true), _) => Ok(Can::AlreadyInstalled),
            (Some(false), _) => Ok(Can::OtherSource),
            (None, Err(why)) => Err(*why),
            (None, Ok(_)) if id.starts_with(RESERVED) && source.our_url.is_none() => Ok(Can::Reserved),
            (None, Ok(_)) if !has_runtime => Ok(Can::NoRuntime),
            (None, Ok(_)) => Ok(Can::Yes),
        };
        Ok(Ok(LookAnswer {
            id: id.into(),
            source: source.name.clone(),
            branch: app.piece.branch.clone(),
            name: Err("not-listed"),
            developer: Err("not-listed"),
            version: Err("not-listed"),
            commit: app.commit.clone(),
            download: app.download(),
            disk: app.disk(),
            brings,
            can,
            permissions: if metadata.is_empty() { Err("not-given") } else { rules::ask(&self.rules, id, metadata) },
        }))
    }

    /// Looks for a runtime in the sources other than the app's own. One that
    /// fails has nothing to do with the app as long as another has the
    /// runtime; when none has, its failure is the answer.
    fn bring_from_another(&self, installation: &Installation, own: &str, runtime: &Piece, is_here: &dyn Fn(&Piece) -> bool, brings: &mut Vec<Brought>) -> Result<bool, Error> {
        // First those that had it when they were last asked: a silent source
        // takes all the time there is, and need not be asked at all. They
        // are asked again all the same. What comes with the runtime needs
        // the source, and there the library takes one that fails for one
        // that has nothing (flatpak_dir_get_remote_state_optional).
        let had_it = |name: &str| installation.offered(name, false).is_ok_and(|all| all.iter().any(|o| o.piece == *runtime));
        let mut others = sources::of_image(&self.folders);
        others.retain(|o| o.name != own && self.source(&o.name).is_ok());
        others.sort_by_cached_key(|o| !had_it(&o.name));
        let mut failure = None;
        for other in others {
            let has_it = installation.offered(&other.name, true).and_then(|all| bring(installation, &other.name, &all, runtime, true, is_here, brings));
            match has_it {
                Ok(true) => return Ok(true),
                Ok(false) => {}
                Err(e) => {
                    eprintln!("rouge-apps: {} could not be asked for {runtime}: {}", other.name, plain(&e));
                    failure.get_or_insert(e);
                }
            }
        }
        failure.map_or(Ok(false), Err)
    }

    pub fn access(&self, id: &str) -> Result<AccessAnswer, Reason> {
        let (account, image) = (self.in_account()?, self.in_image());
        let (app, place) = match (current(&account).get(id), current(image.as_deref().unwrap_or_default()).get(id)) {
            (Some(app), _) => (*app, Place::Account),
            (None, Some(app)) => (*app, Place::Image),
            (None, None) if image.is_err() => return Err(Reason::Failed),
            (None, None) => return Err(Reason::UnknownApp),
        };
        let access = app.metadata().map_err(|e| {
            eprintln!("rouge-apps: what {id} says of itself cannot be read: {}", plain(&e));
            "not-readable"
        });
        Ok(AccessAnswer {
            id: id.into(),
            place,
            source: app.source.clone(),
            branch: app.piece.branch.clone(),
            commit: app.commit.clone(),
            access: access.and_then(|metadata| rules::ask(&self.rules, id, metadata)),
        })
    }

    /// Fetches a source's catalogue: whether it is another one than before.
    /// `on_percent` is called whenever something came, the same percent or
    /// another.
    pub fn refresh(&self, source: &str, on_percent: &dyn Fn(u32)) -> Result<bool, Reason> {
        self.source(source)?;
        let mut last = String::new();
        let installation = self.open()?;
        let result = installation.refresh(source, |percent, words| {
            // The library may repeat itself about a source that hangs.
            if words != last {
                last = words.into();
                on_percent(percent);
            }
        });
        result.map_err(|e| {
            // The library says the same of a source whose list it could not
            // get: asked again, that one says why.
            let why = if is_no_catalogue(&e) { installation.offered(source, true).err() } else { Some(e) };
            match why {
                Some(e) => unanswered(&format!("Refresh {source}"), &e),
                None => {
                    eprintln!("rouge-apps: Refresh {source}: it publishes no catalogue");
                    Reason::NoCatalogue
                }
            }
        })
    }
}

/// Each app once: of its installed branches, the one that runs.
fn current(installed: &[Installed]) -> BTreeMap<&str, &Installed> {
    let mut apps: BTreeMap<&str, &Installed> = BTreeMap::new();
    for i in installed.iter().filter(|i| i.piece.kind == Kind::App) {
        let known = apps.entry(&i.piece.id).or_insert(i);
        if i.is_current {
            *known = i;
        }
    }
    apps
}

/// Of the branches a source offers of an app for this machine: its default,
/// or `stable`, or the first by name. The interface file promises this rule:
/// the App Store finds the same one in the catalogue with it.
fn pick<'a>(offered: &'a [Offered], id: &str, default: Option<&str>) -> Option<&'a Offered> {
    let arch = flatpak::arch();
    let rank = |branch: &str| (default != Some(branch), branch != "stable", branch.to_string());
    offered.iter().filter(|o| o.piece.kind == Kind::App && o.piece.id == id && o.piece.arch == arch).min_by_key(|o| rank(&o.piece.branch))
}

/// Adds what comes with `piece` from a source, and the piece itself for a
/// runtime, less what is here. False when the source does not have it.
#[allow(clippy::too_many_arguments)]
fn bring(
    installation: &Installation,
    source: &str,
    offered: &[Offered],
    piece: &Piece,
    is_itself: bool,
    is_here: &dyn Fn(&Piece) -> bool,
    brings: &mut Vec<Brought>,
) -> Result<bool, Error> {
    let find = |p: &Piece| offered.iter().find(|o| o.piece == *p);
    let mut add = |o: &Offered, partial: bool| {
        let (id, branch) = (o.piece.id.clone(), o.piece.branch.clone());
        if !brings.iter().any(|b| b.id == id && b.branch == branch) {
            brings.push(Brought { id, branch, download: o.download(), disk: o.disk(), partial });
        }
    };
    let Some(main) = find(piece) else { return Ok(false) };
    let related = installation.related(source, piece)?;
    if is_itself {
        add(main, false);
    }
    for r in related.iter().filter(|r| r.is_wanted && !is_here(&r.piece)) {
        if let Some(o) = find(&r.piece) {
            add(o, r.is_partial);
        }
    }
    Ok(true)
}

fn catalogue(remote: &Remote) -> Option<Catalogue> {
    let asked = std::fs::metadata(&remote.asked).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
    remote.catalogue.join("appstream.xml.gz").is_file().then(|| Catalogue { path: remote.catalogue.to_string_lossy().into_owned(), asked })
}

/// FLATPAK_ERROR_NOT_CACHED.
fn is_never_asked(e: &Error) -> bool {
    e.domain == "flatpak-error-quark" && e.code == 20
}

/// There is no list with a catalogue in it.
fn is_no_catalogue(e: &Error) -> bool {
    e.domain == "flatpak-error-quark" && e.code == 21
}

/// An error's words on one line: a server may have chosen some of them.
fn plain(e: &Error) -> String {
    e.to_string().escape_debug().take(500).collect()
}

fn failed(what: &str, e: &Error) -> Reason {
    eprintln!("rouge-apps: {what}: {}", plain(e));
    Reason::Failed
}

fn unanswered(what: &str, e: &Error) -> Reason {
    let reason = reason(e, is_offline);
    eprintln!("rouge-apps: {what}: {reason:?}: {}", plain(e));
    reason
}
