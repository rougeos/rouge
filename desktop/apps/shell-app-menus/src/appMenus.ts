// The menus of the window in front, watched once for the desktop's one program (T741;
// kit/docs/proposals/app-commands-on-the-desktop.md). The compositor says which window that is and where its
// menus are; a program of their own, `rouge-menus`, reads them and hands on what is chosen, so that no app is
// waited for here. It is started for the first window that has menus or is a sandboxed app's, and stays.
//
// - A menu is known by its window and by its binding, a number that is never given again while that program runs.
//   What is said of an older one than the last is passed over, and what is chosen in it goes nowhere.
// - Whoever asks for the menus gets them once. When they count no more, that is said, and nothing else is read until
//   somebody asks again: an app that has other menus all the time is not read all the time.
// - The bar follows the titles of the menus, and has the items of one while the person has it open. The app is told
//   that it is open, and as it closes.
// - A press goes to the window it was shown for and to no other: the compositor refuses one for a window that is
//   not in front any more.
// - A row of a declared menu (`isChord`, T2542) goes to no program: its shortcut goes with the hand-over, and
//   the compositor presses it.
// - A client with which in front the reader ends a second time soon after the first is not told to it again, for
//   as long as that instance lives: its own menus are gone, and everyone else's stay.
// - What an app calls its items is private: no log here has it.
import { log } from "@rouge-kit/react/platform";
import { handOverTo, watchFrontWindow, type FrontWindow } from "@rouge-kit/shell-feed";
import { readAppMenuRows, startMenusReader, type AppMenuRow, type MenusReader } from "@rouge-kit/system";

/** Which menus: those of one window, as they were read once. */
export interface AppMenu {
  readonly window: number;
  readonly binding: number;
  /** Which start of the program that read them. */
  readonly run: number;
}

/** All menus of the window in front. */
export interface ReadAppMenu {
  readonly menu: AppMenu;
  /** The app's id: a claim, unless the app is in a sandbox (`FocusedApp.appId`). */
  readonly appId: string;
  readonly rows: readonly AppMenuRow[];
}

/** The titles of the menus of the window in front, as they are now: each opens a menu (`openInAppMenu`). */
export interface AppMenuBar {
  readonly menu: AppMenu;
  readonly titles: readonly AppMenuRow[];
}

/** What is in a menu that is open: nothing if the app does not answer (`silent`), or has no such menu any more. */
export interface OpenedAppMenu {
  readonly state: "ready" | "silent" | "none";
  readonly rows: readonly AppMenuRow[];
}

type Listener = (read: ReadAppMenu | undefined) => void;
type BarListener = (bar: AppMenuBar | undefined) => void;

/** A menu that a person has open. */
interface Opening {
  readonly menu: AppMenu;
  readonly item: number;
  readonly listener: (read: OpenedAppMenu) => void;
}

/** One who asked for the menus. */
interface Reading {
  readonly listener: Listener;
  /** Those that the program was asked for, and the number of that request. Undefined while there are none. */
  asked: { readonly menu: AppMenu; readonly n: number } | undefined;
}

/** So long the titles of the window that was in front stay while those of the next one are on their way: an app
 *  answers in a few milliseconds, and the bar would be empty for a frame. Nothing opens in them then. */
const TITLES_STAY_MS = 100;

/** A second end of the reader within this counts against the same client in front. */
const ENDS_WITHIN_MS = 60_000;
/** So many of those are remembered. */
const CLIENTS = 64;

const NOTHING: OpenedAppMenu = { state: "none", rows: [] };

const readings = new Set<Reading>();
const barListeners = new Set<BarListener>();
const openings = new Set<Opening>();
let requests = 0;
let isWatching = false;
let reader: MenusReader | undefined;
let run = 0;
/** The last binding that this run of the program told. */
let last = 0;
let front: FrontWindow | undefined;
/** The menus of the window in front, once they can be read. */
let present: AppMenu | undefined;
/** Its titles, as they were told last: those of the window before for a moment. */
let bar: AppMenuBar | undefined;
let barEnds: ReturnType<typeof setTimeout> | undefined;
/** The shortcuts of the present menus' declared rows, by the rows' numbers: what choosing one presses. */
const chords = new Map<number, readonly string[]>();
/** When the reader last ended with each client in front, and those whose menus are not read any more. */
const ends = new Map<string, number>();
const shutOut = new Set<string>();

/** Watches the window in front from now on, so that its menus are known when they are asked for. */
export function watchAppMenus(): void {
  if (!isWatching) {
    isWatching = true;
    follow(watchFrontWindow(follow).now);
  }
}

/** Whether the window in front has menus that can be read, as far as is known now. */
export const hasFrontMenus = (): boolean => present !== undefined;

/** Reads all menus of the window in front once, now or as soon as there are any: `listener` gets them, and
 *  `undefined` as soon as they count no more, which is the last that it hears. Returns the way to stop. */
export function readFrontMenus(listener: Listener): () => void {
  watchAppMenus();
  const reading: Reading = { listener, asked: undefined };
  readings.add(reading);
  readAll();
  return () => readings.delete(reading);
}

/** Follows the titles of the menus of the window in front. `listener` is told each change, and `undefined` when it has
 *  none, or none that can be read. */
export function watchAppMenuBar(listener: BarListener): { readonly now: AppMenuBar | undefined; readonly stop: () => void } {
  watchAppMenus();
  barListeners.add(listener);
  return { now: bar, stop: () => void barListeners.delete(listener) };
}

/** The person opened a menu: the app is told, and asked for what is in it. `listener` is told that, and each change of
 *  it, until the way to close it that this returns is taken. Never before this has returned. */
export function openInAppMenu(menu: AppMenu, item: number, listener: Opening["listener"]): () => void {
  const opening: Opening = { menu, item, listener };
  openings.add(opening);
  if (!isPresent(menu) || !reader?.say({ window: menu.window, binding: menu.binding, open: item })) {
    queueMicrotask(() => endOpening(opening));
  }
  return () => {
    if (openings.delete(opening)) {
      reader?.say({ window: menu.window, binding: menu.binding, close: item });
    }
  };
}

/** The person chose this item, with a press on this program. It runs in its app, or nowhere. */
export async function chooseInAppMenu(menu: AppMenu, item: number): Promise<void> {
  // (One of menus that are no more takes no press of the person's: nothing is handed over for it.)
  if (!isPresent(menu)) {
    log("[app-menus] an item was chosen, and its app is not there or has other menus: it does not run");
    return;
  }
  // (Read now: the menus may be others by the time of the answer.)
  const chord = chords.get(item);
  if (!(await handOverTo(menu.window, chord))) {
    log("[app-menus] an item was chosen, and its window is not in front or does not answer: it does not run");
  } else if (!chord && menu.run === run && !reader?.say({ window: menu.window, binding: menu.binding, press: item })) {
    // (It is not kept for later: nobody expects it then.)
    log("[app-menus] an item was chosen, and the reader of the menus does not listen: it does not run");
  }
}

function follow(next: FrontWindow | undefined): void {
  const isSame = next !== undefined && placeOf(next) === placeOf(front);
  front = next;
  // (The program goes on with the menus that it has.)
  if (!isSame) {
    setPresent(undefined, next?.menus !== undefined);
  }
  if (reader) {
    sayFront();
  } else if (front && (front.menus !== undefined || isSandboxed(front.client))) {
    reader = startMenusReader({
      onStart: () => {
        run += 1;
        last = 0;
        sayFront();
      },
      onLine: hear,
      onRoom: () => {
        sayFront();
        readAll();
      },
      onEnd: () => {
        countEnd();
        setPresent(undefined);
      },
    });
  }
}

/** An app in a sandbox may have menus declared in its package, though it says of none (T2542). */
const isSandboxed = (client: unknown): boolean => typeof client === "object" && client !== null && "sandbox" in client;

/** What makes its menus others than before. */
const placeOf = (of: FrontWindow | undefined): string => JSON.stringify([of?.window, of?.client, of?.menus]);

const clientOf = (of: FrontWindow): string => JSON.stringify(of.client);

/** The reader has ended: one more for the client in front, if its menus were asked for. */
function countEnd(): void {
  if (!front || (front.menus === undefined && !isSandboxed(front.client))) {
    return;
  }
  const client = clientOf(front);
  const last = ends.get(client);
  if (last !== undefined && performance.now() - last < ENDS_WITHIN_MS) {
    shutOut.add(client);
    log("[app-menus] the reader of the menus ended twice with one app in front: that app's menus are not read any more");
  }
  ends.set(client, performance.now());
  for (const kept of [ends, shutOut]) {
    if (kept.size > CLIENTS) {
      kept.delete(kept.keys().next().value!);
    }
  }
}

function sayFront(): void {
  if (!front || shutOut.has(clientOf(front))) {
    reader?.say({ front: null });
    return;
  }
  const { window, isOnly, isDialog, noKeys, client, menus } = front;
  // (`isDialog` only where it is one.)
  reader?.say({ front: { window, isOnly, isDialog: isDialog || undefined, noKeys, client, menus } });
}

const isPresent = (menu: AppMenu): boolean => menu.binding === present?.binding && menu.run === present.run;

/** `areOthersComing`: the titles of the next menus are on their way. */
function setPresent(menu: AppMenu | undefined, areOthersComing = false): void {
  present = menu;
  chords.clear();
  if (!menu && !areOthersComing) {
    setBar(undefined);
  } else if (!menu && bar) {
    barEnds ??= setTimeout(() => setBar(undefined), TITLES_STAY_MS);
  }
  for (const opening of openings) {
    if (!isPresent(opening.menu)) {
      endOpening(opening);
    }
  }
  for (const reading of readings) {
    if (reading.asked) {
      readings.delete(reading);
      reading.listener(undefined);
    }
  }
  readAll();
}

function setBar(next: AppMenuBar | undefined): void {
  clearTimeout(barEnds);
  barEnds = undefined;
  bar = next;
  barListeners.forEach((listener) => listener(next));
}

function endOpening(opening: Opening): void {
  if (openings.delete(opening)) {
    opening.listener(NOTHING);
  }
}

/** Asks for all of the present menus, for those who wait for some. */
function readAll(): void {
  const waiting = [...readings].filter((reading) => !reading.asked);
  if (!present || waiting.length === 0) {
    return;
  }
  // `all` is a number: rouge-menus and the launcher must come from one commit.
  const asked = { menu: present, n: requests + 1 };
  if (reader?.say({ window: present.window, binding: present.binding, all: asked.n })) {
    requests = asked.n;
    waiting.forEach((reading) => {
      reading.asked = asked;
    });
  }
}

/** Keeps the shortcuts of the declared rows among these, and in their menus. */
function keepChords(rows: unknown): void {
  for (const row of Array.isArray(rows) ? rows : []) {
    const { id, isChord, shortcut, items } = (row ?? {}) as Record<string, unknown>;
    if (isChord === true && typeof id === "number" && Array.isArray(shortcut)) {
      chords.set(id, shortcut as readonly string[]);
    }
    keepChords(items);
  }
}

/** A line of the program. */
function hear(line: Record<string, unknown>): void {
  const { window, binding, state, items } = line;
  if (line.press !== undefined) {
    log("[app-menus] an item was chosen, and its app is not there or has other menus: it does not run");
    return;
  }
  if (front === undefined || window !== front.window || typeof binding !== "number" || binding < last) {
    return;
  }
  last = binding;
  if (binding === present?.binding) {
    keepChords(items);
  }
  if (typeof line.all === "number") {
    const { appId } = front;
    const rows = state === "ready" ? readAppMenuRows(items) : undefined;
    for (const { listener, asked } of readings) {
      // (What an earlier request brings is from before this one asked.)
      if (asked?.menu.binding === binding && asked.n <= line.all) {
        listener(rows && { menu: asked.menu, appId, rows });
      }
    }
  } else if (typeof line.menu === "number") {
    const read: OpenedAppMenu = state === "ready" || state === "silent" ? { state, rows: readAppMenuRows(items) } : NOTHING;
    for (const { menu, item, listener } of openings) {
      if (isPresent(menu) && menu.binding === binding && item === line.menu) {
        listener(read);
      }
    }
  } else if (state !== "ready") {
    setPresent(undefined);
  } else {
    if (present?.binding !== binding) {
      setPresent({ window: front.window, binding, run }, true);
    }
    if (present) {
      setBar({ menu: present, titles: readAppMenuRows(items) });
    }
  }
}
