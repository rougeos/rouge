import { setTimeout as sleep } from "node:timers/promises";
import { useEffect, useRef, useState } from "react";
import { BUILT_SETTINGS_PAGES, readSettingsLink } from "@rouge-kit/apps";
import { LiveDb } from "@rouge-kit/live-query";
import { controller, log, onLaunch, type WindowSize } from "@rouge-kit/react";

// General, Password and App Permissions are available only inside Settings.
// The order here is the sidebar's: Account and Environments, which links open too, stand after the computer's own.
export const AREAS = ["general", ...BUILT_SETTINGS_PAGES.filter(page => page !== "account" && page !== "environments"), "account", "password", "environments", "permissions"] as const;
export type Area = (typeof AREAS)[number];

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
    const saved = db.get<{ area: string; width: number | null; height: number | null }>(
      "SELECT area, width, height FROM windows WHERE id = 1",
    );
    const size = saved?.width && saved.height && saved.width > 0 && saved.height > 0
      ? { width: saved.width, height: saved.height }
      : undefined;
    const area = AREAS.find(id => id === saved?.area) ?? "battery";
    return { db, area, size } as const;
  } catch {
    db?.raw.close();
    log("Settings could not restore the window.");
    return undefined;
  }
}

export type WindowState = Awaited<ReturnType<typeof openWindowState>>;

export const useSettingsWindow = controller(function useSettingsWindow(
  saved: WindowState, onOpen: () => void,
): SettingsWindowController {
  const [area, setArea] = useState<Area>(saved?.area ?? "battery");
  const size = useRef(saved?.size);
  const page = useRef(area);
  const hasReported = useRef(false);

  function save() {
    try {
      saved?.db.run(
        `INSERT INTO windows (id, area, width, height) VALUES (1, ?, ?, ?)
         ON CONFLICT(id) DO UPDATE SET area = excluded.area, width = excluded.width, height = excluded.height`,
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
    // Even the current page may be hidden by a search.
    onOpen();
    if (page.current !== next) {
      page.current = next;
      setArea(next);
      save();
    }
  };

  useEffect(() => onLaunch(launch => {
    if (launch.kind !== "link") {
      return;
    }
    const requested = readSettingsLink(launch.uri)?.page;
    // One app's own settings (D578). Until there is a page for each app (T3109), App Permissions.
    if (requested === "apps") {
      open("permissions");
      return;
    }
    const to = BUILT_SETTINGS_PAGES.find(id => id === requested);
    if (to === undefined) {
      return false;
    }
    open(to);
  }), [saved, onOpen]);

  return {
    area, size: saved?.size,
    open,
    keep: next => {
      size.current = next;
      save();
    },
  };
});
