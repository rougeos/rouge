// The system's list of cities, read when an app first asks for a city and let go when nobody has asked for a
// while (T2962). The file is read off the main thread; what is made of it is done in short turns, and the
// rest of the app runs between them.
import { CITIES_AT_MOST, cityQuery, cityWith, findCities, readCityList } from "./cityList.ts";
import type { City, CityList, CityListFault, CityQuery } from "./cityList.ts";

export { CITIES_AT_MOST };
export type { City, CityListFault, CityPlace } from "./cityList.ts";

//
// Types.
//

export type CitySearch =
  /** Nothing is typed: nothing is looked for. */
  | { readonly kind: "idle" }
  | { readonly kind: "unknown" }
  | { readonly kind: "noList"; readonly why: CityListFault }
  /** `isOutdated`: these are of an earlier text, and the answer for this one is on its way. */
  | { readonly kind: "value"; readonly cities: readonly City[]; readonly hasMore: boolean; readonly isOutdated: boolean };

export type CityLookup =
  | { readonly kind: "idle" }
  | { readonly kind: "unknown" }
  | { readonly kind: "noList"; readonly why: CityListFault }
  /** The list no longer has this number. */
  | { readonly kind: "notInList" }
  | { readonly kind: "city"; readonly city: City };

/** One component's question, and the answer to it. `language` is a BCP 47 tag. */
export interface CityAsker<Asked, State> {
  readonly subscribe: (onChange: () => void) => () => void;
  /** The same object until it changes. */
  readonly current: (asked: Asked, language: string) => State;
  readonly ask: (asked: Asked, language: string) => void;
}

interface Question<Asked, State, Wanted> {
  /** Undefined: there is nothing to look for. */
  readonly wanted: (asked: Asked) => Wanted | undefined;
  readonly answer: (list: CityList, wanted: Wanted, language: string) => Generator<void, State>;
  /** What to show while the answer to another question than `state`'s is on its way. */
  readonly meanwhile: (state: State) => State | { readonly kind: "unknown" };
  /** The list is wanted again soon after an answer. */
  readonly isHeld: boolean;
}

interface Held {
  readonly list: Promise<CityList | CityListFault>;
  users: number;
  end: ReturnType<typeof setTimeout> | undefined;
}

//
// Constants.
//

const LIST = "/usr/share/rouge-cities/cities.tsv";
/** Three times the list of 2026. */
const LIST_BYTES = 16 * 1024 * 1024;
const KEEP_MS = 10_000;
/** How long a turn of work may take before the rest of the app runs. */
const TURN_MS = 4;
const IDLE = { kind: "idle" } as const;
const UNKNOWN = { kind: "unknown" } as const;

//
// The list.
//

let path = LIST;
let keepFor = KEEP_MS;
let held: Held | undefined;

/** For the stand-in (citiesTesting.ts): reads another file from now on. The returned function goes back. */
export function readCitiesFrom(other: string, keep = KEEP_MS): () => void {
  const before = [path, keepFor] as const;
  [path, keepFor, held] = [other, keep, undefined];
  return () => ([path, keepFor, held] = [...before, undefined]);
}

/** Does `work` in turns of TURN_MS at most, and calls `done` with what it comes to, or `failed`. The
 *  returned function stops it: neither is then called. */
function run<T>(work: Generator<void, T>, done: (value: T) => void, failed: () => void): () => void {
  let isStopped = false;
  const turn = () => {
    if (isStopped) {
      return;
    }
    try {
      const until = performance.now() + TURN_MS;
      let step = work.next();
      while (!step.done && performance.now() < until) {
        step = work.next();
      }
      if (step.done) {
        done(step.value);
      } else {
        setImmediate(turn);
      }
    } catch {
      failed();
    }
  };
  setImmediate(turn);
  return () => (isStopped = true);
}

async function load(file: string): Promise<CityList | CityListFault> {
  const { readFile, stat } = process.getBuiltinModule("node:fs/promises");
  try {
    const facts = await stat(file);
    if (!facts.isFile() || facts.size > LIST_BYTES) {
      return "broken";
    }
    const bytes = await readFile(file);
    return await new Promise((resolve) => run(readCityList(bytes), resolve, () => resolve("broken")));
  } catch (error) {
    return (error as NodeJS.ErrnoException).code === "ENOENT" ? "missing" : "broken";
  }
}

/** The list, held until `release`. One that could not be read is not kept: the next asks again. */
function take(): { readonly list: Held["list"]; readonly release: () => void } {
  if (held === undefined) {
    const made: Held = { list: load(path), users: 0, end: undefined };
    held = made;
    void made.list.then((list) => {
      if (typeof list === "string" && held === made) {
        held = undefined;
      }
    });
  }
  const taken = held;
  clearTimeout(taken.end);
  taken.users += 1;
  let isReleased = false;
  return {
    list: taken.list,
    release: () => {
      if (isReleased) {
        return;
      }
      isReleased = true;
      taken.users -= 1;
      if (taken.users === 0) {
        taken.end = setTimeout(() => {
          if (held === taken) {
            held = undefined;
          }
        }, keepFor);
        // Waiting to let a list go keeps no program running.
        taken.end.unref?.();
      }
    },
  };
}

//
// Questions.
//

function asker<Asked, State extends { readonly kind: string }, Wanted>(
  { wanted, answer, meanwhile, isHeld }: Question<Asked, State, Wanted>,
): CityAsker<Asked, State | typeof IDLE | typeof UNKNOWN> {
  type Shown = State | typeof IDLE | typeof UNKNOWN;
  const listeners = new Set<() => void>();
  let answered: { readonly asked: Asked; readonly language: string; readonly state: State; readonly meanwhile: Shown } | undefined;
  let taken: ReturnType<typeof take> | undefined;
  let stopWork: (() => void) | undefined;
  let question = 0;

  const stop = () => {
    question += 1;
    stopWork?.();
    stopWork = undefined;
  };
  const release = () => {
    taken?.release();
    taken = undefined;
  };
  const tell = (asked: Asked, language: string, state: State) => {
    answered = { asked, language, state, meanwhile: meanwhile(state) };
    listeners.forEach((listener) => listener());
  };

  return {
    subscribe: (onChange) => {
      listeners.add(onChange);
      return () => {
        listeners.delete(onChange);
        if (listeners.size === 0) {
          stop();
          release();
        }
      };
    },
    current: (asked, language) => {
      if (wanted(asked) === undefined) {
        return IDLE;
      }
      if (answered === undefined) {
        return UNKNOWN;
      }
      return answered.asked === asked && answered.language === language ? answered.state : answered.meanwhile;
    },
    ask: (asked, language) => {
      stop();
      const looked = wanted(asked);
      if (looked === undefined) {
        answered = undefined;
        release();
        return;
      }
      taken ??= take();
      const mine = question;
      void taken.list.then((list) => {
        if (mine !== question) {
          return;
        }
        if (typeof list === "string") {
          release();
          tell(asked, language, { kind: "noList", why: list } as unknown as State);
          return;
        }
        const done = (state: State) => {
          if (!isHeld) {
            release();
          }
          tell(asked, language, state);
        };
        stopWork = run(answer(list, looked, language), done, () => done({ kind: "noList", why: "broken" } as unknown as State));
      });
    },
  };
}

/** A search for what a person has typed. */
export const citySearcher = (): CityAsker<string, CitySearch> => {
  // What a text comes to, kept for the last one: it is asked for at each look.
  let last: { readonly typed: string; readonly query: CityQuery | undefined } | undefined;
  return asker<string, CitySearch, CityQuery>({
    wanted: (typed) => {
      if (last?.typed !== typed) {
        last = { typed, query: cityQuery(typed) };
      }
      return last.query;
    },
    answer: function* (list, query, language) {
      const found = yield* findCities(list, query, language);
      return { kind: "value", ...found, isOutdated: false };
    },
    meanwhile: (state) => (state.kind === "value" ? { ...state, isOutdated: true } : state),
    isHeld: true,
  });
};

/** A search for a saved city by its number. */
export const cityLooker = (): CityAsker<number | undefined, CityLookup> =>
  asker<number | undefined, CityLookup, number>({
    wanted: (number) => number,
    answer: function* (list, number, language) {
      const city = cityWith(list, number, language);
      return city === undefined ? { kind: "notInList" } : { kind: "city", city };
    },
    meanwhile: (state) => (state.kind === "noList" ? state : UNKNOWN),
    isHeld: false,
  });
