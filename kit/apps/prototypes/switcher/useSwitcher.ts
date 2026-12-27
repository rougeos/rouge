// What the key does (T2208), over made-up apps: the list in the order last used, the step held
// with Command, the panel's short delay, and what letting go brings forward. The compositor will
// do this part; here it is only what the drawing needs.
import { useEffect, useState } from "react";
import type { Text } from "@rouge-kit/intl";
import type { SwitchApp, SwitchGlyph, SwitchMark } from "./switch-apps.ts";

//
// Types.
//

/** What Command-Tab goes between: apps, as on a Mac, or windows, as Alt-Tab does on Windows. */
export type SwitchUnit = "apps" | "windows";

export interface SwitchItem {
  readonly id: string;
  /** The app's name, or the window's. */
  readonly name: Text;
  /** The window's title beside an app's name, or the app's name beside a window's. */
  readonly detail: Text;
  readonly icon: string | SwitchGlyph;
  readonly mark: SwitchMark | undefined;
}

export interface SwitchHeld {
  /** The selected item's place in the list. */
  readonly index: number;
  /** The panel is on the screen: false for the first moments, so that a tap only switches. */
  readonly isShown: boolean;
}

//
// Constants.
//

/** How long Command is held before the panel is there. */
export const DELAY_MS = 150;

//
// Hook.
//

export const useSwitcher = (initialApps: readonly SwitchApp[], unit: SwitchUnit, initialHeld: SwitchHeld | undefined) => {
  const [apps, setApps] = useState(initialApps);
  const [held, setHeld] = useState(initialHeld);

  const items: readonly SwitchItem[] = unit === "apps"
    ? apps.map(a => ({ id: a.id, name: a.name, detail: a.windows[0]!.title, icon: a.icon, mark: a.mark }))
    : apps.flatMap(a => a.windows.map(w => ({ id: w.id, name: w.title, detail: a.name, icon: a.icon, mark: a.mark })));

  const isWaiting = held !== undefined && !held.isShown;
  useEffect(() => {
    if (!isWaiting) {
      return;
    }
    const timer = setTimeout(() => setHeld(h => h && { ...h, isShown: true }), DELAY_MS);
    return () => clearTimeout(timer);
  }, [isWaiting]);

  const at = (index: number) => ((index % items.length) + items.length) % items.length;

  // The chosen app comes forward with all its windows; a chosen window comes alone.
  const raise = (id: string) => {
    setHeld(undefined);
    setApps(now => {
      const owner = now.find(a => (unit === "apps" ? a.id === id : a.windows.some(w => w.id === id)));
      if (!owner) {
        return now;
      }
      const windows = unit === "apps" ? owner.windows : [...owner.windows].sort((a, b) => Number(b.id === id) - Number(a.id === id));
      return [{ ...owner, windows }, ...now.filter(a => a !== owner)];
    });
  };

  return {
    apps,
    items,
    held,
    /** Command-Tab, or with `way` -1 Shift-Command-Tab. */
    step: (way: 1 | -1) => {
      if (items.length > 0) {
        setHeld(h => (h ? { ...h, index: at(h.index + way) } : { index: at(way), isShown: false }));
      }
    },
    /** An arrow, by so many places. It does nothing with Command up. */
    move: (by: number) => setHeld(h => h && { index: at(h.index + by), isShown: true }),
    letGo: () => {
      if (held) {
        raise(items[held.index]!.id);
      }
    },
    cancel: () => setHeld(undefined),
    /** Command-Tab and Command up again before the delay is over. */
    tap: () => {
      if (items.length > 1) {
        raise(items[1]!.id);
      }
    },
    pick: raise,
    /** Command-`: the next window of the app in front comes forward, with no panel. */
    cycleWindow: (way: 1 | -1) => setApps(([front, ...rest]) => {
      if (!front) {
        return rest;
      }
      const w = front.windows;
      const windows = way === 1 ? [...w.slice(1), w[0]!] : [w[w.length - 1]!, ...w.slice(0, -1)];
      return [{ ...front, windows }, ...rest];
    }),
  };
};
