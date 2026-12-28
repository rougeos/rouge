// The menus of the window in front, watched once for the desktop's one program (T741;
// kit/docs/proposals/app-commands-on-the-desktop.md). The compositor says which window that is and where its
// menus are; a program of their own, `rouge-menus`, reads them and hands on what is chosen, so that no app is
// waited for here. It is started for the first window that has menus, and stays.
//
// - A menu is known by its window and by its binding, a number that is never given again while that program runs.
//   What is said of an older one than the last is passed over, and what is chosen in it goes nowhere.
// - Whoever asks for the menus gets them once. When they count no more, that is said, and nothing else is read until
//   somebody asks again: an app that has other menus all the time is not read all the time.
// - A press goes to the window it was shown for and to no other: the compositor refuses one for a window that is
//   not in front any more.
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

type Listener = (read: ReadAppMenu | undefined) => void;

/** One who asked for the menus. */
interface Reading {
  readonly listener: Listener;
  /** Those that the program was asked for, and the number of that request. Undefined while there are none. */
  asked: { readonly menu: AppMenu; readonly n: number } | undefined;
}

const readings = new Set<Reading>();
let requests = 0;
let isWatching = false;
let reader: MenusReader | undefined;
let run = 0;
/** The last binding that this run of the program told. */
let last = 0;
let front: FrontWindow | undefined;
/** The menus of the window in front, once they can be read. */
let present: AppMenu | undefined;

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

/** The person chose this item, with a press on this program. It runs in its app, or nowhere. */
export async function chooseInAppMenu(menu: AppMenu, item: number): Promise<void> {
  if (!(await handOverTo(menu.window))) {
    log("[app-menus] an item was chosen, and its window is not in front or does not answer: it does not run");
  } else if (menu.run === run && !reader?.say({ window: menu.window, binding: menu.binding, press: item })) {
    // (It is not kept for later: nobody expects it then.)
    log("[app-menus] an item was chosen, and the reader of the menus does not listen: it does not run");
  }
}

function follow(next: FrontWindow | undefined): void {
  const isSame = next !== undefined && placeOf(next) === placeOf(front);
  front = next;
  // (The program goes on with the menus that it has.)
  if (!isSame) {
    setPresent(undefined);
  }
  if (reader) {
    sayFront();
  } else if (front?.menus !== undefined) {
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
      onEnd: () => setPresent(undefined),
    });
  }
}

/** What makes its menus others than before. */
const placeOf = (of: FrontWindow | undefined): string => JSON.stringify([of?.window, of?.client, of?.menus]);

function sayFront(): void {
  reader?.say({ front: front ? { window: front.window, isOnly: front.isOnly, client: front.client, menus: front.menus } : null });
}

function setPresent(menu: AppMenu | undefined): void {
  present = menu;
  for (const reading of readings) {
    if (reading.asked) {
      readings.delete(reading);
      reading.listener(undefined);
    }
  }
  readAll();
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
  if (typeof line.all === "number") {
    const { appId } = front;
    const rows = state === "ready" ? readAppMenuRows(items) : undefined;
    for (const { listener, asked } of readings) {
      // (What an earlier request brings is from before this one asked.)
      if (asked?.menu.binding === binding && asked.n <= line.all) {
        listener(rows && { menu: asked.menu, appId, rows });
      }
    }
  } else if (line.menu === undefined && (state === "ready" ? present?.binding !== binding : present !== undefined)) {
    setPresent(state === "ready" ? { window: front.window, binding, run } : undefined);
  }
}
