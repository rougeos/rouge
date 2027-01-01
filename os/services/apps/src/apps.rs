//! What is installed, what an app of a source is, and what may be asked for.

use crate::flatpak::{self, Act, Build, Error, Installation, Installed, KeyFile, Kind, Offered, Operation, Piece, Remote};
use crate::failure::{is_offline, reason};
use crate::names::{self, Listed, Names};
use crate::data::{self, Has};
use crate::{bus, changed, framework, languages, links, reasons, records, reserved, rules, settings};
use crate::sources::{self, Folders, Source};
use crate::open::{self, Running, Took};
use crate::wire::{AboutAnswer, AccessAnswer, App, Ask, Brought, Can, Catalogue, KindOf, LinksAnswer, ListAnswer, LookAnswer, ReadAnswer, Maker, Open, Or, Other, Place, Reason, SourceState};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant, UNIX_EPOCH};

/// How long all the sources together may take to say what they have.
const ALL_SOURCES: Duration = Duration::from_secs(100);
/// How long one source is waited for, when a runtime is looked for, before the
/// next is asked beside it.
const PATIENCE: Duration = Duration::from_secs(5);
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
    /// The person's home, which has the apps' folders (records.rs).
    pub home: PathBuf,
    /// The image's.
    pub image: PathBuf,
    pub folders: Folders,
    /// Where an entry is looked for by its name (`links::data_folders`).
    pub data: Vec<PathBuf>,
    /// The sockets of rouge-apps-rules and rouge-apps-bus.
    pub rules: PathBuf,
    pub bus: PathBuf,
    /// The second half's, which also says what apps have data (data.rs).
    pub place: PathBuf,
    /// rouge-apps-names.
    pub helper: PathBuf,
    /// The list of the ids kept for the system.
    pub reserved: PathBuf,
    /// The list of the settings an app gets at its first install.
    pub settings: PathBuf,
    /// Where the graphics cards are told of.
    pub cards: PathBuf,
    /// The accounts' file for this person, with their languages.
    pub person: PathBuf,
    /// The service's own state folder; empty in the units that have none.
    pub state: PathBuf,
}

impl Apps {
    /// `sockets`: the folder of those of the units beside the service.
    pub fn of_account(account: PathBuf, sockets: &Path) -> Apps {
        Apps {
            account,
            home: std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default(),
            image: IMAGE.into(),
            folders: Folders::of_image(),
            data: links::data_folders(std::env::var_os("XDG_DATA_DIRS")),
            rules: sockets.join("rules"),
            bus: sockets.join("bus"),
            place: sockets.join("place"),
            helper: "/usr/libexec/rouge-apps/rouge-apps-names".into(),
            reserved: reserved::LIST.into(),
            settings: settings::LIST.into(),
            cards: settings::CARDS.into(),
            // SAFETY: a call with no memory of ours, which cannot fail.
            person: Path::new(languages::ACCOUNTS).join(format!("{}.json", unsafe { libc::getuid() })),
            state: PathBuf::new(),
        }
    }

    pub fn open(&self) -> Result<Installation, Reason> {
        Installation::at(&self.account).map_err(|e| failed("the account's apps", &e))
    }

    pub fn in_account(&self) -> Result<Vec<Installed>, Reason> {
        self.open()?.installed().map_err(|e| failed("the account's apps", &e))
    }

    /// Not known when they are there and cannot be read, which the log says:
    /// the account's own apps are an answer without them, and what depends on
    /// the image's is then not known either (T1158).
    pub fn in_image(&self) -> Or<Vec<Installed>> {
        let installed = match self.image.join("repo").try_exists() {
            // Not opened: Flatpak would make it.
            Ok(false) => return Ok(Vec::new()),
            Ok(true) => Installation::at(&self.image).and_then(|i| i.installed()).map_err(|e| plain(&e)),
            Err(e) => Err(e.to_string()),
        };
        installed.map_err(|why| {
            rouge_peer::log!("rouge-apps: the image's apps are left out: {why}");
            "not-known"
        })
    }

    /// The ids of the apps that are installed, the account's and the image's.
    /// Fails when either cannot be read: what is left out would be taken for
    /// removed.
    pub fn ids(&self) -> Result<BTreeSet<String>, Reason> {
        let (account, image) = (self.in_account()?, self.in_image().map_err(|_| Reason::Failed)?);
        Ok(current(&account).into_keys().chain(current(&image).into_keys()).map(String::from).collect())
    }

    /// The system comes with apps. Not opened when it does not: Flatpak would
    /// make the folder.
    pub fn has_image(&self) -> bool {
        self.image.join("repo").exists()
    }

    /// The folder of an app's branch in the account.
    pub fn folder(&self, piece: &Piece) -> PathBuf {
        self.account.join(piece.to_string())
    }

    /// The installed branches of an app.
    pub fn branches<'a>(&self, account: &'a [Installed], id: &str) -> Vec<&'a Installed> {
        account.iter().filter(|i| i.piece.kind == Kind::App && i.piece.id == id).collect()
    }

    /// The installations of these branches, as `List` gives them. One that has
    /// none is there by its branch, which no caller can name.
    pub fn installations(&self, branches: &[&Installed]) -> BTreeSet<String> {
        let records = records::copy(&self.account).unwrap_or_default();
        branches.iter().map(|i| self.identified(&records, i).map_or_else(|_| i.piece.to_string(), |(name, _)| name)).collect()
    }

    /// An install of a branch of the account, and when it was made: by the
    /// identifier of its record, or while it has none by Flatpak's mark.
    fn identified(&self, records: &records::All, app: &Installed) -> Or<(String, u64)> {
        let (mark, born) = install_of(&self.folder(&app.piece))?;
        let branches = records.get(&app.piece.id).into_iter().flat_map(|r| &r.branches);
        let known = branches.into_iter().find(|b| b.branch == app.piece.branch && b.flatpak == mark);
        Ok((known.map_or(mark, |b| b.installation.clone()), born))
    }

    /// What is installed and has more at its source, as the source answered the
    /// last time.
    pub fn newer<'a>(&self, installation: &Installation, account: &'a [Installed]) -> Newer<'a> {
        let languages = languages(installation);
        let known = sources::of_image(&self.folders).into_iter().filter(|s| self.source(&s.name).is_ok());
        let offers: Vec<(Source, HashMap<Piece, String>)> =
            known.filter_map(|s| Some((installation.offered(&s.name, false).ok()?.into_iter().map(|o| (o.piece, o.commit)).collect(), s))).map(|(all, s)| (s, all)).collect();
        let has_newer = |i: &&Installed| offers.iter().any(|(s, all)| s.name == i.source && has_more(i, all.get(&i.piece), languages.as_deref()) == Ok(true));
        let may_give = |i: &Installed| offers.iter().any(|(s, _)| s.name == i.source && s.may_give(&i.piece, apps_from(&s.name, account)));
        let taken = self.taken_from_apps_only(account);
        let (held, rest): (Vec<_>, Vec<_>) = account.iter().filter(has_newer).partition(|i| taken.contains(&&i.piece));
        // Flatpak brings the newer build of such a part along with the runtime
        // that declares it, where that one's source has it too, and the whole
        // of an update would end there.
        let would_bring = |i: &Installed| {
            let uses = Uses::of(i).ok()?;
            let has = |p: &Piece| offers.iter().any(|(s, all)| s.name == i.source && all.contains_key(p));
            held.iter().find(|h| uses.takes(&h.piece, &h.source) && has(&h.piece))
        };
        let mut newer = Newer { apps: BTreeMap::new(), shared: Vec::new() };
        for i in rest.into_iter().filter(|i| may_give(i)) {
            match account.iter().find(|app| i.translates(app)).or(Some(i).filter(|i| i.piece.kind == Kind::App)) {
                Some(app) => drop(newer.apps.insert(app.piece.id.clone(), app.source.clone())),
                None => match would_bring(i) {
                    Some(part) => rouge_peer::log!("rouge-apps: {} is not updated: it would bring {}, from a source that gives apps only: remove that first", i.piece, part.piece),
                    None => newer.shared.push(i),
                },
            }
        }
        newer
    }

    /// Asks every source that something came from what it has now: the apps
    /// with something newer, each with its source, and the ids of what they
    /// share that has. A source that fails is passed over as long as another answers.
    pub fn ask_all(&self, on_came: &dyn Fn()) -> Result<News, Reason> {
        let account = self.in_account()?;
        let mut asked: Vec<String> = account.iter().map(|i| i.source.clone()).collect();
        asked.sort();
        asked.dedup();
        asked.retain(|name| self.source(name).inspect_err(|e| rouge_peer::log!("rouge-apps: {} is not asked: {e:?}", name.escape_debug())).is_ok());
        let (say, heard) = mpsc::channel();
        for name in &asked {
            let (say, name, account) = (say.clone(), name.clone(), self.account.clone());
            std::thread::spawn(move || {
                let result = Installation::at(&account).and_then(|i| i.offered(&name, true)).map(drop);
                let _ = say.send(result.map_err(|e| unanswered(&format!("what {name} has"), &e)));
            });
        }
        let (end, mut left, mut answers, mut failure) = (Instant::now() + ALL_SOURCES, asked.len(), 0, None);
        while left > 0 && Instant::now() < end {
            match heard.recv_timeout(Duration::from_secs(1)) {
                Ok(Ok(())) => answers += 1,
                Ok(Err(reason)) => drop(failure.get_or_insert(reason)),
                Err(_) => {
                    on_came();
                    continue;
                }
            }
            left -= 1;
        }
        if answers == 0 && !asked.is_empty() {
            return Err(failure.unwrap_or_else(|| crate::failure::of_network(is_offline)));
        }
        let installation = self.open()?;
        let Newer { apps, shared } = self.newer(&installation, &account);
        Ok((apps.into_iter().collect(), shared.iter().map(|i| i.piece.id.clone()).collect()))
    }

    /// Has Flatpak fetch these languages besides those of the session, and no
    /// longer the ones that were asked for `before`. Those that the person set
    /// stay. Gives the ones that are now there by this.
    pub fn speak(&self, before: &[String], now: &[String]) -> Result<Vec<String>, Reason> {
        let because = |e| failed("the languages to fetch", &e);
        let installation = self.open()?;
        let set = installation.extra_languages().map_err(because)?;
        let theirs: Vec<String> = set.iter().filter(|l| !before.contains(l)).cloned().collect();
        let ours: Vec<String> = now.iter().filter(|l| !theirs.contains(l)).cloned().collect();
        let all = [theirs, ours.clone()].concat();
        if all != set {
            installation.set_extra_languages(&all).map_err(because)?;
        }
        Ok(ours)
    }

    /// Whether a change can be asked for, from what the machine knows, and the
    /// source that it is about.
    pub fn may(&self, ask: &Ask) -> Result<String, Reason> {
        let account = self.in_account()?;
        let Some(id) = ask.id() else { return Err(Reason::Failed) };
        let branches = self.branches(&account, id);
        if let Ask::Install { source, .. } = ask {
            let (source, _) = self.source(source)?;
            if let Some(app) = current(&account).get(id) {
                return Err(if app.source == source.name { Reason::AlreadyInstalled } else { Reason::OtherSource });
            }
            // While the system's apps cannot be read this may be one of them.
            let image = self.in_image().map_err(|_| Reason::Failed)?;
            if current(&image).contains_key(id) {
                return Err(Reason::InImage);
            }
            return self.may_come(id, &source).map(|_| source.name);
        }
        if branches.is_empty() {
            let image = self.in_image().map_err(|_| Reason::Failed)?;
            return Err(if current(&image).contains_key(id) { Reason::InImage } else { Reason::NotInstalled });
        }
        let read = match ask {
            Ask::Update { installations, .. } => installations.as_ref(),
            Ask::Remove { installations, .. } => Some(installations),
            _ => None,
        };
        if read.is_some_and(|read| *read != self.installations(&branches)) {
            return Err(Reason::Changed);
        }
        if matches!(ask, Ask::Update { .. }) {
            branches.iter().try_for_each(|b| self.source(&b.source).map(drop))?;
        }
        Ok(current(&account)[id].source.clone())
    }

    /// Whether an app, or a part of one, may have this id from a source.
    pub fn may_come(&self, id: &str, source: &Source) -> Result<(), Reason> {
        match reserved::is_kept(&self.reserved, id, source.is_ours) {
            Ok(false) => Ok(()),
            Ok(true) => Err(Reason::Reserved),
            Err(_) => Err(Reason::Failed),
        }
    }

    /// Whether a plan keeps to what a source may give that gives apps only: its
    /// own apps and what belongs to them, and nothing that an app runs on or
    /// that another source's apps would use. So what comes is asked about what
    /// is here, and what is here about what comes. What uses such a part already,
    /// which takes the `flatpak` command, is updated all the same until there is
    /// a newer one of the part.
    pub fn may_come_together(&self, plan: &[Operation], account: &[Installed]) -> Result<(), Reason> {
        let sources = sources::of_image(&self.folders);
        let coming: Vec<&Operation> = plan.iter().filter(|o| o.act != Act::Remove).collect();
        let new: Vec<_> = coming.iter().map(|o| (&o.piece, &o.source)).filter(|(p, from)| is_part_of_apps_only(&sources, p, from)).collect();
        let old: Vec<_> = account.iter().map(|i| (&i.piece, &i.source)).filter(|(p, from)| is_part_of_apps_only(&sources, p, from) && !new.iter().any(|(n, _)| n == p)).collect();
        if new.is_empty() && old.is_empty() {
            return Ok(());
        }
        let here = self.uses(account)?;
        let mut come = Vec::new();
        for o in &coming {
            let uses = o.metadata.as_ref().and_then(|m| Uses::read(&o.piece, &o.source, m).ok()).ok_or_else(|| {
                rouge_peer::log!("rouge-apps: what {} says of itself cannot be read", o.piece);
                Reason::Failed
            })?;
            come.push(uses);
        }
        let is_own = |p: &Piece, from: &str| {
            let own = coming.iter().filter(|o| o.piece.kind == Kind::App && o.source == from).map(|o| o.piece.id.as_str()).chain(apps_from(from, account));
            sources.iter().find(|s| s.name == from).is_some_and(|s| s.may_give(p, own))
        };
        let by = |all: &'_ [Uses], p: &Piece, from: &str| -> Vec<Piece> { all.iter().filter(|u| u.takes(p, from)).map(|u| u.piece.clone()).collect() };
        let is_wrong = |p: &Piece, from: &str| !is_own(p, from) || !by(&here, p, from).is_empty() || !by(&come, p, from).is_empty();
        let is_taken_anew = |p: &Piece, from: &str| {
            let before = by(&here, p, from);
            by(&come, p, from).iter().any(|u| !before.contains(u))
        };
        let wrong = new.iter().find(|(p, from)| is_wrong(p, from)).or_else(|| old.iter().find(|(p, from)| is_taken_anew(p, from)));
        let Some((piece, _)) = wrong else { return Ok(()) };
        let first = if account.iter().any(|i| i.piece == **piece) { ": remove it first" } else { "" };
        rouge_peer::log!("rouge-apps: {piece} is from a source that gives apps only. It is no part of one of its apps, or an app would run on it, or something from another source would use it{first}");
        Err(Reason::Failed)
    }

    /// Of what is here, the parts from a source that gives apps only which
    /// something uses that it may not give them to. All of them while that
    /// cannot be told.
    fn taken_from_apps_only<'a>(&self, account: &'a [Installed]) -> Vec<&'a Piece> {
        let sources = sources::of_image(&self.folders);
        let mut parts: Vec<_> = account.iter().filter(|i| is_part_of_apps_only(&sources, &i.piece, &i.source)).collect();
        if !parts.is_empty() {
            if let Ok(here) = self.uses(account) {
                parts.retain(|i| here.iter().any(|u| u.takes(&i.piece, &i.source)));
            }
        }
        parts.into_iter().map(|i| &i.piece).collect()
    }

    /// What everything here uses, the image's too. One that does not say it in
    /// a form that can be read is passed over: it cannot run either.
    fn uses(&self, account: &[Installed]) -> Result<Vec<Uses>, Reason> {
        let image = self.in_image().map_err(|_| Reason::Failed)?;
        let of = |i: &Installed| Uses::of(i).inspect_err(|e| rouge_peer::log!("rouge-apps: what {} says of itself cannot be read: {}", i.piece, plain(e))).ok();
        Ok(account.iter().chain(&image).filter_map(of).collect())
    }

    /// The build with this commit of an app's branch, wherever its folder is:
    /// in place, or set aside while it is open.
    fn build(&self, piece: &Piece, commit: &str) -> Option<Build> {
        let in_place = [&self.account, &self.image].iter().find_map(|i| Build::read(&i.join(piece.to_string()).join(commit)));
        let aside = || std::fs::read_dir(self.account.join(".removed")).into_iter().flatten().flatten().filter_map(|f| Build::read(&f.path())).find(|b| b.commit == commit);
        in_place.or_else(aside)
    }

    /// The builds of an app that are open, the newest first, and whether one of
    /// them is not the one that is installed, or started with another build of
    /// an extension of its own than the one installed (`part`).
    fn open_builds(&self, app: &Installed, running: &[Running], installed: &dyn Fn(&str) -> Option<String>, part: &dyn Fn(&Took) -> Option<String>) -> (Vec<Open>, Or<bool>) {
        let mut open: Vec<Open> = Vec::new();
        let (mut has_other, mut is_known) = (false, true);
        for r in running.iter().filter(|r| r.id == app.piece.id) {
            let commit = if r.commit.is_empty() { Err("not-known") } else { Ok(r.commit.clone()) };
            is_known &= commit.is_ok();
            has_other |= commit.as_ref().is_ok_and(|c| installed(&r.branch).as_ref() != Some(c));
            has_other |= r.took.iter().any(|t| part(t).is_some_and(|now| now != t.commit));
            if let Some(same) = open.iter_mut().find(|o| o.commit == commit) {
                same.count += 1;
                continue;
            }
            let piece = Piece { branch: r.branch.clone(), ..app.piece.clone() };
            let build = commit.as_ref().ok().and_then(|c| self.build(&piece, c));
            open.push(Open {
                commit,
                version: build.as_ref().and_then(|b| names::clean(b.version.as_deref()?)).ok_or("not-known"),
                date: build.map(|b| b.date).ok_or("not-known"),
                count: 1,
            });
        }
        open.sort_by_key(|o| std::cmp::Reverse(o.date.unwrap_or(0)));
        (open, if has_other || is_known { Ok(has_other) } else { Err("not-known") })
    }

    /// A source that may be asked: one of the image's, on in this account,
    /// and still checked as the image has it.
    pub fn source(&self, name: &str) -> Result<(Source, Remote), Reason> {
        let source = sources::of_image(&self.folders).into_iter().find(|s| s.name == name).ok_or(Reason::UnknownSource)?;
        let remotes = self.open()?.remotes().map_err(|e| failed("the account's sources", &e))?;
        let remote = remotes.into_iter().find(|r| r.name == name && !r.is_disabled).ok_or(Reason::SourceOff)?;
        sources::check(&source, &self.account).map_err(|why| {
            rouge_peer::log!("rouge-apps: the source {name} is not used: {why}");
            Reason::BadSignature
        })?;
        Ok((source, remote))
    }

    /// Which installed apps declare a kind of link (D473): each app once, the
    /// account's copy before the image's, by what its installed build exports.
    /// It fails when the image's apps cannot be read: a second app that
    /// declares the kind could be one of them.
    pub fn links(&self, scheme: &str) -> Result<LinksAnswer, Reason> {
        let answer = |kind, apps| Ok(LinksAnswer { scheme: scheme.into(), kind, apps });
        if links::is_system(scheme) {
            return answer(KindOf::System, Vec::new());
        }
        let (account, image) = (self.in_account()?, self.in_image().map_err(|_| Reason::Failed)?);
        let (ours, theirs) = (current(&account), current(&image));
        let ids: BTreeSet<&str> = ours.keys().chain(theirs.keys()).copied().collect();
        let claimant = |id: &str| {
            let (app, place) = ours.get(id).map_or_else(|| (theirs[id], Place::Image), |app| (*app, Place::Account));
            let installation = if place == Place::Account { &self.account } else { &self.image };
            let build = installation.join(app.piece.to_string()).join(&app.commit);
            let entries = links::declaring(&build, id, scheme, &self.data)?;
            let installation = match place {
                Place::Account => install_of(&self.folder(&app.piece)).map(|(name, _)| name),
                Place::Image => Err("not-recorded"),
            };
            Ok((!entries.is_empty()).then(|| links::claimant(id, app.name.as_deref(), &app.source, place, installation, entries)))
        };
        answer(KindOf::App, links::gather(ids, claimant)?)
    }

    pub fn list(&self) -> Result<ListAnswer, Reason> {
        self.list_and(&|| {})
    }

    /// `list`, with something done between the look for the marks and the
    /// reading of what they are of: a change then, in a test.
    pub fn list_and(&self, meanwhile: &dyn Fn()) -> Result<ListAnswer, Reason> {
        self.listed(None, meanwhile)
    }

    /// One app, read now: installed, or removed with its data kept.
    pub fn read(&self, id: &str) -> Result<ReadAnswer, Reason> {
        let mut all = self.listed(Some(id), &|| {})?;
        let (app, kept) = (all.apps.pop(), all.kept.pop());
        match (&app, &kept) {
            // The system's may have it, or the kept ones, and they cannot be read.
            (None, None) if all.image_apps != "known" || all.kept_apps != "known" => Err(Reason::Failed),
            (None, None) => Err(Reason::UnknownApp),
            _ => Ok(ReadAnswer { app, kept, image_apps: all.image_apps, kept_apps: all.kept_apps, open_mark: all.open_mark }),
        }
    }

    /// `List`, of all apps or of the one that is named.
    fn listed(&self, only: Option<&str>, meanwhile: &dyn Fn()) -> Result<ListAnswer, Reason> {
        // Before anything is read: a change while this reads gives a mark that
        // is older than the answer, and the reader asks again.
        let known = sources::of_image(&self.folders);
        let look = changed::look(&self.account, &self.state, &known);
        meanwhile();
        let (account, image) = (self.in_account()?, self.in_image());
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
                            rouge_peer::log!("rouge-apps: what {} offered cannot be read: {}", s.name, plain(&e));
                            Err("not-known")
                        }
                    },
                };
                (s.name.as_str(), offered)
            })
            .collect();
        let languages = languages(&installation);
        let translation = |app: &Installed| account.iter().find(|i| i.translates(app));
        // Whether an extension that the app declares (the web engine, say) has
        // something newer at the source that it came from.
        let has_newer_part = |app: &Installed| {
            declared_of(app, &account).any(|i| offers.get(i.source.as_str()).and_then(|o| o.as_ref().ok()).is_some_and(|all| has_more(i, all.get(&i.piece), languages.as_deref()) == Ok(true)))
        };
        let update = |app: &Installed, place: Place, in_image: bool| -> Or<bool> {
            let offers = offers.get(app.source.as_str()).ok_or("unknown-source")?.as_ref().map_err(|why| *why)?;
            let commit = offers.get(&app.piece).ok_or("not-offered")?;
            match (*commit == app.commit, in_image || image.is_err()) {
                (true, _) if place == Place::Account && has_newer_part(app) => Ok(true),
                (true, _) => translation(app).filter(|_| place == Place::Account).map_or(Ok(false), |i| has_more(i, offers.get(&i.piece), languages.as_deref())),
                (false, false) => Ok(true),
                // Another build, and nothing yet that says which is newer.
                (false, true) => Err("not-known"),
            }
        };

        let copy = records::copy(&self.account);
        let kept_apps = if copy.is_ok() { "known" } else { "not-known" };
        let records = copy.unwrap_or_default();
        // One reading for the mark and for what is said of each app.
        let running = open::now();
        let open_mark = running.as_deref().map(open::mark).map_err(|why| *why);
        let running = running.unwrap_or_default();
        let (ours, theirs) = (current(&account), current(image.as_deref().unwrap_or_default()));
        let ids: BTreeSet<&str> = ours.keys().chain(theirs.keys()).copied().collect();
        let is_asked = |id: &str| only.is_none_or(|one| one == id);
        let mut apps: Vec<App> = ids
            .iter()
            .copied()
            .filter(|id| is_asked(id))
            .map(|id| {
                let (app, place) = match ours.get(id) {
                    Some(app) => (*app, Place::Account),
                    None => (theirs[id], Place::Image),
                };
                let in_image = theirs.contains_key(id);
                let given = |text: &Option<String>| text.as_deref().and_then(names::clean).ok_or("not-given");
                // The account's copy of a branch is the one that starts.
                let installed = |branch: &str| {
                    let find = |all: &[Installed]| all.iter().find(|i| i.piece.kind == Kind::App && i.piece.id == id && i.piece.branch == branch).map(|i| i.commit.clone());
                    find(&account).or_else(|| find(image.as_deref().unwrap_or_default()))
                };
                // Of an extension, the account's copy is the one that is mounted.
                let part = |t: &Took| {
                    let find = |all: &[Installed]| all.iter().find(|i| i.piece.kind == Kind::Runtime && i.piece.id == t.id && i.piece.branch == t.branch).map(|i| i.commit.clone());
                    find(&account).or_else(|| find(image.as_deref().unwrap_or_default()))
                };
                let (open, restart) = self.open_builds(app, &running, &installed, &part);
                let made = |i: &Installed| self.identified(&records, i);
                let (date, install) = match place {
                    Place::Account => (Build::read(&self.folder(&app.piece).join(&app.commit)).map(|b| b.date).ok_or("not-given"), made(app)),
                    // Not true in the image yet (T515).
                    Place::Image => (Err("not-known"), Err("not-recorded")),
                };
                let others = self.branches(&account, id).into_iter().filter(|i| i.piece != app.piece && place == Place::Account);
                App {
                    id: id.into(),
                    name: given(&app.name),
                    version: given(&app.version),
                    source: app.source.clone(),
                    commit: app.commit.clone(),
                    disk: app.disk,
                    place,
                    in_image,
                    running: !open.is_empty(),
                    update: update(app, place, in_image),
                    date,
                    installed: install.as_ref().map(|(_, when)| *when).map_err(|why| *why),
                    installation: install.map(|(name, _)| name),
                    others: others.map(|i| Other { branch: i.piece.branch.clone(), source: i.source.clone(), installation: made(i).map(|(name, _)| name) }).collect(),
                    open,
                    // Nothing seen is not nothing open.
                    restart: if open_mark.is_err() { Err("not-known") } else { restart },
                    has_data: "not-known",
                }
            })
            .collect();

        let shared = account.iter().filter(|i| i.piece.kind == Kind::Runtime).try_fold(0u64, |sum, i| sum.checked_add(i.disk).filter(|s| *s <= flatpak::SIZE_MAX));
        let sources = known
            .iter()
            .zip(look.sources)
            .map(|(s, seen)| SourceState {
                name: s.name.clone(),
                title: s.title.clone(),
                ours: s.is_ours,
                is_on: on(&s.name).is_some(),
                branch: remotes.iter().find(|r| r.name == s.name).and_then(|r| r.default_branch.clone()).ok_or("not-given"),
                catalogue: remotes.iter().find(|r| r.name == s.name).and_then(|r| catalogue(r, seen.catalogue)).ok_or("never-fetched"),
                fetch: seen.fetch,
                mark: seen.mark,
            })
            .collect();
        // The service's own home, where the folders of the apps are.
        let mut kept = records::kept(&records, &self.home, &ids);
        kept.retain(|k| is_asked(&k.id));
        let asked = apps.iter().map(|a| a.id.clone()).chain(kept.iter().map(|k| k.id.clone())).collect();
        let data = data::ask(&self.place, asked);
        let has_data = |id: &str| match data.get(id) {
            Some(Has::Yes) => "yes",
            Some(Has::No | Has::NoFolder) => "no",
            Some(Has::NotKnown) | None => "not-known",
        };
        apps.iter_mut().for_each(|a| a.has_data = has_data(&a.id));
        // One whose folder the person deleted is gone.
        kept.retain(|k| data.get(&k.id) != Some(&Has::NoFolder));
        kept.iter_mut().for_each(|k| {
            k.has_data = has_data(&k.id);
            // An old build may stay open after its program is gone.
            k.running = running.iter().any(|r| r.id == k.id);
        });
        let kept_left_out = kept.len().saturating_sub(records::KEPT_MAX) as u64;
        kept.truncate(records::KEPT_MAX);
        Ok(ListAnswer { apps, kept, kept_left_out, kept_apps, image_apps: image.map_or_else(|why| why, |_| "known"), shared_disk: shared.ok_or("not-measured"), sources, open_mark, sources_mark: look.all })
    }

    pub fn look(&self, id: &str, source: &str) -> Result<LookAnswer, Reason> {
        let (source, remote) = self.source(source)?;
        let (account, image) = (self.in_account()?, self.in_image());
        if current(image.as_deref().unwrap_or_default()).contains_key(id) {
            return Err(Reason::InImage);
        }
        let catalogue = self.own_catalogue(&source, &remote);
        std::thread::scope(|s| {
            let names = s.spawn(|| match &catalogue {
                Some(folder) => names::ask(&self.helper, folder, id),
                None => Listed::none("no-catalogue"),
            });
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

    /// The folder of the catalogue here, if the source as it is now supplied
    /// it: nothing is read from any other.
    fn own_catalogue(&self, source: &Source, remote: &Remote) -> Option<PathBuf> {
        let seen = changed::look(&self.account, &self.state, std::slice::from_ref(source)).sources.pop()?;
        let there = seen.catalogue.ok()?;
        (there.from.ok()? == seen.mark.ok()?).then(|| remote.catalogue.with_file_name(there.folder))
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
            has_runtime = !source.is_apps_only && bring(&installation, &source.name, &offered, runtime, true, &is_here, &mut brings)?
                || self.in_another(&installation, &source.name, runtime, &|_| {}, &mut |name, all| bring(&installation, name, all, runtime, true, &is_here, &mut brings))?.is_some();
        }
        bring(&installation, &source.name, &offered, &app.piece, false, &is_here, &mut brings)?;

        let installed = current(account).get(id).map(|i| i.source == source.name);
        let can = match (installed, image) {
            (Some(true), _) => Ok(Can::AlreadyInstalled),
            (Some(false), _) => Ok(Can::OtherSource),
            (None, Err(why)) => Err(*why),
            (None, Ok(_)) => reserved::is_kept(&self.reserved, id, source.is_ours).map(|is_kept| match (is_kept, has_runtime) {
                (true, _) => Can::Reserved,
                (false, false) => Can::NoRuntime,
                (false, true) => Can::Yes,
            }),
        };
        // Nothing is looked at: what Software is told must not say which
        // folders the person has.
        let (declares, folders, permissions) =
            if metadata.is_empty() { (Err("not-given"), None, Err("not-given")) } else { rules::ask_both(&self.rules, id, metadata, Vec::new(), false) };
        // Look has no first start to say whether this image asks at all.
        let asked = self.folders.asked();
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
            permissions,
            folders: folders.filter(|_| asked.iter().any(|word| word == "files")),
            asks: declares.map(|words| words.into_iter().filter(|word| asked.contains(word)).collect()),
        }))
    }

    /// Looks for a runtime in the sources other than the app's own: the one
    /// where `has_it` finds it. One that gives apps only is not asked. `on_ask`
    /// hears of the one that is waited for. One that fails has nothing to do
    /// with the app as long as another has the runtime; when none has, its
    /// failure is the answer.
    ///
    /// They are asked in order, the next one when the last has answered or
    /// after `PATIENCE`. One that is late still counts when it answers, and
    /// the first that has the runtime is taken, so a slow one can lose to a
    /// later one (T1987). The answer "none has it" waits for all.
    pub fn in_another(
        &self,
        installation: &Installation,
        own: &str,
        runtime: &Piece,
        on_ask: &dyn Fn(&str),
        has_it: &mut HasIt,
    ) -> Result<Option<String>, Error> {
        // First those that had it when they were last asked: a silent source
        // need not be waited for at all. They are asked again all the same.
        // What comes with the runtime needs the source, and there the library
        // takes one that fails for one that has nothing
        // (flatpak_dir_get_remote_state_optional).
        let had_it = |name: &str| installation.offered(name, false).is_ok_and(|all| all.iter().any(|o| o.piece == *runtime));
        let mut others = sources::of_image(&self.folders);
        others.retain(|o| o.name != own && !o.is_apps_only && self.source(&o.name).is_ok());
        others.sort_by_cached_key(|o| !had_it(&o.name));
        // A thread for each: nothing ends the library's wait for a source
        // that says nothing, so it is left behind, and ends with the process.
        let (say, heard) = mpsc::channel();
        let (mut open, mut failure) = (Vec::new(), None);
        for (at, other) in others.iter().enumerate() {
            on_ask(&other.name);
            let (say, name, account) = (say.clone(), other.name.clone(), self.account.clone());
            std::thread::spawn(move || {
                let result = Installation::at(&account).and_then(|i| i.offered(&name, true)).map(drop);
                let _ = say.send((at, result));
            });
            open.push(at);
            let is_last = at + 1 == others.len();
            let end = Instant::now() + PATIENCE;
            // The last one: all that are still open, however long.
            while if is_last { !open.is_empty() } else { open.contains(&at) } {
                let got = if is_last {
                    if !open.contains(&at) {
                        on_ask(&others[open[0]].name);
                    }
                    heard.recv().ok()
                } else {
                    heard.recv_timeout(end.saturating_duration_since(Instant::now())).ok()
                };
                let Some((who, said)) = got else { break };
                open.retain(|o| *o != who);
                let name = &others[who].name;
                // Asked again on this handle, for what comes with it.
                match said.and_then(|()| installation.offered(name, true)).and_then(|all| has_it(name, &all)) {
                    Ok(true) => return Ok(Some(name.clone())),
                    Ok(false) => {}
                    Err(e) => {
                        rouge_peer::log!("rouge-apps: {name} could not be asked for {runtime}: {}", plain(&e));
                        failure.get_or_insert(e);
                    }
                }
            }
        }
        failure.map_or(Ok(None), Err)
    }

    /// The words that the person allowed the installed app. None: they were not
    /// asked about this install yet, and what was said before is no answer, as
    /// at a start. An image that asks about nothing has no first question.
    fn allowed(&self, id: &str, place: Place) -> Or<Option<Vec<String>>> {
        if !self.folders.asks() {
            return Ok(Some(Vec::new()));
        }
        let said = bus::allowed(&self.bus, id).map_err(|e| {
            rouge_peer::log!("rouge-apps: what the person allowed {id} is not known: {e}");
            "answers-not-readable"
        })?;
        let is_this = said.installation.is_some() && said.installation == self.installation(id, place);
        Ok(is_this.then_some(said.words))
    }

    /// Which install of an app this is, as Flatpak tells it to rouge-answers
    /// (patch 0014): of the app's folder, whatever its branches.
    fn installation(&self, id: &str, place: Place) -> Option<String> {
        let base = if place == Place::Account { &self.account } else { &self.image };
        let folder = base.join("app").join(id);
        let is_there = folder.symlink_metadata().is_ok();
        is_there.then(|| install_of(&folder).map_or("none".into(), |(name, _)| name))
    }

    /// The copy of an installed app that runs.
    fn installed<'a>(id: &str, account: &'a [Installed], image: &'a Or<Vec<Installed>>) -> Result<(&'a Installed, Place), Reason> {
        match (current(account).get(id), current(image.as_deref().unwrap_or_default()).get(id)) {
            (Some(app), _) => Ok((app, Place::Account)),
            (None, Some(app)) => Ok((app, Place::Image)),
            (None, None) if image.is_err() => Err(Reason::Failed),
            (None, None) => Err(Reason::UnknownApp),
        }
    }

    /// Who an installed app is from. Whatever is not known makes it one that
    /// nobody confirmed.
    pub fn about(&self, id: &str) -> Result<AboutAnswer, Reason> {
        let (account, image) = (self.in_account()?, self.in_image());
        let (app, place) = Self::installed(id, &account, &image)?;
        let is_confirmed = sources::is_confirmed(&self.folders, &app.source, id);
        let by_name = || is_confirmed.then(|| Source { name: app.source.clone(), title: app.source.clone(), is_ours: false, is_confirmed: false, is_apps_only: false, kept: None });
        let source = sources::of_image(&self.folders).into_iter().find(|s| s.name == app.source).or_else(by_name);
        // The account's setting of it is still the image's. One that is off
        // says as much of what came from it before.
        let checked = source.as_ref().filter(|s| {
            sources::check(s, &self.account).inspect_err(|why| rouge_peer::log!("rouge-apps: who {id} is from is not known: {}: {why}", s.name)).is_ok()
        });
        let (listed, maker, publisher, is_packaged_by_source) = match checked {
            // The image's own folder holds what its build put there and nothing
            // else, whatever the build called the source.
            _ if place == Place::Image => (None, Maker::Ours, None, None),
            Some(s) if s.is_ours => (None, Maker::Ours, None, None),
            Some(s) => {
                let remotes = self.open()?.remotes().map_err(|e| failed("the account's sources", &e))?;
                let catalogue = remotes.iter().find(|r| r.name == s.name).and_then(|r| self.own_catalogue(s, r));
                let listed = catalogue.map_or(Listed::none("no-catalogue"), |folder| names::ask(&self.helper, &folder, id));
                let build = app.piece.to_string();
                // The mark that a maker verified the app, and the address with
                // it, may be the app's own word in the list of a source that
                // passes on what packages say: where the image confirms one app
                // of such a source, neither is taken. A source that the image
                // confirms as a whole is relied on to take these words out of
                // every package and to sign its list, so its mark is its own:
                // without it, the source made the package itself.
                let is_packaged_by_source = listed.has_mark(&build).filter(|_| s.is_confirmed && !is_confirmed).map(|has| !has);
                let (name, maker, publisher) = listed.maker(&build);
                let is_confirmed = is_confirmed || s.is_confirmed;
                let publisher = publisher.filter(|_| !is_confirmed || is_packaged_by_source == Some(false));
                (name, if is_confirmed { Maker::Confirmed } else { maker }, publisher, is_packaged_by_source)
            }
            None => (None, Maker::NotConfirmed, None, None),
        };
        let is_listed = listed.is_some();
        Ok(AboutAnswer {
            id: id.into(),
            name: listed.or_else(|| app.name.as_deref().and_then(names::clean)).ok_or("not-given"),
            is_listed,
            source: app.source.clone(),
            title: source.as_ref().and_then(|s| names::clean(&s.title)).ok_or("unknown-source"),
            maker,
            publisher,
            is_packaged_by_source,
            running: open::now().is_ok_and(|all| all.iter().any(|r| r.id == id)),
            // What cannot be read gives none, as an app that has none.
            reasons: app.metadata().map(|m| reasons::of(&m, &languages::read_by_person(&self.person))).unwrap_or_default(),
        })
    }

    /// `is_bare`: what the app gets before any answer of the person's, and
    /// nothing of whether they were asked.
    pub fn access(&self, id: &str, is_bare: bool) -> Result<AccessAnswer, Reason> {
        let (account, image) = (self.in_account()?, self.in_image());
        let (app, place) = Self::installed(id, &account, &image)?;
        let metadata = app.metadata().map_err(|e| {
            rouge_peer::log!("rouge-apps: what {id} says of itself cannot be read: {}", plain(&e));
            "not-readable"
        });
        let allowed = if is_bare { Ok(None) } else { self.allowed(id, place) };
        let (asks, folders, gets) = match metadata {
            Ok(metadata) => {
                let words = allowed.clone().ok().flatten().unwrap_or_default();
                // Nothing of the person's folders for Software.
                let (asks, folders, gets) = rules::ask_both(&self.rules, id, metadata, words, !is_bare);
                // Not known without the answers.
                (asks, folders, allowed.clone().and(gets))
            }
            Err(why) => (Err(why), None, Err(why)),
        };
        Ok(AccessAnswer {
            id: id.into(),
            place,
            source: app.source.clone(),
            branch: app.piece.branch.clone(),
            commit: app.commit.clone(),
            access: gets,
            first_start: if is_bare { Err("not-for-you") } else { allowed.map(|words| words.is_none()) },
            asks,
            folders,
        })
    }

    /// Fetches a source's catalogue: whether it is another one than before.
    /// `on_percent` is called whenever something came, the same percent or
    /// another.
    pub fn refresh(&self, source: &str, on_percent: &dyn Fn(u32)) -> Result<bool, Reason> {
        let (known, _) = self.source(source)?;
        let mut last = String::new();
        // Before the library reads the account's settings: a change from here
        // on leaves the source with another mark than this one.
        let before = changed::look(&self.account, &self.state, std::slice::from_ref(&known)).sources.pop();
        let installation = self.open()?;
        let result = installation.refresh(source, |percent, words| {
            // The library may repeat itself about a source that hangs.
            if words != last {
                last = words.into();
                on_percent(percent);
            }
        });
        if result.is_ok() {
            changed::fetched(&self.account, &self.state, &known, before.map_or(Err("not-known"), |b| b.mark));
        }
        result.map_err(|e| {
            // The library says the same of a source whose list it could not
            // get: asked again, that one says why.
            let why = if is_no_catalogue(&e) { installation.offered(source, true).err() } else { Some(e) };
            match why {
                Some(e) => unanswered(&format!("Refresh {source}"), &e),
                None => {
                    rouge_peer::log!("rouge-apps: Refresh {source}: it publishes no catalogue");
                    Reason::NoCatalogue
                }
            }
        })
    }
}

/// What the sources have newer: the apps, each with its source, and the ids
/// of what they share.
pub type News = (Vec<(String, String)>, Vec<String>);

/// Whether a source has what is looked for, by its name and what it offers.
type HasIt<'a> = dyn FnMut(&str, &[Offered]) -> Result<bool, Error> + 'a;

/// What is installed and has something to fetch.
pub struct Newer<'a> {
    /// Each app with its source. An app's translation is a part of it.
    pub apps: BTreeMap<String, String>,
    /// What several apps share.
    pub shared: Vec<&'a Installed>,
}

/// Whether there is something to fetch for a piece, of which its source offers
/// this build: another build than the installed one, or a language that was
/// added. Not known when only the languages can tell, and they cannot be read.
pub fn has_more(i: &Installed, offered: Option<&String>, languages: Option<&[String]>) -> Or<bool> {
    match (offered, languages) {
        (None, _) => Ok(false),
        (Some(commit), _) if *commit != i.commit => Ok(true),
        (_, Some(languages)) => Ok(i.lacks(languages)),
        (_, None) if i.is_translation() => Err("not-known"),
        (_, None) => Ok(false),
    }
}

/// What something uses that others can give: the runtime that an app names, and
/// the names of all extensions that it declares.
struct Uses {
    piece: Piece,
    source: String,
    runtime: Option<Piece>,
    extensions: Vec<String>,
}

impl Uses {
    fn read(piece: &Piece, source: &str, metadata: &KeyFile) -> Result<Uses, Error> {
        let runtime = metadata.value("Application", "runtime").ok().and_then(|r| Piece::runtime(&r));
        Ok(Uses { piece: piece.clone(), source: source.into(), runtime, extensions: framework::extensions(metadata)? })
    }

    fn of(i: &Installed) -> Result<Uses, Error> {
        Uses::read(&i.piece, &i.source, &KeyFile::read(&i.metadata()?)?)
    }

    /// Whether a source that gives apps only may not give it this: the runtime
    /// that it runs on, wherever the app is from, or, for something from another
    /// source, an extension of a name that it declares, or below one.
    fn takes(&self, piece: &Piece, from: &str) -> bool {
        let is_extension = |name: &String| piece.id.strip_prefix(name.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'));
        self.runtime.as_ref() == Some(piece) || self.source != from && self.extensions.iter().any(is_extension)
    }
}

/// Whether this is no app, and from a source that gives apps only.
fn is_part_of_apps_only(sources: &[Source], piece: &Piece, from: &str) -> bool {
    piece.kind == Kind::Runtime && sources.iter().any(|s| s.name == from && s.is_apps_only)
}

/// The ids of the installed apps that came from a source.
fn apps_from<'a>(source: &'a str, account: &'a [Installed]) -> impl Iterator<Item = &'a str> {
    account.iter().filter(move |i| i.piece.kind == Kind::App && i.source == source).map(|i| i.piece.id.as_str())
}

/// What is installed of the extensions that an app declares.
fn declared_of<'a>(app: &Installed, all: &'a [Installed]) -> impl Iterator<Item = &'a Installed> {
    let metadata = app.metadata().ok().and_then(|m| KeyFile::read(&m).ok());
    let declared = metadata.and_then(|m| framework::declared(&m, &flatpak::arch())).unwrap_or_default();
    all.iter().filter(move |i| declared.contains(&i.piece))
}

/// The person's languages. None when they cannot be read, which stops nothing
/// else.
pub fn languages(installation: &Installation) -> Option<Vec<String>> {
    installation.languages().inspect_err(|e| rouge_peer::log!("rouge-apps: the account's languages cannot be read: {}", plain(e))).ok()
}

/// An install of a branch, told from any other of the same, and when it was
/// made: Flatpak makes the branch's folder at the install, keeps it through
/// updates, and takes it away with the app. So its number and its birth say
/// which one this is, also for an install from a terminal, and nothing has to
/// be written down.
pub fn install_of(folder: &Path) -> Or<(String, u64)> {
    let of = || {
        let folder = std::fs::symlink_metadata(folder).ok()?;
        let born = folder.created().ok()?.duration_since(UNIX_EPOCH).ok()?;
        Some((format!("{:x}-{:x}", folder.ino(), born.as_nanos()), born.as_secs()))
    };
    of().ok_or("not-recorded")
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
pub fn pick<'a>(offered: &'a [Offered], id: &str, default: Option<&str>) -> Option<&'a Offered> {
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

fn catalogue(remote: &Remote, there: Or<changed::There>) -> Option<Catalogue> {
    let asked = std::fs::metadata(&remote.asked).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
    let has_it = |folder: &Path| folder.join("appstream.xml.gz").is_file();
    // The folder itself, not the link that leads there now: the mark and what
    // is read under the path are then of one catalogue. One that went since it
    // was seen is named by the link again, and by no mark.
    let seen = there.map(|c| (remote.catalogue.with_file_name(c.folder), c.mark, c.from)).ok().filter(|(folder, ..)| has_it(folder));
    let (path, mark, source_mark) = match seen {
        Some((folder, mark, from)) => (folder, Ok(mark), from),
        None if has_it(&remote.catalogue) => (remote.catalogue.clone(), Err("not-known"), Err("not-known")),
        None => return None,
    };
    Some(Catalogue { path: path.to_string_lossy().into_owned(), asked, mark, source_mark })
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
pub fn plain(e: &Error) -> String {
    e.to_string().escape_debug().take(500).collect()
}

fn failed(what: &str, e: &Error) -> Reason {
    rouge_peer::log!("rouge-apps: {what}: {}", plain(e));
    Reason::Failed
}

fn unanswered(what: &str, e: &Error) -> Reason {
    let reason = reason(e, is_offline);
    rouge_peer::log!("rouge-apps: {what}: {reason:?}: {}", plain(e));
    reason
}
