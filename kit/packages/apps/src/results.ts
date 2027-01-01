// What a request to open files or to start an app came to, and what the native module's answer says of it.
import { getSystemErrorName } from "node:util";
import type { AppsAnswer, KindAnswer } from "@rouge-kit/react/platform";

/** The app that a request is about: one a file can be opened in, or the one that was reached. */
export interface TargetApp {
  /** Its desktop entry's file name without ".desktop". */
  readonly id: string;
  /** Its name in the session's language, cleaned and cut: safe to show. */
  readonly name: string;
}

/** Why no app is used without asking. */
export type ChoiceReason =
  /** Nobody chose one, and several could. */
  | "noDefault"
  /** The app the person chose is gone, or no longer opens this kind. Choosing again repairs it. */
  | "savedAppUnavailable"
  /** The list of the person's choices is there and cannot be read. Nothing can be saved in it: a
   *  file can still be opened once, in any app. */
  | "choicesUnreadable";

/** Whose choice the default is: the person's, the system's, or nobody's, it being the only app for
 *  the kind until another is installed. */
export type DefaultFrom = "person" | "system" | "onlyApp";

/** Why nothing can be said of the file itself. */
export type FileFailure =
  /** Nothing has this path. */
  | { readonly kind: "fileMissing" }
  /** The person may not read it, or its disk or network folder failed. `code` is the system's, such
   *  as `EACCES`, or `ETIMEDOUT` for one that did not answer; none, the app could not read it. */
  | { readonly kind: "fileUnreadable"; readonly code: string | undefined }
  /** No app is given this file. `temporaryFolder`: it is in `/tmp` or `/var/tmp`, or reached through one,
   *  where an app can have a folder of its own and find another file under the same path. `sandboxed`:
   *  this app runs in a sandbox, where files are not opened this way yet. */
  | { readonly kind: "refused"; readonly reason: "temporaryFolder" | "sandboxed" };

/** What became of a file. Only `delivered` handed the file over, and `noAnswer` may have. */
export type OpenResult =
  /** The running app took the file, or the app was started with it. It may still decline it. */
  | { readonly kind: "delivered"; readonly app: TargetApp }
  /** Given up before it was handed over: no app has the file, or will. One that was being started
   *  for it may open all the same, without it. */
  | { readonly kind: "canceled" }
  /** Several apps could, and none is the default; or the default is gone, or the file's name gives it two
   *  kinds whose defaults differ. `apps` may then hold only one. */
  | { readonly kind: "needsChoice"; readonly fileKind: string; readonly apps: readonly TargetApp[]; readonly reason: ChoiceReason }
  /** No installed app declares this kind. */
  | { readonly kind: "noApp"; readonly fileKind: string; readonly reason: ChoiceReason }
  /** `openFileWith`, `openFilesWith`: that app is not installed any more, or is disabled. */
  | { readonly kind: "appMissing" }
  /** The app does not open this kind: it does not declare it, or says so itself. */
  | { readonly kind: "kindNotOpened"; readonly app: TargetApp; readonly fileKind: string }
  /** This app cannot be given this name: it is not text, or is too long. */
  | { readonly kind: "nameNotCarried"; readonly app: TargetApp }
  /** The app refused the request: it opens only what is in Files and the file is not (`notInHome`), or
   *  for another reason of its own. */
  | { readonly kind: "refused"; readonly reason: "notInHome" | "byApp"; readonly app: TargetApp }
  /** `openFiles`: more than `MAX_FILES`, and none of them was opened; or this file's app takes one at a
   *  time, and would have been started too often in one call. */
  | { readonly kind: "refused"; readonly reason: "tooMany" }
  /** The app was asked and gave no answer in time. It may have the file: never sent again. */
  | { readonly kind: "noAnswer"; readonly app: TargetApp }
  /** The app could not be started, or needs a terminal. */
  | { readonly kind: "startFailed"; readonly app: TargetApp }
  /** The file's external drive was closed before the file was handed over: nothing went out. Open the
   *  volume again, find the file by its place in it, and ask anew. */
  | { readonly kind: "closedBeforeDelivery" }
  | FileFailure;

export type StartResult =
  /** It ran, and was asked to come forward. */
  | { readonly kind: "activated"; readonly app: TargetApp }
  /** It did not run, or only its command line reaches it, and it has been started. */
  | { readonly kind: "started"; readonly app: TargetApp }
  /** Given up through the `signal` before it was asked anything. */
  | { readonly kind: "canceled" }
  /** It is not installed any more, or is disabled. */
  | { readonly kind: "appMissing" }
  /** This process runs in a sandbox, where no app can be started this way. */
  | { readonly kind: "refused"; readonly reason: "sandboxed" }
  | { readonly kind: "refused"; readonly reason: "byApp"; readonly app: TargetApp }
  /** It was asked, or was being started, and nothing came of it in time, or before the `signal`. It may
   *  still open. */
  | { readonly kind: "noAnswer"; readonly app: TargetApp }
  /** It could not be started, or needs a terminal. Its name is its id where its entry could not be read
   *  in time. */
  | { readonly kind: "startFailed"; readonly app: TargetApp };

/** The apps for a kind of file, and which one is used without asking. */
export interface AppsOfKind {
  /** The system's own name for the kind, a MIME type. */
  readonly fileKind: string;
  /** The apps that declare the kind, by name. */
  readonly apps: readonly TargetApp[];
  /** The default's id. None: opening asks. */
  readonly defaultId: string | undefined;
  /** None with no default. */
  readonly defaultFrom: DefaultFrom | undefined;
  /** Why there is no default. None with one. */
  readonly reason: ChoiceReason | undefined;
}

export type AppsResult = ({ readonly kind: "apps" } & AppsOfKind) | FileFailure;

/** A kind of file or of link with its apps, for a page that lists kinds. */
export interface KindApps extends AppsOfKind {
  /** `web` and `mail` are links: `x-scheme-handler/https`, which stands for http too, and
   *  `x-scheme-handler/mailto`. */
  readonly group: "file" | "web" | "mail";
  /** "PDF document", in the session's language: safe to show. None for the web and mail, which the page names
   *  itself, and for a kind that the system has no name for. */
  readonly name: string | undefined;
  /** The language `name` is in, as a BCP 47 tag (`pt-BR`, `sr-Latn`), which need not be the interface's: compare
   *  and search the name by its rules. Absent where the system's file did not say, and with no name. */
  readonly nameLanguage?: string;
  /** The endings of such files' names, without the dot: `["jpg", "jpeg"]`. Empty for a link and a folder. */
  readonly extensions: readonly string[];
}

export type KindResult =
  | ({ readonly kind: "apps" } & KindApps)
  /** No file or link has this kind here. Not the same as a kind that no app opens, which has empty `apps`. Also
   *  the answer for `x-scheme-handler/http`: ask for https, one choice covers both. */
  | { readonly kind: "unknownKind" }
  | KindsUnavailable;

export type KindsResult = { readonly kind: "kinds"; readonly kinds: readonly KindApps[] } | KindsUnavailable;

/** Nothing can be said of any kind: this app runs in a sandbox, or the system's disk did not answer. */
export interface KindsUnavailable {
  readonly kind: "unavailable";
  readonly reason: "sandboxed" | "timedOut";
}

/** What became of a choice that was to be saved. Read the kind again after any of them. */
export type SaveResult =
  /** The person's list has it, read back. `didOthersChange`, here and in `failed`: another maker's program wrote the
   *  list at the same moment, and the choices for other kinds are not what they were. Nothing is put back: read all
   *  the kinds again, and say it. */
  | { readonly kind: "saved"; readonly didOthersChange: boolean }
  /** No file or link has this kind here, as for {@link KindResult}. */
  | { readonly kind: "unknownKind" }
  /** The app is not installed any more, or does not open the kind. */
  | { readonly kind: "appUnavailable" }
  /** The list of the person's choices cannot be read whole. It was left as it is: writing would lose the others.
   *  It can come where the kind's own default is shown, for a fault in another line. */
  | { readonly kind: "choicesUnreadable" }
  /** It was not written, or for the web only half. Saving it again is safe. */
  | { readonly kind: "failed"; readonly didOthersChange: boolean }
  /** In a sandbox nothing was done. `timedOut`: it is not known. Another save may be under way that does not end, or a
   *  disk does not answer. */
  | KindsUnavailable;

/** The apps for a selection. */
export type SelectionAppsResult =
  | {
      readonly kind: "files";
      /** What `appsForFile` says of each, in the order of the paths. */
      readonly files: readonly AppsResult[];
      /** The apps that every file has, by name. Empty: they have none in common. None: a file has no list
       *  of apps, being missing or not readable. */
      readonly common: readonly TargetApp[] | undefined;
    }
  /** More than `MAX_FILES`. */
  | { readonly kind: "tooMany" };

/** The apps that every one of `files` has, or none when one of them has no list. */
export function commonApps(files: readonly AppsResult[]): readonly TargetApp[] | undefined {
  const lists = files.map((file) => (file.kind === "apps" ? file.apps : undefined));
  if (lists.includes(undefined)) return undefined;
  const [first = [], ...others] = lists as (readonly TargetApp[])[];
  const ids = others.map((apps) => new Set(apps.map((app) => app.id)));
  return first.filter((app) => ids.every((has) => has.has(app.id)));
}

/** The native module's answer for a file that was to be opened. */
export function openResult(answer: AppsAnswer): OpenResult {
  return resultOf(answer) as OpenResult;
}

/** The native module's answer for an app that was to be started. */
export function startResult(answer: AppsAnswer): StartResult {
  return resultOf(answer) as StartResult;
}

/** The native module's answer for a file whose apps were asked for. */
export function appsResult(answer: AppsAnswer): AppsResult {
  return resultOf(answer) as AppsResult;
}

/** The native module's answer for a kind. */
export function kindApps({ group, name, nameLanguage, extensions, found }: KindAnswer): KindApps {
  const { kind, ...apps } = resultOf(found) as { kind: "apps" } & AppsOfKind;
  return { ...apps, group, name: name ?? undefined, ...(nameLanguage != null && { nameLanguage }), extensions };
}

/** The answer as one of the results: only the fields its kind has. */
function resultOf(answer: AppsAnswer): OpenResult | AppsResult | StartResult {
  const { kind } = answer;
  const app = answer.app!;
  const fileKind = answer.fileKind!;
  const reason = answer.reason as ChoiceReason;
  const defaultFrom = (answer.defaultFrom ?? undefined) as DefaultFrom | undefined;
  switch (kind) {
    case "apps":
      return { kind, fileKind, apps: answer.apps!, defaultId: answer.defaultId ?? undefined, defaultFrom, reason: reason ?? undefined };
    case "needsChoice":
      return { kind, fileKind, apps: answer.apps!, reason };
    case "noApp":
      return { kind, fileKind, reason };
    case "kindNotOpened":
      return { kind, app, fileKind };
    case "activated":
    case "started":
    case "delivered":
    case "nameNotCarried":
    case "noAnswer":
    case "startFailed":
      return { kind, app };
    case "refused":
      if (answer.reason === "sandboxed" || answer.reason === "temporaryFolder" || answer.reason === "tooMany") return { kind, reason: answer.reason };
      return { kind, reason: answer.reason === "notInHome" ? "notInHome" : "byApp", app };
    case "fileUnreadable":
      return { kind, code: answer.isTimedOut ? "ETIMEDOUT" : answer.errno ? getSystemErrorName(-answer.errno) : undefined };
    case "canceled":
    case "fileMissing":
    case "appMissing":
    case "closedBeforeDelivery":
      return { kind };
  }
}
