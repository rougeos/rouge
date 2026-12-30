import { useCallback, useLayoutEffect, useRef, useState } from "react";
import type { TerminalSize } from "@rouge-kit/components";
import { controller, onClosing } from "@rouge-kit/react";
import { listEnvironments, type Environment, type newSession, type Session } from "./sessions.ts";

interface Listing {
  readonly environments: readonly Environment[];
  readonly isLoading: boolean;
  readonly starting: string | undefined;
  readonly problem: "unavailable" | "missing" | "failed" | "uncertain" | "uncertainUnavailable" | undefined;
}

export interface SessionPickerController extends Listing {
  readonly refresh: () => void;
  readonly start: (environment: string, size: TerminalSize) => void;
  readonly resume: (pair: Session) => void;
}

export const useSessionPicker = controller(function useSessionPicker(
  onOpen: (pair: Session, environmentName: string, sessionName?: string) => void,
  create: typeof newSession | undefined,
): SessionPickerController {
  const [listing, setListing] = useState<Listing>({
    environments: [], isLoading: true, starting: undefined, problem: undefined,
  });
  const lifetime = useRef<AbortSignal | undefined>(undefined);
  const ready = useRef<Listing | undefined>(undefined);

  const show = useCallback((environments: readonly Environment[], problem?: Listing["problem"]) => {
    const next = { environments, isLoading: false, starting: undefined, problem };
    ready.current = next;
    setListing(next);
  }, []);

  const hasService = create !== undefined;
  const read = useCallback(async (signal: AbortSignal, isUncertain: boolean) => {
    const result = hasService ? await listEnvironments(signal).catch(() => undefined) : undefined;
    if (signal.aborted) {
      return;
    }
    if (result?.kind === "done") {
      show(result.value, isUncertain ? "uncertain" : undefined);
    } else {
      show([], isUncertain ? "uncertainUnavailable" : "unavailable");
    }
  }, [hasService, show]);

  useLayoutEffect(() => {
    const scope = new AbortController();
    lifetime.current = scope.signal;
    const stop = onClosing(() => scope.abort());
    void read(scope.signal, false);
    return () => {
      stop();
      scope.abort();
      ready.current = undefined;
    };
  }, [read]);

  // Consume a choice before React draws the pending state. Even a second
  // press delivered after the answer must belong to the new listing.
  function begin() {
    const signal = lifetime.current;
    if (!signal || signal.aborted || ready.current !== listing) {
      return;
    }
    ready.current = undefined;
    return signal;
  }

  function refresh() {
    const signal = begin();
    if (signal) {
      setListing({ ...listing, isLoading: true });
      void read(signal, listing.problem === "uncertainUnavailable" || listing.problem === "uncertain");
    }
  }

  async function start(id: string, size: TerminalSize) {
    const signal = begin();
    if (!signal) {
      return;
    }
    const environment = listing.environments.find(row => row.id === id);
    if (!environment || !create) {
      show(listing.environments, environment ? "unavailable" : "missing");
      return;
    }

    // NewSession starts a stopped environment too. Only a press may do this.
    setListing({ ...listing, starting: id, problem: undefined });
    const result = await create(id, size, signal).catch(() => undefined);
    if (signal.aborted) {
      return;
    }
    if (result?.kind === "done") {
      onOpen(result.value, environment.name);
    } else if (result?.kind === "uncertain") {
      if (result.refreshed.kind === "done") {
        show(result.refreshed.value, "uncertain");
      } else {
        show([], "uncertainUnavailable");
      }
    } else if (!result || result.kind === "unknown") {
      show([], "uncertainUnavailable");
    } else if (result.kind === "notSent") {
      show([], "unavailable");
    } else if (result.parameters.reason === "no_environment") {
      show(listing.environments.filter(row => row.id !== id), "missing");
    } else {
      show(listing.environments, "failed");
    }
  }

  function resume(pair: Session) {
    if (!begin()) {
      return;
    }
    const environment = listing.environments.find(row => row.id === pair.environment);
    const session = environment?.sessions.find(row => row.id === pair.session);
    if (environment?.state !== "running" || !session) {
      show(listing.environments, "missing");
      return;
    }
    onOpen(pair, environment.name, session.name || undefined);
  }

  return { ...listing, refresh, start, resume };
});
