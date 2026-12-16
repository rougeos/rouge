// The canvas app (kit/apps/canvas/README.md), started by `kit-canvas`. The entry files come from
// `virtual:canvas-entries`, which kit-canvas builds from the folders it is pointed at.
import { render } from "@rouge-kit/react";
import { files } from "virtual:canvas-entries";
import { Canvas } from "./Canvas.tsx";
import { SnapshotCanvas } from "./Snapshot.tsx";
import { AgentCanvas } from "./Agent.tsx";
import { loadSettings } from "./state.ts";

if (process.env.KIT_CANVAS_MODE === "snapshot") {
  // Fake requests settle at once, so pictures show the settled state.
  (globalThis as any).__kitCanvasSettle = true;
  render(<SnapshotCanvas files={files} only={process.env.KIT_CANVAS_ONLY || undefined} />);
} else if (process.env.KIT_CANVAS_MODE === "agent") {
  // The headless canvas agents drive (kit-canvas start; AGENTS.md).
  render(<AgentCanvas files={files} initial={loadSettings()} />);
} else {
  render(<Canvas files={files} initial={loadSettings()} />);
}
