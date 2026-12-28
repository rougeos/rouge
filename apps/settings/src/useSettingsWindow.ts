import { useEffect, useRef, useState } from "react";
import { readSettingsLink } from "@rouge-kit/apps";
import { LiveDb } from "@rouge-kit/live-query";
import { controller, log, onLaunch, type WindowSize } from "@rouge-kit/react";

export type Area = "battery" | "sound" | "password";

export interface SettingsWindowController {
  readonly area: Area;
  readonly size: WindowSize | undefined;
  readonly open: (area: Area) => void;
  readonly keep: (size: WindowSize) => void;
}

// Only the page and the size belong to this window. The system always owns
// the settings themselves, including when it cannot give the window a folder.
export async function openWindowState() {
  let db: LiveDb | undefined;
  try {
    const state = await LiveDb.openState("windows.sqlite", { newestVersion: 1 });
    if (state.reason !== undefined) {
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
    const saved = db.get<{ area: string; width: number | null; height: number | null }>(
      "SELECT area, width, height FROM windows WHERE id = 1",
    );
    const size = saved?.width && saved.height && saved.width > 0 && saved.height > 0
      ? { width: saved.width, height: saved.height }
      : undefined;
    const area = saved?.area === "sound" || saved?.area === "password" ? saved.area : "battery";
    return { db, area, size } as const;
  } catch {
    db?.raw.close();
    log("Settings could not restore the window.");
    return undefined;
  }
}

export type WindowState = Awaited<ReturnType<typeof openWindowState>>;

export const useSettingsWindow = controller(function useSettingsWindow(saved: WindowState): SettingsWindowController {
  const [area, setArea] = useState<Area>(saved?.area ?? "battery");
  const size = useRef(saved?.size);
  const page = useRef(area);
  const hasReported = useRef(false);

  function save() {
    try {
      saved?.db.run(
        "INSERT OR REPLACE INTO windows (id, area, width, height) VALUES (1, ?, ?, ?)",
        [page.current, size.current?.width ?? null, size.current?.height ?? null],
        ["windows"],
      );
    } catch {
      if (!hasReported.current) {
        log("Settings could not save the window.");
        hasReported.current = true;
      }
    }
  }

  const open = (next: Area) => {
    if (page.current !== next) {
      page.current = next;
      setArea(next);
      save();
    }
  };

  // A link names a page: the menu bar's "Sound Settings…" and "Battery Settings…".
  useEffect(() => onLaunch(launch => {
    if (launch.kind !== "link") return;
    const to = readSettingsLink(launch.uri)?.page;
    if (to === "battery" || to === "sound") {
      open(to);
    }
  }), []);

  return {
    area, size: saved?.size,
    open,
    keep: next => {
      size.current = next;
      save();
    },
  };
});
