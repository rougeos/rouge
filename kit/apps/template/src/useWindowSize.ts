// The size the person gave the app's window, kept so that it opens at it again
// (kit/docs/app-structure.md, "A window that opens at the size it kept"): the window's controller.
import { getDb, useLiveQuery } from "@rouge-kit/live-query";
import { controller, type WindowSize } from "@rouge-kit/react";

/** One row for each window that was resized; an app with several gives each a key of its own. */
export const WINDOWS_TABLE = "CREATE TABLE IF NOT EXISTS windows (key TEXT PRIMARY KEY, width REAL NOT NULL, height REAL NOT NULL);";

const KEY = "main";

export interface WindowSizeController {
  /** Undefined until the person has resized the window: it opens at the size the app declares. */
  readonly size: WindowSize | undefined;
  readonly keep: (size: WindowSize) => void;
}

export const useWindowSize = controller(function useWindowSize(): WindowSizeController {
  const [size] = useLiveQuery<WindowSize>("SELECT width, height FROM windows WHERE key = ?", [KEY], ["windows"]);
  const keep = ({ width, height }: WindowSize) => {
    getDb().run(
      "INSERT INTO windows (key, width, height) VALUES (?, ?, ?) ON CONFLICT (key) DO UPDATE SET width = excluded.width, height = excluded.height",
      [KEY, width, height],
      ["windows"],
    );
  };
  return { size, keep };
});
