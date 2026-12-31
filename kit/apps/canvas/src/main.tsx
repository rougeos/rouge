// The canvas app (kit/apps/canvas/README.md), started by `kit-canvas`. The entry files come from
// `virtual:canvas-entries`, which kit-canvas builds from the folders it is pointed at.
import { render } from "@rouge-kit/react";
import { files } from "virtual:canvas-entries";
import { Canvas } from "./canvas.tsx";
import { SnapshotCanvas } from "./snapshotCanvas.tsx";
import { AgentCanvas } from "./agentCanvas.tsx";
import { loadSettings } from "./state.ts";
import { FocusCanvas, type Focus } from "./focusCanvas.tsx";
import { replyWith } from "../../../../tools/tasks/src/folder.ts";

if (process.env.KIT_CANVAS_MODE === "snapshot") {
  // Fake requests settle at once, so pictures show the settled state.
  (globalThis as any).__kitCanvasSettle = true;
  const size = process.env.KIT_CANVAS_SIZE?.split("x").map(Number) as [number, number] | undefined;
  render(<SnapshotCanvas files={files} only={process.env.KIT_CANVAS_ONLY || undefined} isOnePerFile={process.env.KIT_CANVAS_ONE_PER_FILE === "1"} isHeld={process.env.KIT_CANVAS_HELD === "1"} size={size} />);
} else if (process.env.KIT_CANVAS_MODE === "agent") {
  // The headless canvas agents drive (kit-canvas start; AGENTS.md).
  render(<AgentCanvas files={files} initial={loadSettings()} />);
} else if (process.env.KIT_CANVAS_MODE === "focus") {
  // A design round's window (dev/preview-mac): only the task's entries, and its thread.
  const focus = JSON.parse(process.env.KIT_CANVAS_FOCUS ?? "{}") as Focus;
  render(<FocusCanvas files={files} focus={focus} onReply={replyWith(focus.folder)} />);
} else {
  render(<Canvas files={files} />);
}
