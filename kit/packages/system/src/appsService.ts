// The system's apps service, com.rougeos.Apps (T807), as an app reads it: what is installed, what an
// app of a source is, and a source's catalogue fetched again. One file for every app that asks it
// (Software, Settings), so that a change of the service is made here once (T817). Its names
// and types are those of its interface file in os/services/apps, which test/appsService.test.mjs
// holds this file to.
//
// Two rules of the service hold for every answer. A field it cannot give is left out, with the
// reason beside it: that is a `Given`, never an empty text or a zero. And it may say more than it
// used to: a field not known here is passed over, and a reason not known here is `not-known`.
//
// What an app may do comes in two answers of one shape: `look`'s is what the build that the source
// offers would get here, `access`'s what the installed one has now. What the person granted the app
// earlier counts in both. Each names the build it speaks of (`source` and `commit`).
// Every name in them comes from a stranger's package: draw it as plain text, cut to a length. The names
// and versions of installed and removed apps come here already on one line, without the characters
// that turn the direction of writing, and cut to 200 characters.
import { callService, type ServiceAddress, type ServiceMethod, type ServiceResult } from "./serviceCall.ts";
import { countOf, fieldsOf, foldersOf, listOf, oneOf, textOf, truthOf, type Fields } from "./serviceRead.ts";
import { cleaned } from "./strangerName.ts";

/** A value, or why there is none. `not-known`: the service cannot tell, or gives a reason that this
 *  file does not have yet. */
export type Given<T, Reason extends string> =
  | { readonly kind: "value"; readonly value: T }
  | { readonly kind: "missing"; readonly reason: Reason | "not-known" };

export interface InstalledApp {
  readonly id: string;
  readonly name: Given<string, "not-given">;
  readonly version: Given<string, "not-given">;
  /** The source it came from: one that `sources` may not list. */
  readonly source: string;
  /** The exact build. */
  readonly commit: string;
  /** Bytes, without the runtimes it shares with others. */
  readonly disk: number;
  /** Which copy runs: the person's, or the one that comes with the system. */
  readonly place: "account" | "image";
  /** The system carries a copy, whichever one runs. `undefined`: not known (`imageApps`), which is
   *  shown as that and never as "it does not". */
  readonly isInImage: boolean | undefined;
  /** `undefined`: none was seen and what is open cannot be told (`openMark`), which is not "no". */
  readonly isRunning: boolean | undefined;
  /** Whether its source has an update for it, as of when the source was last asked. That can be language
   *  files alone, for the build that is installed. */
  readonly hasUpdate: Given<boolean, "never-asked" | "not-offered" | "unknown-source" | "source-off">;
  /** When the installed build was made: seconds since 1970. */
  readonly builtAt: Given<number, "not-given">;
  /** When it was installed: seconds since 1970. */
  readonly installedAt: Given<number, "not-recorded">;
  /** Tells this install from any other: kept through updates, another after a reinstall, and also
   *  after the account was restored or copied to another disk, so do not keep it. `not-recorded`: a
   *  copy that comes with the system. `update` and `remove` take `installationsOf`, not this. */
  readonly installation: Given<string, "not-recorded">;
  /** Its other branches in the account, which share its data. Empty for nearly every app. Missing
   *  only for a service that does not tell, which is never "there are none". */
  readonly otherBranches: Given<readonly AppBranch[], never>;
  /** The builds of it that are open, the newest first; empty when it is not running. Missing: none
   *  was seen and it cannot be told. */
  readonly openBuilds: Given<readonly OpenBuild[], never>;
  /** An open build is not the installed one: the next start uses the new one. */
  readonly needsRestart: Given<boolean, never>;
  /** Whether the app's own folder has data. `undefined`: it cannot be told, which is shown as that
   *  and never as "it has none". */
  readonly hasData: boolean | undefined;
}

/** An app that was removed and whose data is kept. */
export interface KeptApp {
  readonly id: string;
  /** As the app's own files said: a stranger's text. */
  readonly name: Given<string, "not-given">;
  /** The file of the picture it had, in its folder. */
  readonly icon: Given<string, "not-given">;
  /** When it was removed: seconds since 1970. */
  readonly removedAt: number;
  /** Every branch it had. */
  readonly branches: readonly KeptBranch[];
  /** As `InstalledApp.hasData`. */
  readonly hasData: boolean | undefined;
  /** An older build of it is still open. `undefined`: none was seen and what is open cannot be told,
   *  which is not "no". */
  readonly isRunning: boolean | undefined;
}

/** A branch of a removed app, as it was. */
export interface KeptBranch {
  readonly branch: string;
  readonly source: string;
  readonly installation: string;
}

/** Another branch of an installed app, in the account. */
export interface AppBranch {
  readonly branch: string;
  readonly source: string;
  /** As the app's own. */
  readonly installation: Given<string, "not-recorded">;
}

/** A build of an app that is open. */
export interface OpenBuild {
  readonly commit: Given<string, never>;
  readonly version: Given<string, never>;
  /** When it was made: seconds since 1970. */
  readonly builtAt: Given<number, never>;
  /** How many times it is open. */
  readonly count: number;
}

/** What `update` and `remove` take for `app`: its installation and those of its other branches.
 *  `undefined`: not all of them are known, or two branches claim one, and then no part of them will
 *  do. */
export function installationsOf(app: Pick<InstalledApp, "installation" | "otherBranches">): readonly string[] | undefined {
  if (app.otherBranches.kind !== "value") return undefined;
  const all = [app.installation, ...app.otherBranches.value.map((other) => other.installation)];
  const known = all.flatMap((installation) => (installation.kind === "value" ? [installation.value] : []));
  return new Set(known).size === all.length ? known : undefined;
}

/** What a reading of one app could not see. `image-apps`: which apps the system itself carries, so a
 *  copy may stand behind this one. `kept-apps`: the index of the removed apps, so more may be kept than
 *  it says. `open-apps`: what is open, so it may be running. */
export type AppGap = "image-apps" | "kept-apps" | "open-apps";

/** An app that `read` found. With anything in `incomplete`, do not offer to remove it or to erase its
 *  data as if it were known to be safe. */
export type FoundApp =
  | { readonly kind: "installed"; readonly app: InstalledApp; readonly incomplete: readonly AppGap[] }
  | { readonly kind: "kept"; readonly app: KeptApp; readonly incomplete: readonly AppGap[] };

/** One app, read now (`readApp`). */
export type AppReading =
  | FoundApp
  /** In neither list: the service's `UnknownApp`, which it says only when it could read both the
   *  system's apps and the kept ones. It does not say that data was erased. */
  | { readonly kind: "neither" }
  /** No reading: nothing is known of the app, not even that it is gone. `result` says why. */
  | { readonly kind: "failed"; readonly result: Exclude<ServiceResult<FoundApp>, { readonly kind: "done" }> };

export interface AppCatalogue {
  /** The folder of its files: of this catalogue alone, and gone once another one is there. */
  readonly path: string;
  /** When the source last answered: seconds since 1970. */
  readonly askedAt: number;
  /** Which catalogue it is. Only compare it. */
  readonly mark: Given<string, never>;
  /** The `mark` of the source that supplied it. The catalogue is the source's only when this is
   *  there and equals the source's own `mark`. */
  readonly sourceMark: Given<string, "not-known">;
}

/** Why a source's catalogue is not here yet, or is not a newer one. `fetching`: the service is at it.
 *  `offline`. `failed`: it is tried again later. `metered`: the connection costs, so it is not fetched
 *  by itself; `refresh` fetches it all the same, so call that only when the person asks. `not-known`:
 *  a word that this file does not have, which is none of the others. */
export type CatalogueFetch = "fetching" | "offline" | "failed" | "metered" | "not-known";

export interface AppSource {
  /** What `look` and `refresh` take. */
  readonly name: string;
  readonly title: string;
  readonly isOurs: boolean;
  /** False once it was turned off or removed in this account. */
  readonly isOn: boolean;
  /** Its default branch. A source can offer an app in more than one: `look`
   *  takes this one, else `stable`, else the first by name. In the catalogue's files, an app's
   *  entry for a branch is the one whose flatpak bundle is app/ID/ARCH/BRANCH. */
  readonly branch: Given<string, "not-given">;
  readonly catalogue: Given<AppCatalogue, "never-fetched">;
  /** Said only while the catalogue is missing or old, and it can stand beside an old one, which is
   *  still to be shown. `undefined`: nothing is said, as by a service older than the word. When it
   *  changes, `watch` says another `sourcesMark`. */
  readonly catalogueFetch: CatalogueFetch | undefined;
  /** Which source this is, under this name, on or off. Only compare it. Missing: it cannot be told,
   *  so hold back what was read of it before. */
  readonly mark: Given<string, never>;
}

export interface InstalledApps {
  /** One for each id. */
  readonly apps: readonly InstalledApp[];
  /** Removed apps whose data is kept, none of them in `apps`. Missing: the service does not tell, or
   *  could not read them and has none to show: never "there are none". */
  readonly kept: Given<readonly KeptApp[], never>;
  /** Whether the index of the kept apps could be read. With `not-known`, `kept` may lack some. */
  readonly keptApps: "known" | "not-known";
  /** How many more are kept than `kept` has. */
  readonly keptLeftOut: Given<number, never>;
  /** Whether the apps that come with the system could be read. With `not-known`, `apps` may lack some
   *  of them, and a copy in the account may hide one. A system that comes with none is `known`. */
  readonly imageApps: "known" | "not-known";
  /** Bytes that the runtimes and extensions in the account take, all together. */
  readonly sharedDisk: Given<number, "not-measured">;
  readonly sources: readonly AppSource[];
  /** A mark of the builds that are open now. When `watch` says another one, read `list` again. Only
   *  compare it. Missing: it cannot be told, which does not mean that nothing is open. */
  readonly openMark: Given<string, never>;
  /** One mark of all the sources, their catalogues with them. When `watch` says another one, read
   *  `list` again. Only compare it. */
  readonly sourcesMark: Given<string, never>;
}

/** What else an app brings, as the machine lacks it. */
export interface AppExtra {
  readonly id: string;
  readonly branch: string;
  readonly download: number;
  readonly disk: number;
  /** Only the person's languages are fetched, far less than the sizes say: not for a sum. */
  readonly isPartial: boolean;
}

/** Something an app can be let do, in Flatpak's own words. What is not known here is passed on as
 *  it is, so that a page can show it: never leave one out. */
export interface AppPermission {
  /** `unknown`: a kind that the service, or this file, does not have. */
  readonly kind:
    | "share" | "socket" | "device" | "feature" | "folder" | "session_name" | "system_name" | "accessibility_name" | "policy" | "usb" | "unknown";
  /** `network`, `wayland`, `dri`, `~/files`, `org.example.Name`. */
  readonly name: string;
  /** A folder's: `read`, `write` (and read), `create` (and write). A name's: `see`, `talk`, `own`. For
   *  `policy` and `unknown`, the value. */
  readonly level: string | undefined;
  /** It holds only while one of these is true (`has-wayland`, `!has-wayland`). Empty: always. */
  readonly onlyIf: readonly string[];
}

export interface GivenPermission {
  readonly what: AppPermission;
  /** What gives it: `app`, the app's own wish; `image`, every app has it here; `account`, a setting
   *  of this account. */
  readonly from: "app" | "image" | "account" | "not-known";
  /** The app asks for it, or for less of it, whatever gives it. */
  readonly isAsked: boolean;
}

export interface RefusedPermission {
  /** As the app asks for it. */
  readonly what: AppPermission;
  /** What it gets of it, each also in `gets`. Empty: nothing of it. */
  readonly part: readonly AppPermission[];
}

/** An app that asks for nothing has nothing in `refused`, and nothing in `gets` that is asked. What
 *  an app must ask the person for while it runs (a file, the camera, a notification) is not in here:
 *  an empty `gets` means nothing without asking, never nothing at all. */
export interface AppPermissions {
  readonly gets: readonly GivenPermission[];
  readonly refused: readonly RefusedPermission[];
}

/** A folder that a build asks for with `files`: what is asked, not what the person granted. */
export interface OfferedFolder {
  readonly name: string;
  readonly level: "read" | "write";
}

/** The same of the installed build, which also says whether the person has it. The build offered
 *  online never does: the store is not told which folders a person has. */
export interface InstalledFolder extends OfferedFolder {
  /** The person has no such folder now, or something else stands in its place. Left out: it is there,
   *  or that is not known. */
  readonly isMissing?: boolean;
}

export interface InstalledAccess {
  readonly id: string;
  readonly place: "account" | "image";
  /** The installed build: another than `look`'s when the source offers a newer one. */
  readonly source: string;
  readonly branch: string;
  readonly commit: string;
  /** To Software, which is not told the person's answers, this is what the build gets before any
   *  answer: what belongs to a word of `asks` and is in `refused` there was not refused by the person. */
  readonly access: Given<AppPermissions, "not-readable" | "rules-not-readable" | "answers-not-readable" | "too-many">;
  /** Whether the first permission question is still pending for this install. Even when true, there
   *  is a question only if `asks` is nonempty. A start at sign-in can skip questions. Software is not
   *  told: it always reads as `not-known`, which is neither yes nor no. */
  readonly isFirstStart: Given<boolean, "answers-not-readable">;
  /** The permissions this build declares for the first start, in order. An empty list means none. */
  readonly asks: Given<readonly string[], "not-readable">;
  /** The folders this build asks for, where `asks` has `files`. Left out: all of them to see and
   *  change, also from a service that does not say folders. */
  readonly folders?: readonly InstalledFolder[] | "not-known";
}

export interface AppAbout {
  readonly id: string;
  /** Only `source` names the app from the signed catalogue. An app can call itself anything. */
  readonly name: Given<{ readonly text: string; readonly from: "source" | "app" | "not-known" }, "not-given">;
  readonly source: string;
  /** The source's title. */
  readonly title: Given<string, "unknown-source">;
  readonly maker: "ours" | "confirmed" | "not_confirmed";
  /** The website or account the source checked. Only given for a confirmed maker. */
  readonly publisher: string | undefined;
  /** True: the source made the package and the maker has not verified the app. False: the maker did.
   *  `undefined`: not known. Only given for a confirmed maker. */
  readonly isPackagedBySource: boolean | undefined;
  /** False also when the service cannot tell. */
  readonly isRunning: boolean;
  /** Empty when its package gives none. A permission that is missing here may still be asked for. */
  readonly reasons: readonly AppReason[];
}

/** Why an app wants a permission, in its own words and in the person's language. Nobody has checked
 *  the text, so never show it as the system's. */
export interface AppReason {
  /** The permission, such as `microphone`. */
  readonly word: string;
  /** One line. */
  readonly text: string;
}

export interface OfferedApp {
  readonly id: string;
  readonly source: string;
  /** The one that all of this is about, and that an install would take. */
  readonly branch: string;
  readonly name: Given<string, "no-catalogue" | "not-listed">;
  readonly developer: Given<string, "no-catalogue" | "not-listed">;
  /** To be shown only: the newest in the catalogue as last fetched, which can be older than
   *  `commit`. A build is told from another by its source and commit. */
  readonly version: Given<string, "no-catalogue" | "not-listed" | "not-given">;
  readonly commit: string;
  /** Bytes, for the app alone; the most it can be. */
  readonly download: number;
  readonly disk: number;
  readonly brings: readonly AppExtra[];
  /** Whether it can be installed, or why not. Only `yes` is a yes: `not-known` when the apps that
   *  come with the system could not be read. */
  readonly can: "yes" | "AlreadyInstalled" | "OtherSource" | "Reserved" | "NoRuntime" | "not-known";
  /** What this build would get here. `not-given`: the source does not say. `rules-not-readable`: this
   *  computer's own rules cannot be read, and an app started now gets nothing; it was not refused
   *  anything. `too-many`: more than the service passes on, which is never a part of the list. */
  readonly permissions: Given<AppPermissions, "not-given" | "not-readable" | "rules-not-readable" | "too-many">;
  /** What the person will be asked at the first start here, in order. What belongs to such a word is
   *  in `refused` too, as nobody has said yes yet, and is not refused for good. An empty list means
   *  every refusal stands, also for an app that declares words on a system that asks no such
   *  question (unlike `InstalledAccess.asks`): no permission is asked about. Whether the publisher is
   *  confirmed is a question of its own and may still come. */
  readonly asks: Given<readonly string[], "not-given" | "not-readable">;
  /** The folders this build asks for, where `asks` has `files`. Left out: all of them to see and
   *  change, also from a service that does not say folders. */
  readonly folders?: readonly OfferedFolder[] | "not-known";
}

export type CatalogueRefresh =
  /** `waiting`: another source's refresh is running. */
  | { readonly step: "waiting" | "asking" }
  /** 0 to 100: it never goes down, and may stand still. */
  | { readonly step: "fetching"; readonly percent: number }
  | { readonly step: "done"; readonly hasChanged: boolean }
  /** A step this app does not know: work goes on. */
  | { readonly step: "not-known" };

const ERRORS = [
  "Offline", "SourceDown", "BadSignature", "UnknownSource", "SourceOff", "UnknownApp", "InImage", "NoCatalogue", "NoRoom", "Reserved",
  "AlreadyInstalled", "OtherSource", "NotInstalled", "Changed", "Busy", "UnknownJob", "TooLate", "NoRuntime", "NoFramework", "Interrupted",
  "BadRequest", "NotAllowed", "Failed",
] as const;

/** The errors of `appsService`, without the interface's name: of a call, and of a failed job. */
export type AppsServiceError = (typeof ERRORS)[number];

/** A change to an app, as the service tells it (`watch`). Find yours by `job`, never by the order of
 *  things: `watch` can tell that a job is done before the call that began it has returned. */
export type AppJob = {
  /** What that call answered, and what `cancel` takes. Never comes back, also after a restart. */
  readonly job: string;
  readonly kind: "install" | "update" | "updateAll" | "remove" | "not-known";
  /** `many`: all of `updateAll`. `shared`: an update of what several apps need. */
  readonly appId: Given<string, "many" | "shared">;
  /** The source of a job about one app, where the service gives it: none for `updateAll`'s own, and
   *  today none for a `remove` made again after the app was removed (`done`, `hasChanged` false: it is
   *  gone already). Never drop a row for it. */
  readonly source: string | undefined;
  /** `itself`: the service's own updates. Who else asked reads as `person`. */
  readonly by: "person" | "itself";
} & (
  /** `not-known`: a step this app does not know, so it is not over as far as the app can tell. `cancel`
   *  works until `installing` or `removing`. */
  | { readonly step: "waiting" | "installing" | "removing" | "cancelled" | "not-known" }
  /** `waitsFor`: the name of another source that is asked for the framework the app needs, as the app's
   *  own does not have it. `undefined` while no other is asked. */
  | { readonly step: "preparing"; readonly waitsFor: string | undefined }
  /** 0 to 100. It goes down only if the job waited in between: one of the service's own goes back to
   *  `waiting` when the person asks for something, and its percent then starts again. */
  | { readonly step: "downloading"; readonly percent: number }
  /** `needsRestart`: the app is open with the build from before. */
  | { readonly step: "done"; readonly hasChanged: boolean; readonly needsRestart: boolean }
  /** `tooOld`: which of the two has to be made anew. A later try can help with the framework. */
  | { readonly step: "failed"; readonly error: "NoFramework"; readonly tooOld: "app" | "framework" | "not-known" }
  /** `Offline`, `SourceDown` and `BadSignature` can be about another source than the app's own, where
   *  what the app needs was looked for: do not name `source` with them. */
  | { readonly step: "failed"; readonly error: Exclude<AppsServiceError, "NoFramework"> }
);

export interface AppJobs {
  /** The newest first, the whole list each time. An ended job stays for ten minutes; a part of an
   *  `updateAll`, as long as the whole runs. */
  readonly jobs: readonly AppJob[];
  /** Whether the service makes updates by itself. `not-readable`: what was saved cannot be read, and
   *  no updates are made until it is set again. Show what this says, not what was pressed. */
  readonly updates: Given<"on" | "off", "not-readable">;
  /** As `list`'s `openMark`, of this moment. */
  readonly openMark: Given<string, never>;
  /** As `list`'s `sourcesMark`, of this moment. */
  readonly sourcesMark: Given<string, never>;
}

const NAME = "com.rougeos.Apps";
/** Its name until D227's prefix. It goes once the image's service answers to the other. */
const FORMER_NAME = "io.rouge.Apps";
const service: ServiceAddress = { interface: NAME, formerInterface: FORMER_NAME, socket: { perPerson: "rouge-apps/apps" } };

/** What `install`, `update`, `updateAll` and `remove` answer is the job, at once: it goes on when the
 *  app leaves. After a lost answer (`unknown`) make the same call again: while its job waits or runs
 *  it gives that job. */
export const appsService: {
  readonly list: ServiceMethod<Record<string, never>, InstalledApps>;
  /** One app, read now. Ask through `readApp`, which tells "in neither list" from a failure. */
  readonly read: ServiceMethod<{ readonly id: string }, FoundApp>;
  readonly look: ServiceMethod<{ readonly id: string; readonly source: string }, OfferedApp>;
  /** What an installed app has now. */
  readonly access: ServiceMethod<{ readonly id: string }, InstalledAccess>;
  /** Who an installed app is from. */
  readonly about: ServiceMethod<{ readonly id: string }, AppAbout>;
  /** Goes on when nobody follows it; asked again meanwhile, it joins the one that runs. */
  readonly refresh: ServiceMethod<{ readonly source: string }, CatalogueRefresh>;
  /** Follow it (`followService`) for every change, or ask once (`callService`). At most eight
   *  follow at a time: `Busy`. */
  readonly watch: ServiceMethod<Record<string, never>, AppJobs>;
  /** `commit` is the one that `look` answered: the job fails with `Changed` if it is another by then. */
  readonly install: ServiceMethod<{ readonly id: string; readonly source: string; readonly commit: string }, { readonly job: string }>;
  /** Every installed branch. With `installations` (`installationsOf`), only if they are still those. */
  readonly update: ServiceMethod<{ readonly id: string; readonly installations?: readonly string[] }, { readonly job: string }>;
  /** A job for the whole and one for each part, which does not say that it is one: show each error on
   *  its app. The whole fails when it had parts and none was done, with the first of their errors,
   *  `Offline` before the others. If some were done it is done, and each part that failed says so in
   *  its own row. */
  readonly updateAll: ServiceMethod<Record<string, never>, { readonly job: string }>;
  /** Every branch, and never the app's data. `installations` is `installationsOf` the app as shown:
   *  `Changed` if another set is installed, and then ask the person again. */
  readonly remove: ServiceMethod<{ readonly id: string; readonly installations: readonly string[] }, { readonly job: string }>;
  /** Until the job is installing or removing; then `TooLate`. */
  readonly cancel: ServiceMethod<{ readonly job: string }, Record<string, never>>;
  /** Answers what was saved. With no answer, or an `unknown` result, it is not known which value
   *  holds: open a new `watch` and believe its first answer. */
  readonly setUpdates: ServiceMethod<{ readonly on: boolean }, Pick<AppJobs, "updates">>;
} = {
  list: { service, method: "List", read: readInstalled },
  read: { service, method: "Read", read: readFound },
  // It asks the network, and answers within 30 s.
  look: { service, method: "Look", read: readOffered, timeoutMs: 35_000 },
  access: { service, method: "Access", read: readAccess },
  // Reading the source's local catalogue can take 20 s.
  about: { service, method: "About", read: readAbout, timeoutMs: 25_000 },
  // It gives a step at least every 10 s.
  refresh: { service, method: "Refresh", read: readRefresh, timeoutMs: 30_000 },
  // It gives the list at least every 10 s.
  watch: { service, method: "Watch", read: readWatch, timeoutMs: 30_000 },
  install: { service, method: "Install", read: readStarted },
  update: { service, method: "Update", read: readStarted },
  updateAll: { service, method: "UpdateAll", read: readStarted },
  remove: { service, method: "Remove", read: readStarted },
  cancel: { service, method: "Cancel", read: readNothing },
  // It can take up to 30 s; only after that is it not known which value holds.
  setUpdates: { service, method: "SetUpdates", read: readSetting, timeoutMs: 35_000 },
};

/** Which of the service's errors `error` names (a result's `error`); `Failed` for one not known. */
export function appsServiceError(error: string): AppsServiceError {
  return ERRORS.find((e) => error === `${NAME}.${e}` || error === `${FORMER_NAME}.${e}`) ?? "Failed";
}

/** One app as it is now, installed or removed with its data kept. Follow `followAppChanges` to know
 *  when what this answered no longer holds. A service from before `Read` is `failed`. */
export async function readApp(id: string, options: { readonly signal?: AbortSignal } = {}): Promise<AppReading> {
  const result = await callService(appsService.read, { id }, options);
  if (result.kind === "done") return result.value;
  return result.kind === "failed" && appsServiceError(result.error) === "UnknownApp" ? { kind: "neither" } : { kind: "failed", result };
}

//
// The readers. Each throws at an answer without what the page promises.
//

function percentOf(v: unknown): number {
  const percent = countOf(v);
  if (percent > 100) throw new Error("not a percentage");
  return percent;
}

/** The field or its reason. Both at once is no answer. Neither is `not-known`: a service older than
 *  this file has no word for a field it never heard of. */
function given<T, Reason extends string>(o: Fields, name: string, read: (v: unknown) => T, reasons: readonly Reason[]): Given<T, Reason> {
  const reason = o[`${name}_missing`];
  if (o[name] !== undefined && reason !== undefined) throw new Error("a value, and a reason for none");
  return o[name] === undefined
    ? { kind: "missing", reason: reason === undefined ? "not-known" : oneOf(textOf(reason), reasons) }
    : { kind: "value", value: read(o[name]) };
}

/** A field that has no reason beside it, as it is always there: missing from a service that is older
 *  than the field. */
function told<T>(v: unknown, read: (v: unknown) => T): Given<T, never> {
  return v === undefined ? { kind: "missing", reason: "not-known" } : { kind: "value", value: read(v) };
}

/** `given` for a text. The service never gives an empty one; if it does, that reads as none, so that
 *  one app without a name does not cost the person the whole list. */
function givenText<Reason extends string>(o: Fields, name: string, reasons: readonly Reason[]): Given<string, Reason> {
  return given(o[name] === "" ? { ...o, [name]: undefined } : o, name, textOf, reasons);
}

function readInstalled(answer: unknown): InstalledApps {
  const o = fieldsOf(answer);
  // A service older than the field reads as `not-known` too: it cannot say that it saw them all.
  const imageApps = oneOf(o.image_apps, ["known"]);
  const openMark = givenText(o, "open_mark", []);
  const keptApps = oneOf(o.kept_apps, ["known"]);
  const kept = told(o.kept, (v) => listOf(v, (item) => readKept(item, openMark.kind === "value")));
  const isNoneUnread = keptApps === "not-known" && kept.kind === "value" && kept.value.length === 0;
  return {
    apps: firstOfEach(listOf(o.apps, (item) => readInstalledApp(item, imageApps === "known", openMark.kind === "value"))),
    imageApps,
    kept: isNoneUnread ? { kind: "missing", reason: "not-known" } : kept,
    keptApps,
    keptLeftOut: told(keptApps === "known" ? o.kept_left_out : undefined, countOf),
    sharedDisk: given(o, "shared_disk", countOf, ["not-measured"]),
    sources: listOf(o.sources, readSource),
    openMark,
    sourcesMark: givenText(o, "sources_mark", []),
  };
}

/** `Read`'s answer: one of `app` and `kept`, and List's words for what it could not see. A service
 *  that does not send those words has not said that it saw everything. */
function readFound(answer: unknown): FoundApp {
  const o = fieldsOf(answer);
  const isImageKnown = oneOf(o.image_apps, ["known"]) === "known";
  const isKeptKnown = oneOf(o.kept_apps, ["known"]) === "known";
  const isOpenKnown = givenText(o, "open_mark", []).kind === "value";
  const incomplete = ([["image-apps", isImageKnown], ["kept-apps", isKeptKnown], ["open-apps", isOpenKnown]] as const)
    .flatMap(([gap, isKnown]) => (isKnown ? [] : [gap]));
  if ((o.app == null) === (o.kept == null)) throw new Error("one of an installed and a kept app");
  return o.app == null
    ? { kind: "kept", app: readKept(o.kept, isOpenKnown), incomplete }
    : { kind: "installed", app: readInstalledApp(o.app, isImageKnown, isOpenKnown), incomplete };
}

/** A stranger's text as it can be shown: one line, no characters that turn the direction of writing,
 *  and not without end. */
function shownText(v: unknown): string {
  return Array.from(cleaned(textOf(v))).slice(0, 200).join("");
}

/** `givenText` for a text of an app's own. */
function givenShown<Reason extends string>(o: Fields, name: string, reasons: readonly Reason[]): Given<string, Reason> {
  const value = typeof o[name] === "string" && o[name] !== "" ? shownText(o[name]) : o[name];
  return givenText({ ...o, [name]: value }, name, reasons);
}

function placeOf(v: unknown): "account" | "image" {
  const place = oneOf(v, ["account", "image"]);
  if (place === "not-known") throw new Error("not a place");
  return place;
}

let isRepeatSaid = false;

/** The service gives an id once. A second row of it is left out here, so that no app has to choose
 *  between two, and the first one's other branches are then not known: the second may be of an
 *  installation that the first does not name, and a removal must not take a part. Said once in the
 *  log, without the name, which is a stranger's. */
function firstOfEach(apps: readonly InstalledApp[]): readonly InstalledApp[] {
  const seen = new Set<string>();
  const repeated = new Set<string>();
  const first = apps
    .filter(({ id }) => (seen.has(id) ? !repeated.add(id) : seen.add(id)))
    .map((app): InstalledApp => (repeated.has(app.id) ? { ...app, otherBranches: { kind: "missing", reason: "not-known" } } : app));
  if (first.length < apps.length && !isRepeatSaid) {
    isRepeatSaid = true;
    console.warn("[system] the apps service listed an app twice: the first row of each is used");
  }
  return first;
}

function readInstalledApp(item: unknown, isImageKnown: boolean, isOpenKnown: boolean): InstalledApp {
  const o = fieldsOf(item);
  const isInImage = truthOf(o.in_image);
  const isRunning = truthOf(o.running);
  const openBuilds = told(o.open, (v) => listOf(v, readOpenBuild));
  return {
    id: textOf(o.id),
    name: givenShown(o, "name", ["not-given"]),
    version: givenShown(o, "version", ["not-given"]),
    source: textOf(o.source),
    commit: textOf(o.commit),
    disk: countOf(o.disk),
    place: placeOf(o.place),
    // The service says no for one it did not see.
    isInImage: isInImage || isImageKnown ? isInImage : undefined,
    isRunning: isRunning || isOpenKnown ? isRunning : undefined,
    hasUpdate: given(o, "update", truthOf, ["never-asked", "not-offered", "unknown-source", "source-off"]),
    builtAt: given(o, "date", countOf, ["not-given"]),
    installedAt: given(o, "installed", countOf, ["not-recorded"]),
    installation: givenText(o, "installation", ["not-recorded"]),
    otherBranches: told(o.others, (v) => listOf(v, readBranch)),
    openBuilds: !isOpenKnown && openBuilds.kind === "value" && openBuilds.value.length === 0 ? { kind: "missing", reason: "not-known" } : openBuilds,
    needsRestart: given(o, "restart", truthOf, []),
    hasData: hasDataOf(o.has_data),
  };
}

/** `yes`, `no`, or a word that is neither: `not-known`, as is a service that does not say. */
function hasDataOf(v: unknown): boolean | undefined {
  const word = v === undefined ? "not-known" : oneOf(v, ["yes", "no"]);
  return word === "not-known" ? undefined : word === "yes";
}

function readKept(item: unknown, isOpenKnown: boolean): KeptApp {
  const o = fieldsOf(item);
  const isRunning = o.running === undefined ? undefined : truthOf(o.running);
  return {
    id: textOf(o.id),
    name: givenShown(o, "name", ["not-given"]),
    icon: givenText(o, "icon", ["not-given"]),
    removedAt: countOf(o.removed),
    branches: listOf(o.branches, readKeptBranch),
    hasData: hasDataOf(o.has_data),
    isRunning: isRunning || isOpenKnown ? isRunning : undefined,
  };
}

function readKeptBranch(item: unknown): KeptBranch {
  const o = fieldsOf(item);
  return { branch: textOf(o.branch), source: textOf(o.source), installation: textOf(o.installation) };
}

function readBranch(item: unknown): AppBranch {
  const o = fieldsOf(item);
  return { branch: textOf(o.branch), source: textOf(o.source), installation: givenText(o, "installation", ["not-recorded"]) };
}

function readOpenBuild(item: unknown): OpenBuild {
  const o = fieldsOf(item);
  return {
    commit: givenText(o, "commit", []),
    version: givenText(o, "version", []),
    builtAt: given(o, "date", countOf, []),
    count: countOf(o.count),
  };
}

function readSource(item: unknown): AppSource {
  const o = fieldsOf(item);
  return {
    name: textOf(o.name),
    title: textOf(o.title),
    isOurs: truthOf(o.ours),
    isOn: o.state === "on",
    branch: givenText(o, "branch", ["not-given"]),
    catalogue: given(o, "catalogue", (v) => {
      const c = fieldsOf(v);
      return { path: textOf(c.path), askedAt: countOf(c.asked), mark: givenText(c, "mark", []), sourceMark: givenText(c, "source_mark", []) };
    }, ["never-fetched"]),
    catalogueFetch: o.catalogue_fetch === undefined ? undefined : oneOf<Exclude<CatalogueFetch, "not-known">>(textOf(o.catalogue_fetch), ["fetching", "offline", "failed", "metered"]),
    mark: givenText(o, "mark", []),
  };
}

const CAN = ["yes", "AlreadyInstalled", "OtherSource", "Reserved", "NoRuntime"] as const;

/** The `folders` of an answer, as a part of what is read: nothing where it has none. */
function foldersIn<T extends OfferedFolder>(o: Fields, read: (folder: OfferedFolder, item: Fields) => T): { readonly folders?: readonly T[] | "not-known" } {
  if (o.folders === undefined || o.folders === null) return {};
  return { folders: foldersOf<T>(o.folders, (name, level, item) => read({ name, level }, item)) };
}

/** Of the installed build alone. */
function readInstalledFolder(folder: OfferedFolder, item: Fields): InstalledFolder {
  return item.missing === undefined || item.missing === null ? folder : { ...folder, isMissing: truthOf(item.missing) };
}

function readOffered(answer: unknown): OfferedApp {
  const o = fieldsOf(answer);
  const can = given(o, "can", (v) => oneOf(v, CAN), []);
  return {
    id: textOf(o.id),
    source: textOf(o.source),
    branch: textOf(o.branch),
    name: givenText(o, "name", ["no-catalogue", "not-listed"]),
    developer: givenText(o, "developer", ["no-catalogue", "not-listed"]),
    version: givenText(o, "version", ["no-catalogue", "not-listed", "not-given"]),
    commit: textOf(o.commit),
    download: countOf(o.download),
    disk: countOf(o.disk),
    brings: listOf(o.brings, readExtra),
    can: can.kind === "value" ? can.value : can.reason,
    permissions: given(o, "permissions", readPermissions, ["not-given", "not-readable", "rules-not-readable", "too-many"]),
    asks: given(o, "asks", readWords, ["not-given", "not-readable"]),
    ...foldersIn<OfferedFolder>(o, (folder) => folder),
  };
}

function readAccess(answer: unknown): InstalledAccess {
  const o = fieldsOf(answer);
  return {
    id: textOf(o.id),
    place: placeOf(o.place),
    source: textOf(o.source),
    branch: textOf(o.branch),
    commit: textOf(o.commit),
    access: given(o, "access", readPermissions, ["not-readable", "rules-not-readable", "answers-not-readable", "too-many"]),
    isFirstStart: given(o, "first_start", truthOf, ["answers-not-readable"]),
    asks: given(o, "asks", readWords, ["not-readable"]),
    ...foldersIn(o, readInstalledFolder),
  };
}

function readWords(v: unknown): readonly string[] {
  const words = listOf(v, textOf);
  if (words.some((word) => !word.trim())) throw new Error("empty permission name");
  return words;
}

function readAbout(answer: unknown): AppAbout {
  const o = fieldsOf(answer);
  if ((o.name === undefined) !== (o.name_from === undefined)) throw new Error("a name without its origin, or the reverse");
  const maker = textOf(o.maker);
  return {
    id: textOf(o.id),
    name: given(o, "name", (v) => ({
      text: textOf(v),
      from: oneOf(textOf(o.name_from), ["source", "app"]),
    }), ["not-given"]),
    source: textOf(o.source),
    title: givenText(o, "title", ["unknown-source"]),
    maker: maker === "ours" || maker === "confirmed" ? maker : "not_confirmed",
    publisher: maker === "confirmed" && o.publisher !== undefined ? textOf(o.publisher) : undefined,
    isPackagedBySource: maker === "confirmed" && o.is_packaged_by_source !== undefined ? truthOf(o.is_packaged_by_source) : undefined,
    isRunning: truthOf(o.running),
    reasons: o.reasons === undefined ? [] : listOf(o.reasons, readReason),
  };
}

function readReason(item: unknown): AppReason {
  const o = fieldsOf(item);
  return { word: textOf(o.word), text: textOf(o.text) };
}

function readPermissions(v: unknown): AppPermissions {
  const o = fieldsOf(v);
  return {
    gets: listOf(o.gets, (item) => {
      const g = fieldsOf(item);
      return { what: readPermission(g.what), from: oneOf(g.from, ["app", "image", "account"]), isAsked: truthOf(g.asked) };
    }),
    refused: listOf(o.refused, (item) => {
      const r = fieldsOf(item);
      return { what: readPermission(r.what), part: listOf(r.part, readPermission) };
    }),
  };
}

const KINDS: readonly AppPermission["kind"][] = [
  "share", "socket", "device", "feature", "folder", "session_name", "system_name", "accessibility_name", "policy", "usb", "unknown",
];

function readPermission(v: unknown): AppPermission {
  const o = fieldsOf(v);
  const kind = oneOf(textOf(o.kind), KINDS);
  return {
    kind: kind === "not-known" ? "unknown" : kind,
    name: textOf(o.name),
    level: o.level === undefined ? undefined : textOf(o.level),
    onlyIf: o.only_if === undefined ? [] : listOf(o.only_if, textOf),
  };
}

function readExtra(item: unknown): AppExtra {
  const o = fieldsOf(item);
  return {
    id: textOf(o.id),
    branch: textOf(o.branch),
    download: countOf(o.download),
    disk: countOf(o.disk),
    isPartial: o.partial === true,
  };
}

function readRefresh(answer: unknown): CatalogueRefresh {
  const o = fieldsOf(answer);
  const step = oneOf(o.step, ["waiting", "asking", "fetching", "done"]);
  switch (step) {
    case "fetching": return { step, percent: percentOf(o.percent) };
    case "done": return { step, hasChanged: truthOf(o.changed) };
    default: return { step };
  }
}

function readStarted(answer: unknown): { readonly job: string } {
  return { job: textOf(fieldsOf(answer).job) };
}

function readNothing(answer: unknown): Record<string, never> {
  fieldsOf(answer);
  return {};
}

function readSetting(answer: unknown): Pick<AppJobs, "updates"> {
  return { updates: readUpdates(fieldsOf(answer)) };
}

function readUpdates(o: Fields): AppJobs["updates"] {
  const updates = given(o, "updates", (v) => oneOf<"on" | "off">(v, ["on", "off"]), ["not-readable"]);
  if (updates.kind === "missing") return updates;
  return updates.value === "not-known" ? { kind: "missing", reason: "not-known" } : { kind: "value", value: updates.value };
}

function readWatch(answer: unknown): AppJobs {
  const o = fieldsOf(answer);
  return { jobs: listOf(o.jobs, readJob), updates: readUpdates(o), openMark: givenText(o, "open_mark", []), sourcesMark: givenText(o, "sources_mark", []) };
}

function readJob(item: unknown): AppJob {
  const o = fieldsOf(item);
  const kind = oneOf(textOf(o.kind), ["install", "update", "update_all", "remove"]);
  const job = {
    job: textOf(o.job),
    kind: kind === "update_all" ? "updateAll" : kind,
    appId: givenText(o, "id", ["many", "shared"]),
    source: o.source === undefined ? undefined : textOf(o.source),
    by: textOf(o.by) === "itself" ? "itself" : "person",
  } as const;
  const step = oneOf(textOf(o.step), ["waiting", "preparing", "downloading", "installing", "removing", "done", "failed", "cancelled"]);
  switch (step) {
    case "preparing": return { ...job, step, waitsFor: o.waits_for === undefined ? undefined : textOf(o.waits_for) };
    case "downloading": return { ...job, step, percent: percentOf(o.percent) };
    case "done": return { ...job, step, hasChanged: truthOf(o.changed), needsRestart: truthOf(o.restart) };
    case "failed": {
      const name = textOf(o.error);
      const error = ERRORS.find((e) => e === name) ?? "Failed";
      return error === "NoFramework"
        ? { ...job, step, error, tooOld: oneOf(textOf(o.too_old), ["app", "framework"]) }
        : { ...job, step, error };
    }
    default: return { ...job, step };
  }
}
