// What the canvas remembers across restarts and reloads: the selected entry and the stage
// settings, in a JSON file (KIT_CANVAS_STATE, set by kit-canvas).
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import type { Background, StageSizeName } from "@rouge-kit/canvas";

export type SizeChoice = "preferred" | StageSizeName;
export type BackgroundChoice = "preferred" | Background;

export interface Settings {
  selected: string | null;
  /** The focused canvas: the task's entries that `selected` was chosen among. */
  selectedAmong: string | null;
  dark: boolean;
  size: SizeChoice;
  background: BackgroundChoice;
  /** The stage's zoom: 1 is 100%. Set by the Scale control, the zoom keys, Control with the wheel and pinches. */
  scale: number;
  filter: string;
  /** List the hidden entries (fixtures for checks) in the sidebar too. */
  showHidden: boolean;
}

// KIT_CANVAS_DARK=1: the system is dark (open-mac reads it); only the first value, before any is kept.
export const DEFAULTS: Settings = { selected: null, selectedAmong: null, dark: process.env.KIT_CANVAS_DARK === "1", size: "preferred", background: "preferred", scale: 1, filter: "", showHidden: false };

const path = process.env.KIT_CANVAS_STATE;

// The settings in effect, kept on the global object so they outlive a hot update of this module
// or of the Canvas. A hot update that remounts the Canvas (a change to its hooks) starts it from
// these; it used to start from what was read at launch, which put back the launch's entry and
// settings and saved them, so the entry chosen since was lost at the next restart.
const g = globalThis as { __kitCanvasSettings?: Settings };

export function loadSettings(): Settings {
  if (g.__kitCanvasSettings) return { ...g.__kitCanvasSettings };
  if (!path) return { ...DEFAULTS };
  try {
    return { ...DEFAULTS, ...JSON.parse(readFileSync(path, "utf8")) };
  } catch {
    return { ...DEFAULTS };
  }
}

let timer: ReturnType<typeof setTimeout> | undefined;
let pending: Settings | null = null;

function write(s: Settings) {
  if (!path) return;
  try {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, JSON.stringify(s, null, 2) + "\n");
  } catch (e) {
    console.error("canvas: could not save its settings:", (e as Error).message);
  }
}

// Written 150 ms after the first change not yet saved, with the latest settings. The timer is not
// restarted by later changes: a zoom glide changes the scale every frame, and restarting it held
// the save back until the glide ended (long on an entry that is slow to draw).
export function saveSettings(s: Settings) {
  g.__kitCanvasSettings = s;
  if (!path) return;
  pending = s;
  timer ??= setTimeout(() => {
    timer = undefined;
    const latest = pending;
    pending = null;
    if (latest) write(latest);
  }, 150);
}

// A change made just before the canvas quits is written on the way out, by the module as last
// loaded: a program reload in dev mode loads this module again (docs/threads.md), and one
// listener per load piled up on the process.
const exiting = globalThis as { __kitCanvasOnExit?: () => void };
if (!exiting.__kitCanvasOnExit) process.on("exit", () => exiting.__kitCanvasOnExit?.());
exiting.__kitCanvasOnExit = () => { if (pending) write(pending); };
