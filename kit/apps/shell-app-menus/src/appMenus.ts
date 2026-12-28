// The menus of the window in front, watched once for the desktop's one program (T741;
// kit/docs/proposals/app-commands-on-the-desktop.md). The compositor says which window that is and where its
// menus are; a program of their own, `rouge-menus`, reads them and hands on what is chosen, so that no app is
// waited for here. It is started for the first window that has menus, and stays.
//
// - A menu is known by its window and by its binding, a number that is never given again while that program runs.
//   What is said of another than the present one is passed over, and what is chosen in it goes nowhere.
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

const listeners = new Set<Listener>();
let isWatching = false;
let reader: MenusReader | undefined;
let run = 0;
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

/** Reads all menus of the window in front now, and again when another is, or has others: `listener` gets them
 *  each time, and `undefined` as soon as they count no more. Returns the way to stop. */
export function readFrontMenus(listener: Listener): () => void {
  watchAppMenus();
  listeners.add(listener);
  readAll();
  return () => listeners.delete(listener);
}

/** The person chose this item, with a press on this program. It runs in its app, or nowhere. */
export async function chooseInAppMenu(menu: AppMenu, item: number): Promise<void> {
  if (!(await handOverTo(menu.window))) {
    log("[app-menus] an item was chosen, and its window is not in front or does not answer: it does not run");
  } else if (menu.run === run) {
    reader?.say({ window: menu.window, binding: menu.binding, press: item });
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
        sayFront();
      },
      onLine: hear,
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
  if (present !== undefined) {
    listeners.forEach((listener) => listener(undefined));
  }
  present = menu;
  readAll();
}

function readAll(): void {
  if (present && listeners.size > 0) {
    reader?.say({ window: present.window, binding: present.binding, all: true });
  }
}

/** A line of the program. */
function hear(line: Record<string, unknown>): void {
  const { window, binding, state, items } = line;
  if (line.press !== undefined) {
    log("[app-menus] an item was chosen, and its app is not there or has other menus: it does not run");
    return;
  }
  if (front === undefined || window !== front.window || typeof binding !== "number" || binding < (present?.binding ?? 0)) {
    return;
  }
  if (line.all === true) {
    const menu = present;
    if (menu?.binding === binding) {
      const read = state === "ready" ? { menu, appId: front.appId, rows: readAppMenuRows(items) } : undefined;
      listeners.forEach((listener) => listener(read));
    }
  } else if (line.menu === undefined && (state === "ready") !== (present?.binding === binding)) {
    setPresent(state === "ready" ? { window: front.window, binding, run } : undefined);
  }
}
