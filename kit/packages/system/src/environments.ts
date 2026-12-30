// Links between apps and development environments, as far as the desktop's question needs them
// (T2357; os/services/environments/com.rougeos.Environments.varlink, spec 43 section 3): the apps
// that asked to run a command and have no link, and the person's answer. For the desktop's own piece
// alone: the service answers no app.
//
// No service, no file and no environment are ordinary: nothing is asked then. No app's and no
// environment's name is in a log line.
import { followStateFile } from "./stateFile.ts";
import { callService, type ServiceMethod, type ServiceResult } from "./serviceCall.ts";
import { fieldsOf, listOf, textOf } from "./serviceRead.ts";

export interface Environment {
  readonly id: string;
  /** As the person named it. */
  readonly name: string;
}

export interface LinkRequests {
  /** The apps that wait for an answer, by id. */
  readonly apps: readonly string[];
  /** What an app can be linked to. */
  readonly environments: readonly Environment[];
}

/** How an answer ended. `failed`, `noEnvironment`: nothing was done, and it can be said again.
 *  `never`: the person can do nothing about it (the app is gone, no dev mode, not allowed).
 *  `notKnown`: it may or may not have been done. */
export type LinkEnd =
  | { readonly kind: "done" }
  | { readonly kind: "failed" | "noEnvironment" | "never"; readonly reason: string }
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
const FIRST_PAUSE_MS = 1000;
const LAST_PAUSE_MS = 30_000;
const NONE: LinkRequests = { apps: [], environments: [] };

export function environmentsAt({ file, socket }: EnvironmentsPlaces): Environments {
  const service = { interface: NAME, socket };
  const method = <R>(name: string, read: (parameters: unknown) => R): ServiceMethod<object, R> => ({ service, method: name, read });
  const requests = method("Requests", (o) => listOf(fieldsOf(o).requests, (item) => textOf(fieldsOf(item).app)));
  const list = method("List", (o) => listOf(fieldsOf(o).environments, (item) => {
    const { id, name } = fieldsOf(item);
    return { id: textOf(id), name: textOf(name) };
  }));
  const [answer, dismiss] = [method("Answer", () => undefined), method("Dismiss", () => undefined)];
  const said = async (call: ServiceMethod<object, undefined>, parameters: object) => endOf(await callService(call, parameters));

  return {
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
    link: (app, environment) => said(answer, { app, environment }),
    refuse: (app) => said(answer, { app }),
    dismiss: (app) => said(dismiss, { app }),
  };
}

function endOf(result: ServiceResult<undefined>): LinkEnd {
  switch (result.kind) {
    case "done": return { kind: "done" };
    case "failed": {
      if (result.error === `${NAME}.NotKnown`) return { kind: "notKnown" };
      const reason = typeof result.parameters.reason === "string" ? result.parameters.reason : result.error.slice(result.error.lastIndexOf(".") + 1);
      if (reason === "no_environment") return { kind: "noEnvironment", reason };
      return { kind: reason === "not_installed" || reason === "not_in_dev_mode" || reason === "not_allowed" ? "never" : "failed", reason };
    }
    case "notSent": return { kind: "failed", reason: result.reason };
    default: return { kind: "notKnown" };
  }
}

const RUNTIME = process.env.XDG_RUNTIME_DIR;

export const environments: Environments = environmentsAt({
  // Without a runtime folder there is no service: a folder that is not there.
  file: `${RUNTIME ?? "/nonexistent"}/rouge-environments/requests`,
  socket: { perPerson: "rouge-environments/sessions.sock" },
});
