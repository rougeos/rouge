// How each app is, joined once for the desktop's one program and watched by its parts. It is kept for
// the life of the process from its first use: how an app ended is told only to who listens then.
import { askApps, endProgram, watchApps, type ToldApps } from "@rouge-kit/shell-feed";
import { watchFailedStarts } from "@rouge-kit/shell-launcher/starts";
import { apps, current, forceQuit, ownAppStartsKeeper, watch } from "@rouge-kit/system";
import { appStatesJoiner, type AppState, type AppStates } from "./joinAppStates.ts";

export type { AppStates };

const joiner = appStatesJoiner();
const listeners = new Set<(states: AppStates) => void>();
let told: ToldApps | undefined;
let joined: AppStates = { states: [], focused: undefined, failed: [], quits: [] };
let timer: ReturnType<typeof setTimeout> | undefined;
let isWatching = false;

/** The clock the compositor counts a launch on, in milliseconds. */
const now = (): number => Number(process.hrtime.bigint() / 1_000_000n);

function runsNow() {
  const runs = current(apps.runs);
  return runs.kind === "value" ? runs.value : undefined;
}

function joinAgain(): void {
  clearTimeout(timer);
  // With nothing told by the compositor nothing is known, whatever has started; the notices then say
  // every fault, as there is nobody to say which had no window.
  const { againInMs, ...states } = told === undefined
    ? { states: [], focused: undefined, failed: [], quits: runsNow()?.ends ?? [], againInMs: undefined }
    : joiner.join(told, runsNow(), now());
  timer = againInMs === undefined ? undefined : setTimeout(joinAgain, againInMs);
  joined = states;
  listeners.forEach((listener) => listener(states));
}

/** What Task Manager is told of a start later (`apps.copies`): kept from the desktop's own start. */
function keepStarts(): void {
  const keeper = ownAppStartsKeeper();
  const runsTold = () => {
    const runs = runsNow();
    if (runs) keeper.runs(runs.runs);
  };
  const namesTold = () => {
    const names = current(apps.names);
    if (names.kind === "value") keeper.names(names.value.names);
  };
  watch(apps.runs, runsTold);
  watch(apps.names, namesTold);
  namesTold();
  runsTold();
}

/** How each app is now, and at each change; returns the way to stop. */
export function watchAppStates(listener: (states: AppStates) => void): { readonly now: AppStates; readonly stop: () => void } {
  if (!isWatching) {
    isWatching = true;
    watch(apps.runs, joinAgain);
    watchFailedStarts((appId) => {
      joiner.notStarted(appId, now());
      joinAgain();
    });
    keepStarts();
    told = watchApps((apps) => {
      told = apps;
      joinAgain();
    }).now;
    joinAgain();
  }
  listeners.add(listener);
  return { now: joined, stop: () => listeners.delete(listener) };
}

/** Has one app, or every one, asked whether it answers. A program by itself is asked with every one. */
export function askAppState(app?: AppState): void {
  askApps(app?.appId);
}

/** Takes away the mark of an app that ended. */
export function dismissAppState({ appId }: Pick<AppState, "appId">): void {
  if (appId !== undefined) {
    joiner.dismiss(appId);
    joinAgain();
  }
}

/** Force Quit: every start of the app there is now, or the program. Whether it is over; of a program the
 *  compositor says it by its row alone. */
export async function endApp({ appId, program }: AppState): Promise<boolean> {
  if (program !== undefined) {
    endProgram(program);
    return true;
  }
  // A package is one program, whichever of its entries is shown or was started (LibreOffice Calc): its
  // Force Quit ends every start of its sandbox.
  const box = told?.apps.find((app) => app.id === appId)?.of ?? appId;
  const starts = (runsNow()?.runs ?? []).filter((run) => run.id === appId || (box !== undefined && run.sandbox === box));
  const results = await Promise.all(starts.map((run) => forceQuit(run.start)));
  return results.length > 0 && results.every((result) => result.kind === "done");
}
