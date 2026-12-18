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
//   fd-win      a unified window, 260 by 300, with a faded sidebar beside the content panel
//               (fd-win-panel fills the panel); fd-win-flat the same window without the fade,
//               its pane padded 4 points at the top as an app's is today (T167).
import { render } from "@rouge-kit/react";
import { Sidebar, WindowContent, WindowFrame, type SidebarSection } from "../../src/index.ts";

const SECTIONS: SidebarSection[] = Array.from({ length: 6 }, (_, s) => ({
  id: `s${s}`, title: `Section ${s + 1}`,
  items: Array.from({ length: 8 }, (_, i) => ({ id: `r${s}-${i}`, label: `Row ${s + 1}.${i + 1}` })),
}));

function Win({ fade, testID }: { fade: boolean; testID: string }) {
  return (
    <WindowFrame title="Window" layout="unified" width={260} height={300} testID={testID}>
      <view role="none" className="flex flex-row w-full h-full min-h-0">
        <view role="none" className={fade ? "flex flex-col w-[150px] shrink-0 h-full" : "flex flex-col w-[150px] shrink-0 h-full pt-1"}>
          <Sidebar label="Window" sections={SECTIONS} scrollFade={fade} testID={`${testID}-sidebar`} />
        </view>
        <WindowContent><view role="group" testID={`${testID}-panel`} className="w-full h-full" /></WindowContent>
      </view>
    </WindowFrame>
  );
}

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
        <view className="flex flex-row gap-6">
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
        <view className="flex flex-row gap-6">
          <Win fade testID="fd-win" />
          <Win fade={false} testID="fd-win-flat" />
        </view>
      </view>
    </view>
  );
}

render(<App />);
