// A List never starts an environment. NewSession can, so send it only for a fresh press.
import { useEffectEvent, useLayoutEffect, useRef, useState } from "react";
import { controller, onClosing } from "@rouge-kit/react";
import type { connectTerminal, listEnvironments, newSession, Environment, Session } from "./sessions.ts";
import type { Layout } from "./layout.ts";
import type { WindowState } from "./windowState.ts";

export interface Service {
  readonly list: typeof listEnvironments;
  readonly create: typeof newSession;
  readonly connect: typeof connectTerminal;
}

interface Listing {
  readonly environments: readonly Pick<Environment, "id" | "name" | "state">[];
  readonly isBusy: boolean;
  readonly problem?: "developerMode" | "unavailable" | "failed" | "missing" | "uncertain" | "uncertainUnavailable";
}

export interface SessionsController extends Listing {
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

  function show(environments: Listing["environments"], problem?: Listing["problem"]) {
    const next = { environments, problem, isBusy: false };
    ready.current = next;
    setListing(next);
  }

  async function read(signal: AbortSignal, previous: Listing) {
    const result = await service?.list(signal).catch(() => undefined);
    if (signal.aborted) {
      return;
    }
    const isUncertain = previous.problem === "uncertainUnavailable" || previous.problem === "uncertain";
    if (result?.kind === "done") {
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

  async function create(id: string, onCreated: (pair: Session) => void) {
    const signal = begin();
    if (!signal) {
      return;
    }
    const hosts = listing.environments;
    if (!service || !hosts.some(row => row.id === id) || listing.problem === "uncertainUnavailable") {
      show(hosts, listing.problem ?? "missing");
      return;
    }
    const result = await service.create(id, { rows: 24, columns: 80 }, signal).catch(() => undefined);
    if (signal.aborted) {
      return;
    }
    if (result?.kind === "done") {
      onCreated(result.value);
      show(hosts.map(host => host.id === id ? { ...host, state: "running" } : host));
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
      show(hosts, "failed");
    }
  }

  function acknowledge() {
    if (ready.current === listing && listing.problem && listing.problem !== "uncertainUnavailable") {
      show(listing.environments);
    }
  }

  return { ...listing, refresh, create, acknowledge, save: layout => saved?.save(layout) };
});
