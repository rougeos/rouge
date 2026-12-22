// A source's value in a component or a controller (D228): read through React's external-store
// subscription, so that a change renders what reads it and nothing else. The family's helper is
// started by the first component that reads one of its sources, and ended after the last.
import { useCallback, useSyncExternalStore } from "react";
import { current, watch } from "./family.ts";
import type { Source, SystemValue } from "./sources.ts";

/** `source`'s value: `unknown` until the helper has said, `noService` when there is no service
 *  to ask, else the value. An app reads it in a controller of its own (docs/app-structure.md),
 *  which a canvas entry fakes. */
export function useSystemValue<T>(source: Source<T>): SystemValue<T> {
  const subscribe = useCallback((onChange: () => void) => watch(source, onChange), [source]);
  const snapshot = useCallback(() => current(source), [source]);
  return useSyncExternalStore(subscribe, snapshot);
}
