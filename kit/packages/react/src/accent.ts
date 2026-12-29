// The accent the person chose, for what an app draws in code (`useAccent`). Classes follow it by
// themselves (design/accent.md). The backend says when it changes (docs/protocol.md, `accent`), and
// the module is asked again; an off-screen picture may have one of its own (picture.ts).
import { createContext, useContext, useSyncExternalStore } from "react";
import { controller } from "./fakes.tsx";
import type { NativeHost } from "./platform.ts";

/** Ours, the theme's `--color-accent` in light: where no module is loaded, and from an older one. */
const OURS = "#f0b100";

/** The accent of the off-screen picture a tree is rendered for (reconciler.ts, batchOf). */
export const PictureAccent = createContext<string | undefined>(undefined);

// One set for the process's JavaScript thread, whichever copy of this module reads it (as
// displayScale.ts has its scale).
const listeners = (): Set<() => void> => ((globalThis as any).__kitAccentListeners ??= new Set());

/** The backend's `accent`: the components that read it render again. */
export function accentChanged(): void {
  for (const listener of [...listeners()]) listener();
}

function subscribe(listener: () => void): () => void {
  listeners().add(listener);
  return () => {
    listeners().delete(listener);
  };
}

function now(): string {
  const host: NativeHost | undefined = (globalThis as any).__kitHost;
  return host?.accent?.() ?? OURS;
}

/**
 * The accent, `#rrggbb`: the one the person chose for the desktop, or ours. It is the light
 * appearance's in dark too. The component renders again when another is chosen.
 *
 * Few components need it: `bg-accent`, `text-accent-ink`, `ring-focus-ring` and the other classes
 * of the accent follow it by themselves, with the text on it kept readable. It is for a picture that
 * an app draws in code, such as a folder's.
 */
export const useAccent = controller(function useAccent(): string {
  const ofPicture = useContext(PictureAccent);
  const chosen = useSyncExternalStore(subscribe, now);
  return ofPicture ?? chosen;
});
