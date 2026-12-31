// A source's value in a component or a controller (D228): read through React's external-store
// subscription, so that a change renders what reads it and nothing else. The family's helper is
// started by the first component that reads one of its sources, and ended after the last.
import { useCallback, useSyncExternalStore } from "react";
import { current, watch } from "./family.ts";
import type { Source, SystemValue } from "./sources.ts";

const UNKNOWN: SystemValue<never> = { kind: "unknown" };

/** `source`'s value: `unknown` until the helper has said, `noService` when there is no service
 *  to ask, else the value. An app reads it in a controller of its own (docs/app-structure.md),
 *  which a canvas entry fakes. With no source nothing is watched and the value is `unknown`: for
 *  a value that is read only some of the time. */
export function useSystemValue<T>(source: Source<T> | undefined): SystemValue<T> {
  const subscribe = useCallback((onChange: () => void) => (source === undefined ? () => {} : watch(source, onChange)), [source]);
  const snapshot = useCallback((): SystemValue<T> => (source === undefined ? UNKNOWN : current(source)), [source]);
  return useSyncExternalStore(subscribe, snapshot);
}
