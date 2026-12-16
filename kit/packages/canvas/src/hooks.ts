// What an entry reads from the stage it is shown on: the fixed time and its database; a hook
// for fake requests; and a ticker for entries that play something on a loop.
import { createContext, useCallback, useContext, useEffect, useState } from "react";
import type { LiveDb } from "@rouge-kit/live-query";
import { fakeRequest, toDate, type FakeRequestOptions, type RequestState } from "./fake.ts";

export interface StageData {
  now: Date;
  db: LiveDb | null;
}

/** Provided by the canvas around each entry. */
export const StageContext = createContext<StageData>({ now: toDate(undefined), db: null });

/** Whether the canvas is taking snapshots (everything settles at once, nothing loops). */
export function isSnapshot(): boolean {
  return !!(globalThis as any).__kitCanvasSettle;
}

/** The entry's fixed "now" (its `now` setting). Components that show times read it. */
export function useNow(): Date {
  return useContext(StageContext).now;
}

/** The entry's throwaway database (its `db` setting), to change it from the entry and show
 *  live updates. `useLiveQuery` reads the same database. */
export function useFakeDb(): LiveDb {
  const db = useContext(StageContext).db;
  if (!db) throw new Error("this entry has no database: give it a `db` fixture");
  return db;
}

/**
 * A fake request, started when the component mounts: `loading`, then `done` with the value or
 * `error` after the delay. `retry` starts it again.
 */
export function useFakeRequest<T>(value: T | (() => T), opts: FakeRequestOptions = {}): RequestState<T> & { retry: () => void } {
  const [run, setRun] = useState(0);
  const [state, setState] = useState<RequestState<T>>({ status: "loading" });
  const { delay, fail } = opts;
  useEffect(() => {
    const ac = new AbortController();
    setState({ status: "loading" });
    fakeRequest(value, { delay, fail, signal: ac.signal }).then(
      (data) => setState({ status: "done", data }),
      (error: Error) => { if (!ac.signal.aborted) setState({ status: "error", error }); },
    );
    return () => ac.abort();
    // `value` is fixed data in an entry; re-running on its identity would loop.
  }, [run, delay, String(fail)]);
  const retry = useCallback(() => setRun((n) => n + 1), []);
  return { ...state, retry };
}

/**
 * A number that goes up by one every `ms` milliseconds, for entries that play something on a
 * loop (a motion specimen, a live update). Stays at 0 in snapshots.
 */
export function useTicker(ms: number): number {
  const [n, setN] = useState(0);
  useEffect(() => {
    if (isSnapshot()) return;
    const t = setInterval(() => setN((x) => x + 1), ms);
    return () => clearInterval(t);
  }, [ms]);
  return n;
}
