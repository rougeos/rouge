// The running copies of each app, for the system's Task Manager (T2412): the service manager's starts
// (`apps.runs`), with what each uses, read from its control group (runningApps.ts), and what the
// desktop saw of it when it started. Read only: nothing here ends anything.
//
// One launch is one copy. A sandboxed app's launch has two units, the one the desktop started and the
// scope Flatpak made for what runs: they are one only where the first one's process is in the second,
// or started what is in it. Never by their name or their time. Where a scope cannot be tied so, the
// app's copies are marked `isLaunchUnsure`.
//
// A launch whose app has not been started (`isWaiting`, as `apps.runs` tells it) is no copy yet.
//
// Who reads it: any program outside a sandbox, as it could ask the service manager itself. No
// sandboxed app can: it has neither the manager nor the control groups.
import { ownSlice, observeUnitUse, type UnitUse } from "./runningApps.ts";

export interface AppCopy {
  /** The app's id, by the name of its unit: to be shown, never trusted. */
  readonly id: string;
  /** The service manager's own id of the launch, which no other ever has. It stays for the copy's life,
   *  also when the desktop's unit of it has ended first: it is then in `starts` no more. */
  readonly start: string;
  /** The ids of its units' starts that are not over. */
  readonly starts: readonly string[];
  /** It cannot be told whether this is a launch of its own or part of another of the same app. Where any
   *  copy of an app has it, show the app's total and count no copies. */
  readonly isLaunchUnsure?: true;
  /** When the service manager began it, in milliseconds since 1970. */
  readonly startedAt: number | undefined;
  /** The app's name as the desktop saw it when this copy started. Undefined: nobody saw it start. It is
   *  written by programs of the person's own: to be shown as text, never used to choose what is acted
   *  on. */
  readonly name: string | undefined;
  /** Whether it runs the version that is installed now. Undefined: it cannot be told. */
  readonly isInstalled: boolean | undefined;
  /** Cores kept busy over about the last second, 1 being one. Undefined where it is not known, never 0
   *  for that. */
  readonly cpu: number | undefined;
  /** Bytes, as `apps.running` counts them. Undefined where it is not known. */
  readonly memory: number | undefined;
}

export interface AppCopies {
  readonly copies: readonly AppCopy[];
}

/** A start as `apps.runs` tells it, with what only this file reads. */
export interface StartedRun {
  readonly id: string;
  readonly start: string;
  readonly unit?: string;
  readonly since?: number;
  readonly pid?: number;
  /** The unit is up and its app has not been started: it waits for the person's answer. */
  readonly isWaiting?: true;
}

/** What the desktop kept of a start that it saw (appStarts.ts). */
export interface SeenStart {
  readonly name: string;
  /** The desktop entry the app had then, and its file's time: for an app that is no Flatpak. */
  readonly entry?: { readonly path: string; readonly time: number };
}

/** Whether a unit is one that Flatpak makes for a sandbox, by its name. */
export const isScope = (unit: string): boolean => unit.startsWith("app-flatpak-") && unit.endsWith(".scope");

/** Both, or not known. */
const sum = (values: readonly (number | undefined)[]) =>
  values.length === 0 || values.some((value) => value === undefined) ? undefined : (values as readonly number[]).reduce((a, b) => a + b, 0);

/** The launch that a scope was once seen to be part of. It stays so: at an end the desktop's unit has
 *  no main process any more, and may be gone while what it started runs on. */
export type Joined = Map<string, { readonly start: string; readonly startedAt: number | undefined }>;

/** The copies of `runs`. `use`: by unit, only what was read of the start that the unit has now.
 *  `joined`: by a scope's start, kept from one call to the next and added to. */
export function joinCopies(
  runs: readonly StartedRun[], use: ReadonlyMap<string, UnitUse>, seen: (start: string) => SeenStart | undefined,
  isEntryStill: (id: string, entry: SeenStart["entry"]) => boolean | undefined, joined: Joined,
): readonly AppCopy[] {
  const useOf = (run: StartedRun) => (run.unit === undefined ? undefined : use.get(run.unit));
  runs = runs.filter((run) => !run.isWaiting);
  const services = runs.filter((run) => !isScope(run.unit ?? ""));
  const scopesOf = new Map<StartedRun, StartedRun[]>();
  const loose: StartedRun[] = [];
  for (const scope of runs.filter((run) => isScope(run.unit ?? ""))) {
    const chain = useOf(scope)?.chain ?? [];
    const was = joined.get(scope.start);
    const launch = services.find((run) => run.id === scope.id
      && (was ? run.start === was.start : run.pid !== undefined && chain.includes(run.pid)));
    if (launch) {
      joined.set(scope.start, { start: launch.start, startedAt: launch.since });
      scopesOf.set(launch, [...(scopesOf.get(launch) ?? []), scope]);
    } else {
      loose.push(scope);
    }
  }
  // A scope that was not read yet cannot be told apart from a part of another of the app's runs: it is
  // left out until it is, about a second, so that a new launch is one row from the first.
  const told = loose.filter((scope) => useOf(scope) !== undefined || !runs.some((run) => run !== scope && run.id === scope.id));
  // An app has a part whose launch cannot be told: a scope the portal made, or one beside a launch
  // whose own unit is empty, so that what it started is somewhere.
  const unsure = new Set(told.filter((scope) => !joined.has(scope.start)).filter((scope) => {
    const read = useOf(scope);
    return read !== undefined
      && (read.isFromPortal || services.some((run) => run.id === scope.id && !scopesOf.has(run) && useOf(run)?.isEmpty === true));
  }).map((scope) => scope.id));

  return [...services, ...told].map((run): AppCopy => {
    const members = [run, ...(scopesOf.get(run) ?? [])];
    // A unit with no process has nothing to count.
    const counted = members.map(useOf).filter((read) => read === undefined || !read.isEmpty);
    const kept = members.map((member) => seen(member.start)).find((one) => one !== undefined);
    const flatpak = members.map((member) => useOf(member)?.isInstalled).find((one) => one !== undefined);
    const isSandboxed = members.some((member) => isScope(member.unit ?? ""));
    // What is left of a launch keeps the launch's id and time.
    const was = joined.get(run.start);
    return {
      id: run.id,
      start: was?.start ?? run.start,
      starts: members.map((member) => member.start),
      ...(unsure.has(run.id) && { isLaunchUnsure: true as const }),
      startedAt: was ? was.startedAt : run.since,
      name: kept?.name,
      isInstalled: isSandboxed ? flatpak : isEntryStill(run.id, kept?.entry),
      cpu: sum(counted.map((read) => read?.cpu)),
      memory: sum(counted.map((read) => read?.memory)),
    };
  }).sort((a, b) => (a.id < b.id ? -1 : a.id > b.id ? 1 : (a.startedAt ?? 0) - (b.startedAt ?? 0)));
}

export interface CopiesPlaces {
  /** The app.slice folder of control groups. */
  readonly slice: string;
  readonly proc: string;
  readonly intervalMs: number;
  /** Where the desktop keeps what it saw of each start. */
  readonly seenFile: string;
  /** The data folders that desktop entries are looked for in, the person's first. */
  readonly dataFolders: readonly string[];
}

/** Drops what is kept of units and starts that are not among `runs`, so that nothing of what ended
 *  stays for as long as the app runs. */
export function forget(runs: readonly StartedRun[], lives: Map<string, unknown>, joined: Joined): void {
  const units = new Set(runs.map((run) => run.unit));
  const starts = new Set(runs.map((run) => run.start));
  for (const unit of lives.keys()) if (!units.has(unit)) lives.delete(unit);
  for (const start of joined.keys()) if (!starts.has(start)) joined.delete(start);
}

/** Calls `onValue` with the copies, about once a second; `onNoService` where the units cannot be read.
 *  `watchRuns` tells the starts, at once and at each change, and returns the way to stop. */
export function observeCopies(
  watchRuns: (onRuns: (runs: readonly StartedRun[] | undefined) => void) => () => void,
  places: CopiesPlaces, onValue: (value: AppCopies) => void, onNoService: () => void,
): () => void {
  let runs: readonly StartedRun[] | undefined;
  let hasRead = false;
  /** For each unit: the start it has, how many readings have come since that start was told, and the
   *  last of them that is surely of it. */
  const lives = new Map<string, { start: string; readings: number; use: UnitUse | undefined }>();
  const joined: Joined = new Map();
  const tell = () => {
    if (runs === undefined || !hasRead) return;
    const use = new Map<string, UnitUse>();
    for (const [unit, life] of lives) if (life.use) use.set(unit, life.use);
    const kept = readSeen(places.seenFile);
    onValue({ copies: joinCopies(runs, use, (start) => kept.get(start), (id, entry) => isEntryStill(places.dataFolders, id, entry), joined) });
  };
  const stopRuns = watchRuns((next) => {
    runs = next;
    if (next !== undefined) forget(next, lives, joined);
    for (const run of next ?? []) {
      if (run.unit !== undefined && lives.get(run.unit)?.start !== run.start) lives.set(run.unit, { start: run.start, readings: 0, use: undefined });
    }
    // A start and an end are told at once, and not at the next reading.
    tell();
  });
  const stopReading = observeUnitUse((read) => {
    hasRead = true;
    const rows = new Map(read.map((row) => [row.unit, row]));
    for (const [unit, life] of lives) {
      // The first reading after a start is told may have been taken before it, of the unit's last life.
      // A scope is named after its sandbox (by number), so its name is not another's from before.
      life.use = life.readings++ > 0 || isScope(unit) ? rows.get(unit) : undefined;
    }
    tell();
  }, onNoService, places.slice, places.intervalMs, places.proc);
  return () => {
    stopRuns();
    stopReading();
  };
}

/** The app's desktop entry as it is found now: the first folder that has one. */
export function entryOf(dataFolders: readonly string[], id: string): SeenStart["entry"] {
  const { statSync, realpathSync } = process.getBuiltinModule("node:fs");
  if (id.includes("/")) return undefined;
  for (const folder of dataFolders) {
    try {
      const path = realpathSync(`${folder}/applications/${id}.desktop`);
      return { path, time: statSync(path).mtimeMs };
    } catch {
      // Not in this one.
    }
  }
  return undefined;
}

function isEntryStill(dataFolders: readonly string[], id: string, entry: SeenStart["entry"]): boolean | undefined {
  const now = entryOf(dataFolders, id);
  // The image's own cannot change while the computer runs.
  if (now?.path.startsWith("/usr/") && (entry === undefined || entry.path === now.path)) return true;
  if (entry === undefined) return undefined;
  return now?.path === entry.path && now.time === entry.time;
}

export function readSeen(file: string): ReadonlyMap<string, SeenStart> {
  const { readFileSync } = process.getBuiltinModule("node:fs");
  try {
    const json: unknown = JSON.parse(readFileSync(file, "utf8"));
    return new Map(Object.entries(json as Record<string, SeenStart>).filter(([, one]) => typeof one?.name === "string"));
  } catch {
    return new Map();
  }
}

/** Where things are for the person the app runs as. */
export function ownPlaces(): CopiesPlaces {
  const { HOME = "", XDG_RUNTIME_DIR = "", XDG_DATA_HOME, XDG_DATA_DIRS } = process.env;
  return {
    slice: ownSlice(), proc: "/proc", intervalMs: 1000,
    seenFile: `${XDG_RUNTIME_DIR}/rouge-app-starts.json`,
    dataFolders: [XDG_DATA_HOME || `${HOME}/.local/share`, ...(XDG_DATA_DIRS || "/usr/local/share:/usr/share").split(":")].filter(Boolean),
  };
}
