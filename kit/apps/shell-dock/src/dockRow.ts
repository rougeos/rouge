// Which apps the dock shows, in what order, and how each is (T780): the ones a person keeps, then
// the others that run. Worked out from what the desktop is told and from nothing else, so that with
// the compositor's feed gone the kept apps stay and no app is said to run.
import type { AppCondition, AppState } from "@rouge-kit/shell-app-states";
import type { ToldWindow } from "@rouge-kit/shell-feed";
import type { AppIconFile, AppNames } from "@rouge-kit/system";

//
// Types.
//

/** How an app is, as far as the dock shows it. `late`: it has been opening for 10 s. `stuck`: it does
 *  not answer. */
export type DockCondition = "closed" | "starting" | "late" | "running" | "stuck";

export interface DockApp {
  readonly id: string;
  readonly name: string;
  readonly icon: AppIconFile | undefined;
  readonly condition: DockCondition;
  readonly isKept: boolean;
  /** Its window has the keyboard. */
  readonly isInFront: boolean;
  /** What is told of it now: none while it does not run. */
  readonly state: AppState | undefined;
  /** On every desktop, the one used last first. */
  readonly windows: readonly ToldWindow[];
}

//
// Constants.
//

// How an app ended is not shown yet: it is then one that does not run.
const CONDITIONS: Readonly<Record<AppCondition, DockCondition>> = {
  open: "running",
  opening: "starting",
  takingLong: "late",
  notAnswering: "stuck",
  quitUnexpectedly: "closed",
  couldNotOpen: "closed",
};

//
// The row.
//

export function dockRow(kept: readonly string[], installed: AppNames, states: readonly AppState[], focused: AppState | undefined, windows: readonly ToldWindow[]): DockApp[] {
  const byId = new Map(states.flatMap(state => (state.appId === undefined ? [] : [[state.appId, state] as const])));
  const show = (id: string): DockApp => {
    const state = byId.get(id);
    return {
      id,
      name: installed.names.get(id) || id,
      icon: installed.icons.get(id),
      condition: state === undefined ? "closed" : CONDITIONS[state.condition],
      isKept: kept.includes(id),
      isInFront: state !== undefined && state.key === focused?.key,
      state,
      windows: windows.filter(({ app }) => "id" in app && app.id === id),
    };
  };
  // One that was removed is not drawn, and keeps its place for when it is back.
  const stays = kept.filter(id => installed.apps.has(id) || byId.has(id)).map(show);
  // What goes on with no window is there only if the launcher lists it: a helper is no app to a person.
  const comes = (state: AppState) => state.windows > 0 || installed.apps.get(state.appId!)?.isUnlisted === false;
  const others = [...byId].filter(([id, state]) => !kept.includes(id) && comes(state)).map(([id]) => show(id));
  return [...stays, ...others.filter(app => app.condition !== "closed")];
}
