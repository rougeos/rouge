// Links between apps and development environments (T2357; os/services/environments/
// com.rougeos.Environments.varlink, spec 43 section 3), of two sorts. `environments` is the desktop's
// question: the apps that asked to run a command and have no link, and the person's answer to it.
// `environmentLinks` and `environmentLinksService` are for Settings and Software: who is linked to
// what, and a link made or taken away. The service answers the person's programs outside a sandbox
// alone: no app in one.
//
// An app that goes on showing the links reads `environmentLinks.list` (environmentsList.ts), which
// follows the changes made elsewhere, and changes them through `environmentLinksService`, which has
// the list read again before it ends.
//
// No service, no file and no environment are ordinary. No app's and no environment's name is in a log
// line.
import { environmentLinksListOf } from "./environmentsList.ts";
import { followStateFile, reread, type Followed } from "./stateFile.ts";
import type { OwnSource } from "./sources.ts";
import { callService, type ServiceMethod, type ServiceResult } from "./serviceCall.ts";
import { fieldsOf, listOf, textOf, truthOf } from "./serviceRead.ts";

export interface Environment {
  readonly id: string;
  /** As the person named it. */
  readonly name: string;
}

/** An app that the person has linked, or said "Don't Link" to. */
export interface AppLink {
  /** The app's id. */
  readonly id: string;
  /** In the order linked, the first being where the app's commands run. Empty after a "Don't Link". */
  readonly environments: readonly Environment[];
  /** The person said "Don't Link": the app is not asked about. */
  readonly isRefused: boolean;
}

/** Why the service would not say. It is never that there is nothing. */
export type LinksReadRefusal = "notInDevMode" | "notAllowed" | "failed" | "other";

export type LinksState =
  /** `apps`: by id, as the service orders them. `environments`: all there are, linked or not. */
  | { readonly kind: "read"; readonly apps: readonly AppLink[]; readonly environments: readonly Environment[] }
  | { readonly kind: "refused"; readonly reason: LinksReadRefusal };

export type LinksRead =
  | LinksState
  /** There is no service on this system. */
  | { readonly kind: "noService" }
  /** It could not be read this time. `reason` is a word for a log, not for the person. */
  | { readonly kind: "notRead"; readonly reason: string };

/** Why a change was not made. `failed`: the service could not save it. `noService`, `notSent`: the
 *  call did not go out. `other`: a refusal that this file does not know. */
export type LinkRefusal = "notInstalled" | "noEnvironment" | "notInDevMode" | "notAllowed" | "failed" | "noService" | "notSent" | "other";

export type LinkChange =
  | { readonly kind: "done" }
  /** Certainly not done. */
  | { readonly kind: "refused"; readonly reason: LinkRefusal }
  /** It may or may not have been done. The list says; never send it again by itself. */
  | { readonly kind: "notKnown" };

export interface EnvironmentLinksService {
  readonly read: (options?: { readonly signal?: AbortSignal }) => Promise<LinksRead>;
  /** Links the app to this environment too. The first one linked stays where its commands run. */
  readonly link: (app: string, environment: string) => Promise<LinkChange>;
  /** Takes this link away: what the app started there is ended, and nothing new begins. What a program
   *  left inside the environment stays there. Without `environment`: from all of them, and a "Don't
   *  Link" is forgotten. */
  readonly unlink: (app: string, environment?: string) => Promise<LinkChange>;
}

export interface EnvironmentLinks {
  /** What `read` says, read again at each change of the service's `requests` file. `noService`: there
   *  is no such service here; `unknown`: it could not be read. Neither is "nothing is linked". */
  readonly list: OwnSource<LinksState>;
  /** Reads `list` again: at a press of "Try Again", and when the app's window becomes active.
   *  `isCurrent`: `list` shows a reading that began after this call. False: two seconds passed, or
   *  nothing watches `list`, and what it shows may be from before. */
  readonly refresh: () => Promise<{ readonly isCurrent: boolean }>;
}

export interface LinkRequests {
  /** The apps that wait for an answer, by id. */
  readonly apps: readonly string[];
  /** What an app can be linked to. */
  readonly environments: readonly Environment[];
}

/** How an answer ended. `failed` (it was not saved), `noEnvironment`: nothing was done, and it can be
 *  said again. `notLinked`: nothing was done, for a reason that this file does not know.
 *  `never`: the person can do nothing about it (the app is gone, no dev mode, not allowed).
 *  `notKnown`: it may or may not have been done. */
export type LinkEnd =
  | { readonly kind: "done" }
  | { readonly kind: "failed" | "noEnvironment" | "notLinked" | "never"; readonly reason: string }
  | { readonly kind: "notKnown" };

export interface Environments {
  /** Says what waits, and what there is, at once and at each change of the service's `requests` file.
   *  The service replaces the file at every change of the requests and of the links, an environment
   *  renamed or removed included, so a change says nothing of a request: it is asked again. A call that
   *  does not go through keeps what was said, and is made again after a pause. Returns the end of the
   *  watch. */
  readonly watchRequests: (onRequests: (requests: LinkRequests) => void) => () => void;
  /** Links the app to this environment. */
  readonly link: (app: string, environment: string) => Promise<LinkEnd>;
  /** "Don't Link": remembered until the app is linked or removed. */
  readonly refuse: (app: string) => Promise<LinkEnd>;
  /** Closed without an answer: not asked again until sign-out. */
  readonly dismiss: (app: string) => Promise<LinkEnd>;
}

export interface EnvironmentsPlaces {
  readonly file: string;
  readonly socket: { readonly path: string } | { readonly perPerson: string };
}

const NAME = "com.rougeos.Environments";

/** Where the service listens, in the person's runtime folder. */
export const ENVIRONMENTS_SOCKET = "rouge-environments/sessions.sock";
const FIRST_PAUSE_MS = 1000;
const LAST_PAUSE_MS = 30_000;
const NONE: LinkRequests = { apps: [], environments: [] };

const READ_REFUSALS: Readonly<Record<string, LinksReadRefusal>> = { not_in_dev_mode: "notInDevMode", not_allowed: "notAllowed", failed: "failed" };
const CHANGE_REFUSALS: Readonly<Record<string, LinkRefusal>> = {
  not_installed: "notInstalled", no_environment: "noEnvironment", not_in_dev_mode: "notInDevMode", not_allowed: "notAllowed", failed: "failed",
};

export function environmentsAt({ file, socket }: EnvironmentsPlaces): Environments & {
  readonly links: EnvironmentLinks;
  readonly linksService: EnvironmentLinksService;
} {
  const service = { interface: NAME, socket };
  const method = <R>(name: string, read: (parameters: unknown) => R): ServiceMethod<object, R> => ({ service, method: name, read });
  const requests = method("Requests", (o) => listOf(fieldsOf(o).requests, (item) => textOf(fieldsOf(item).app)));
  const list = method("List", (o) => listOf(fieldsOf(o).environments, (item) => {
    const { id, name } = fieldsOf(item);
    return { id: textOf(id), name: textOf(name) };
  }));
  const linked = method("Links", (o) => listOf(fieldsOf(o).links, (item) => {
    const { app, environments, refused } = fieldsOf(item);
    return { app: textOf(app), environments: listOf(environments, textOf), isRefused: truthOf(refused) };
  }));
  const [answer, dismiss, link, unlink] = ["Answer", "Dismiss", "Link", "Unlink"].map((name) => method(name, () => undefined));
  const following = new Set<Followed>();

  const readLinks: EnvironmentLinksService["read"] = async (options) => {
    const rows = await callService(linked, {}, options);
    if (rows.kind !== "done") return notRead(rows);
    const listed = await callService(list, {}, options);
    if (listed.kind !== "done") return notRead(listed);
    const byId = new Map(listed.value.map((one) => [one.id, one]));
    return {
      kind: "read",
      environments: listed.value,
      // One that went between the two calls is left out: the file says so, and it is read again.
      apps: rows.value.map(({ app, environments, isRefused }) => ({ id: app, environments: environments.flatMap((id) => byId.get(id) ?? []), isRefused })),
    };
  };
  const changed = async (call: ServiceMethod<object, undefined>, parameters: object): Promise<LinkChange> => {
    const result = await callService(call, parameters);
    // Whatever it answered: only a reading says what is linked now.
    await reread(following);
    return changeOf(result);
  };
  const said = async (call: ServiceMethod<object, undefined>, parameters: object) => endOf(await callService(call, parameters));

  return {
    links: {
      list: environmentLinksListOf(file, () => readLinks(), following),
      refresh: async () => {
        const asked = [...following];
        const isRead = await reread(asked);
        return { isCurrent: isRead && asked.length > 0 && asked.every((one) => following.has(one)) };
      },
    },
    linksService: {
      read: readLinks,
      link: (app, environment) => changed(link!, { app, environment }),
      unlink: (app, environment) => changed(unlink!, { app, environment }),
    },
    watchRequests: (onRequests) => {
      let isOver = false;
      /** Another with each read: an older one says nothing. */
      let turn = 0;
      let retry: ReturnType<typeof setTimeout> | undefined;
      let pauseMs = FIRST_PAUSE_MS;
      const read = async () => {
        clearTimeout(retry);
        const mine = ++turn;
        const asked = await callService(requests, {});
        // With no request too: a dialog that says a link was made still names an environment.
        const listed = asked.kind === "done" ? await callService(list, {}) : undefined;
        if (isOver || mine !== turn) return;
        if (asked.kind === "done" && listed?.kind === "done") {
          pauseMs = FIRST_PAUSE_MS;
          onRequests({ apps: asked.value, environments: listed.value });
        } else {
          retry = setTimeout(read, pauseMs);
          pauseMs = Math.min(LAST_PAUSE_MS, pauseMs * 2);
        }
      };
      const none = () => {
        turn += 1;
        clearTimeout(retry);
        onRequests(NONE);
      };
      // The file's content means nothing, but that it is another at each change.
      const followed = followStateFile({ file, maxBytes: 256, read: (text) => text }, () => void read(), none, none);
      return () => {
        isOver = true;
        clearTimeout(retry);
        followed.end();
      };
    },
    link: (app, environment) => said(answer!, { app, environment }),
    refuse: (app) => said(answer!, { app }),
    dismiss: (app) => said(dismiss!, { app }),
  };
}

/** The service's word for a refusal, or the error's last name. */
function reasonOf(result: { readonly error: string; readonly parameters: Readonly<Record<string, unknown>> }): string {
  return typeof result.parameters.reason === "string" ? result.parameters.reason : result.error.slice(result.error.lastIndexOf(".") + 1);
}

function notRead(result: Exclude<ServiceResult<unknown>, { kind: "done" }>): LinksRead {
  switch (result.kind) {
    case "failed":
      return result.error === `${NAME}.Refused`
        ? { kind: "refused", reason: READ_REFUSALS[reasonOf(result)] ?? "other" }
        : { kind: "notRead", reason: reasonOf(result) };
    case "notSent":
      if (result.reason === "notAllowed") return { kind: "refused", reason: "notAllowed" };
      return result.reason === "noService" ? { kind: "noService" } : { kind: "notRead", reason: result.reason };
    default: return { kind: "notRead", reason: result.reason };
  }
}

function changeOf(result: ServiceResult<undefined>): LinkChange {
  switch (result.kind) {
    case "done": return { kind: "done" };
    case "failed":
      return result.error === `${NAME}.NotKnown` ? { kind: "notKnown" } : { kind: "refused", reason: CHANGE_REFUSALS[reasonOf(result)] ?? "other" };
    case "notSent": {
      const { reason } = result;
      return { kind: "refused", reason: reason === "noService" || reason === "notAllowed" ? reason : "notSent" };
    }
    default: return { kind: "notKnown" };
  }
}

function endOf(result: ServiceResult<undefined>): LinkEnd {
  switch (result.kind) {
    case "done": return { kind: "done" };
    case "failed": {
      if (result.error === `${NAME}.NotKnown`) return { kind: "notKnown" };
      const reason = reasonOf(result);
      if (reason === "no_environment") return { kind: "noEnvironment", reason };
      if (reason === "not_installed" || reason === "not_in_dev_mode" || reason === "not_allowed") return { kind: "never", reason };
      return { kind: reason === "failed" ? "failed" : "notLinked", reason };
    }
    case "notSent": return { kind: "failed", reason: result.reason };
    default: return { kind: "notKnown" };
  }
}

const RUNTIME = process.env.XDG_RUNTIME_DIR;

const own = environmentsAt({
  // Without a runtime folder there is no service: a folder that is not there.
  file: `${RUNTIME ?? "/nonexistent"}/rouge-environments/requests`,
  socket: { perPerson: ENVIRONMENTS_SOCKET },
});

export const environments: Environments = own;
export const environmentLinks: EnvironmentLinks = own.links;
export const environmentLinksService: EnvironmentLinksService = own.linksService;
