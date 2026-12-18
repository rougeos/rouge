// The control server's health (server.mjs).
import { writeSync } from "node:fs";
import { relative } from "node:path";
import { findEntryFiles } from "../discover.mjs";
import { KIT } from "./session.mjs";

export function entryHealth(cx) {
  const { app, folders } = cx;

  // Entry files that failed to load (a missing module, a syntax error, an import that throws):
  // each new failure is written to the canvas's log as an `entry-error` line, and `health`
  // answers with all of them, so a canvas that opened with broken entries says so.
  const logged = new Set();
  function logEntryErrors() {
    const info = app()?.info();
    if (!info?.loaded) return;
    const now = new Set();
    for (const e of info.errors ?? []) {
      const k = `${e.file}\n${e.message}`;
      now.add(k);
      if (!logged.has(k)) writeSync(2, JSON.stringify({ event: "entry-error", file: e.file, message: e.message }) + "\n");
    }
    logged.clear();
    for (const k of now) logged.add(k);
  }
  setInterval(logEntryErrors, 250).unref?.();

  // `loading` until the first entry list has arrived: until then 0 entries is not a result.
  function health() {
    const info = app()?.info();
    if (!info?.loaded) return { ok: false, loading: true, entries: 0, files: info?.files?.length ?? 0, failed: [], unlisted: [] };
    logEntryErrors();
    const failed = info.errors ?? [];
    // Entry files on disk that the list does not hold (once, files added while the canvas ran
    // dropped out of it at a later update, and health went on saying ok: T192).
    const listed = new Set(info.files.map((f) => f.file));
    const unlisted = findEntryFiles(folders).filter((f) => !listed.has(f)).map((f) => relative(KIT, f));
    return { ok: failed.length === 0 && unlisted.length === 0, loading: false, entries: info.items.length, files: info.files.length, failed, unlisted, assistive: info.assistive ?? false };
  }

  return { health };
}
