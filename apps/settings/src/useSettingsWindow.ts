import { setTimeout as sleep } from "node:timers/promises";
import { useEffect, useRef, useState } from "react";
import { BUILT_SETTINGS_PAGES, readSettingsLink } from "@rouge-kit/apps";
import { LiveDb } from "@rouge-kit/live-query";
import { controller, log, onLaunch, type WindowSize } from "@rouge-kit/react";
import { PAGES, type Page, type Part, type Place } from "./areas.ts";

//
// Types.
//

export interface SettingsWindowController {
  readonly place: Place;
  readonly size: WindowSize | undefined;
  readonly sidebarWidth: number;
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  /** Goes to a page, which Back comes back from. */
  readonly show: (to: Place) => void;
  /** Another part of the page's area, which is no step to come back from. */
  readonly swap: (to: Place) => void;
  readonly back: () => void;
  readonly forward: () => void;
  readonly keep: (size: WindowSize) => void;
  readonly keepSidebar: (width: number) => void;
}

interface History {
  readonly stack: readonly Place[];
  readonly at: number;
}

//
// Constants.
//

export const SIDEBAR_WIDTH = 200;

/** The places a window keeps; older ones are dropped. */
const KEPT = 50;

const isSame = (a: Place, b: Place) => a.page === b.page && a.part === b.part && a.environment === b.environment;

//
// Functions.
//

// The columns added since the window's first form. An older Settings reads and writes only the ones it
// knows, so it keeps these (T2923), and the version stays as it is so that it still opens the file.
function addColumns(db: LiveDb) {
  const has = new Set(db.raw.all<{ name: string }>("PRAGMA table_info(windows)").map(column => column.name));
  db.transaction(() => {
    if (!has.has("tab")) {
      db.run("ALTER TABLE windows ADD COLUMN tab TEXT", [], ["windows"]);
    }
    if (!has.has("sidebar")) {
      db.run("ALTER TABLE windows ADD COLUMN sidebar REAL", [], ["windows"]);
    }
  });
}

// Only the page, its part and the sizes belong to this window. The system always owns
// the settings themselves, including when it cannot give the window a folder.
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
      log("Settings could not open its window state.");
      return undefined;
    }
    db = state.db;
    if (db.get<{ user_version: number }>("PRAGMA user_version")?.user_version === 0) {
      state.db.transaction(() => {
        state.db.run(
          "CREATE TABLE IF NOT EXISTS windows (id INTEGER PRIMARY KEY, area TEXT NOT NULL, width REAL, height REAL)",
          [], ["windows"],
        );
        state.db.run("PRAGMA user_version = 1", [], ["windows"]);
      });
    }
    addColumns(db);
    // `area` holds the page's name, as it did before there were areas.
    const saved = db.get<{ area: string; tab: string | null; width: number | null; height: number | null; sidebar: number | null }>(
      "SELECT area, tab, width, height, sidebar FROM windows WHERE id = 1",
    );
    const size = saved?.width && saved.height && saved.width > 0 && saved.height > 0
      ? { width: saved.width, height: saved.height }
      : undefined;
    const page: Page = PAGES.find(id => id === saved?.area) ?? "account";
    const part: Part | undefined = page === "battery" && (saved?.tab === "health" || saved?.tab === "sleep") ? saved.tab : undefined;
    const sidebar = saved?.sidebar && saved.sidebar > 0 ? saved.sidebar : undefined;
    return { db, place: { page, part } satisfies Place, size, sidebar } as const;
  } catch {
    db?.raw.close();
    log("Settings could not restore the window.");
    return undefined;
  }
}

export type WindowState = Awaited<ReturnType<typeof openWindowState>>;

// A password or an environment opened at the start has the page that holds it behind it.
function startAt(place: Place): History {
  const behind: Place | undefined = place.page === "password" ? { page: "account" } : undefined;
  const stack = behind ? [behind, place] : [place];
  return { stack, at: stack.length - 1 };
}

export const useSettingsWindow = controller(function useSettingsWindow(
  saved: WindowState, onOpen: () => void,
): SettingsWindowController {
  const [history, setHistory] = useState(() => startAt(saved?.place ?? { page: "account" }));
  const [sidebarWidth, setSidebarWidth] = useState(saved?.sidebar ?? SIDEBAR_WIDTH);
  const size = useRef(saved?.size);
  const sidebar = useRef(saved?.sidebar);
  const kept = useRef(history);
  const hasReported = useRef(false);

  function save() {
    const place = kept.current.stack[kept.current.at]!;
    try {
      saved?.db.run(
        `INSERT INTO windows (id, area, tab, width, height, sidebar) VALUES (1, ?, ?, ?, ?, ?)
         ON CONFLICT(id) DO UPDATE SET area = excluded.area, tab = excluded.tab, width = excluded.width,
           height = excluded.height, sidebar = excluded.sidebar`,
        [place.page, place.part ?? null, size.current?.width ?? null, size.current?.height ?? null, sidebar.current ?? null],
        ["windows"],
      );
    } catch {
      if (!hasReported.current) {
        log("Settings could not save the window.");
        hasReported.current = true;
      }
    }
  }

  // Goes through the history at once, so that two moves in one turn follow each other.
  const move = (next: (history: History) => History) => {
    // Even the current page may be hidden by a search.
    onOpen();
    const before = kept.current.stack[kept.current.at]!;
    kept.current = next(kept.current);
    setHistory(kept.current);
    const after = kept.current.stack[kept.current.at]!;
    if (before.page !== after.page || before.part !== after.part) {
      save();
    }
  };

  const show = (to: Place) => move(({ stack, at }) => {
    if (isSame(to, stack[at]!)) {
      return { stack, at };
    }
    const next = [...stack.slice(0, at + 1), to].slice(-KEPT);
    return { stack: next, at: next.length - 1 };
  });
  const swap = (to: Place) => move(({ stack, at }) => ({ stack: stack.map((place, i) => (i === at ? to : place)), at }));
  const back = () => move(({ stack, at }) => ({ stack, at: Math.max(0, at - 1) }));
  const forward = () => move(({ stack, at }) => ({ stack, at: Math.min(stack.length - 1, at + 1) }));

  useEffect(() => onLaunch(launch => {
    if (launch.kind !== "link") {
      return;
    }
    const requested = readSettingsLink(launch.uri)?.page;
    // One app's own settings (D578). Until there is a page for each app (T3109), App Permissions.
    if (requested === "apps") {
      show({ page: "permissions" });
      return;
    }
    // A link names the page; it lands on the area and the tab that hold it.
    const page = PAGES.find(id => id === BUILT_SETTINGS_PAGES.find(built => built === requested));
    if (page === undefined) {
      return false;
    }
    show({ page });
  }), [saved, onOpen]);

  return {
    place: history.stack[history.at]!,
    size: saved?.size,
    sidebarWidth,
    canGoBack: history.at > 0,
    canGoForward: history.at < history.stack.length - 1,
    show, swap, back, forward,
    keep: next => {
      size.current = next;
      save();
    },
    keepSidebar: width => {
      sidebar.current = width;
      setSidebarWidth(width);
      save();
    },
  };
});
