// What the canvas remembers across restarts and reloads: the selected entry and the stage
// settings, in a JSON file (KIT_CANVAS_STATE, set by kit-canvas).
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import type { Background, StageSizeName } from "@rouge-kit/canvas";

export type SizeChoice = "preferred" | StageSizeName;
export type BackgroundChoice = "preferred" | Background;

export interface Settings {
  selected: string | null;
  dark: boolean;
  size: SizeChoice;
  background: BackgroundChoice;
  /** The stage's zoom: 1 is 100%. Set by the Scale control, the zoom keys, Control with the wheel and pinches. */
  scale: number;
  filter: string;
}

// KIT_CANVAS_DARK=1: the system is dark (open-mac reads it); only the first value, before any is kept.
export const DEFAULTS: Settings = { selected: null, dark: process.env.KIT_CANVAS_DARK === "1", size: "preferred", background: "preferred", scale: 1, filter: "" };

const path = process.env.KIT_CANVAS_STATE;

export function loadSettings(): Settings {
  if (!path) return { ...DEFAULTS };
  try {
    return { ...DEFAULTS, ...JSON.parse(readFileSync(path, "utf8")) };
  } catch {
    return { ...DEFAULTS };
  }
}

let timer: ReturnType<typeof setTimeout> | undefined;
export function saveSettings(s: Settings) {
  if (!path) return;
  clearTimeout(timer);
  timer = setTimeout(() => {
    try {
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, JSON.stringify(s, null, 2) + "\n");
    } catch (e) {
      console.error("canvas: could not save its settings:", (e as Error).message);
    }
  }, 150);
}
