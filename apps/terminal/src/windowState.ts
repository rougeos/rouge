// D501, D554. Layout and final window size share one row. The two saves cannot overwrite
// each other, including during an outstanding first List.
import { setTimeout as sleep } from "node:timers/promises";
import { LiveDb } from "@rouge-kit/live-query";
import { log, type WindowSize } from "@rouge-kit/react";
import { decode, serialize, type Layout } from "./layout.ts";

export async function openWindowState() {
  let db: LiveDb | undefined;
  try {
    const open = () => LiveDb.openState("windows.sqlite", { newestVersion: 1 });
    let state = await open();
    for (let i = 0; state.reason === "inUse" && i < 20; i++) {
      await sleep(250);
      state = await open();
    }
    db = state.db;
    if (!db) {
      log("Terminal could not open its window state.");
      return undefined;
    }
    const store = db;
    if (store.get<{ user_version: number }>("PRAGMA user_version")?.user_version === 0) {
      store.transaction(() => {
        store.run("CREATE TABLE IF NOT EXISTS windows (id INTEGER PRIMARY KEY, layout TEXT, width REAL, height REAL)", [], ["windows"]);
        store.run("PRAGMA user_version = 1", [], ["windows"]);
      });
    }
    const row = store.get<{ layout?: string; width?: number; height?: number }>("SELECT * FROM windows WHERE id = 1");
    const size = row?.width && row.height && Number.isFinite(row.width) && Number.isFinite(row.height)
      && row.width > 0 && row.height > 0 ? { width: row.width, height: row.height } : undefined;
    let hasReported = false;
    function write(sql: string, values: (string | number)[]) {
      try {
        store.run(sql, values, ["windows"]);
      } catch {
        if (!hasReported) {
          log("Terminal could not save its window state.");
          hasReported = true;
        }
      }
    }
    return {
      db: store,
      size,
      layout: row?.layout ? decode(row.layout) : undefined,
      save: (layout: Layout) => write(
        "INSERT INTO windows (id, layout) VALUES (1, ?) ON CONFLICT(id) DO UPDATE SET layout = excluded.layout",
        [serialize(layout)],
      ),
      keep: ({ width, height }: WindowSize) => write(
        "INSERT INTO windows (id, width, height) VALUES (1, ?, ?) ON CONFLICT(id) DO UPDATE SET width = excluded.width, height = excluded.height",
        [width, height],
      ),
    };
  } catch {
    db?.raw.close();
    log("Terminal could not restore its window.");
    return undefined;
  }
}

export type WindowState = Awaited<ReturnType<typeof openWindowState>>;
