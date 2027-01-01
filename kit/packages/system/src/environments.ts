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
// `developmentEnvironments` and `developmentEnvironmentsService` are the environments themselves (T2871,
// spec 43 sections 1 and 5): what there is, the image's download, a session, and what Settings makes and
// changes. The Terminal may call `read`, `newSession` and `waitForSetup`; the service refuses it the rest.
//
// The images, the colors and the apps that can be linked (T2940, T2952) came with image 37. A service
// from before says `unsupported`, which is never an empty list.
//
// No service, no file and no environment are ordinary. No app's, folder's and environment's name is in a
// log line.
import { environmentsListOf } from "./environmentsList.ts";
import { followStateFile, reread, type Followed } from "./stateFile.ts";
import type { OwnSource } from "./sources.ts";
import { callService, type ServiceMethod, type ServiceResult } from "./serviceCall.ts";
import { countOf, fieldsOf, listOf, textOf, truthOf } from "./serviceRead.ts";

/** The colors an environment can have, in the service's order. The words alone: the shades are the
 *  reader's. */
export const ENVIRONMENT_COLORS = ["red", "orange", "yellow", "green", "teal", "blue", "purple", "pink"] as const;

export type EnvironmentColor = (typeof ENVIRONMENT_COLORS)[number];

export interface Environment {
  readonly id: string;
  /** As the person named it. */
  readonly name: string;
  /** Left out by an older service, and for a word that is not one of `ENVIRONMENT_COLORS`. */
  readonly color?: EnvironmentColor;
}

/** A Linux that a new environment can start from. */
export interface EnvironmentImage {
  /** What `create` takes. */
  readonly id: string;
  /** What the person reads, with its version. */
  readonly name: string;
  /** Its full name, as `DevelopmentEnvironment.image` has it. */
  readonly image: string;
  readonly isDefault: boolean;
}

/** An image that was offered once. */
export type PastEnvironmentImage = Pick<EnvironmentImage, "name" | "image">;

/** Why the image's last download did not finish. `failed`: all else, and a reason that this file does
 *  not know. */
export type SetupFailure = "noNetwork" | "diskFull" | "notFound" | "broken" | "failed";

/** The environment's image, which is downloaded at its first use (about 400 MB) and not before. */
export type EnvironmentSetup =
  /** Not there yet, and nothing is being downloaded. `isMetered`: the download waits for a
   *  connection that is not metered; left out for any other reason, and for none. */
  | { readonly kind: "waiting"; readonly isMetered?: true }
  /** Bytes of the parts known so far, so `total` can grow. Each is left out while not known.
   *  `isWaitingForNetwork`: nothing has come for a while, for want of a network. That is no failure: the download
   *  goes on by itself once there is one, and it is left out again then. */
  | { readonly kind: "fetching"; readonly received?: number; readonly total?: number; readonly isWaitingForNetwork?: true }
  | { readonly kind: "ready" }
  /** Nothing is left half made: a new session, or `fetch`, tries again. */
  | { readonly kind: "failed"; readonly reason: SetupFailure };

export interface EnvironmentSession {
  readonly id: string;
  readonly name: string;
  /** How many windows are attached; 0 is a detached session. */
  readonly windows: number;
  readonly folder?: string;
}

export interface EndedSession {
  readonly id: string;
  readonly name: string;
  readonly cause: "networkRestarted" | "stoppedByPerson" | "engineFailed" | "other";
}

/** An environment with all that the list says of it. */
export interface DevelopmentEnvironment extends Environment {
  readonly folders: readonly string[];
  readonly state: "stopped" | "running";
  /** Whether what runs there has other folders than `folders`: they come with its next start. False again as soon
   *  as they are in force. Left out by a service from before it, which says it in the answer to `setFolders` alone. */
  readonly isRestartNeeded?: boolean;
  readonly sessions: readonly EnvironmentSession[];
  readonly ended: readonly EndedSession[];
  /** The full name of the image it was made with, which never changes. The list of images may no longer
   *  have it: then this is what there is to show. */
  readonly image?: string;
  /** `ready` from a service that says nothing of it. */
  readonly setup: EnvironmentSetup;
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
  | { readonly kind: "read"; readonly apps: readonly AppLink[]; readonly environments: readonly DevelopmentEnvironment[] }
  | { readonly kind: "refused"; readonly reason: LinksReadRefusal };

export type LinksRead =
  | LinksState
  /** There is no service on this system. */
  | { readonly kind: "noService" }
  /** It could not be read this time. `reason` is a word for a log, not for the person. */
  | { readonly kind: "notRead"; readonly reason: string };

/** What a call for one thing to read says. */
export type EnvironmentAnswer<Answer extends object> =
  | ({ readonly kind: "read" } & Answer)
  | { readonly kind: "refused"; readonly reason: LinksReadRefusal }
  /** The service is from before this call: that is not "there are none". */
  | { readonly kind: "unsupported" }
  /** There is no service on this system. */
  | { readonly kind: "noService" }
  /** It could not be read this time. `reason` is a word for a log, not for the person. */
  | { readonly kind: "notRead"; readonly reason: string };

/** `images`: in the order to show, one of them the default. `past`: those offered once, for the name of
 *  an environment made from one; none can be chosen. Empty from a service before image 44. */
export type EnvironmentImagesRead = EnvironmentAnswer<{ readonly images: readonly EnvironmentImage[]; readonly past: readonly PastEnvironmentImage[] }>;

/** `apps`: the ids of the installed apps whose package asks to run commands, sorted. */
export type LinkableAppsRead = EnvironmentAnswer<{ readonly apps: readonly string[] }>;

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
  /** The apps to offer for a link. One that was given the right by hand is not among them, though `link`
   *  takes it. The service asks about each installed app, which takes a moment: call it when a page
   *  opens, never in a loop or at each change of a list. */
  readonly linkableApps: (options?: { readonly signal?: AbortSignal }) => Promise<LinkableAppsRead>;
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

export type EnvironmentsState =
  | {
    readonly kind: "read";
    readonly environments: readonly DevelopmentEnvironment[];
    /** Whether the person has Developer Mode on, so that an empty list can say what to do. Left out where it is
     *  not known, which is not "off": by a service from before it, or when it could not be found out. */
    readonly isDeveloperModeOn?: boolean;
  }
  | { readonly kind: "refused"; readonly reason: LinksReadRefusal };

export type EnvironmentsRead =
  | EnvironmentsState
  /** There is no service on this system. */
  | { readonly kind: "noService" }
  /** It could not be read this time. `reason` is a word for a log, not for the person. */
  | { readonly kind: "notRead"; readonly reason: string };

export interface DevelopmentEnvironments {
  /** All environments, read again at each change of the service's `requests` file, and about once a
   *  second while an image is being downloaded. Nothing is asked while nothing watches it. In a
   *  sandbox the file is not there: read again with `refresh` when the window becomes active. */
  readonly list: OwnSource<EnvironmentsState>;
  /** As `EnvironmentLinks.refresh`. */
  readonly refresh: () => Promise<{ readonly isCurrent: boolean }>;
}

export type SessionRefusal =
  | "noEnvironment" | "notInDevMode" | "notAllowed" | "failed"
  /** 32 sessions in this environment. */
  | "busy"
  /** The environment did not start. */
  | "notStarted"
  /** It has to be stopped once before it can hold sessions. */
  | "restartNeeded"
  | "noService" | "notSent" | "other";

export type SessionStart =
  | { readonly kind: "started"; readonly session: string }
  /** The image is not there and is now being downloaded: no fault. Show the download's progress
   *  (`waitForSetup`, or `list`), and ask again once it is ready. No session was made. */
  | { readonly kind: "preparing" }
  /** Certainly not done. */
  | { readonly kind: "refused"; readonly reason: SessionRefusal }
  /** The reply was lost: a session may have been made. Read the list and let the person choose; never
   *  ask for a second one by itself. */
  | { readonly kind: "notKnown" };

/** How the wait for an image ended. */
export type SetupEnd =
  | { readonly kind: "ready" }
  | { readonly kind: "failed"; readonly reason: SetupFailure }
  /** Nothing is being downloaded: it was stopped from elsewhere. */
  | { readonly kind: "waiting" }
  /** The environment was removed. */
  | { readonly kind: "noEnvironment" }
  /** The list is refused, there is no service, or no reading was understood for 15 seconds: `reason` is
   *  then the last one's, a word for a log. */
  | { readonly kind: "unavailable"; readonly reason: LinksReadRefusal | "noService" | (string & {}) }
  | { readonly kind: "aborted" };

/** `folder`: the path that cannot be an environment's (it is not a directory at or under the person's
 *  own, or its path has a link, a colon or a line break); left out when no folder was given. `image`:
 *  the service has no image of that id. `color`: it has no such color. `unsupported`: the service is
 *  from before this call. */
export type EnvironmentRefusal =
  | { readonly kind: "refused"; readonly reason: "folder"; readonly folder?: string }
  | { readonly kind: "refused"; readonly reason: "name" | "image" | "color" | "noEnvironment" | "notInDevMode" | "notAllowed" | "failed" | "unsupported" | "noService" | "notSent" | "other" };

/** How a change of an environment ended. `refused`: certainly not done. `notKnown`: read the list; never
 *  send it again by itself. */
export type EnvironmentChange<Done extends object = object> =
  | ({ readonly kind: "done" } & Done)
  | EnvironmentRefusal
  | { readonly kind: "notKnown" };

export interface SessionSize {
  readonly rows: number;
  readonly columns: number;
}

export interface DevelopmentEnvironmentsService {
  readonly read: (options?: { readonly signal?: AbortSignal }) => Promise<EnvironmentsRead>;
  /** A shell in the environment's first folder, detached: attach to it. It starts the environment, and
   *  where its image is missing it starts the download and says `preparing`. It can take long. */
  readonly newSession: (environment: string, size: SessionSize, options?: { readonly name?: string; readonly signal?: AbortSignal }) => Promise<SessionStart>;
  /** After `preparing`: reads the list about once a second until the download ends one way or another.
   *  `onSetup` hears each state that differs from the last, the progress among them. A reading that
   *  fails is made again, for 15 seconds of failures in a row. The download has no limit, and ending
   *  the wait, however it ends, never stops it. */
  readonly waitForSetup: (environment: string, options?: { readonly signal?: AbortSignal; readonly onSetup?: (setup: EnvironmentSetup) => void }) => Promise<SetupEnd>;
  /** The images to choose from. */
  readonly images: (options?: { readonly signal?: AbortSignal }) => Promise<EnvironmentImagesRead>;
  /** A new environment of the image with that `id` of `images`, or of the default. Nothing is downloaded
   *  or started. An older service passes over `image`: offer no choice where `images` is `unsupported`. */
  readonly create: (name: string, folders: readonly string[], options?: { readonly image?: string }) => Promise<EnvironmentChange<{ readonly environment: string }>>;
  /** Changes the word alone: no session, link or folder is touched. */
  readonly setColor: (environment: string, color: EnvironmentColor) => Promise<EnvironmentChange>;
  readonly rename: (environment: string, name: string) => Promise<EnvironmentChange>;
  /** `isRestartNeeded`: it runs with the folders it had until it is stopped and started again. */
  readonly setFolders: (environment: string, folders: readonly string[]) => Promise<EnvironmentChange<{ readonly isRestartNeeded: boolean }>>;
  /** Ends what runs in it, and a download. */
  readonly stop: (environment: string) => Promise<EnvironmentChange>;
  /** Stops and deletes it and its links. The folders stay. */
  readonly remove: (environment: string) => Promise<EnvironmentChange>;
  /** Downloads the image where it is not there, also after a failure, and returns at once: follow the
   *  list. */
  readonly fetch: (environment: string) => Promise<EnvironmentChange>;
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

/** Time as `waitForSetup` reads it. */
export interface EnvironmentsClock {
  /** Milliseconds from any start, never back. */
  readonly now: () => number;
  /** Ends after `ms`, or at once when `signal` aborts. */
  readonly pause: (ms: number, signal?: AbortSignal) => Promise<void>;
}

export interface EnvironmentsPlaces {
  readonly file: string;
  readonly socket: { readonly path: string } | { readonly perPerson: string };
  /** A test's own, which it moves itself. */
  readonly clock?: EnvironmentsClock;
}

const NAME = "com.rougeos.Environments";
/** What a service says to a call that it does not have. */
const METHOD_NOT_FOUND = "org.varlink.service.MethodNotFound";

/** Where the service listens, in the person's runtime folder. */
export const ENVIRONMENTS_SOCKET = "rouge-environments/sessions.sock";
const FIRST_PAUSE_MS = 1000;
const LAST_PAUSE_MS = 30_000;
const NONE: LinkRequests = { apps: [], environments: [] };
/** How often a download is asked about. */
const SETUP_PAUSE_MS = 1000;
/** The longest wait for the apps that can be linked. */
const APPS_MS = 60_000;
/** How long readings may fail in a row before the wait ends: a service that restarts is back well within. */
const LOST_MS = 15_000;
const CLOCK: EnvironmentsClock = {
  now: () => performance.now(),
  pause: (ms, signal) => new Promise((resolve) => {
    const end = () => {
      clearTimeout(timer);
      signal?.removeEventListener("abort", end);
      resolve();
    };
    const timer = setTimeout(end, ms);
    signal?.addEventListener("abort", end);
  }),
};

const READ_REFUSALS: Readonly<Record<string, LinksReadRefusal>> = { not_in_dev_mode: "notInDevMode", not_allowed: "notAllowed", failed: "failed" };
const SETUP_FAILURES: Readonly<Record<string, SetupFailure>> = {
  no_network: "noNetwork", disk_full: "diskFull", not_found: "notFound", broken: "broken", failed: "failed",
};
const ENDED_CAUSES: Readonly<Record<string, EndedSession["cause"]>> = {
  network_restarted: "networkRestarted", stopped_by_person: "stoppedByPerson", engine_failed: "engineFailed",
};
const SESSION_REFUSALS: Readonly<Record<string, SessionRefusal>> = {
  no_environment: "noEnvironment", not_in_dev_mode: "notInDevMode", not_allowed: "notAllowed", failed: "failed", busy: "busy",
  not_started: "notStarted", restart_needed: "restartNeeded",
};
const ENVIRONMENT_REFUSALS: Readonly<Record<string, Exclude<EnvironmentRefusal["reason"], "folder">>> = {
  name: "name", image: "image", color: "color", no_environment: "noEnvironment", not_in_dev_mode: "notInDevMode", not_allowed: "notAllowed", failed: "failed",
};
const CHANGE_REFUSALS: Readonly<Record<string, LinkRefusal>> = {
  not_installed: "notInstalled", no_environment: "noEnvironment", not_in_dev_mode: "notInDevMode", not_allowed: "notAllowed", failed: "failed",
};

export function environmentsAt({ file, socket, clock = CLOCK }: EnvironmentsPlaces): Environments & {
  readonly links: EnvironmentLinks;
  readonly linksService: EnvironmentLinksService;
  readonly developmentEnvironments: DevelopmentEnvironments;
  readonly developmentEnvironmentsService: DevelopmentEnvironmentsService;
} {
  const service = { interface: NAME, socket };
  const method = <R>(name: string, read: (parameters: unknown) => R): ServiceMethod<object, R> => ({ service, method: name, read });
  const requests = method("Requests", (o) => listOf(fieldsOf(o).requests, (item) => textOf(fieldsOf(item).app)));
  const list = method("List", (o) => {
    const { environments, dev_mode } = fieldsOf(o);
    return { environments: listOf(environments, environmentOf), ...(dev_mode != null && { isDeveloperModeOn: truthOf(dev_mode) }) };
  });
  const linked = method("Links", (o) => listOf(fieldsOf(o).links, (item) => {
    const { app, environments, refused } = fieldsOf(item);
    return { app: textOf(app), environments: listOf(environments, textOf), isRefused: truthOf(refused) };
  }));
  const [answer, dismiss, link, unlink] = ["Answer", "Dismiss", "Link", "Unlink"].map((name) => method(name, () => undefined));
  // Starting an environment may outlast a normal call, and so may a change that waits for that or
  // deletes much. A lost connection still ends each.
  const long = <R>(name: string, read: (parameters: unknown) => R): ServiceMethod<object, R> => ({ ...method(name, read), timeoutMs: Infinity });
  const started = long("NewSession", (o) => textOf(fieldsOf(o).session));
  const made = method("Create", (o) => ({ environment: textOf(fieldsOf(o).environment) }));
  const foldersSet = long("SetFolders", (o) => ({ isRestartNeeded: truthOf(fieldsOf(o).restart_needed) }));
  const [renamed, stopped, removed] = ["Rename", "Stop", "Remove"].map((name) => long(name, () => ({})));
  const colored = method("SetColor", () => ({}));
  const images = method("Images", (o) => ({ images: listOf(fieldsOf(o).images, imageOf), past: pastImagesOf(fieldsOf(o).past) }));
  // The service asks Flatpak about each installed app.
  const apps: ServiceMethod<object, { readonly apps: readonly string[] }> = {
    ...method("Apps", (o) => ({ apps: listOf(fieldsOf(o).apps, textOf) })), timeoutMs: APPS_MS,
  };
  const answerOf = async <Answer extends object>(call: ServiceMethod<object, Answer>, options?: { readonly signal?: AbortSignal }): Promise<EnvironmentAnswer<Answer>> => {
    const result = await callService(call, {}, options);
    if (result.kind === "done") return { kind: "read", ...result.value };
    return result.kind === "failed" && result.error === METHOD_NOT_FOUND ? { kind: "unsupported" } : notRead(result);
  };
  const fetched = method("Fetch", () => ({}));
  const following = new Set<Followed>();
  const listFollowing = new Set<Followed>();
  const rereadAll = () => reread([...following, ...listFollowing]);
  const refreshOf = (of: Set<Followed>) => async () => {
    const asked = [...of];
    const isRead = await reread(asked);
    return { isCurrent: isRead && asked.length > 0 && asked.every((one) => of.has(one)) };
  };

  const readEnvironments: DevelopmentEnvironmentsService["read"] = async (options) => {
    const listed = await callService(list, {}, options);
    return listed.kind === "done" ? { kind: "read", ...listed.value } : notRead(listed);
  };
  const changedEnvironment = async <Done extends object>(call: ServiceMethod<object, Done>, parameters: object): Promise<EnvironmentChange<Done>> => {
    const result = await callService(call, parameters);
    await rereadAll();
    return environmentChangeOf(result);
  };
  const waitForSetup: DevelopmentEnvironmentsService["waitForSetup"] = async (environment, { signal, onSetup } = {}) => {
    let told: string | undefined;
    /** When the first of the failed readings in a row began. */
    let lostSince: number | undefined;
    while (!signal?.aborted) {
      const began = clock.now();
      const read = await readEnvironments({ signal });
      if (signal?.aborted) break;
      if (read.kind === "refused") return { kind: "unavailable", reason: read.reason };
      if (read.kind === "noService") return { kind: "unavailable", reason: "noService" };
      if (read.kind === "read") {
        lostSince = undefined;
        const setup = read.environments.find((one) => one.id === environment)?.setup;
        if (!setup) return { kind: "noEnvironment" };
        const text = JSON.stringify(setup);
        if (text !== told) onSetup?.(setup);
        told = text;
        if (setup.kind !== "fetching") return setup;
      } else {
        lostSince ??= began;
        if (clock.now() - lostSince >= LOST_MS) return { kind: "unavailable", reason: read.reason };
      }
      await clock.pause(SETUP_PAUSE_MS, signal);
    }
    return { kind: "aborted" };
  };

  const readLinks: EnvironmentLinksService["read"] = async (options) => {
    const rows = await callService(linked, {}, options);
    if (rows.kind !== "done") return notRead(rows);
    const listed = await callService(list, {}, options);
    if (listed.kind !== "done") return notRead(listed);
    const named = new Map(listed.value.environments.map((one) => [one.id, namedOf(one)]));
    return {
      kind: "read",
      environments: listed.value.environments,
      // One that went between the two calls is left out: the file says so, and it is read again.
      apps: rows.value.map(({ app, environments, isRefused }) => ({ id: app, environments: environments.flatMap((id) => named.get(id) ?? []), isRefused })),
    };
  };
  const changed = async (call: ServiceMethod<object, undefined>, parameters: object): Promise<LinkChange> => {
    const result = await callService(call, parameters);
    // Whatever it answered: only a reading says what is linked now.
    await rereadAll();
    return changeOf(result);
  };
  const said = async (call: ServiceMethod<object, undefined>, parameters: object) => endOf(await callService(call, parameters));

  return {
    links: {
      list: environmentsListOf("environments.links", file, () => readLinks(), following),
      refresh: refreshOf(following),
    },
    developmentEnvironments: {
      list: environmentsListOf("environments.list", file, () => readEnvironments(), listFollowing),
      refresh: refreshOf(listFollowing),
    },
    developmentEnvironmentsService: {
      read: readEnvironments,
      newSession: async (environment, { rows, columns }, { name, signal } = {}) => {
        const result = await callService(started, { environment, rows, columns, name }, { signal });
        const start = sessionStartOf(result);
        // The list shows the new session, or the download, when this ends.
        if (start.kind !== "refused") await rereadAll();
        return start;
      },
      waitForSetup,
      images: (options) => answerOf(images, options),
      create: (name, folders, { image } = {}) => changedEnvironment(made, { name, folders, image }),
      setColor: (environment, color) => changedEnvironment(colored, { environment, color }),
      rename: (environment, name) => changedEnvironment(renamed!, { environment, name }),
      setFolders: (environment, folders) => changedEnvironment(foldersSet, { environment, folders }),
      stop: (environment) => changedEnvironment(stopped!, { environment }),
      remove: (environment) => changedEnvironment(removed!, { environment }),
      fetch: (environment) => changedEnvironment(fetched, { environment }),
    },
    linksService: {
      read: readLinks,
      link: (app, environment) => changed(link!, { app, environment }),
      unlink: (app, environment) => changed(unlink!, { app, environment }),
      linkableApps: (options) => answerOf(apps, options),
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
          onRequests({ apps: asked.value, environments: listed.value.environments.map(namedOf) });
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

function environmentOf(item: unknown): DevelopmentEnvironment {
  const { id, name, color, folders, state, restart_needed, sessions, ended, image, setup } = fieldsOf(item);
  const known = ENVIRONMENT_COLORS.find((one) => one === color);
  if (state !== "running" && state !== "stopped") throw new Error("not a state");
  return {
    id: textOf(id),
    name: textOf(name),
    ...(known && { color: known }),
    ...(image != null && { image: textOf(image) }),
    folders: listOf(folders, textOf),
    state,
    ...(restart_needed != null && { isRestartNeeded: truthOf(restart_needed) }),
    sessions: listOf(sessions, (row) => {
      const { id, name, windows, folder } = fieldsOf(row);
      return { id: textOf(id), name: textOf(name), windows: countOf(windows), ...(folder != null && { folder: textOf(folder) }) };
    }),
    ended: listOf(ended, (row) => {
      const { id, name, cause } = fieldsOf(row);
      return { id: textOf(id), name: textOf(name), cause: ENDED_CAUSES[textOf(cause)] ?? "other" };
    }),
    setup: setupOf(setup),
  };
}

/** An environment as the links and the requests name it. */
function namedOf({ id, name, color }: Environment): Environment {
  return { id, name, ...(color && { color }) };
}

/** Names alone: a list that is not there or not understood is empty, and takes nothing else with it. */
function pastImagesOf(value: unknown): PastEnvironmentImage[] {
  try {
    return listOf(value, (item) => {
      const { name, image } = fieldsOf(item);
      return { name: textOf(name), image: textOf(image) };
    });
  } catch {
    return [];
  }
}

function imageOf(item: unknown): EnvironmentImage {
  const { id, name, image, default: isDefault } = fieldsOf(item);
  return { id: textOf(id), name: textOf(name), image: textOf(image), isDefault: truthOf(isDefault) };
}

function setupOf(v: unknown): EnvironmentSetup {
  // A service from before the download at first use had every image.
  if (v == null) return { kind: "ready" };
  const { state, reason, received, total } = fieldsOf(v);
  switch (state) {
    case "waiting": return reason === "metered" ? { kind: state, isMetered: true } : { kind: state };
    case "ready": return { kind: state };
    case "fetching":
      return {
        kind: state,
        ...(received != null && { received: countOf(received) }),
        ...(total != null && { total: countOf(total) }),
        ...(reason === "no_network" && { isWaitingForNetwork: true }),
      };
    case "failed": return { kind: state, reason: SETUP_FAILURES[String(reason)] ?? "failed" };
    default: throw new Error("not a setup");
  }
}

/** The service's word for a refusal, or the error's last name. */
function reasonOf(result: { readonly error: string; readonly parameters: Readonly<Record<string, unknown>> }): string {
  return typeof result.parameters.reason === "string" ? result.parameters.reason : result.error.slice(result.error.lastIndexOf(".") + 1);
}

function notRead(result: Exclude<ServiceResult<unknown>, { kind: "done" }>): Exclude<EnvironmentsRead, { kind: "read" }> {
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

/** Why a call did not do its work, or that it is not known whether it did. */
function failureOf(result: Exclude<ServiceResult<unknown>, { kind: "done" }>):
  { readonly kind: "refused"; readonly word: string; readonly field?: unknown } | { readonly kind: "notSent"; readonly reason: "noService" | "notAllowed" | "notSent" } | { readonly kind: "notKnown" } {
  switch (result.kind) {
    case "failed":
      return result.error === `${NAME}.NotKnown` ? { kind: "notKnown" } : { kind: "refused", word: reasonOf(result), field: result.parameters.field };
    case "notSent": {
      const { reason } = result;
      return { kind: "notSent", reason: reason === "noService" || reason === "notAllowed" ? reason : "notSent" };
    }
    default: return { kind: "notKnown" };
  }
}

function sessionStartOf(result: ServiceResult<string>): SessionStart {
  if (result.kind === "done") return { kind: "started", session: result.value };
  const failure = failureOf(result);
  if (failure.kind === "notKnown") return failure;
  if (failure.kind === "notSent") return { kind: "refused", reason: failure.reason };
  return failure.word === "preparing" ? { kind: "preparing" } : { kind: "refused", reason: SESSION_REFUSALS[failure.word] ?? "other" };
}

function environmentChangeOf<Done extends object>(result: ServiceResult<Done>): EnvironmentChange<Done> {
  if (result.kind === "done") return { kind: "done", ...result.value };
  if (result.kind === "failed" && result.error === METHOD_NOT_FOUND) return { kind: "refused", reason: "unsupported" };
  const failure = failureOf(result);
  if (failure.kind === "notKnown") return failure;
  if (failure.kind === "notSent") return { kind: "refused", reason: failure.reason };
  const { word, field } = failure;
  if (word === "folder") return { kind: "refused", reason: "folder", ...(typeof field === "string" && { folder: field }) };
  return { kind: "refused", reason: ENVIRONMENT_REFUSALS[word] ?? "other" };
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
export const developmentEnvironments: DevelopmentEnvironments = own.developmentEnvironments;
export const developmentEnvironmentsService: DevelopmentEnvironmentsService = own.developmentEnvironmentsService;
