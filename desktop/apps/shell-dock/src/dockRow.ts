// Which apps the dock shows, in what order, and how each is (T780): the ones a person keeps, then
// the others that run. One that stays running with no window (`kit.runsWithoutWindow`) does not run,
// for the person, while it has none. Worked out from what the desktop is told and from nothing else, so that with
// the compositor's feed gone the kept apps stay and no app is said to run.
import { t } from "@rouge-kit/intl";
import type { AppCondition, AppState } from "@rouge-kit/shell-app-states";
import type { ToldWindow } from "@rouge-kit/shell-feed";
import type { AppIconFile, AppNames } from "@rouge-kit/system";

//
// Types.
//

/** How an app is, as far as the dock shows it. `late`: it has been opening for 10 s. `stuck`: it does
 *  not answer. `ended`: it quit by a fault. `unopened`: it ended before it showed a window; `unasked`,
 *  as nobody could be asked what it may do; `changed`, as it was changed while that was asked. */
export type DockCondition = "closed" | "starting" | "late" | "running" | "stuck" | "ended" | "unopened" | "unasked" | "changed";

export interface DockApp {
  readonly id: string;
  readonly name: string;
  /** Of an entry of a package that has several (LibreOffice Calc): the package's name. */
  readonly packageName?: string | undefined;
  readonly icon: AppIconFile | undefined;
  readonly condition: DockCondition;
  readonly isKept: boolean;
  /** Part of the system. */
  readonly isSystem: boolean;
  /** Its window has the keyboard. */
  readonly isInFront: boolean;
  /** What is told of it now: none while it does not run. */
  readonly state: AppState | undefined;
  /** On every desktop, the one used last first. */
  readonly windows: readonly ToldWindow[];
}

/** A minimized window. */
export interface DockWindow {
  readonly window: number;
  /** Its title: private, so never logged. Its app's name when it has none. */
  readonly name: string;
  /** Its app's. */
  readonly icon: AppIconFile | undefined;
  /** The size of the small picture that the compositor has of it, in pixels; none where it has none. */
  readonly picture: readonly [number, number] | undefined;
  /** It is on its way here and still far: its icon is not drawn yet. */
  readonly isComing: boolean;
}

//
// Constants.
//

const CONDITIONS: Readonly<Record<AppCondition, DockCondition>> = {
  open: "running",
  opening: "starting",
  takingLong: "late",
  notAnswering: "stuck",
  quitUnexpectedly: "ended",
  couldNotOpen: "unopened",
  couldNotAsk: "unasked",
  changedMeanwhile: "changed",
};

const ENDED: ReadonlySet<DockCondition> = new Set(["ended", "unopened", "unasked", "changed"]);

//
// The row.
//

/** It does not run, and how it ended is told until its next start or until the person dismisses it. */
export const hasEnded = (condition: DockCondition): boolean => ENDED.has(condition);

export function dockRow(kept: readonly string[], installed: AppNames, states: readonly AppState[], focused: AppState | undefined, windows: readonly ToldWindow[]): DockApp[] {
  const byId = new Map(states.flatMap(state => (state.appId === undefined ? [] : [[state.appId, state] as const])));
  // Running as it should with no window: nothing is said of it. How it fails still is.
  const isUnseen = ({ appId, windows, condition }: AppState) => windows === 0 && condition === "open" && installed.apps.get(appId!)?.staysWithoutWindow === true;
  const show = (id: string): DockApp => {
    const state = byId.get(id);
    const of = state?.of;
    return {
      id,
      name: installed.names.get(id) || id,
      icon: installed.icons.get(id),
      condition: state === undefined || isUnseen(state) ? "closed" : CONDITIONS[state.condition],
      isKept: kept.includes(id),
      isSystem: installed.apps.get(id)?.isSystem === true,
      packageName: of === undefined ? undefined : installed.names.get(of) || of,
      isInFront: state !== undefined && state.key === focused?.key,
      state,
      windows: windows.filter(({ app }) => "id" in app && app.id === id),
    };
  };
  // What goes on with no window is there only if the launcher lists it: a helper is no app to a person. One
  // whose end is told was asked for, or had a window.
  const comes = (state: AppState) => state.windows > 0 || hasEnded(CONDITIONS[state.condition]) || installed.apps.get(state.appId!)?.isUnlisted === false;
  // One that was removed is not drawn once its last window has closed, and keeps its place for when it is
  // back. While it has one, `installed` still has it (useInstalledNames).
  const stays = kept.filter(id => installed.apps.has(id) || (byId.has(id) && comes(byId.get(id)!))).map(show);
  const others = [...byId].filter(([id, state]) => !kept.includes(id) && !isUnseen(state) && comes(state)).map(([id]) => show(id));
  return [...stays, ...others];
}

/** Whether the person may move it from the dock. */
export const canMove = ({ isMinimized, isFullscreen }: ToldWindow): boolean => !isMinimized && !isFullscreen;

/** The minimized windows, for the row's end: the one that came last is last, and none changes its place
 *  while it is there. (None is used meanwhile, so their order by use stands.) */
export function minimizedWindows(installed: AppNames, windows: readonly ToldWindow[]): DockWindow[] {
  return windows.filter(({ isMinimized }) => isMinimized).reverse().map(({ window, title, app, picture, isComing }) => {
    const id = "id" in app ? app.id : undefined;
    return { window, name: title.trim() || (id && installed.names.get(id)) || id || t.string`Window`, icon: id === undefined ? undefined : installed.icons.get(id), picture, isComing };
  });
}
