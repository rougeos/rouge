// Whether the person has Reduce Motion on (`useIsMotionReduced`). The backend says so when it
// changes (docs/protocol.md, `motionreduced`); it is off until told.
import { useSyncExternalStore } from "react";
import { controller } from "./fakes.tsx";
import type { Told } from "./surfaces.ts";

// One value for the process's JavaScript thread, whichever copy of this module reads it (as
// displayScale.ts has its scale).
const reduced = (): Told<boolean> => ((globalThis as any).__kitMotionReduced ??= { value: false, listeners: new Set<() => void>() });

/** The backend's `motionreduced`: the components that read it render again. */
export function setMotionReduced(value: boolean): void {
  const told = reduced();
  if (told.value === value) return;
  told.value = value;
  for (const listener of [...told.listeners]) listener();
}

function subscribe(listener: () => void): () => void {
  const { listeners } = reduced();
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/**
 * Whether the person has Reduce Motion on, on Linux and on macOS; the component renders again when
 * it changes.
 *
 * Most apps never need it: the `motion-*` classes, `enter-*`, `exit-*` and the components already
 * follow the setting (docs/motion.md). It is for what moves without them: motion an app computes
 * frame by frame or times with a timer, such as a picture that pans by itself or a page that
 * scrolls on its own.
 */
export const useIsMotionReduced = controller(function useIsMotionReduced(): boolean {
  return useSyncExternalStore(subscribe, () => reduced().value);
});
