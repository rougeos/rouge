// A List never starts an environment. NewSession can, so send it only for a fresh press.
import { useContext, useEffectEvent, useLayoutEffect, useRef, useState } from "react";
import { addWindowSignalListener, controller, onClosing, SurfaceContext } from "@rouge-kit/react";
import type { developmentEnvironmentsService, EnvironmentSetup, SetupFailure } from "@rouge-kit/system/environments";
import type { connectTerminal, listEnvironments, newSession, Environment, Session } from "./sessions.ts";
import type { Layout } from "./layout.ts";
import type { WindowState } from "./windowState.ts";
import { useEnvironmentSetups, type EnvironmentSetups } from "./useEnvironmentSetups.ts";

export interface Service {
  readonly list: typeof listEnvironments;
  readonly create: typeof newSession;
  readonly connect: typeof connectTerminal;
  readonly waitForSetup: typeof developmentEnvironmentsService.waitForSetup;
  readonly setups: EnvironmentSetups;
}

/** The image that a press for a shell waits for, or why the wait ended without one. */
export type Download = { readonly environment: string } & (
  | { readonly state: "fetching"; readonly received?: number; readonly total?: number; readonly isWaitingForNetwork?: boolean }
  | { readonly state: "failed"; readonly reason: Failure }
);

type Failure = "network" | "disk" | "interrupted" | "unavailable" | "other";

export const FAILURES: Readonly<Record<SetupFailure, Failure>> = {
  noNetwork: "network", diskFull: "disk", notFound: "unavailable", broken: "other", failed: "other",
};

interface Listing {
  readonly environments: readonly (Pick<Environment, "id" | "name" | "state">
    & Partial<Pick<Environment, "folders" | "needsDownload">>
    // T2987. How its software stands before any press, from useEnvironmentSetups.
    & { readonly setup?: EnvironmentSetup })[];
  readonly isBusy: boolean;
  readonly problem?: "developerMode" | "unavailable" | "failed" | "missing" | "uncertain" | "uncertainUnavailable";
  /** Left out where the system does not say. */
  readonly isDeveloperModeOn?: boolean;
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
  const developerMode = useRef<boolean>(undefined);
  const surface = useContext(SurfaceContext);
  const followed = useEnvironmentSetups(
    service?.setups, listing.environments, download?.state === "fetching" ? download.environment : undefined,
  );

  function show(environments: Listing["environments"], problem?: Listing["problem"]) {
    const next = { environments, problem, isBusy: false, isDeveloperModeOn: developerMode.current };
    ready.current = next;
    shown.current = next;
    setListing(next);
  }

  async function read(signal: AbortSignal, previous: Listing) {
    const mine = ++turn.current;
    const result = await service?.list(signal).catch(() => undefined);
    if (signal.aborted || mine !== turn.current) {
      return;
    }
    const isUncertain = previous.problem === "uncertainUnavailable" || previous.problem === "uncertain";
    if (result?.kind === "done") {
      developerMode.current = result.isDeveloperModeOn;
      onList(result.value, isFirstList.current && !isUncertain);
      isFirstList.current = false;
      show(result.value, isUncertain ? "uncertain" : undefined);
    } else if (result?.kind === "failed" && result.parameters.reason === "not_in_dev_mode" && !isUncertain) {
      show(previous.environments, "developerMode");
    } else {
      show(previous.environments, isUncertain ? "uncertainUnavailable" : "unavailable");
    }
  }

  const firstRead = useEffectEvent((signal: AbortSignal) => read(signal, { environments: [], isBusy: true }));
  useLayoutEffect(() => {
    const scope = new AbortController();
    life.current = scope.signal;
    const stop = onClosing(() => scope.abort());
    void firstRead(scope.signal);
    return () => {
      stop();
      scope.abort();
      ready.current = undefined;
    };
  }, [service]);

  // In the sandbox nothing tells of a change. With nothing listed, an environment added elsewhere, or
  // Developer Mode switched, is read on the way back, with what is shown left up until the answer.
  const comeBack = useEffectEvent(async () => {
    const signal = life.current;
    const before = ready.current;
    if (!signal || !before || before.environments.length || before.problem) {
      return;
    }
    const mine = ++turn.current;
    const result = await service?.list(signal).catch(() => undefined);
    if (signal.aborted || mine !== turn.current || ready.current !== before || result?.kind !== "done") {
      return;
    }
    developerMode.current = result.isDeveloperModeOn;
    if (result.value.length) {
      onList(result.value, false);
    }
    show(result.value);
  });
  useLayoutEffect(() => {
    if (!surface) {
      return;
    }
    // A listener is told at once where the focus is already: the first list has just been asked for.
    let isOld = true;
    const unfocus = addWindowSignalListener(({ kind }) => {
      if (kind === "focus" && !isOld) {
        void comeBack();
      }
    }, surface);
    isOld = false;
    return unfocus;
  }, [surface]);

  // Consume the press before scheduling React's next render. A delayed second press belongs
  // to the previous list, even when the service has answered in the meantime.
  function begin() {
    const signal = life.current;
    if (!signal || signal.aborted || ready.current !== listing) {
      return;
    }
    ready.current = undefined;
    setListing({ ...listing, isBusy: true });
    return signal;
  }

  function refresh() {
    const signal = begin();
    if (signal) {
      void read(signal, listing);
    }
  }

  function request(id: string, signal: AbortSignal) {
    return service?.create(id, { rows: 24, columns: 80 }, signal).catch(() => undefined);
  }

  function isPreparing(result: Awaited<ReturnType<typeof request>>) {
    return result?.kind === "failed" && result.parameters.reason === "preparing";
  }

  // Follows the download for the press that asked. Answers true when its shell can be asked for.
  async function waitForDownload(environment: string, signal: AbortSignal, known: EnvironmentSetup | undefined) {
    const running = known?.kind === "fetching" ? known : undefined;
    setDownload({
      environment, state: "fetching", received: running?.received, total: running?.total,
      isWaitingForNetwork: running?.isWaitingForNetwork,
    });
    // The list is usable again: other shells can be chosen, typed in and closed.
    show(shown.current.environments);
    const end = await service!.waitForSetup(environment, {
      signal,
      onSetup: setup => {
        if (signal.aborted) {
          return;
        }
        followed.record(environment, setup);
        if (setup.kind === "fetching") {
          const { received, total, isWaitingForNetwork } = setup;
          setDownload({ environment, state: "fetching", received, total, isWaitingForNetwork });
        }
      },
    }).catch(() => ({ kind: "unavailable", reason: "failed" }) as const);
    if (signal.aborted || end.kind === "aborted") {
      return false;
    }
    if (end.kind === "ready") {
      return true;
    }
    const hosts = shown.current.environments;
    if (end.kind === "unavailable") {
      followed.record(environment, undefined);
    }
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
    const signal = begin();
    if (!signal) {
      return;
    }
    let hosts = listing.environments;
    if (!service || !hosts.some(row => row.id === id) || listing.problem === "uncertainUnavailable") {
      show(hosts, listing.problem ?? "missing");
      return;
    }
    if (download?.environment !== id) {
      setDownload(undefined);
    }
    // A download already known to run is followed first: the press then asks for its one shell.
    const known = followed.environments.find(host => host.id === id)?.setup;
    const isRunning = known?.kind === "fetching";
    let result = isRunning ? undefined : await request(id, signal);
    if (!signal.aborted && (isRunning || isPreparing(result))) {
      isWaiting.current = true;
      const isReady = await waitForDownload(id, signal, known);
      isWaiting.current = false;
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
    if (isPreparing(result)) {
      followed.record(id, undefined);
    }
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
    if (ready.current === listing && listing.problem && listing.problem !== "uncertainUnavailable") {
      show(listing.environments);
    }
  }

  // A failure that the list has since moved past: the download runs again, or the image is there.
  const setup = followed.environments.find(host => host.id === download?.environment)?.setup;
  const isOutdated = download?.state === "failed" && (setup?.kind === "fetching" || setup?.kind === "ready");
  return {
    ...listing, environments: followed.environments, download: isOutdated ? undefined : download,
    refresh, create, acknowledge, save: layout => saved?.save(layout),
  };
});
