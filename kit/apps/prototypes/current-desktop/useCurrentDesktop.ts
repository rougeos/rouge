// What the current desktop holds: which apps' windows are open, their order and places, and whether the
// launcher and the Control Center are open. Only what a showcase needs, not what a compositor does.
import { useState } from "react";
import { controller } from "@rouge-kit/react";
import { DESKTOP_APPS, type DesktopAppId, type DesktopAppInfo } from "./desktopApps.ts";
import { useTerminalEngine } from "./useTerminalEngine.ts";

//
// Types.
//

export interface OpenWindow {
  readonly id: DesktopAppId;
  /** Its number, as the dock names a minimized one. */
  readonly window: number;
  readonly place: readonly [number, number];
  readonly isMinimized: boolean;
}

export interface CurrentDesktopController {
  /** Those that can be opened, in the dock's order: Terminal only where its panes can draw. */
  readonly apps: readonly DesktopAppInfo[];
  /** Back to front. */
  readonly windows: readonly OpenWindow[];
  /** The app whose window is in front; undefined with none shown. */
  readonly front: DesktopAppId | undefined;
  readonly isLauncherOpen: boolean;
  readonly isColumnOpen: boolean;
  /** Chosen in the Control Center; undefined: the canvas's own. */
  readonly appearance: "dark" | "light" | undefined;
  /** Opens the app's window, or brings the one it has forward. */
  readonly open: (id: DesktopAppId) => void;
  readonly close: (id: DesktopAppId) => void;
  readonly minimize: (id: DesktopAppId) => void;
  readonly hideOthers: () => void;
  readonly showAll: () => void;
  readonly move: (id: DesktopAppId, place: readonly [number, number]) => void;
  readonly setLauncherOpen: (isOpen: boolean) => void;
  readonly setColumnOpen: (isOpen: boolean) => void;
  readonly setAppearance: (appearance: "dark" | "light") => void;
}

//
// Constants.
//

const opened = (id: DesktopAppId): OpenWindow => ({
  id,
  window: DESKTOP_APPS.findIndex(app => app.id === id) + 1,
  place: DESKTOP_APPS.find(app => app.id === id)!.place,
  isMinimized: false,
});

/** At first: Files, and Notes in front of it. */
const START: readonly OpenWindow[] = [opened("files"), opened("notes")];

//
// Controller.
//

export const useCurrentDesktop = controller(function useCurrentDesktop(): CurrentDesktopController {
  const [windows, setWindows] = useState(START);
  const [isLauncherOpen, setLauncherOpen] = useState(false);
  const [isColumnOpen, setColumnOpen] = useState(false);
  const [appearance, setAppearance] = useState<"dark" | "light">();

  const hasEngine = useTerminalEngine();
  const apps = DESKTOP_APPS.filter(app => app.id !== "terminal" || hasEngine);

  const front = windows.findLast(window => !window.isMinimized)?.id;
  const change = (id: DesktopAppId, part: Partial<OpenWindow>) => setWindows(all => all.map(window => (window.id === id ? { ...window, ...part } : window)));

  return {
    apps, windows, front, isLauncherOpen, isColumnOpen, appearance, setLauncherOpen, setAppearance,
    // The launcher does not stay over the Control Center.
    setColumnOpen: isOpen => {
      setColumnOpen(isOpen);
      if (isOpen) {
        setLauncherOpen(false);
      }
    },
    open: id => setWindows(all => [...all.filter(window => window.id !== id), { ...(all.find(window => window.id === id) ?? opened(id)), isMinimized: false }]),
    close: id => setWindows(all => all.filter(window => window.id !== id)),
    minimize: id => change(id, { isMinimized: true }),
    hideOthers: () => setWindows(all => all.map(window => (window.id === front ? window : { ...window, isMinimized: true }))),
    showAll: () => setWindows(all => all.map(window => ({ ...window, isMinimized: false }))),
    // A window is not left where its title bar cannot be reached: under the dock, or off a side.
    move: (id, [x, y]) => change(id, { place: [Math.min(Math.max(x, -400), 1300), Math.min(y, 740)] }),
  };
});
