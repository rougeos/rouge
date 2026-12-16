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
import { memo, useCallback, useEffect, type ReactNode } from "react";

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

// The overlay scroll bar every scrolling element draws (kit/docs/scrolling.md, "The overlay
// scroll bar"): a long list (8,400 points, as in the measurements against AppKit), one that
// barely overflows, a horizontal strip, and a list without a bar (scrollBar={false}). The stage's
// appearance gives the light and the dark bar (`kit-canvas stage dark`; snapshots take both).
const LONG = Array.from({ length: 300 }, (_, i) => i);
const SHORT = Array.from({ length: 14 }, (_, i) => i);
const WIDE = Array.from({ length: 40 }, (_, i) => i);

function Row({ i }: { i: number }) {
  return (
    <view className={i % 2 ? "flex flex-row items-center h-7 px-3" : "flex flex-row items-center h-7 px-3 bg-fill-1"}>
      <text className="text-xs text-primary">{`Row ${i + 1}`}</text>
    </view>
  );
}

function Pane({ title, children }: { title: string; children: ReactNode }) {
  return (
    <view className="flex flex-col grow min-w-0 h-full gap-1">
      <text className="text-xs font-medium text-secondary px-1">{title}</text>
      <view className="flex flex-col grow min-h-0 rounded-lg border border-line-0 bg-surface-1">{children}</view>
    </view>
  );
}

export const Bar = entry("Scroll bar", () => (
  <view className="flex flex-col w-full h-full gap-4 p-4">
    <view className="flex flex-row grow min-h-0 gap-4">
      <Pane title="Long (300 rows)">
        <scroll testID="bar-long" className="grow min-h-0">{LONG.map((i) => <Row key={i} i={i} />)}</scroll>
      </Pane>
      <Pane title="Just over">
        <scroll testID="bar-short" className="grow min-h-0">{SHORT.map((i) => <Row key={i} i={i} />)}</scroll>
      </Pane>
      <Pane title="No bar">
        <scroll testID="bar-none" scrollBar={false} className="grow min-h-0">{LONG.map((i) => <Row key={i} i={i} />)}</scroll>
      </Pane>
    </view>
    <view className="flex flex-col h-16 rounded-lg border border-line-0 bg-surface-1">
      <scroll testID="bar-wide" horizontal className="grow min-w-0">
        {WIDE.map((i) => (
          <view key={i} className={i % 2 ? "flex items-center justify-center w-24 h-full" : "flex items-center justify-center w-24 h-full bg-fill-1"}>
            <text className="text-xs text-primary">{`Column ${i + 1}`}</text>
          </view>
        ))}
      </scroll>
    </view>
  </view>
), { group: "Scrolling" });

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
