import { setTimeout as sleep } from "node:timers/promises";
import { useRef, useState } from "react";
import type { TableSort } from "@rouge-kit/components";
import { LiveDb } from "@rouge-kit/live-query";
import { controller, log, type WindowSize } from "@rouge-kit/react";

interface View {
  readonly search: string;
  readonly sort: TableSort;
  readonly size: WindowSize | undefined;
}

export interface TaskManagerWindowController extends View {
  readonly setSearch: (search: string) => void;
  readonly setSort: (sort: TableSort) => void;
  readonly keep: (size: WindowSize) => void;
}

const INITIAL: View = { search: "", sort: { column: "cpu", direction: "descending" }, size: undefined };

// Only the live app opens its window database. Each start gets fresh readings and no selection.
export async function openWindowState() {
  let db: LiveDb | undefined;
  try {
    // The app's last start may still be ending: ask again for a while, as the guide says.
    const open = () => LiveDb.openState("windows.sqlite", { newestVersion: 1 });
    let state = await open();
    for (let i = 0; state.reason === "inUse" && i < 20; i++) {
      await sleep(250);
      state = await open();
    }
    if (state.reason !== undefined) {
      log("Task Manager could not open its window state.");
      return undefined;
    }
    db = state.db;
    if (db.get<{ user_version: number }>("PRAGMA user_version")?.user_version === 0) {
      db.transaction(() => {
        state.db.run(
          `CREATE TABLE IF NOT EXISTS windows (
            id INTEGER PRIMARY KEY, search TEXT NOT NULL, sort_column TEXT NOT NULL,
            direction TEXT NOT NULL, width REAL, height REAL
          )`, [], ["windows"],
        );
        state.db.run("PRAGMA user_version = 1", [], ["windows"]);
      });
    }
    const row = db.get<{
      search: string; sort_column: string; direction: string; width: number | null; height: number | null;
    }>("SELECT search, sort_column, direction, width, height FROM windows WHERE id = 1");
    const view: View = {
      search: typeof row?.search === "string" ? row.search : "",
      sort: row && ["name", "cpu", "memory"].includes(row.sort_column)
        && (row.direction === "ascending" || row.direction === "descending")
        ? { column: row.sort_column, direction: row.direction } : INITIAL.sort,
      size: row?.width && row.height && Number.isFinite(row.width) && Number.isFinite(row.height)
        && row.width > 0 && row.height > 0 ? { width: row.width, height: row.height } : undefined,
    };
    return { db, view };
  } catch {
    db?.raw.close();
    log("Task Manager could not restore the window.");
    return undefined;
  }
}

export type WindowState = Awaited<ReturnType<typeof openWindowState>>;

export const useTaskManagerWindow = controller(function useTaskManagerWindow(saved: WindowState): TaskManagerWindowController {
  const [view, setView] = useState(saved?.view ?? INITIAL);
  const latest = useRef(view);
  const hasReported = useRef(false);

  // A search edit, a sort and the end of a resize can arrive before the next render.
  function change(update: Partial<View>) {
    const previous = latest.current;
    const next = { ...previous, ...update };
    const { search, sort, size } = next;
    if (search === previous.search && sort.column === previous.sort.column && sort.direction === previous.sort.direction
      && size?.width === previous.size?.width && size?.height === previous.size?.height) {
      return;
    }
    latest.current = next;
    setView(next);
    try {
      saved?.db.run(
        `INSERT INTO windows (id, search, sort_column, direction, width, height) VALUES (1, ?, ?, ?, ?, ?)
         ON CONFLICT(id) DO UPDATE SET search = excluded.search, sort_column = excluded.sort_column,
           direction = excluded.direction, width = excluded.width, height = excluded.height`,
        [search, sort.column, sort.direction, size?.width ?? null, size?.height ?? null],
        ["windows"],
      );
    } catch {
      if (!hasReported.current) {
        log("Task Manager could not save the window.");
        hasReported.current = true;
      }
    }
  }

  return {
    search: view.search, sort: view.sort, size: view.size,
    setSearch: search => change({ search }),
    setSort: sort => change({ sort }),
    keep: size => change({ size }),
  };
});
