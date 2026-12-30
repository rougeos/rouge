// The apps running in the person's session, with the processor time and the memory each uses (T788):
// read from the control groups the service manager keeps for them in app.slice, one folder a unit.
// A unit's name says whose it is; a program outside a sandbox can take any name (D183), so this is
// for showing, and decides nothing.
// A unit whose app has not been started, as `apps.runs` tells it (`isWaiting`), is left out.
//
// All of it is in a thread of its own (readApps). Reading a unit is 0.03 ms of the kernel's work, but
// now and then 1 ms and up to 14 (measured, 40 units): the app's own thread would answer nothing
// meanwhile. What comes here is the finished value.
import type { MessagePort } from "node:worker_threads";

/** An app that runs, by its id: all its units together. */
export interface RunningApp {
  /** The name of its desktop entry's file, without ".desktop". */
  readonly id: string;
  /** Processor time used since the last reading, 1 being one core kept busy: several cores give more.
   *  Undefined where it is not known, as at an app's first reading: never 0 for that. */
  readonly cpu: number | undefined;
  /** Bytes held, without the files the system keeps in memory and can drop. Undefined where it is
   *  not known. */
  readonly memory: number | undefined;
}

/** One unit of an app, for `apps.copies` (appCopies.ts). */
export interface UnitUse {
  readonly unit: string;
  readonly id: string;
  readonly cpu: number | undefined;
  readonly memory: number | undefined;
  /** No process is in it: what it held has moved to another unit, or it is ending. */
  readonly isEmpty: boolean;
  /** The next four are read of a Flatpak's scope alone. Its processes and those that started them. */
  readonly chain: readonly number[];
  /** Flatpak's portal started it, for an app that is already running or for itself: whose it is cannot
   *  be told. */
  readonly isFromPortal: boolean;
  /** Whether what runs in it is the version that is installed now. Undefined: not known. */
  readonly isInstalled: boolean | undefined;
}

const PAUSE_MS = 1000;
/** How long the first reading waits for the starts to be told. */
const STARTS_WITHIN_MS = 2000;

/** A start, as `apps.runs` tells it. */
interface Start {
  readonly unit?: string;
  readonly isWaiting?: true;
}

/** Tells the starts, at once where it has them and at each change; undefined: nothing tells them.
 *  Returns the way to stop. */
type WatchStarts = (onStarts: (starts: readonly Start[] | undefined) => void) => () => void;

/** What the thread is told of the starts. */
interface Told {
  readonly units: readonly string[];
  readonly waiting: readonly string[];
}

/** The person's own app.slice. */
export function ownSlice(): string {
  const uid = process.getuid?.();
  return `/sys/fs/cgroup/user.slice/user-${uid}.slice/user@${uid}.service/app.slice`;
}

/** Calls `onValue` with the apps that run, by id, now and about once a second; `onNoService` where
 *  the session's units cannot be read (a sandbox, a Mac). Until the returned function is called.
 *  With `watchStarts` a unit that waits is not counted; the first reading is after the first starts
 *  are told, or 2 s. */
export function observeRunningApps(
  onValue: (value: readonly RunningApp[]) => void, onNoService: () => void, slice = ownSlice(), pauseMs = PAUSE_MS,
  watchStarts?: WatchStarts,
): () => void {
  return inAThread(onValue, onNoService, slice, pauseMs, undefined, watchStarts);
}

/** The same reading, unit by unit, told after each one whether or not it differs. `proc`: where the
 *  processes are read. */
export function observeUnitUse(
  onValue: (value: readonly UnitUse[]) => void, onNoService: () => void, slice = ownSlice(), pauseMs = PAUSE_MS, proc = "/proc",
): () => void {
  return inAThread(onValue, onNoService, slice, pauseMs, proc);
}

function inAThread<T>(
  onValue: (value: T) => void, onNoService: () => void, slice: string, pauseMs: number, proc: string | undefined,
  watchStarts?: WatchStarts,
): () => void {
  const { Worker } = process.getBuiltinModule("node:worker_threads");
  let isOver = false;
  // Started from the function's text: an app is bundled in one file, with none beside it to name.
  // With none of this process's options, which may load a development server's code.
  const worker = new Worker(`(${readApps})(require("node:worker_threads").parentPort, ${JSON.stringify(slice)}, ${pauseMs}, ${JSON.stringify(proc ?? null)}, ${watchStarts !== undefined})`, { eval: true, execArgv: [] });
  worker.unref();
  worker.on("message", (value: T | undefined) => {
    if (isOver) return;
    if (value === undefined) onNoService();
    else onValue(value);
  });
  worker.on("error", (e: Error) => {
    process.stderr.write(`kit-system: the running apps are read no more: ${e.message}\n`);
    if (!isOver) onNoService();
  });
  const tell = (starts: readonly Start[] | undefined) => {
    if (isOver) return;
    const units = (some: readonly Start[]) => some.flatMap(({ unit }) => (unit === undefined ? [] : [unit]));
    const told: Told | null = starts === undefined ? null : { units: units(starts), waiting: units(starts.filter((start) => start.isWaiting)) };
    worker.postMessage(told);
  };
  const stopStarts = watchStarts?.(tell);
  // A helper that says nothing must not keep the apps from being shown.
  const startsLate = watchStarts && setTimeout(() => worker.postMessage("late"), STARTS_WITHIN_MS);
  startsLate?.unref();
  return () => {
    isOver = true;
    clearTimeout(startsLate);
    stopStarts?.();
    // Its files are closed with it.
    void worker.terminate();
  };
}

/** The thread: reads now and `pauseMs` after each reading, and posts the apps when they are not what
 *  it posted last; undefined where `slice` cannot be read. It runs from its own text, so it names
 *  nothing of this file.
 *
 *  Each unit's two files are kept open between readings: opening them each time costs four times as
 *  much. A unit's end takes its files with it: one kept open then fails to read, even where a new
 *  unit has its name. So a file that has to be opened again is another life of the unit, and what
 *  the last one counted is no baseline for it. */
function readApps(port: MessagePort, slice: string, pauseMs: number, proc: string | null, hasStarts: boolean): void {
  interface Unit {
    cpuFile: number | undefined;
    memoryFile: number | undefined;
    /** Its processor time, in microseconds, and when that was read. */
    usage: number | undefined;
    at: number;
  }
  const { isUtf8 } = process.getBuiltinModule("node:buffer");
  const { closeSync, existsSync, openSync, readdirSync, readFileSync, readlinkSync, readSync } = process.getBuiltinModule("node:fs");
  // More than the kernel writes in either file: about 2 KB.
  const buffer = Buffer.alloc(16 * 1024);
  const known = new Map<string, Unit>();
  let last: string | undefined;
  /** The units of the starts that are told, and those of them that wait; null where none are. */
  let told: { readonly units: ReadonlySet<string>; readonly waiting: ReadonlySet<string> } | null = null;

  /** The app a unit belongs to, or undefined for a unit that is no app's, by the system helper's rule
   *  (desktop/system/helper/src/units.rs): `app-ID.service`, `app-ID@ANY.service` or `app-ID-ANY.scope`,
   *  each with or without a launcher's name before the id (`app-flatpak-ID-ANY.scope`). A `-` in a
   *  name is written `\x2d`, so that one more is always between two names. A slice is not a unit of
   *  one start and is not read, as the helper lists none. */
  const appOf = (unit: string) => {
    const match = /^app-([^@]*)(?:@.*)?\.service$/s.exec(unit) ?? /^app-(.*)-[^-]*\.scope$/s.exec(unit);
    if (match === null) return undefined;
    // As systemd escapes a name: `\x2d` is a byte.
    const parts = match[1]!.slice(match[1]!.lastIndexOf("-") + 1).split("\\x");
    if (!parts.slice(1).every((part) => /^[0-9a-f]{2}/i.test(part))) return undefined;
    const bytes = Buffer.concat(parts.map((part, i) =>
      i === 0 ? Buffer.from(part) : Buffer.concat([Buffer.from(part.slice(0, 2), "hex"), Buffer.from(part.slice(2))])));
    // What a window's id can be (`is_id`, entry.rs): none of the characters the compositor takes
    // out. Its 255 bytes at most need no look: a unit's whole name has no more.
    if (bytes.length === 0 || !isUtf8(bytes)) return undefined;
    const id = bytes.toString();
    return /[\p{Cc}\u2028\u2029\u202a-\u202e\u2066-\u2069]/u.test(id) ? undefined : id;
  };

  /** Both, or not known: a sum without one of them would understate the app. */
  const sum = (a: number | undefined, b: number | undefined) => (a === undefined || b === undefined ? undefined : a + b);

  const usageOf = (text: string) => {
    const match = /^usage_usec (\d+)$/m.exec(text);
    return match === null ? undefined : Number(match[1]);
  };

  const memoryOf = (text: string) => {
    let total = 0;
    for (const field of [/^anon (\d+)$/m, /^kernel (\d+)$/m, /^shmem (\d+)$/m]) {
      const match = field.exec(text);
      if (match === null) return undefined;
      total += Number(match[1]);
    }
    // A program that runs holds something. The kernel gathers these counts now and then, and a small
    // unit that has just started reads 0 until it has.
    return total > 0 ? total : undefined;
  };

  /** `figure` of the file at `path`, through `file` where it still answers, else opened anew. */
  const readFigure = (path: string, file: number | undefined, figure: (text: string) => number | undefined) => {
    const read = (from: number) => figure(buffer.toString("latin1", 0, readSync(from, buffer, 0, buffer.length, 0)));
    if (file !== undefined) {
      try {
        const value = read(file);
        if (value !== undefined) return { file, value, isNew: false };
      } catch {
        // Its unit has ended.
      }
      closeSync(file);
    }
    let opened: number | undefined;
    try {
      opened = openSync(path, "r");
      return { file: opened, value: read(opened), isNew: true };
    } catch {
      if (opened !== undefined) closeSync(opened);
      return { file: undefined, value: undefined, isNew: true };
    }
  };

  const forget = (unit: string) => {
    const { cpuFile, memoryFile } = known.get(unit)!;
    known.delete(unit);
    for (const file of [cpuFile, memoryFile]) {
      if (file !== undefined) closeSync(file);
    }
  };

  /** A unit's use, or undefined for one that has ended. */
  const readUnit = (unit: string): Omit<RunningApp, "id"> | undefined => {
    const folder = `${slice}/${unit}`;
    const before = known.get(unit);
    const at = performance.now();
    const usage = readFigure(`${folder}/cpu.stat`, before?.cpuFile, usageOf);
    const memory = readFigure(`${folder}/memory.stat`, before?.memoryFile, memoryOf);
    known.set(unit, { cpuFile: usage.file, memoryFile: memory.file, usage: usage.value, at });
    if ((usage.value === undefined || memory.value === undefined) && !existsSync(folder)) {
      forget(unit);
      return undefined;
    }
    let cpu: number | undefined;
    if (!usage.isNew && usage.value !== undefined && before?.usage !== undefined && usage.value >= before.usage && at > before.at) {
      // Microseconds of processor time over milliseconds.
      cpu = (usage.value - before.usage) / ((at - before.at) * 1000);
    }
    return { cpu, memory: memory.value };
  };

  const textOf = (path: string) => {
    try {
      return readFileSync(path, "utf8");
    } catch {
      return undefined;
    }
  };

  /** Whether the version of the Flatpak `id` that `pid` runs in is the active one of its installation. */
  const isStillInstalled = (id: string, pid: number) => {
    const info = textOf(`${proc}/${pid}/root/.flatpak-info`);
    const path = info && /^app-path=(.+)\/files$/m.exec(info)?.[1];
    const commit = info && /^app-commit=([0-9a-f]+)$/m.exec(info)?.[1];
    // …/app/ID/ARCH/BRANCH/COMMIT
    const branch = path ? path.slice(0, path.lastIndexOf("/")) : undefined;
    if (!commit || !branch?.includes(`/app/${id}/`)) return undefined;
    try {
      return readlinkSync(`${branch}/active`) === commit;
    } catch (error) {
      return (error as NodeJS.ErrnoException).code === "ENOENT" ? false : undefined;
    }
  };

  const unitUse = (unit: string, id: string, use: Omit<RunningApp, "id">) => {
    const procs = textOf(`${slice}/${unit}/cgroup.procs`);
    const pids = (procs ?? "").split("\n").filter(Boolean).map(Number);
    const row = { unit, id, ...use, isEmpty: procs !== undefined && pids.length === 0, chain: [] as number[], isFromPortal: false, isInstalled: undefined as boolean | undefined };
    if (!unit.startsWith("app-flatpak-") || !unit.endsWith(".scope")) return row;
    const chain = new Set<number>();
    for (const first of pids) {
      for (let pid = first; pid > 1 && !chain.has(pid);) {
        chain.add(pid);
        row.isFromPortal ||= /\/flatpak-portal\.service$/m.test(textOf(`${proc}/${pid}/cgroup`) ?? "");
        // The fourth field, after a name that may hold anything.
        const stat = textOf(`${proc}/${pid}/stat`) ?? "";
        pid = Number(stat.slice(stat.lastIndexOf(")") + 2).split(" ")[1] ?? 0);
      }
      row.isInstalled ??= isStillInstalled(id, first);
    }
    row.chain = [...chain];
    return row;
  };

  /** The apps by id, or undefined where there is nothing to read. */
  const readAll = (): readonly unknown[] | undefined => {
    let units: Map<string, string>;
    try {
      units = new Map(readdirSync(slice).flatMap((unit) => {
        const id = appOf(unit);
        return id === undefined ? [] : [[unit, id] as const];
      }));
    } catch {
      return undefined;
    }
    for (const unit of [...known.keys()]) {
      if (!units.has(unit)) forget(unit);
    }
    const apps = new Map<string, RunningApp>();
    for (const [unit, id] of units) {
      const isNew = !known.has(unit);
      const use = readUnit(unit);
      if (use === undefined) continue;
      // One that waits is read all the same, to have a baseline once it runs. One that came since the
      // starts were last told may be one that waits: it is counted from the next reading.
      if (told !== null && (told.waiting.has(unit) || (isNew && !told.units.has(unit)))) continue;
      if (proc !== null) {
        apps.set(unit, unitUse(unit, id, use));
        continue;
      }
      const others = apps.get(id);
      apps.set(id, others === undefined ? { id, ...use } : { id, cpu: sum(others.cpu, use.cpu), memory: sum(others.memory, use.memory) });
    }
    return [...apps.values()].sort((a, b) => (a.id < b.id ? -1 : 1));
  };

  const read = () => {
    const value = readAll();
    const now = JSON.stringify(value) ?? "none";
    if (now !== last || proc !== null) port.postMessage(value);
    last = now;
    setTimeout(read, pauseMs);
  };
  if (!hasStarts) {
    read();
    return;
  }
  let isReading = false;
  port.on("message", (value: Told | null | "late") => {
    if (value !== "late") told = value && { units: new Set(value.units), waiting: new Set(value.waiting) };
    if (!isReading) {
      isReading = true;
      read();
    }
  });
}
