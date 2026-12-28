import { useEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { callService, followService, type ServiceAddress, type ServiceMethod } from "@rouge-kit/system";

//
// Types.
//

export type Supply = "battery" | "plugged";

interface Times {
  readonly battery: number;
  readonly plugged: number;
  readonly canEdit: boolean;
}

type Problem = "unknown" | "notSent" | "failed";
type State =
  | { readonly status: "checking" | "unavailable"; readonly problem?: Problem }
  | { readonly status: "ready"; readonly times: Times; readonly problem?: Problem }
  | { readonly status: "pending"; readonly times: Times; readonly supply: Supply };

export interface SleepTimesController {
  readonly state: State;
  readonly change: ((supply: Supply, seconds: number) => void) | undefined;
  readonly check: (() => void) | undefined;
}

//
// Service.
//

// The image's own values can be outside the range an administrator can set.
function isDuration(value: unknown): value is number {
  return typeof value === "number" && Number.isInteger(value) && value >= 0 && value <= 604800;
}

function readTimes(input: unknown): Times {
  const fields = input as Record<string, unknown> | undefined;
  if (!isDuration(fields?.battery) || !isDuration(fields.plugged) || typeof fields.may_set !== "boolean") {
    throw new Error("Invalid sleep times");
  }
  const { battery, plugged, may_set } = fields;
  // Both zero is also what the service returns when the saved settings cannot
  // be used. A write in that state would replace the other timer with a default.
  return { battery, plugged, canEdit: may_set && (battery !== 0 || plugged !== 0) };
}

function readSaved(input: unknown) {
  if (typeof input !== "object" || input === null || Array.isArray(input)) {
    throw new Error("Invalid reply to SetTimes");
  }
}

//
// Controller.
//

// One watcher for the window. Retire a value as soon as the service changes it,
// even if a menu opened for that value is still on screen.
export const useSleepTimes = controller(function useSleepTimes(service: ServiceAddress): SleepTimesController {
  const [state, setState] = useState<State>({ status: "checking" });
  const current = useRef<State | undefined>(undefined);
  const active = useRef<AbortController | undefined>(undefined);
  const retry = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const delay = useRef(1000);

  function publish(next: State) {
    current.current = next;
    setState(next);
  }

  function replace() {
    clearTimeout(retry.current);
    active.current?.abort();
    active.current = new AbortController();
    return active.current.signal;
  }

  async function watch(problem?: Problem) {
    const signal = replace();
    // A background reconnect keeps the failure and retry button on screen.
    if (current.current?.status !== "unavailable") {
      publish({ status: "checking", problem });
    }
    const started = performance.now();
    const end = await followService({ service, method: "Watch", read: readTimes, isSubscription: true }, {}, {
      signal,
      onProgress: times => {
        if (!signal.aborted) {
          publish({ status: "ready", times, problem });
        }
      },
    });
    if (signal.aborted) {
      return;
    }
    publish({ status: "unavailable", problem });
    if (performance.now() - started > 60_000) {
      delay.current = 1000;
    }
    if (end.kind !== "failed" || end.error.endsWith(".TooManyWatchers")) {
      retry.current = setTimeout(() => watch(problem), delay.current);
      delay.current = Math.min(30_000, delay.current * 2);
    }
  }

  useEffect(() => {
    void watch();
    return () => {
      current.current = undefined;
      clearTimeout(retry.current);
      active.current?.abort();
    };
  }, [service]);

  async function change(supply: Supply, seconds: number) {
    if (state !== current.current || state.status !== "ready" || !state.times.canEdit) {
      return;
    }
    if (supply !== "battery" && supply !== "plugged") {
      return;
    }
    const isNever = supply === "plugged" && seconds === 0;
    if (!isNever && (!Number.isInteger(seconds) || seconds < 180 || seconds > 86400)) {
      return;
    }
    if (seconds === state.times[supply]) {
      return;
    }
    const signal = replace();
    publish({ status: "pending", times: state.times, supply });
    const set: ServiceMethod<{ battery: number } | { plugged: number }, void> = {
      service, method: "SetTimes", read: readSaved,
    };
    const result = await callService(set, supply === "battery" ? { battery: seconds } : { plugged: seconds }, { signal });
    if (!signal.aborted) {
      // A lost answer is never a reason to repeat a write. Even a successful
      // answer has no values in it, so start from the current pair in all cases.
      void watch(result.kind === "done" ? undefined : result.kind);
    }
  }

  return {
    state,
    change: state.status === "ready" && state.times.canEdit ? change : undefined,
    check: state.status === "unavailable" ? () => {
      if (state === current.current) {
        publish({ status: "checking", problem: state.problem });
        void watch(state.problem);
      }
    } : undefined,
  };
});
