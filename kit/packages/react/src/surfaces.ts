// Which of the program's surfaces a component is in: which `<Window>` of an app, or which
// `<ShellSurface>` of a program of the desktop's. Each is on a display of its own scale, and one of
// them at a time has the keyboard: what the backend tells of one names it by its element
// (docs/protocol.md, `root`), and only the components in that one hear of it.
import { createContext } from "react";
import type { FocusedField } from "./focusedField.ts";

/** A value that components render with, and those that do. */
export interface Told<T> {
  value: T;
  readonly listeners: Set<() => void>;
}

/** A surface as the components in it know it. */
export interface Surface {
  /** The scale of the display it is on. */
  readonly scale: Told<number>;
  /** The text field in it that has the focus (focusedField.ts). */
  readonly field: Told<FocusedField | undefined>;
}

/** The surface a component is in. None: it is above or beside them, or its app draws no `<Window>`. */
export const SurfaceContext = createContext<Surface | undefined>(undefined);

/** The mounted surfaces by their elements' numbers. One map for the process's JavaScript thread,
 *  whichever copy of this module reads it (as closing.ts has its handlers). */
const surfaces: Map<number, Surface> = ((globalThis as any).__kitSurfaces ??= new Map<number, Surface>());

/** The surface is mounted as element `id`. Returns what forgets it. */
export function mountSurface(id: number, surface: Surface): () => void {
  surfaces.set(id, surface);
  return () => {
    surfaces.delete(id);
  };
}

/** The elements of the mounted `<ShellSurface>`s, which are among `surfaces` with the windows'. */
const shells: Set<number> = ((globalThis as any).__kitShellSurfaces ??= new Set<number>());

/** `mountSurface`, for a `<ShellSurface>`. */
export function mountShellSurface(id: number, surface: Surface): () => void {
  shells.add(id);
  const forget = mountSurface(id, surface);
  return () => {
    shells.delete(id);
    forget();
  };
}

/** Whether the app has a shell surface mounted. */
export const hasShellSurfaces = (): boolean => shells.size > 0;

/** The element of a mounted surface. */
export const elementOf = (surface: Surface): number | undefined => {
  for (const [id, mounted] of surfaces) if (mounted === surface) return id;
  return undefined;
};

/** The surface whose element is `id`, while it is mounted. */
export const surfaceOf = (id: number | undefined): Surface | undefined => (id === undefined ? undefined : surfaces.get(id));
