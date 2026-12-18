// The scroll fade (test/fade.py; packages/style/README.md, "Scroll fade"): scrollers of solid
// black content on white, so that a picture of each reads the fade's length at each end, and a
// sidebar with the fade for the keyboard's reveal.
//   fd-tall     400 pt tall, 2000 pt of content: the full fade is the cap, 40.
//   fd-short    250 pt tall: the full fade is 12% of it, 30.
//   fd-fits     content as tall as the scroller: nothing to scroll, the two minimums.
//   fd-custom   its end sized by classes: cap 24, minimum 2, reveal 48.
//   fd-zero     a minimum of 0: a hard edge at rest.
//   fd-inset    its end fade ends 16 pt before the edge (scroll-fade-inset-e-4): clear below.
//   fd-plain    no fade: hard edges.
//   fd-x        horizontal, 300 pt wide, 1500 pt of content.
//   fd-sidebar  a sidebar with the fade, 420 pt tall; fd-flat the same without (the cost
//               measurement, tests/bench/scroll_fade.py).
import { render } from "@rouge-kit/react";
import { Sidebar, type SidebarSection } from "../../src/index.ts";

const SECTIONS: SidebarSection[] = Array.from({ length: 6 }, (_, s) => ({
  id: `s${s}`, title: `Section ${s + 1}`,
  items: Array.from({ length: 8 }, (_, i) => ({ id: `r${s}-${i}`, label: `Row ${s + 1}.${i + 1}` })),
}));

function App() {
  return (
    <view className="flex flex-row gap-6 p-6 bg-white w-full h-full">
      <view className="flex flex-col gap-6">
        <scroll testID="fd-tall" className="w-[120px] h-[400px] shrink-0 scroll-fade"><view className="w-full h-[2000px] shrink-0 bg-black" /></scroll>
      </view>
      <view className="flex flex-col gap-6">
        <scroll testID="fd-short" className="w-[120px] h-[250px] shrink-0 scroll-fade"><view className="w-full h-[2000px] shrink-0 bg-black" /></scroll>
        <scroll testID="fd-fits" className="w-[120px] h-[200px] shrink-0 scroll-fade"><view className="w-full h-[200px] shrink-0 bg-black" /></scroll>
      </view>
      <view className="flex flex-col gap-6">
        <scroll testID="fd-custom" className="w-[120px] h-[400px] shrink-0 scroll-fade scroll-fade-e-6 scroll-fade-min-e-0.5 scroll-fade-reveal-e-12"><view className="w-full h-[2000px] shrink-0 bg-black" /></scroll>
      </view>
      <view className="flex flex-col gap-6">
        <scroll testID="fd-plain" className="w-[120px] h-[400px] shrink-0"><view className="w-full h-[2000px] shrink-0 bg-black" /></scroll>
        <scroll testID="fd-zero" className="w-[120px] h-[200px] shrink-0 scroll-fade scroll-fade-min-0"><view className="w-full h-[2000px] shrink-0 bg-black" /></scroll>
        <scroll testID="fd-inset" className="w-[120px] h-[200px] shrink-0 scroll-fade scroll-fade-inset-e-4"><view className="w-full h-[2000px] shrink-0 bg-black" /></scroll>
      </view>
      <view className="flex flex-col gap-6">
        <scroll testID="fd-x" horizontal className="w-[300px] h-[60px] shrink-0 scroll-fade"><view className="w-[1500px] h-full shrink-0 bg-black" /></scroll>
        <view className="flex flex-col w-[220px] h-[420px] shrink-0 bg-surface-1">
          <Sidebar label="Fade" sections={SECTIONS} defaultSelected="r0-2" scrollFade testID="fd-sidebar" />
        </view>
      </view>
      <view className="flex flex-col w-[220px] h-[420px] shrink-0 bg-surface-1">
        <Sidebar label="Flat" sections={SECTIONS} defaultSelected="r0-2" testID="fd-flat" />
      </view>
    </view>
  );
}

render(<App />);
