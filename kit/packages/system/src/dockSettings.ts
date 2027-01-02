// The Dock's size and whether it hides (T780, T3183): read, followed and set. The desktop's own program
// serves it (desktop/apps/shell-dock, foldersService.ts), so there is nothing to ask where no dock runs,
// or in a sandbox.
import { followAlways } from "./followAlways.ts";
import { callService, type ServiceAddress, type ServiceMethod } from "./serviceCall.ts";
import type { OwnSource } from "./sources.ts";

//
// Types.
//

export interface DockSettings {
  /** The size chosen for an icon in the Dock, in whole points. */
  readonly size: number;
  /** It is out of sight until the pointer is at the screen's edge. */
  readonly isHiding: boolean;
  /** Its icons are drawn smaller than `size`, as it is full. */
  readonly isFull: boolean;
}

/** `noDock`: there is no dock to ask. `unknown`: it did not say; `dockSettings` has what is so. */
export type SetDockResult = "set" | "noDock" | "unknown";

interface DockChange {
  readonly size?: number;
  readonly isHiding?: boolean;
}

//
// Constants.
//

/** The sizes a person can choose: from, to, and the one before they choose. */
export const DOCK_SMALLEST = 32, DOCK_LARGEST = 72, DOCK_USUAL = 48;

const DOCK: ServiceAddress = { interface: "com.rougeos.Dock", socket: { perPerson: "com.rougeos.Dock" } };

const GET_SETTINGS: ServiceMethod<Record<string, never>, DockSettings> = {
  service: DOCK,
  method: "GetSettings",
  read: parameters => {
    const { size, isHiding, isFull } = parameters as Record<string, unknown>;
    if (typeof size !== "number" || typeof isHiding !== "boolean" || typeof isFull !== "boolean") {
      throw new Error("not the dock's settings");
    }
    return { size, isHiding, isFull };
  },
  isSubscription: true,
};

const SET_SETTINGS: ServiceMethod<DockChange, true> = { service: DOCK, method: "SetSettings", read: () => true };

/** Followed with `useSystemValue`. */
export const dockSettings: OwnSource<DockSettings> = {
  family: "dock-settings",
  name: "settings",
  observe: (onValue, onNoService, onUnknown) =>
    followAlways(GET_SETTINGS, { name: "the dock's settings", onValue, onLost: () => {}, onNoService, onUnknown }),
};

//
// Functions.
//

/** What was asked for and not sent yet, and when it is. */
let waiting: DockChange = {};
let queued: Promise<SetDockResult> | undefined;
let last: Promise<unknown> = Promise.resolve();

/** The size in whole points, from `DOCK_SMALLEST` to `DOCK_LARGEST`. It may be called at each step of a
 *  slider: one call is out at a time, and what comes meanwhile goes as one, the last value. */
export const setDockSize = (size: number): Promise<SetDockResult> =>
  set({ size: Math.min(Math.max(Math.round(size), DOCK_SMALLEST), DOCK_LARGEST) });

export const setDockHiding = (isHiding: boolean): Promise<SetDockResult> => set({ isHiding });

function set(change: DockChange): Promise<SetDockResult> {
  waiting = { ...waiting, ...change };
  queued ??= last.then(async () => {
    const sent = waiting;
    waiting = {};
    queued = undefined;
    const result = await callService(SET_SETTINGS, sent);
    if (result.kind === "done") {
      return "set";
    }
    return result.kind === "notSent" && (result.reason === "noService" || result.reason === "notAllowed") ? "noDock" : "unknown";
  });
  last = queued;
  return queued;
}
