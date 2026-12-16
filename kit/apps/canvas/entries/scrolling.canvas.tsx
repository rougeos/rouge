// Scrolling: the three ways a window can scroll on a trackpad, under the same hands. Three lists
// side by side; the window switches while the pointer is over each: ours (our momentum and
// edges, computed from the finger deltas), the platform's glide with our edges (on macOS the
// system's momentum moves the list after the fingers lift, and where it reaches an end it turns
// into our stretch and return), and the platform's as it is (the system's momentum, stopping dead
// at the ends). Started with KIT_SCROLL_RECORD=FILE, the window records every scroll event and
// every drawn offset of the three lists, for tests/bench/scroll_analyze.py
// (kit/apps/canvas/README.md, "Scrolling: compare").
import { entry } from "@rouge-kit/canvas";
import { request } from "@rouge-kit/react";
import { memo, useCallback, useEffect } from "react";

// Long enough for a flick to glide and reach an end; short enough to open at once.
const ROWS = Array.from({ length: 60 }, (_, i) => i);

type Mode = "own" | "system-glide" | "platform";

const Rows = memo(function Rows() {
  return (
    <>
      {ROWS.map((i) => (
        <view key={i} className={i % 2 ? "flex flex-row items-center h-7 px-3" : "flex flex-row items-center h-7 px-3 bg-fill-1"}>
          <text className="text-xs text-primary">{`Row ${i + 1}`}</text>
        </view>
      ))}
    </>
  );
});

function List({ title, mode }: { title: string; mode: Mode }) {
  const onHover = useCallback((on: boolean) => { if (on) request({ op: "scrolling", mode }); }, [mode]);
  return (
    <view className="flex flex-col grow min-w-0 h-full gap-1">
      <text className="text-xs font-medium text-secondary px-1">{title}</text>
      <view onHoverChange={onHover} className="flex flex-col grow min-h-0 rounded-lg border border-line-0 bg-surface-1">
        <scroll testID={`scroll-${mode}`} className="grow min-h-0">
          <Rows />
        </scroll>
      </view>
    </view>
  );
}

export const Compare = entry("Scrolling: compare", () => {
  // Back to our own scrolling when the entry goes away.
  useEffect(() => () => { request({ op: "scrolling", mode: "own" }); }, []);
  return (
    <view className="flex flex-row w-full h-full gap-4 p-4">
      <List title="Ours" mode="own" />
      <List title="The platform's glide, our edges" mode="system-glide" />
      <List title="The platform's" mode="platform" />
    </view>
  );
}, { group: "Scrolling" });
