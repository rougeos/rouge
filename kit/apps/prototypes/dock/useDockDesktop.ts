// The state of the dock's desktop (T780): which apps run and how each is doing, the windows from
// back to front, and what a press on an icon does. All of it made up, in memory: on the real
// desktop the compositor's list says which app has which windows.
import { useEffect, useRef, useState } from "react";
import type { Text } from "@rouge-kit/intl";
import { APPS, KEPT, type AppId } from "./dock-apps.ts";
import { AREA_H, SCREEN_W } from "./dock-geometry.ts";

//
// Types.
//

/** How an app is doing. `starting`: pressed, no window yet. `late`: no window after LATE_MS.
 *  `stuck`: it has a window and does not answer. `ended`: it quit by a fault. */
export type AppState = "closed" | "starting" | "late" | "running" | "stuck" | "ended";

export interface DockWindow {
  readonly id: string;
  readonly app: AppId;
  /** The window's own name: a document, a folder, a conversation. */
  readonly title: Text;
  readonly at: readonly [number, number];
  readonly size: readonly [number, number];
  readonly isMinimized: boolean;
  readonly isZoomed: boolean;
}

interface Desktop {
  readonly kept: readonly AppId[];
  readonly states: Readonly<Partial<Record<AppId, AppState>>>;
  /** Back to front. */
  readonly windows: readonly DockWindow[];
  /** The window with the keyboard, if any. */
  readonly front: string | undefined;
  /** What waits in an app, for its badge: a count, or that it asks for the person. */
  readonly waiting: Readonly<Partial<Record<AppId, number | "asks">>>;
}

/** Previews only: other windows than the first two, back to front; those that start minimized, and one
 *  that starts zoomed. */
interface StartingWindows {
  readonly windows?: readonly DockWindow[];
  readonly minimized?: readonly string[];
  readonly zoomed?: string;
}

//
// Constants.
//

/** A made-up app's window comes this long after its press. */
const OPENS_MS = 900;
/** How long an app may take to open before the dock says so (T662): a healthy one on a slow machine
 *  takes long too, and it is then only called slow. */
const LATE_MS = 10_000;

const EXAMPLE: readonly [number, number] = [520, 340];

const FIRST: Desktop = {
  kept: KEPT,
  states: { files: "running", messages: "running", mail: "running", agents: "running" },
  windows: [
    { id: "files-1", app: "files", title: APPS.files.windowTitle, at: [56, 40], size: [820, 480], isMinimized: false, isZoomed: false },
    { id: "messages-1", app: "messages", title: APPS.messages.windowTitle, at: [600, 220], size: [760, 500], isMinimized: false, isZoomed: false },
  ],
  front: "messages-1",
  waiting: { mail: 3 },
};

//
// Hook.
//

export function useDockDesktop(start: StartingWindows = {}) {
  const [desktop, setDesktop] = useState<Desktop>(() => withWindows(minimized(startingWith(start.windows), start.minimized ?? []), w => ({ ...w, isZoomed: w.id === start.zoomed })));
  const timers = useRef<ReturnType<typeof setTimeout>[]>([]);
  const nextWindow = useRef(1);
  /** How many times each app was started. */
  const starts = useRef<Partial<Record<AppId, number>>>({});
  useEffect(() => () => timers.current.forEach(clearTimeout), []);

  const stateOf = (app: AppId): AppState => desktop.states[app] ?? "closed";
  // What comes of a start after so long, if the app is still in that same start: not after a Force
  // Quit, nor in the start that follows one.
  const afterStart = (app: AppId, ms: number, change: (d: Desktop) => Desktop) => {
    const start = (starts.current[app] ?? 0) + 1;
    starts.current[app] = start;
    timers.current.push(setTimeout(() => {
      if (starts.current[app] === start) {
        setDesktop(d => (d.states[app] === "starting" ? change(d) : d));
      }
    }, ms));
  };

  const pressApp = (app: AppId) => {
    const state = stateOf(app);
    if (state === "closed" || state === "ended") {
      setDesktop(d => withState(d, app, "starting"));
      if (APPS[app].neverOpens) {
        afterStart(app, LATE_MS, d => withState(d, app, "late"));
        return;
      }
      const id = `${app}-new-${nextWindow.current++}`;
      afterStart(app, OPENS_MS, d => withWindow(withState(d, app, "running"), app, id));
      return;
    }
    if (state === "starting" || state === "late") {
      return;
    }
    const id = `${app}-new-${nextWindow.current++}`;
    setDesktop(d => pressRunning(d, app, id));
  };

  return {
    desktop,
    stateOf,
    pressApp,
    onFocusWindow: (id: string | undefined) => setDesktop(d => (id ? toFront(d, [id]) : { ...d, front: undefined })),
    onMinimize: (id: string) => setDesktop(d => minimized(d, [id])),
    onRestore: (id: string) => setDesktop(d => toFront(d, [id])),
    onClose: (id: string) => setDesktop(d => withoutWindows(d, w => w.id === id)),
    onZoom: (id: string) => setDesktop(d => withWindows(d, w => (w.id === id ? { ...w, isZoomed: !w.isZoomed } : w))),
    onMove: (id: string, at: readonly [number, number]) => setDesktop(d => withWindows(d, w => (w.id === id ? { ...w, at } : w))),
    onCenter: (id: string) => setDesktop(d => toFront(withWindows(d, w => (w.id === id ? { ...w, at: [(SCREEN_W - w.size[0]) / 2, (AREA_H - w.size[1]) / 2 - 40] } : w)), [id])),
    onNewWindow: (app: AppId) => {
      const id = `${app}-new-${nextWindow.current++}`;
      setDesktop(d => withWindow(d, app, id));
    },
    onQuit: (app: AppId) => setDesktop(d => withState(withoutWindows(d, w => w.app === app), app, "closed")),
    onToggleKept: (app: AppId) => setDesktop(d => ({ ...d, kept: d.kept.includes(app) ? d.kept.filter(a => a !== app) : [...d.kept, app] })),
  };
}
export type DockDesktopState = ReturnType<typeof useDockDesktop>;

//
// Helpers.
//

function startingWith(windows: readonly DockWindow[] | undefined): Desktop {
  if (!windows) {
    return FIRST;
  }
  const running = Object.fromEntries(windows.map(w => [w.app, "running" as const]));
  return { ...FIRST, states: { ...FIRST.states, ...running }, windows, front: windows[windows.length - 1]?.id };
}

function withState(d: Desktop, app: AppId, state: AppState): Desktop {
  return { ...d, states: { ...d.states, [app]: state } };
}

function withWindows(d: Desktop, change: (w: DockWindow) => DockWindow): Desktop {
  return { ...d, windows: d.windows.map(change) };
}

/** The windows named come forward, in the order they had, and the last of them has the keyboard. */
function toFront(d: Desktop, ids: readonly string[]): Desktop {
  const moved = d.windows.filter(w => ids.includes(w.id)).map(w => ({ ...w, isMinimized: false }));
  const last = moved[moved.length - 1];
  if (!last) {
    return d;
  }
  return { ...d, windows: [...d.windows.filter(w => !ids.includes(w.id)), ...moved], front: last.id };
}

/** The keyboard goes to the frontmost window left. */
function withFrontmost(d: Desktop): Desktop {
  const open = d.windows.filter(w => !w.isMinimized);
  return { ...d, front: open[open.length - 1]?.id };
}

function minimized(d: Desktop, ids: readonly string[]): Desktop {
  return withFrontmost(withWindows(d, w => (ids.includes(w.id) ? { ...w, isMinimized: true } : w)));
}

function withoutWindows(d: Desktop, isGone: (w: DockWindow) => boolean): Desktop {
  return withFrontmost({ ...d, windows: d.windows.filter(w => !isGone(w)) });
}

function withWindow(d: Desktop, app: AppId, id: string): Desktop {
  const step = 28 * d.windows.filter(w => w.app === app).length;
  const size: readonly [number, number] = app === "files" ? [820, 480] : app === "messages" ? [760, 500] : EXAMPLE;
  const window: DockWindow = { id, app, title: APPS[app].windowTitle, at: [300 + step, 120 + step], size, isMinimized: false, isZoomed: false };
  return { ...d, windows: [...d.windows, window], front: id };
}

/** A press on a running app's icon: its windows come forward together; if all are minimized, the
 *  last one comes back; if it has none, it opens one. On the app in front it does nothing, as on
 *  macOS: a second press by habit makes no window vanish. */
function pressRunning(d: Desktop, app: AppId, newId: string): Desktop {
  const own = d.windows.filter(w => w.app === app);
  const open = own.filter(w => !w.isMinimized);
  if (own.length === 0) {
    return withWindow(d, app, newId);
  }
  if (open.length === 0) {
    return toFront(d, [own[own.length - 1]!.id]);
  }
  if (open.some(w => w.id === d.front)) {
    return d;
  }
  return toFront(d, open.map(w => w.id));
}
