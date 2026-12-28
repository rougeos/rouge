// The menus of the app in front, for all that the launcher's panel shows (T741): one reading for the program.
//
// They are read once, as the panel opens. The list of shortcuts is made of them, so for that they are read
// earlier: as the compositor says that the panel will show the list. They go as the panel closes.
import { hasFrontMenus, readFrontMenus, watchAppMenus, type ReadAppMenu } from "@rouge-kit/shell-app-menus";
import { watchLauncher, watchLauncherView, type LauncherEvent, type ToldLauncherView } from "@rouge-kit/shell-feed";

const listeners = new Set<() => void>();
let isWatching = false;
let isOpen = false;
let isListNext = false;
let read: ReadAppMenu | undefined;
let stopReading: (() => void) | undefined;

/** What was read, as far as it is there. */
export const frontMenus = (): ReadAppMenu | undefined => read;

/** Each change of `frontMenus`; returns the way to stop. */
export function watchFrontMenus(listener: () => void): () => void {
  start();
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** Calls `then` once the menus are read, or `ms` later: at once for a window that has none. Returns the way to
 *  have it not called. */
export function onceFrontIsRead(ms: number, then: () => void): () => void {
  start();
  if (read !== undefined || !hasFrontMenus()) {
    then();
    return () => {};
  }
  const end = () => {
    clearTimeout(late);
    stop();
  };
  const go = () => {
    end();
    then();
  };
  const late = setTimeout(go, ms);
  const stop = watchFrontMenus(go);
  return end;
}

function start(): void {
  if (isWatching) {
    return;
  }
  isWatching = true;
  watchAppMenus();
  const seeLauncher = (event: LauncherEvent | undefined) => {
    isOpen = event === "opened" || (event === "wanted" && isOpen);
    look();
  };
  const seeView = (told: ToldLauncherView | undefined) => {
    isListNext = told?.view === "shortcuts";
    look();
  };
  seeView(watchLauncherView(seeView).now);
  seeLauncher(watchLauncher(seeLauncher).now);
}

function look(): void {
  if (isOpen || isListNext) {
    stopReading ??= readFrontMenus(publish);
  } else if (stopReading) {
    stopReading();
    stopReading = undefined;
    publish(undefined);
  }
}

function publish(next: ReadAppMenu | undefined): void {
  if (next !== read) {
    read = next;
    listeners.forEach((listener) => listener());
  }
}
