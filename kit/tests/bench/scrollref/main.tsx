// The scrolling fixture compared frame by frame with a plain AppKit scroll view fed the same
// gestures (tests/bench/scroll_accept.py, docs/scrolling.md): rows of 28 points, alternating, in
// one scroll view that fills the window. KIT_SCROLLREF picks the layout: "vertical" (default),
// "horizontal" (columns of 28 points), or "nested" (a horizontal strip at rows 5 to 10 inside
// the vertical list). The scroll views' testIDs are "list" and "inner", the recorder's keys.
// KIT_SCROLLREF_MODE: a scrolling mode to switch to at start ("system-glide"; the others are
// KIT_PLATFORM_SCROLLING's).
import { render, request } from "@rouge-kit/react";

const layout = process.env.KIT_SCROLLREF || "vertical";
const N = Number(process.env.KIT_SCROLLREF_ROWS || 300);

function Rows({ n, horizontal }: { n: number; horizontal?: boolean }) {
  return (
    <>
      {Array.from({ length: n }, (_, i) => (
        <view key={i} className={`${horizontal ? "w-7 h-full" : "h-7 w-full"} shrink-0 flex flex-row items-center ${i % 2 === 0 ? "bg-[#ededed]" : "bg-white"}`}>
          {horizontal ? null : <text className="text-[13px] text-black pl-3">{`Row ${i + 1}`}</text>}
        </view>
      ))}
    </>
  );
}

function App() {
  if (layout === "horizontal") {
    return (
      <scroll testID="list" horizontal className="w-full h-full bg-white">
        <view className="flex flex-row h-full"><Rows n={N} horizontal /></view>
      </scroll>
    );
  }
  return (
    <scroll testID="list" className="w-full h-full bg-white">
      {layout === "nested" ? (
        <>
          <Rows n={4} />
          <scroll testID="inner" horizontal className="w-full h-[168px] shrink-0 bg-white">
            <view className="flex flex-row h-full"><Rows n={60} horizontal /></view>
          </scroll>
          <Rows n={N - 10} />
        </>
      ) : <Rows n={N} />}
    </scroll>
  );
}

render(<App />);
if (process.env.KIT_SCROLLREF_MODE) request({ op: "scrolling", mode: process.env.KIT_SCROLLREF_MODE });
