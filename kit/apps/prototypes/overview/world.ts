// The windows that are open, and what opening and closing one does to who sits where (T801). It knows
// nothing of any layout but which grid a seat or a slot is in (seats.ts).
import type { AppId } from "../dock/dock-apps.ts";
import type { Text } from "@rouge-kit/intl";
import { cellOf, freeSeat, gridAt, settled, stepFor, type Grid, type Seats } from "./seats.ts";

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
  /** Which of its app's windows it was when it opened, so that it is drawn the same ever after. */
  readonly variant: number;
}

/** The two layouts that give an app a seat, each by its own rule. */
export type SeatedLayout = "places" | "columns";

export interface World {
  /** In the order they were opened. */
  readonly windows: readonly OpenWindow[];
  /** From back to front. */
  readonly order: readonly string[];
  readonly desktops: number;
  /** The desktop in sight, from 0. */
  readonly desktop: number;
  /** An app's seat in each layout, which it keeps when its last window closes until another app
   *  takes it. */
  readonly seats: Readonly<Record<SeatedLayout, Seats>>;
  /** The rooms (roomOf) whose plate reaches over the place under its own as well. */
  readonly tall: readonly string[];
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
/** The same when the app has the place under its own too, from its fifth window on. */
export const TALL_STEPS: readonly Grid[] = [[2, 3], [2, 4], [3, 4], [3, 5]];
/** The highest slot that a plate of one place shows well. */
const LAST_OF_ONE = 3;
/** The apps' columns side by side: one row, which only gets more columns. */
export const COLUMN_STEPS: readonly Grid[] = [[6, 1], [8, 1], [10, 1], [12, 1], [14, 1]];

export const SEAT_STEPS: Record<SeatedLayout, readonly Grid[]> = { places: APP_STEPS, columns: COLUMN_STEPS };

export const EMPTY: World = { windows: [], order: [], desktops: 1, desktop: 0, seats: { places: {}, columns: {} }, tall: [], slots: {}, held: {} };

//
// Functions.
//

export const roomOf = (app: AppId, desktop: number) => `${app}/${desktop}`;

/** The apps that have a window on any desktop. */
export const openApps = (world: World): readonly AppId[] => [...new Set(world.windows.map(w => w.app))];

/** The seats of the apps that are open. */
export function takenSeats(world: World, layout: SeatedLayout): Seats {
  return Object.fromEntries(openApps(world).map(app => [app, world.seats[layout][app]!]));
}

/** The highest number a grid must have room for: that of who sits there, or what it had room for.
 *  `room` is a layout, for its grid of apps, or an app's windows on a desktop. */
export function highest(world: World, room: string): number {
  const seats = room === "places" || room === "columns" ? takenSeats(world, room) : world.slots[room] ?? {};
  return Math.max(0, world.held[room] ?? 0, ...Object.values(seats));
}

/** The step a layout's grid of apps is at. */
export const appStep = (world: World, layout: SeatedLayout) => stepFor(SEAT_STEPS[layout], highest(world, layout));

/** The seat right under `seat` in the grid as it is, if there is one. */
export function seatUnder(world: World, seat: number): number | undefined {
  const [columns, rows] = gridAt(APP_STEPS, appStep(world, "places"));
  const [column, row] = cellOf(APP_STEPS, seat);
  return Array.from({ length: columns * rows }, (_, one) => one).find(one => {
    const [c, r] = cellOf(APP_STEPS, one);
    return c === column && r === row + 1;
  });
}

/** The places that a tall plate reaches over, by the app whose it is. */
export function reached(world: World): ReadonlyMap<number, string> {
  return new Map(world.tall.flatMap(room => {
    const app = room.slice(0, room.lastIndexOf("/"));
    const under = seatUnder(world, world.seats.places[app]!);
    return under === undefined ? [] : [[under, app] as const];
  }));
}

/** The world with `room`'s plate tall, if it has windows enough and nobody is under it. */
function reaching(world: World, room: string): World {
  const app = room.slice(0, room.lastIndexOf("/"));
  if (world.tall.includes(room) || highest(world, room) <= LAST_OF_ONE) {
    return world;
  }
  const under = seatUnder(world, world.seats.places[app]!);
  const by = under === undefined ? undefined : reached(world).get(under);
  const isFree = under !== undefined && !Object.values(takenSeats(world, "places")).includes(under) && (by === undefined || by === app);
  return isFree ? { ...world, tall: [...world.tall, room] } : world;
}

/** Where an app that opens sits: where it sat before if that is free, else in the lowest free seat. A
 *  place that another app reaches over is taken only when the grid has no other. */
function seated(world: World, layout: SeatedLayout, app: AppId): Seats {
  const before = world.seats[layout];
  const taken = takenSeats(world, layout);
  if (app in taken) {
    return before;
  }
  const others = Object.values(taken);
  const over = layout === "places" ? [...reached(world).keys()] : [];
  const former = before[app];
  const [columns, rows] = gridAt(SEAT_STEPS[layout], appStep(world, layout));
  const untouched = freeSeat([...others, ...over]);
  const seat = former !== undefined && !others.includes(former) && !over.includes(former) ? former
    : untouched < columns * rows ? untouched : freeSeat(others);
  // Whoever is closed and sat there before has lost it.
  return { ...Object.fromEntries(Object.entries(before).filter(([one, at]) => one in taken || at !== seat)), [app]: seat };
}

/** A window opens in front, on its desktop, in the lowest free slot of its app's. */
export function withWindow(world: World, window: OpenWindow): World {
  const { id, app, desktop } = window;
  const room = roomOf(app, desktop);
  const slots = world.slots[room] ?? {};
  const seats = { places: seated(world, "places", app), columns: seated(world, "columns", app) };
  // A plate that reached over the seat now taken gives it back.
  const giver = app in takenSeats(world, "places") ? undefined : reached(world).get(seats.places[app]!);
  return reaching({
    ...world,
    windows: [...world.windows, window],
    order: [...world.order, id],
    desktops: Math.max(world.desktops, desktop + 1),
    seats,
    tall: world.tall.filter(one => giver === undefined || !one.startsWith(`${giver}/`)),
    slots: { ...world.slots, [room]: { ...slots, [id]: freeSeat(Object.values(slots)) } },
  }, room);
}

/** A window closes. Nobody else moves, and no grid or plate shrinks until the overview is opened again. */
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
    held: { ...world.held, [room]: highest(world, room), places: highest(world, "places"), columns: highest(world, "columns") },
  };
}

/** A layout's seats in the smallest grid that has room for all: only those outside it move. */
function reseated(world: World, layout: SeatedLayout): Seats {
  const taken = takenSeats(world, layout);
  const after = settled(SEAT_STEPS[layout], taken);
  const moved = new Set(Object.keys(after).filter(app => after[app] !== taken[app]).map(app => after[app]));
  const closed = Object.entries(world.seats[layout]).filter(([app, seat]) => !(app in taken) && !moved.has(seat));
  return { ...Object.fromEntries(closed), ...after };
}

/** The overview opens: a grid with too much room is made smaller, and only those outside the smaller
 *  one move, into its free places. Then the plates with many windows reach over what is free. */
export function reopened(world: World): World {
  const slots = Object.fromEntries(Object.entries(world.slots).map(([room, seats]) => [room, settled(PLACE_STEPS, seats)]));
  const seats = { places: reseated(world, "places"), columns: reseated(world, "columns") };
  const rooms = Object.keys(slots).filter(room => Object.keys(slots[room]!).length > 0);
  return rooms.reduce(reaching, { ...world, slots, seats, tall: [], held: {} });
}

/** That window in front, on the desktop in sight. */
export function inFront(world: World, id: string): World {
  const window = world.windows.find(w => w.id === id);
  return window === undefined ? world : { ...world, desktop: window.desktop, order: [...world.order.filter(one => one !== id), id] };
}
