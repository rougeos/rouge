// What a request to open a file came to, and what the native module's answer says of it.
import { getSystemErrorName } from "node:util";
import type { AppsAnswer } from "@rouge-kit/react/platform";

export interface InstalledApp {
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

/** What became of a request. Only `delivered` handed the file over, and `noAnswer` may have. */
export type OpenResult =
  /** The running app took the file, or the app was started with it. It may still decline it. */
  | { readonly kind: "delivered"; readonly app: InstalledApp }
  /** Given up before anything was handed over: no app has the file, or will. One that was being started
   *  for it may open all the same, without it. */
  | { readonly kind: "canceled" }
  /** Several apps could, and none is the default; or the default is gone, or the file's name gives it two
   *  kinds whose defaults differ. `apps` may then hold only one. */
  | { readonly kind: "needsChoice"; readonly fileKind: string; readonly apps: readonly InstalledApp[]; readonly reason: ChoiceReason }
  /** No installed app declares this kind. */
  | { readonly kind: "noApp"; readonly fileKind: string; readonly reason: ChoiceReason }
  /** `openFileWith`: that app is not installed any more, or is disabled. */
  | { readonly kind: "appMissing" }
  /** The app does not open this kind: it does not declare it, or says so itself. */
  | { readonly kind: "kindNotOpened"; readonly app: InstalledApp; readonly fileKind: string }
  /** This app cannot be given this name: it is not text, or is too long. */
  | { readonly kind: "nameNotCarried"; readonly app: InstalledApp }
  /** The app refused the request: it opens only what is in Home and the file is not (`notInHome`), or
   *  for another reason of its own. */
  | { readonly kind: "refused"; readonly reason: "notInHome" | "byApp"; readonly app: InstalledApp }
  /** The app was asked and gave no answer in time. It may have the file: never sent again. */
  | { readonly kind: "noAnswer"; readonly app: InstalledApp }
  /** The app could not be started, or needs a terminal. */
  | { readonly kind: "startFailed"; readonly app: InstalledApp }
  | FileFailure;

export type AppsResult =
  | {
      readonly kind: "apps";
      readonly fileKind: string;
      /** The apps that declare the file's kind, by name. */
      readonly apps: readonly InstalledApp[];
      /** The default's id. None: opening asks. */
      readonly defaultId: string | undefined;
      /** None with no default. */
      readonly defaultFrom: DefaultFrom | undefined;
      /** Why there is no default. None with one. */
      readonly reason: ChoiceReason | undefined;
    }
  | FileFailure;

/** The native module's answer as one of the results: only the fields its kind has. */
export function resultOf(answer: AppsAnswer): OpenResult | AppsResult {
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
    case "delivered":
    case "nameNotCarried":
    case "noAnswer":
    case "startFailed":
      return { kind, app };
    case "refused":
      if (answer.reason === "sandboxed" || answer.reason === "temporaryFolder") return { kind, reason: answer.reason };
      return { kind, reason: answer.reason === "notInHome" ? "notInHome" : "byApp", app };
    case "fileUnreadable":
      return { kind, code: answer.isTimedOut ? "ETIMEDOUT" : answer.errno ? getSystemErrorName(-answer.errno) : undefined };
    case "canceled":
    case "fileMissing":
    case "appMissing":
      return { kind };
  }
}
