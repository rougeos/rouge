// The windows that are open, and what opening and closing one does to who sits where (T801). It knows
// nothing of any layout but which grid a seat or a slot is in (seats.ts).
import type { AppId } from "../dock/dock-apps.ts";
import type { Text } from "@rouge-kit/intl";
import { freeSeat, settled, stepFor, type Grid, type Seats } from "./seats.ts";

//
// Types.
//

/** Start, top, width and height, in the screen's points. */
export type Rect = readonly [number, number, number, number];

export interface OpenWindow {
  readonly id: string;
  readonly app: AppId;
  readonly title: Text;
  readonly desktop: number;
  /** Where it is on its desktop. */
  readonly rect: Rect;
}

export interface World {
  /** In the order they were opened. */
  readonly windows: readonly OpenWindow[];
  /** From back to front. */
  readonly order: readonly string[];
  readonly desktops: number;
  /** The desktop in sight, from 0. */
  readonly desktop: number;
  /** An app's seat, which it keeps when its last window closes until another app takes it. */
  readonly seats: Seats;
  /** By app and desktop, each window's slot. */
  readonly slots: Readonly<Record<string, Seats>>;
  /** How many windows or apps a grid had room for since the overview opened: it does not shrink
   *  under the person's hand when one closes. */
  readonly held: Readonly<Record<string, number>>;
}

//
// Constants.
//

/** The apps' grid when every app has a place: six fit before anything has to give way. */
export const APP_STEPS: readonly Grid[] = [[3, 2], [4, 2], [4, 3], [5, 3], [5, 4], [6, 4]];
/** An app's windows in its place. */
export const PLACE_STEPS: readonly Grid[] = [[1, 1], [2, 1], [2, 2], [3, 2], [3, 3], [4, 3], [4, 4]];
/** The apps' columns side by side: one row, which only gets more columns. */
export const COLUMN_STEPS: readonly Grid[] = [[6, 1], [8, 1], [10, 1], [12, 1], [14, 1]];

export const EMPTY: World = { windows: [], order: [], desktops: 1, desktop: 0, seats: {}, slots: {}, held: {} };

/** The name `held` has for the apps' own grid. */
export const APPS_ROOM = "apps";

//
// Functions.
//

export const roomOf = (app: AppId, desktop: number) => `${app}/${desktop}`;

/** The apps that have a window on any desktop. */
export const openApps = (world: World): readonly AppId[] => [...new Set(world.windows.map(w => w.app))];

/** The seats of the apps that are open. */
export function takenSeats(world: World): Seats {
  return Object.fromEntries(openApps(world).map(app => [app, world.seats[app]!]));
}

/** The highest number a grid must have room for: that of who sits there, or what it had room for. */
export function highest(world: World, room: string): number {
  const seats = room === APPS_ROOM ? takenSeats(world) : world.slots[room] ?? {};
  return Math.max(0, world.held[room] ?? 0, ...Object.values(seats));
}

/** A window opens in front, on its desktop. Its app has its former seat if nobody took it, else the
 *  lowest free one; the window has the lowest free slot. */
export function withWindow(world: World, window: OpenWindow): World {
  const { id, app, desktop } = window;
  const room = roomOf(app, desktop);
  const taken = takenSeats(world);
  const isOpen = app in taken;
  const others = Object.values(taken);
  const former = world.seats[app];
  const seat = isOpen ? taken[app]! : former !== undefined && !others.includes(former) ? former : freeSeat(others);
  // Whoever is closed and sat there before has lost it.
  const seats = Object.fromEntries(Object.entries(world.seats).filter(([one, at]) => one === app || at !== seat || one in taken));
  const slots = world.slots[room] ?? {};
  return {
    ...world,
    windows: [...world.windows, window],
    order: [...world.order, id],
    desktops: Math.max(world.desktops, desktop + 1),
    seats: { ...seats, [app]: seat },
    slots: { ...world.slots, [room]: { ...slots, [id]: freeSeat(Object.values(slots)) } },
  };
}

/** A window closes. Nobody else moves, and no grid shrinks until the overview is opened again. */
export function withoutWindow(world: World, id: string): World {
  const window = world.windows.find(w => w.id === id);
  if (window === undefined) {
    return world;
  }
  const room = roomOf(window.app, window.desktop);
  const { [id]: _, ...slots } = world.slots[room]!;
  return {
    ...world,
    windows: world.windows.filter(w => w.id !== id),
    order: world.order.filter(one => one !== id),
    slots: { ...world.slots, [room]: slots },
    held: { ...world.held, [room]: highest(world, room), [APPS_ROOM]: highest(world, APPS_ROOM) },
  };
}

/** The overview opens: a grid with too much room is made smaller, and only those outside the smaller
 *  one move, into its free places. */
export function reopened(world: World): World {
  const slots = Object.fromEntries(Object.entries(world.slots).map(([room, seats]) => [room, settled(PLACE_STEPS, seats)]));
  const taken = takenSeats(world);
  const after = settled(APP_STEPS, taken);
  const moved = new Set(Object.keys(after).filter(app => after[app] !== taken[app]).map(app => after[app]));
  const closed = Object.entries(world.seats).filter(([app, seat]) => !(app in taken) && !moved.has(seat));
  return { ...world, slots, seats: { ...Object.fromEntries(closed), ...after }, held: {} };
}

/** That window in front, on the desktop in sight. */
export function inFront(world: World, id: string): World {
  const window = world.windows.find(w => w.id === id);
  return window === undefined ? world : { ...world, desktop: window.desktop, order: [...world.order.filter(one => one !== id), id] };
}

/** The step the apps' grid is at. */
export const appStep = (world: World, steps: readonly Grid[]) => stepFor(steps, highest(world, APPS_ROOM));
