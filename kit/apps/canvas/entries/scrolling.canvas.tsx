// Scrolling: ours against the platform's, under the same hands. Two lists side by side; the
// window uses our scrolling physics while the pointer is over the left list and the platform's
// (on macOS, the system's momentum) while it is over the right one. Started with
// KIT_SCROLL_RECORD=FILE, the window records every scroll event and every drawn offset of both
// lists, for tests/bench/scroll_analyze.py (kit/apps/canvas/README.md, "Scrolling: compare").
import { entry } from "@rouge-kit/canvas";
import { request } from "@rouge-kit/react";
import { memo, useCallback, useEffect } from "react";

// Long enough for a flick to glide and reach an end; short enough to open at once.
const ROWS = Array.from({ length: 100 }, (_, i) => i);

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

function List({ id, title, platform }: { id: string; title: string; platform: boolean }) {
  const onHover = useCallback((on: boolean) => { if (on) request({ op: "scrolling", platform }); }, [platform]);
  return (
    <view className="flex flex-col grow min-w-0 h-full gap-1">
      <text className="text-xs font-medium text-secondary px-1">{title}</text>
      <view onHoverChange={onHover} className="flex flex-col grow min-h-0 rounded-lg border border-line-0 bg-surface-1">
        <scroll testID={id} className="grow min-h-0">
          <Rows />
        </scroll>
      </view>
    </view>
  );
}

export const Compare = entry("Scrolling: compare", () => {
  // Back to our own scrolling when the entry goes away.
  useEffect(() => () => { request({ op: "scrolling", platform: false }); }, []);
  return (
    <view className="flex flex-row w-full h-full gap-4 p-4">
      <List id="scroll-own" title="Ours" platform={false} />
      <List id="scroll-platform" title="The platform's" platform={true} />
    </view>
  );
}, { group: "Scrolling" });
