// Fake data for entries: what an app would otherwise get from its database, the clock and the
// network. No JSX here, so this file runs under plain Node for the unit tests.
import { LiveDb } from "@rouge-kit/live-query";
import { openSqliteSync } from "@rouge-kit/react/platform";

// ------------------------------------------------------------------ database

/** How an entry's throwaway database is filled: SQL text, or a function given the database. */
export type Fixture = string | ((db: LiveDb) => void);

/**
 * A new in-memory SQLite database filled from the fixture, made in the caller's pass. Live
 * queries read it as they read an app's database, and writes through `db.run` update them. It
 * lives as long as the entry is open. The canvas makes it while rendering the switch to the
 * entry, so the entry's first frame is its content (D70: a fixture of a few hundred rows and a
 * generated 10,000 takes about 4 ms; a slower one slows the switch rather than showing a
 * placeholder).
 */
export function fixtureDbSync(fixture: Fixture): LiveDb {
  const db = new LiveDb(openSqliteSync(":memory:"));
  if (typeof fixture === "string") db.raw.exec(fixture);
  else fixture(db);
  return db;
}

/** The same, as a promise (for code that awaits it). */
export async function fixtureDb(fixture: Fixture): Promise<LiveDb> {
  return fixtureDbSync(fixture);
}

/** A key that changes when the fixture's source changes, so an edit to it makes a new database. */
export function fixtureKey(fixture: Fixture | undefined): string {
  return fixture === undefined ? "" : typeof fixture === "string" ? fixture : fixture.toString();
}

// ------------------------------------------------------------------ time

/** The time entries see when they set none: a weekday morning, so dates look ordinary. */
export const DEFAULT_NOW = "2026-01-15T09:30:00Z";

export function toDate(v: string | number | Date | undefined): Date {
  const d = v === undefined ? new Date(DEFAULT_NOW) : v instanceof Date ? new Date(v.getTime()) : new Date(v);
  if (Number.isNaN(d.getTime())) throw new Error(`not a time: ${String(v)}`);
  return d;
}

/** The run's time where `kit-canvas snapshot --now` gave one, else `own`. `useNow()` reads it
 *  already; an entry that fixes a time of its own asks here if the run's should stand for it. */
export function runNow(own: string | number | Date): Date {
  const run = typeof process === "undefined" ? undefined : process.env.KIT_CANVAS_NOW;
  return toDate(run || own);
}

/** `now` plus a duration: `later(now, { minutes: -5 })` for "five minutes ago". */
export function later(now: Date, by: { days?: number; hours?: number; minutes?: number; seconds?: number }): Date {
  const ms = (((by.days ?? 0) * 24 + (by.hours ?? 0)) * 60 + (by.minutes ?? 0)) * 60_000 + (by.seconds ?? 0) * 1000;
  return new Date(now.getTime() + ms);
}

// ------------------------------------------------------------------ requests

export interface FakeRequestOptions {
  /** Milliseconds before it settles; `Infinity` never settles (a loading state). Default 600. */
  delay?: number;
  /** Fail instead of succeeding: `true`, a message, or an Error. */
  fail?: boolean | string | Error;
  /** Something that cancels the request (an AbortController's signal). */
  signal?: AbortSignal;
}

/** A request that resolves with `value` (or rejects) after a delay: for loading and error states. */
export function fakeRequest<T>(value: T | (() => T), opts: FakeRequestOptions = {}): Promise<T> {
  // Snapshots show the settled state: every finite delay becomes 0 there.
  const settle = !!(globalThis as any).__kitCanvasSettle;
  const delay = opts.delay === Infinity ? Infinity : settle ? 0 : (opts.delay ?? 600);
  return new Promise<T>((resolve, reject) => {
    if (delay === Infinity) return;
    const t = setTimeout(() => {
      if (opts.fail) {
        const f = opts.fail;
        reject(f instanceof Error ? f : new Error(typeof f === "string" ? f : "The request failed"));
      } else {
        try {
          resolve(typeof value === "function" ? (value as () => T)() : value);
        } catch (e) {
          reject(e);
        }
      }
    }, delay);
    opts.signal?.addEventListener("abort", () => {
      clearTimeout(t);
      reject(new Error("aborted"));
    });
  });
}

export type RequestState<T> =
  | { status: "loading"; data?: undefined; error?: undefined }
  | { status: "done"; data: T; error?: undefined }
  | { status: "error"; data?: undefined; error: Error };
