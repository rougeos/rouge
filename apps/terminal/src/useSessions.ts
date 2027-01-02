// A List never starts an environment. NewSession can, so send it only for a fresh press.
import { useContext, useEffectEvent, useLayoutEffect, useRef, useState } from "react";
import { addWindowSignalListener, controller, onClosing, SurfaceContext } from "@rouge-kit/react";
import type { developmentEnvironmentsService, SetupFailure } from "@rouge-kit/system/environments";
import type {
  connectTerminal, followEnvironments, listEnvironments, newSession, Environment, News, Session,
} from "./sessions.ts";
import { panesOf, type Layout } from "./layout.ts";
import type { WindowState } from "./windowState.ts";

export interface Service {
  readonly list: typeof listEnvironments;
  readonly create: typeof newSession;
  readonly connect: typeof connectTerminal;
  readonly waitForSetup: typeof developmentEnvironmentsService.waitForSetup;
  /** Left out where nothing tells of a change: the list is then read on the way back alone. */
  readonly follow?: typeof followEnvironments;
}

/** The image that a press for a shell waits for, or why the wait ended without one. */
export type Download = { readonly environment: string } & (
  | { readonly state: "fetching"; readonly received?: number; readonly total?: number }
  | { readonly state: "failed"; readonly reason: Failure }
);

type Failure = "network" | "disk" | "interrupted" | "unavailable" | "other";

const FAILURES: Readonly<Record<SetupFailure, Failure>> = {
  noNetwork: "network", diskFull: "disk", notFound: "unavailable", broken: "other", failed: "other",
};

// How often the list is asked for again while a session in it has not answered, and how many times:
// about ten seconds. A program in an environment can leave such an entry there for good (T3246).
const ASK_AGAIN_MS = 2_000;
const ASKS_AGAIN = 5;

type List = Extract<Awaited<ReturnType<Service["list"]>>, { kind: "done" }>;

interface Listing {
  readonly environments: readonly (Pick<Environment, "id" | "name" | "state">
    & Partial<Pick<Environment, "folders" | "needsDownload">>)[];
  readonly isBusy: boolean;
  readonly problem?: "developerMode" | "unavailable" | "failed" | "missing" | "uncertain" | "uncertainUnavailable";
  /** Left out where the system does not say. */
  readonly isDeveloperModeOn?: boolean;
  /** The first shell of all is being started: no press was made, so there is nothing to choose yet. */
  readonly isStarting?: boolean;
}

// What Terminal shows of an environment. Its sessions and their windows change with every attach.
function isSame(shown: Listing["environments"], next: Listing["environments"]) {
  const text = (rows: Listing["environments"]) => JSON.stringify(
    rows.map(({ id, name, state, folders, needsDownload }) => [id, name, state, folders, !!needsDownload]),
  );
  return text(shown) === text(next);
}

export interface SessionsController extends Listing {
  readonly download?: Download;
  readonly refresh: () => void;
  readonly create: (id: string, onCreated: (pair: Session) => void) => void;
  readonly acknowledge: () => void;
  readonly save: (layout: Layout) => void;
}

export const useSessions = controller(function useSessions(
  service: Service | undefined,
  saved: WindowState,
  onList: (environments: readonly Environment[], canSelectFirst: boolean) => void,
  /** A shell is about to be asked for with no press. Returns what takes it when it is there. */
  onFirstShell: () => (pair: Session) => void,
): SessionsController {
  const [listing, setListing] = useState<Listing>({ environments: [], isBusy: true });
  const ready = useRef<Listing | undefined>(undefined);
  const life = useRef<AbortSignal | undefined>(undefined);
  const isFirstList = useRef(true);
  const [download, setDownload] = useState<Download>();
  // One press waits for a download at a time, and nothing else starts a shell meanwhile.
  const isWaiting = useRef(false);
  const shown = useRef<Listing>(listing);
  // A list asked for before the second request for a shell must not replace its outcome.
  const turn = useRef(0);
  // The service's last word of the environments, until there is a list to hold it against.
  const news = useRef<News>(undefined);
  // The window came back, or the service told of a change, and the list has not been read since.
  const isOwed = useRef(false);
  // The list that a read on the way back replaced: a press made on it still counts.
  const replaced = useRef<Listing>(undefined);
  const developerMode = useRef<boolean>(undefined);
  const surface = useContext(SurfaceContext);

  function show(environments: Listing["environments"], problem?: Listing["problem"]) {
    const next = { environments, problem, isBusy: false, isDeveloperModeOn: developerMode.current };
    replaced.current = undefined;
    ready.current = next;
    shown.current = next;
    setListing(next);
  }

  async function read(signal: AbortSignal, previous: Listing) {
    isOwed.current = false;
    const mine = ++turn.current;
    const result = await service?.list(signal).catch(() => undefined);
    if (signal.aborted || mine !== turn.current) {
      return;
    }
    const isUncertain = previous.problem === "uncertainUnavailable" || previous.problem === "uncertain";
    if (result?.kind === "done") {
      const isFirst = isFirstList.current && !isUncertain;
      const list = isFirst ? await answered(result, signal) : result;
      if (signal.aborted || mine !== turn.current) {
        return;
      }
      developerMode.current = list.isDeveloperModeOn;
      onList(list.value, isFirst);
      isFirstList.current = false;
      show(list.value, isUncertain ? "uncertain" : undefined);
      if (isFirst) {
        startFirst(list.value, signal);
      }
    } else if (result?.kind === "failed" && result.parameters.reason === "not_in_dev_mode" && !isUncertain) {
      show(previous.environments, "developerMode");
    } else {
      show(previous.environments, isUncertain ? "uncertainUnavailable" : "unavailable");
    }
  }

  // The service's word is no list to show: it says whether what is shown is old. A list is then read
  // as on the way back, so that one set of rules takes every list that Terminal did not ask a press for.
  function compare() {
    const told = news.current;
    const shownNow = ready.current;
    if (!told || !shownNow) {
      return;
    }
    news.current = undefined;
    if (shownNow.problem === "unavailable" || shownNow.problem === "developerMode"
      || developerMode.current !== told.isDeveloperModeOn || !isSame(shownNow.environments, told.environments)) {
      isOwed.current = true;
    }
  }
  const hear = useEffectEvent((told: News) => {
    news.current = told;
    compare();
    void catchUp();
  });

  const firstRead = useEffectEvent((signal: AbortSignal) => read(signal, { environments: [], isBusy: true }));
  useLayoutEffect(() => {
    const scope = new AbortController();
    life.current = scope.signal;
    const unfollow = service?.follow?.(hear);
    scope.signal.addEventListener("abort", () => unfollow?.());
    const stop = onClosing(() => scope.abort());
    void firstRead(scope.signal);
    return () => {
      stop();
      scope.abort();
      ready.current = undefined;
    };
  }, [service]);

  // The list is read again when the service tells of a change, and on the way back to the window,
  // which is all there is with a service from before `Watch` and while its connection is being made
  // again. What is shown stays until the answer, and stays as it is if the answer says nothing new or
  // does not come. A list asked for during a press is read once that is over; during the wait for a
  // download the list is in use, and is read as at any other time.
  const catchUp = useEffectEvent(async () => {
    const signal = life.current;
    const before = ready.current;
    if (!isOwed.current || !signal || signal.aborted || !before
      || before.problem === "uncertain" || before.problem === "uncertainUnavailable") {
      return;
    }
    const mine = ++turn.current;
    let result = await service?.list(signal).catch(() => undefined);
    if (signal.aborted || mine !== turn.current) {
      return;
    }
    if (ready.current !== before) {
      void catchUp();
      return;
    }
    isOwed.current = false;
    if (result?.kind !== "done") {
      return;
    }
    if (isFirstList.current && isAwaited(result)) {
      // As at the start: nothing to press on until the sessions have answered, or the wait is over.
      consume({ environments: before.environments, isBusy: true });
      result = await answered(result, signal);
      if (signal.aborted || mine !== turn.current) {
        return;
      }
    }
    // What a press was refused for is still true of it. A list that could not be read is read now.
    const problem = before.problem === "failed" || before.problem === "missing" ? before.problem : undefined;
    const isUnchanged = problem === before.problem && developerMode.current === result.isDeveloperModeOn
      && isSame(before.environments, result.value);
    developerMode.current = result.isDeveloperModeOn;
    if (isUnchanged) {
      return;
    }
    // Only a first environment brings its shells with it. With some listed, no tab is closed from
    // here: a shell tells of its own end, and Refresh then takes its tab.
    const isFirst = isFirstList.current;
    if (!before.environments.length && result.value.length) {
      onList(result.value, isFirst);
    }
    isFirstList.current = false;
    show(result.value, problem);
    replaced.current = before;
    // The first list that could be read may come this way, after one that could not.
    if (isFirst) {
      startFirst(result.value, signal);
    }
  });
  // A read or a comparison that had to wait for a press.
  useLayoutEffect(() => {
    compare();
    void catchUp();
  }, [listing, download]);
  useLayoutEffect(() => {
    if (!surface) {
      return;
    }
    // A listener is told at once where the focus is already: the first list has just been asked for.
    let isOld = true;
    const unfocus = addWindowSignalListener(({ kind }) => {
      if (kind === "focus" && !isOld) {
        isOwed.current = true;
        void catchUp();
      }
    }, surface);
    isOld = false;
    return unfocus;
  }, [surface]);

  // The list a press acts on: the one on screen when it was made, or what a read on the way back
  // has put in its place since.
  function pressed() {
    const current = ready.current;
    return current && (current === listing || replaced.current === listing) ? current : undefined;
  }

  // Consume the press before scheduling React's next render. A delayed second press belongs
  // to the previous list, even when the service has answered in the meantime.
  function begin() {
    const signal = life.current;
    const current = pressed();
    if (!signal || signal.aborted || !current) {
      return;
    }
    consume({ ...current, isBusy: true });
    return { signal, current };
  }

  function consume(busy: Listing) {
    ready.current = undefined;
    replaced.current = undefined;
    setListing(busy);
  }

  // Where a first shell would be started: in the environment of the shell that was in front, else
  // in the first. A download is large and waits for a press.
  function firstHost(environments: readonly Environment[]) {
    const front = saved?.layout?.sessions.find(session => session.id === saved.layout?.selected)?.environment;
    return [environments.find(row => row.id === front), environments[0]].find(row => row && !row.needsDownload);
  }

  // A session that did not answer in time may be there (T3246). It is waited for where it matters:
  // it was kept, so that its place would be lost, or a first shell would be started beside it. One
  // that Terminal never had, in another environment, holds up nothing.
  function isAwaited({ value: environments, isDeveloperModeOn }: List) {
    if (!saved) {
      return false;
    }
    const isKept = saved.layout?.sessions.flatMap(panesOf).some(pane =>
      environments.find(row => row.id === pane.environment)?.unanswered?.includes(pane.session));
    return !!isKept || (isDeveloperModeOn !== false && !environments.some(row => row.sessions.length)
      && !!firstHost(environments)?.unanswered);
  }

  // The first list to go by: asked for again while a session is waited for. A list that could not be
  // read leaves the one before. Closing the window ends the wait and its timer.
  async function answered(first: List, signal: AbortSignal) {
    let list = first;
    for (let asked = 0; asked < ASKS_AGAIN && !signal.aborted && isAwaited(list); asked++) {
      await new Promise<void>(resolve => {
        const end = () => {
          clearTimeout(timer);
          signal.removeEventListener("abort", end);
          resolve();
        };
        const timer = setTimeout(end, ASK_AGAIN_MS);
        signal.addEventListener("abort", end);
      });
      const again = signal.aborted ? undefined : await service!.list(signal).catch(() => undefined);
      if (again?.kind === "done") {
        list = again;
      }
    }
    return list;
  }

  // With no shell in any environment there is nothing to restore, so the window opens on a new one,
  // as if an environment had been pressed, whatever was kept from before (T3210): in that of the shell
  // that was in front, else in the first. Nothing is started when the saved state could not be read,
  // which is also what a second Terminal finds while the first has it, and nothing beside a session
  // there that has still not answered.
  function startFirst(environments: readonly Environment[], signal: AbortSignal) {
    const host = firstHost(environments);
    const current = ready.current;
    if (!saved || developerMode.current === false || environments.some(row => row.sessions.length)
      || !host || host.unanswered || !current) {
      return;
    }
    consume({ ...current, isBusy: true, isStarting: true });
    void ask(host.id, { signal, current }, onFirstShell());
  }

  function refresh() {
    const press = begin();
    if (press) {
      void read(press.signal, press.current);
    }
  }

  function request(id: string, signal: AbortSignal) {
    return service?.create(id, { rows: 24, columns: 80 }, signal).catch(() => undefined);
  }

  function isPreparing(result: Awaited<ReturnType<typeof request>>) {
    return result?.kind === "failed" && result.parameters.reason === "preparing";
  }

  // Follows the download for the press that asked. Answers true when its shell can be asked for.
  async function waitForDownload(environment: string, signal: AbortSignal) {
    setDownload({ environment, state: "fetching" });
    // The list is usable again: other shells can be chosen, typed in and closed.
    show(shown.current.environments);
    const end = await service!.waitForSetup(environment, {
      signal,
      onSetup: setup => {
        if (setup.kind === "fetching" && !signal.aborted) {
          setDownload({ environment, state: "fetching", received: setup.received, total: setup.total });
        }
      },
    }).catch(() => ({ kind: "unavailable", reason: "failed" }) as const);
    isWaiting.current = false;
    if (signal.aborted || end.kind === "aborted") {
      return false;
    }
    if (end.kind === "ready") {
      return true;
    }
    const hosts = shown.current.environments;
    if (end.kind === "noEnvironment") {
      setDownload(undefined);
      show(hosts.filter(host => host.id !== environment), "missing");
    } else if (end.kind === "unavailable" && end.reason === "notInDevMode") {
      setDownload(undefined);
      show(hosts, "developerMode");
    } else {
      const reason = end.kind === "failed" ? FAILURES[end.reason] : end.kind === "waiting" ? "interrupted" : "unavailable";
      setDownload({ environment, state: "failed", reason });
    }
    return false;
  }

  async function create(id: string, onCreated: (pair: Session) => void) {
    if (isWaiting.current) {
      return;
    }
    const press = begin();
    if (press) {
      await ask(id, press, onCreated);
    }
  }

  // The request for a shell, and all that may come of it.
  async function ask(id: string, { signal, current }: NonNullable<ReturnType<typeof begin>>, onCreated: (pair: Session) => void) {
    let hosts = current.environments;
    if (!service || !hosts.some(row => row.id === id) || current.problem === "uncertainUnavailable") {
      show(hosts, current.problem ?? "missing");
      return;
    }
    if (download?.environment !== id) {
      setDownload(undefined);
    }
    let result = await request(id, signal);
    if (!signal.aborted && isPreparing(result)) {
      isWaiting.current = true;
      const isReady = await waitForDownload(id, signal);
      if (!isReady) {
        return;
      }
      // The one repeat for this press. It is busy like any other request.
      turn.current++;
      ready.current = undefined;
      setListing({ ...shown.current, isBusy: true });
      result = await request(id, signal);
      hosts = shown.current.environments;
    }
    if (signal.aborted) {
      return;
    }
    // Still preparing after a ready download: the image went again. A fresh press starts over.
    setDownload(isPreparing(result) ? { environment: id, state: "failed", reason: "interrupted" } : undefined);
    if (result?.kind === "done") {
      onCreated(result.value);
      show(hosts.map(host => host.id === id ? { ...host, state: "running", needsDownload: false } : host));
    } else if (result?.kind === "uncertain" && result.refreshed.kind === "done") {
      onList(result.refreshed.value, false);
      show(result.refreshed.value, "uncertain");
    } else if (!result || result.kind === "unknown" || result.kind === "uncertain") {
      show(hosts, "uncertainUnavailable");
    } else if (result.kind === "notSent") {
      show(hosts, "unavailable");
    } else if (result.parameters.reason === "not_in_dev_mode") {
      show(hosts, "developerMode");
    } else if (result.parameters.reason === "no_environment") {
      show(hosts, "missing");
    } else {
      show(hosts, isPreparing(result) ? undefined : "failed");
    }
  }

  function acknowledge() {
    const current = pressed();
    if (current?.problem && current.problem !== "uncertainUnavailable") {
      show(current.environments);
    }
  }

  return { ...listing, download, refresh, create, acknowledge, save: layout => saved?.save(layout) };
});
