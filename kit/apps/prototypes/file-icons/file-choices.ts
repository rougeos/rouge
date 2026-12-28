// What the file icons are shown with (T1128): the kinds, the accent, and two app icons.
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import type { FileKind } from "./file-drawing.ts";

export const KINDS: readonly FileKind[] = ["plain", "text", "pdf", "image", "video", "audio", "sheet", "slides", "code", "archive"];

/** The theme's yellow. */
export const ACCENT = "#f0b100";

/** The pictures of two apps, one deep and one light. The bundle is built elsewhere, so they are found from
 *  the folder that the canvas was started in. */
export const APPS: readonly string[] = (() => {
  for (let at = process.cwd(); at !== dirname(at); at = dirname(at)) {
    const icons = [at, join(at, "kit")].map(kit => join(kit, "design", "app-icons")).find(existsSync);
    if (icons) {
      return ["Files", "Notes"].map(name => join(icons, `com.rougeos.${name}.svg`));
    }
  }
  return [];
})();
