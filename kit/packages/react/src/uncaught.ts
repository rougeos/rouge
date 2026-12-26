// What dev mode's window shows when an error that no boundary caught took the app's tree down and
// the app, mounted again, threw again (reconciler.ts, "an error nothing caught"): the error, and
// what brings the app back. Drawn with the renderer's own elements and no component of a library:
// what failed may be the library. A built app never shows it.
import { createElement, type ReactNode } from "react";

const LINES = 12;

export function uncaughtView(error: unknown): ReactNode {
  const e = error instanceof Error ? error : new Error(String(error));
  // The app's own frames, each path cut to its file's name: a window may be on a shared screen.
  const frames = (e.stack ?? "").split("\n")
    .filter((l) => /^\s+at /.test(l) && !l.includes("node_modules"))
    .map((l) => l.replace(/(?:file:\/\/)?\/[^\s()]*\/([^/\s()]+:\d+:\d+)/g, "$1").trim())
    .slice(0, LINES);
  const text = (key: string, style: Record<string, unknown>, children: string) => createElement("text", { key, style }, children);
  return createElement("view", {
    testID: "kit-uncaught", role: "alert", "aria-label": e.message,
    style: { dir: "col", w: "full", h: "full", pt: 48, pr: 24, pb: 24, pl: 24, gap: 12, fill: "#1c1c1e", clip: true },
  },
    text("title", { size: 15, weight: 600, color: "#ff6961" }, "The app threw an error and is not drawn"),
    text("message", { size: 13, color: "#ffffff" }, e.message),
    text("frames", { size: 11, mono: true, color: "#c7c7cc" }, frames.join("\n")),
    text("next", { size: 13, color: "#c7c7cc" }, "Save a file of the app to draw it again."));
}
