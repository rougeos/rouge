// The helper's processes, one per family, started at a family's first watch and ended after its
// last (D228, desktop/system/README.md). Nothing is loaded or started for an app that watches nothing:
// Node's child-process module is taken at the first start.
//
// The lines: the helper's first is {"family":…,"protocol":1}; a helper of another number is
// refused, and nothing it writes after is read, however its output is cut into chunks
// (readHelper). Each later line is {"source":…,"state":"unknown"|"noService"|"value","value":…}. When
// the helper ends, every value of its family is unknown again, and it is started again after a
// pause (1 s, doubling to 30 s; back to 1 s once a helper has run a minute), while something
// still watches it. Ending it is closing its input: it ends by itself, a moment later, and a new
// watch may have started another by then. The one told to end is no longer its family's: nothing
// it still says is heard, its end included.
//
// A source read in the app's own process (OwnSource) is a family with no helper: it is observed
// from the first watch to the last, and its value is unknown until it is read. It takes its own
// writes, if any (serviceSource.ts).
//
// A write is a line on the helper's input, {"write":source,"id":N,"value":…}; its answer is a line
// with the same id and a result (WriteResult). A source served on demand (HelperSource) is served
// once a line says that it is watched, {"watch":[source,…]}: the whole list, each time it changes.
// A helper that ends answers nothing more: its writes in flight end unknown, as it may have handed
// them on, and unavailable only if it never ran.
import type { HelperSource, Source, SystemValue, WritableSource } from "./sources.ts";

/** A write's answer. `refused` carries the service's own words; the value shown after a write
 *  is always the one read back. */
export type WriteResult =
  | { readonly kind: "done" }
  | { readonly kind: "refused"; readonly detail: string }
  | { readonly kind: "unavailable"; readonly detail?: string }
  | { readonly kind: "invalid" }
  | { readonly kind: "superseded" }
  /** Of what the computer remembers only: the service answered, and what is on the disk still says
   *  something else. */
  | { readonly kind: "notKept" }
  /** It may or may not have happened: it was handed on and its end was not heard. Nothing is tried
   *  again by itself; the value read back says what is so. `unavailable`, in contrast, says that
   *  nothing was sent. */
  | { readonly kind: "unknown"; readonly detail?: string };

const PROTOCOL = 1;
/** The longest line taken from a helper. */
const MAX_LINE = 1 << 20;
const FIRST_PAUSE_MS = 1000;
const LAST_PAUSE_MS = 30_000;
const STEADY_MS = 60_000;

const UNKNOWN: SystemValue<never> = { kind: "unknown" };
const NO_SERVICE: SystemValue<never> = { kind: "noService" };

interface Helper {
  readonly end: () => void;
  readonly send: (line: string) => void;
  /** A process of it was started, so that what was sent may have been read. */
  readonly hasRun: boolean;
}

/** A source's line as it came, and when. */
interface Said {
  readonly state: unknown;
  readonly value: unknown;
  readonly at: number;
}

interface Family {
  readonly name: string;
  /** The watchers of each source, by the source's name. */
  readonly watchers: Map<string, Set<() => void>>;
  /** The value of each source, read through its source; kept until it changes, so that its
   *  identity is stable for React. */
  readonly values: Map<string, SystemValue<unknown>>;
  readonly sources: Map<string, Source<unknown>>;
  /** The last line of each source that was never watched, for its first watch: a helper says a value
   *  once, and again only when it changes (T2966). It goes with the helper that said it. */
  readonly unread: Map<string, Said>;
  helper: Helper | undefined;
  restart: ReturnType<typeof setTimeout> | undefined;
  pauseMs: number;
  /** A helper that cannot be started or speaks another protocol is not started again. */
  isRefused: boolean;
  /** There is no helper program to start. */
  isMissing: boolean;
  /** Writes sent and not answered, by id. */
  readonly pending: Map<number, (result: WriteResult) => void>;
}

let nextWrite = 1;
const UNAVAILABLE: WriteResult = { kind: "unavailable" };
const RESULTS = new Set(["done", "refused", "unavailable", "invalid", "superseded", "notKept", "unknown"]);

/** Ends every write that the helper has not answered and will not: it is going, or gone. It may
 *  have handed each on, unless it never ran. */
function answerAll(family: Family, hasRun: boolean): void {
  const all = [...family.pending.values()];
  family.pending.clear();
  for (const resolve of all) resolve(hasRun ? { kind: "unknown" } : UNAVAILABLE);
}

const families = new Map<string, Family>();

/** Where the helper may be, in order: KIT_SYSTEM_HELPER; beside the framework's native module
 *  (KIT_ADDON), where the framework installs it; and desktop/system's own build, found from this
 *  file's place in a checkout (packages/system/src), as the React package finds the native
 *  module's. Elsewhere (an installed package) that last one names no file, and is passed over. */
export function helperCandidates(env: NodeJS.ProcessEnv): string[] {
  const { dirname, join } = process.getBuiltinModule("node:path");
  const { fileURLToPath } = process.getBuiltinModule("node:url");
  const here = dirname(fileURLToPath(import.meta.url));
  return [
    env.KIT_SYSTEM_HELPER,
    env.KIT_ADDON ? join(dirname(env.KIT_ADDON), "kit-system") : undefined,
    join(here, "..", "..", "..", "..", "desktop", "system", "target", "release", "kit-system"),
  ].filter((p): p is string => !!p);
}

function helperPath(): string | undefined {
  const { existsSync } = process.getBuiltinModule("node:fs");
  return helperCandidates(process.env).find((p) => existsSync(p));
}

function log(text: string): void {
  process.stderr.write(`kit-system: ${text}\n`);
}

function notifyAll(family: Family): void {
  for (const set of family.watchers.values()) {
    for (const onChange of [...set]) onChange();
  }
}

function setAll(family: Family, value: SystemValue<never>): void {
  family.unread.clear();
  for (const name of family.sources.keys()) family.values.set(name, value);
}

function set(family: Family, name: string, value: SystemValue<unknown>): void {
  family.values.set(name, value);
  for (const onChange of [...(family.watchers.get(name) ?? [])]) onChange();
}

function onLine(family: Family, line: string): void {
  let o: { source?: unknown; state?: unknown; value?: unknown; write?: unknown; result?: unknown; detail?: unknown };
  try {
    o = JSON.parse(line);
  } catch {
    log(`${family.name}: not a line of JSON: ${line.slice(0, 200)}`);
    return;
  }
  if (typeof o.write === "number") {
    const resolve = family.pending.get(o.write);
    if (resolve === undefined) return;
    family.pending.delete(o.write);
    const kind = typeof o.result === "string" && RESULTS.has(o.result) ? o.result : "unknown";
    const detail = typeof o.detail === "string" ? o.detail.slice(0, 400) : undefined;
    resolve(kind === "refused" ? { kind, detail: detail ?? "" }
      : (kind === "unavailable" || kind === "unknown") && detail !== undefined ? { kind, detail }
      : { kind } as WriteResult);
    return;
  }
  if (typeof o.source !== "string") return;
  // Stamped here, once: a watch that comes later gets the same value, `at` included.
  const said: Said = { state: o.state, value: o.value, at: performance.now() };
  const source = family.sources.get(o.source);
  if (source === undefined) {
    family.unread.set(o.source, said);
    return;
  }
  if ("observe" in source) return;
  // On its way as the last watch of it ended: the next would begin with what may be long over.
  if (isOnDemand(source) && !family.watchers.has(source.name)) return;
  set(family, source.name, valueOf(source, said));
}

function valueOf(source: HelperSource<unknown>, { state, value, at }: Said): SystemValue<unknown> {
  return state === "value" ? { kind: "value", value: source.read(value, at) } : state === "noService" ? NO_SERVICE : UNKNOWN;
}

export interface HelperReader {
  /** The first line was the protocol's: the lines after it are read. */
  readonly onAccept: () => void;
  /** The first line was not the protocol's (`first`, cut short): nothing after it is read. */
  readonly onRefuse: (first: string) => void;
  /** A line after an accepted first line. */
  readonly onLine: (line: string) => void;
}

/** Reads a helper's output as it comes, in chunks cut anywhere: whole lines only, its first line
 *  deciding whether any other is read. A line longer than MAX_LINE is a refusal if it is the
 *  first, and is skipped otherwise. */
export function readHelper(family: string, on: HelperReader): (chunk: string) => void {
  let state: "first" | "accepted" | "refused" = "first";
  // Read through a function: `take` changes the state, which TypeScript's narrowing cannot see.
  const isRefused = () => state === "refused";
  let rest = "";
  let isSkipping = false;
  const take = (line: string) => {
    if (state === "accepted") return on.onLine(line);
    let first: { protocol?: unknown; family?: unknown } = {};
    try {
      first = JSON.parse(line) ?? {};
    } catch {}
    if (first.protocol === PROTOCOL && first.family === family) {
      state = "accepted";
      on.onAccept();
    } else {
      state = "refused";
      on.onRefuse(line.slice(0, 100));
    }
  };
  return (chunk) => {
    if (isRefused()) return;
    rest += chunk;
    let at: number;
    while (!isRefused() && (at = rest.indexOf("\n")) >= 0) {
      const line = rest.slice(0, at);
      rest = rest.slice(at + 1);
      if (isSkipping) {
        isSkipping = false;
      } else {
        take(line);
      }
    }
    if (rest.length > MAX_LINE && !isRefused()) {
      rest = "";
      if (state === "first") {
        state = "refused";
        on.onRefuse("a first line too long");
      } else {
        isSkipping = true;
      }
    }
  };
}

function start(family: Family): void {
  family.restart = undefined;
  const path = helperPath();
  if (path === undefined) {
    log(`${family.name}: the helper kit-system was not found (set KIT_SYSTEM_HELPER); its values stay unknown`);
    family.isRefused = true;
    family.isMissing = true;
    return;
  }
  const { spawn } = process.getBuiltinModule("node:child_process");
  const startedAt = performance.now();
  // Two memory pools, as for an app (docs/environment.md, "The memory pools"): the C library reads the
  // limit as a program starts, and the launcher took the app's own out of this environment.
  const env = { ...process.env, MALLOC_ARENA_MAX: "2" };
  const child = spawn(path, [family.name], { env, stdio: ["pipe", "pipe", "inherit"] });
  /** Whether this helper is still its family's: it was not told to end, and has not ended. */
  const isOurs = () => family.helper === helper;
  child.stdin.on("error", () => {});
  child.stdout.setEncoding("utf8");
  child.stdout.on("data", readHelper(family.name, {
    onAccept: () => {},
    onRefuse: (first) => {
      if (!isOurs()) return;
      log(`${family.name}: the helper at ${path} speaks ${first}, not protocol ${PROTOCOL}; its values stay unknown`);
      family.isRefused = true;
      child.stdin.end();
    },
    onLine: (line) => {
      if (isOurs()) onLine(family, line);
    },
  }));
  const over = (why: string) => {
    if (!isOurs()) return;
    family.helper = undefined;
    answerAll(family, helper.hasRun);
    setAll(family, UNKNOWN);
    if (!family.isRefused) {
      family.pauseMs = performance.now() - startedAt > STEADY_MS ? FIRST_PAUSE_MS : family.pauseMs;
      log(`${family.name}: the helper ${why}; started again in ${family.pauseMs / 1000} s`);
      family.restart = setTimeout(() => start(family), family.pauseMs);
      family.pauseMs = Math.min(LAST_PAUSE_MS, family.pauseMs * 2);
    }
    // Told last: a watcher that leaves as it hears this, and comes back, finds the restart to
    // clear and starts the one helper itself.
    notifyAll(family);
  };
  child.on("error", (e: NodeJS.ErrnoException) => {
    if (isOurs() && (e.code === "ENOENT" || e.code === "EACCES")) family.isRefused = true;
    over(`could not start (${e.message})`);
  });
  child.on("exit", (code, signal) => over(signal ? `ended by ${signal}` : `ended with ${code}`));
  // (No number: it could not be started.)
  const helper: Helper = { end: () => child.stdin.end(), send: (line) => child.stdin.write(line), hasRun: child.pid !== undefined };
  family.helper = helper;
  // A helper serves none of them until it is told.
  if ([...family.watchers.keys()].some((name) => isOnDemand(family.sources.get(name)))) tellWatched(family);
}

function isOnDemand(source: Source<unknown> | undefined): boolean {
  return source !== undefined && "isOnDemand" in source && source.isOnDemand === true;
}

/** Tells the helper which of the sources it serves on demand are watched. */
function tellWatched(family: Family): void {
  const names = [...family.watchers.keys()].filter((name) => isOnDemand(family.sources.get(name)));
  family.helper?.send(`${JSON.stringify({ watch: names })}\n`);
}

/** Calls `onChange` each time `source`'s value changes, until the returned function is called.
 *  The family's helper, or the reading of a source of the app's own, starts at its first watch. */
export function watch<T>(source: Source<T>, onChange: () => void): () => void {
  let family = families.get(source.family);
  if (family === undefined) {
    family = {
      name: source.family, watchers: new Map(), values: new Map(), sources: new Map(), unread: new Map(), helper: undefined,
      restart: undefined, pauseMs: FIRST_PAUSE_MS, isRefused: false, isMissing: false, pending: new Map(),
    };
    families.set(source.family, family);
  }
  const f = family;
  f.sources.set(source.name, source as Source<unknown>);
  const said = f.unread.get(source.name);
  f.unread.delete(source.name);
  if (!f.values.has(source.name)) {
    f.values.set(source.name, said === undefined || "observe" in source || isOnDemand(source) ? UNKNOWN : valueOf(source, said));
  }
  const watching = f.watchers.get(source.name) ?? new Set();
  f.watchers.set(source.name, watching);
  const isFirst = watching.size === 0;
  watching.add(onChange);
  if (f.helper === undefined && f.restart === undefined && !f.isRefused) {
    if ("observe" in source) {
      const end = source.observe(
        (value) => set(f, source.name, { kind: "value", value }), () => set(f, source.name, NO_SERVICE), () => set(f, source.name, UNKNOWN));
      f.helper = { end, send: () => {}, hasRun: false };
    } else {
      start(f);
    }
  } else if (isFirst && isOnDemand(f.sources.get(source.name))) {
    tellWatched(f);
  }
  if (f.isMissing && "isAbsentWithoutHelper" in source && source.isAbsentWithoutHelper === true) f.values.set(source.name, NO_SERVICE);
  return () => {
    const isLast = watching.delete(onChange) && watching.size === 0;
    if (watching.size === 0) f.watchers.delete(source.name);
    if (f.watchers.size > 0) {
      if (isLast && isOnDemand(f.sources.get(source.name))) {
        // Served no longer: what it held is not known to be so from now on.
        f.values.set(source.name, UNKNOWN);
        tellWatched(f);
      }
      return;
    }
    // Nothing of the family is watched any more: its helper ends, and its values are forgotten.
    clearTimeout(f.restart);
    f.restart = undefined;
    const helper = f.helper;
    f.helper = undefined;
    helper?.end();
    answerAll(f, helper?.hasRun === true);
    setAll(f, UNKNOWN);
    f.pauseMs = FIRST_PAUSE_MS;
  };
}

/** `source`'s value now: unknown until its helper has said. The same object until it changes. */
export function current<T>(source: Source<T>): SystemValue<T> {
  return (families.get(source.family)?.values.get(source.name) ?? UNKNOWN) as SystemValue<T>;
}

/** Asks the source's helper, or its service, to write `value`. The family must be watched
 *  (useSystemWrite keeps a watch while it is mounted); with no helper running the answer is
 *  `unavailable` at once. */
export function write<T, W>(source: WritableSource<T, W>, value: W): Promise<WriteResult> {
  const family = families.get(source.family);
  const helper = family?.helper;
  if (family === undefined || helper === undefined) return Promise.resolve(UNAVAILABLE);
  if ("request" in source) return source.request(value);
  const id = nextWrite++;
  return new Promise((resolve) => {
    family.pending.set(id, resolve);
    helper.send(`${JSON.stringify({ write: source.name, id, value: source.write(value) })}\n`);
  });
}
