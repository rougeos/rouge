import { useLayoutEffect, useRef, useSyncExternalStore } from "react";
import { controller } from "@rouge-kit/react";
import { callService, followService, type appsService, type AppJobs, type ServiceResult } from "@rouge-kit/system";

//
// Types.
//

type Shared = ReturnType<typeof appUpdates>;
type Updates = AppJobs["updates"];
type Failure = Exclude<ServiceResult<unknown>, { kind: "done" }>;

type State =
  | { readonly status: "checking"; readonly lost?: Extract<Failure, { kind: "unknown" }> }
  | { readonly status: "unavailable"; readonly failure: Failure | { readonly kind: "ended" } }
  | { readonly status: "ready"; readonly updates: Updates; readonly refusal?: Extract<Failure, { kind: "failed" }> }
  | { readonly status: "pending"; readonly updates: Updates; readonly isRequestedOn: boolean };

export interface AppUpdatesController {
  readonly state: State;
  readonly set: (isOn: boolean) => void;
  readonly check: () => void;
}

//
// Controller.
//

// Created once at the Settings root. Only the mounted readers keep the Watch open.
export function appUpdates(service: Pick<typeof appsService, "watch" | "setUpdates">) {
  const listeners = new Set<() => void>();
  let state: State = { status: "checking" };
  let current: AbortController | undefined;

  function snapshot() {
    return state;
  }

  function publish(next: State) {
    state = next;
    listeners.forEach(notify => notify());
  }

  // Watch also reports job progress. Only a change to the switch supersedes a refusal.
  function receive(updates: Updates) {
    if (state.status === "ready") {
      const previous = state.updates;
      if (updates.kind === "value" && previous.kind === "value" && updates.value === previous.value) return;
      if (updates.kind === "missing" && previous.kind === "missing" && updates.reason === previous.reason) return;
    }
    publish({ status: "ready", updates });
  }

  function replace() {
    current?.abort();
    current = new AbortController();
    return current.signal;
  }

  async function watch(signal: AbortSignal) {
    const result = await followService(service.watch, {}, {
      signal,
      onProgress: reading => receive(reading.updates),
    });
    if (!signal.aborted) {
      // Even a clean end leaves us unable to observe the next change.
      publish({ status: "unavailable", failure: result.kind === "done" ? { kind: "ended" } : result });
    }
  }

  function subscribe(notify: () => void) {
    listeners.add(notify);
    if (listeners.size === 1) void watch(replace());
    return () => {
      listeners.delete(notify);
      if (!listeners.size) {
        current?.abort();
        current = undefined;
        state = { status: "checking" };
      }
    };
  }

  async function save(shown: State, isOn: boolean) {
    if (shown !== state || shown.status !== "ready") return;
    if (shown.updates.kind === "value" && (shown.updates.value === "on") === isOn) return;
    // Retire the old stream before writing. A delayed snapshot must not undo the reply.
    const signal = replace();
    publish({ status: "pending", updates: shown.updates, isRequestedOn: isOn });
    const result = await callService(service.setUpdates, { on: isOn }, { signal });
    if (signal.aborted) return;

    switch (result.kind) {
      case "done":
        receive(result.value.updates);
        break;
      case "failed":
        publish({ ...shown, refusal: result });
        break;
      case "unknown":
        // Only a new Watch's first snapshot can resolve an uncertain write. Never repeat it.
        publish({ status: "checking", lost: result });
        break;
      case "notSent":
        publish({ status: "unavailable", failure: result });
        return;
    }
    void watch(signal);
  }

  function check(shown: State) {
    if (shown !== state || shown.status === "pending" || shown.status === "checking") return;
    const signal = replace();
    publish({ status: "checking" });
    void watch(signal);
  }

  return { subscribe, snapshot, save, check };
}

export const useAppUpdates = controller(function useAppUpdates(shared: Shared): AppUpdatesController {
  const state = useSyncExternalStore(shared.subscribe, shared.snapshot);
  // Closing this page must retire its callbacks even if another page keeps the same reading.
  const active = useRef<Shared | undefined>(undefined);
  useLayoutEffect(() => {
    active.current = shared;
    return () => { active.current = undefined; };
  }, [shared]);

  return {
    state,
    set: isOn => {
      if (active.current === shared) void shared.save(state, isOn);
    },
    check: () => {
      if (active.current === shared) shared.check(state);
    },
  };
});
