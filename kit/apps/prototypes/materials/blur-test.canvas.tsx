// Blur test screens (T061): does a blur draw, and does it draw right? Sharp, high-contrast
// content (a black and white edge, 1 pt stripes, a checker, small text, saturated blocks) under
// elements that blur what is behind them (`backdrop-blur-*`) or themselves (`blur-*`), at several
// radii. `packages/components/test/blur.mjs` reads the pixels of these entries' snapshots: the
// edge's spread against the Gaussian of each radius, the element's own edges and rounded corners,
// and the cases (a scroller, a popup, a clipped parent, fractional positions, nesting).
//
// The radii are given as a style value (`bblur`, `blur`): the same as the classes compile to, a
// Gaussian standard deviation in points (CSS `blur()`).
import { useLayoutEffect, useRef, type ReactNode } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

export const RADII = [0, 4, 8, 20, 30] as const;
const CELL = 240, STEP = 252, LEFT = 16;
const STRIPES = Array.from({ length: CELL / 2 }, (_, i) => i);
const CHECKER = Array.from({ length: (CELL / 12) * 4 }, (_, i) => i);
const Block = tiwi.view`w-10 h-full ${{
  hue: { red: "bg-red-500", orange: "bg-orange-500", yellow: "bg-yellow-400", green: "bg-green-500", blue: "bg-blue-600", violet: "bg-violet-600" },
}}`;
const BLOCKS = ["red", "orange", "yellow", "green", "blue", "violet"] as const;

const Label = ({ at, children }: { at: [number, number]; children: ReactNode }) => (
  <text className="text-xs text-secondary" style={{ abs: at }}>{children}</text>
);

/** Black on the start half, white on the end half: one sharp vertical edge. */
function Edge({ w, h }: { w: number; h: number }) {
  return (
    <view style={{ abs: [0, 0], w, h }}>
      <view className="bg-black" style={{ abs: [0, 0], w: w / 2, h }} />
      <view className="bg-white" style={{ abs: [w / 2, 0], w: w / 2, h }} />
    </view>
  );
}

/** Fine detail, 240 pt wide and `h` tall: 1 pt stripes, a 12 pt checker, small text, saturated blocks. */
export function Detail({ h = 200 }: { h?: number }) {
  return (
    <view className="bg-white" style={{ abs: [0, 0], w: CELL, h, clip: true }}>
      <view className="flex flex-row" style={{ abs: [0, 0], w: CELL, h: 48 }}>
        {STRIPES.map((i) => <view key={i} className="flex flex-row"><view className="w-px h-12 bg-black" /><view className="w-px h-12" /></view>)}
      </view>
      <view className="flex flex-row flex-wrap" style={{ abs: [0, 48], w: CELL, h: 48 }}>
        {CHECKER.map((i) => <view key={i} className={(Math.floor(i / 20) + i) % 2 ? "size-3 bg-black" : "size-3 bg-white"} />)}
      </view>
      <view className="flex flex-col" style={{ abs: [6, 98], w: CELL - 12, h: 44 }}>
        <text className="text-xs text-black">The quick brown fox jumps 0123456789</text>
        <text className="text-xs text-black">over the lazy dog. ABCDEFGHIJKLMNO</text>
      </view>
      <view className="flex flex-row" style={{ abs: [0, 144], w: CELL, h: h - 144 }}>
        {BLOCKS.map((c) => <Block key={c} $hue={c} />)}
      </view>
    </view>
  );
}

// ---------------------------------------------------------------- radius: the edge's spread

// One black and white edge down the whole entry, so every column under an element is the same
// colour from top to bottom: what a blur takes from above and below an element changes nothing,
// and each element reaches at least four radii either side of the edge.
const BY_RADIUS = [60, 30, 20, 8, 4, 0] as const;
const ROW_Y = [200, 330, 450, 560, 660, 760];

export const BackdropRadius = entry("Blur test: backdrop blur by radius", () => (
  <view className="relative" style={{ w: 1280, h: 900 }}>
    <Edge w={1280} h={900} />
    {BY_RADIUS.map((r, i) => {
      const half = Math.max(5 * r, 60);
      return (
        <view key={r}>
          <text className="text-xs text-white" style={{ abs: [16, ROW_Y[i] + 30] }}>{r ? `backdrop-blur ${r} pt` : "no blur"}</text>
          {/* No fill: what the element draws is the blur alone. */}
          <view testID={`edge-blur-${r}`} style={{ abs: [640 - half, ROW_Y[i]], w: 2 * half, h: 80, bblur: r }} />
        </view>
      );
    })}
  </view>
), { group: "Materials/Blur test", size: [1280, 900] });

// The element's own blur: a black and white panel blurred whole, the edge in its middle.
export const ElementRadius = entry("Blur test: element blur by radius", () => (
  <view className="relative" style={{ w: 1280, h: 560 }}>
    {RADII.map((r, i) => (
      <view key={r}>
        <text className="text-xs text-secondary" style={{ abs: [16, 24 + i * 108 + 40] }}>{r ? `blur ${r} pt` : "no blur"}</text>
        <view testID={`self-blur-${r}`} style={{ abs: [320, 24 + i * 108], w: 640, h: 96, blur: r }}><Edge w={640} h={96} /></view>
      </view>
    ))}
  </view>
), { group: "Materials/Blur test", size: [1280, 560] });

// ---------------------------------------------------------------- over detail; of the element itself

export const OverDetail = entry("Blur test: over detail, and of the element", () => (
  <view className="relative" style={{ w: 1280, h: 560 }}>
    {RADII.map((r, i) => <Label key={r} at={[LEFT + i * STEP, 4]}>{r ? `backdrop-blur ${r}, white 10%; strip: no blur` : "white 10%, no blur"}</Label>)}
    {RADII.map((r, i) => (
      <view key={r} testID={`detail-${r}`} style={{ abs: [LEFT + i * STEP, 24], w: CELL, h: 200 }}>
        <Detail />
        <view testID={`detail-blur-${r}`} className="rounded-2xl bg-white/10" style={{ abs: [12, 12], w: 176, h: 176, bblur: r }} />
        <view testID={`detail-strip-${r}`} className="rounded-lg bg-white/10" style={{ abs: [196, 12], w: 32, h: 176 }} />
      </view>
    ))}
    {RADII.map((r, i) => <Label key={r} at={[LEFT + i * STEP, 264]}>{r ? `blur ${r} pt (the content itself)` : "no blur"}</Label>)}
    {RADII.map((r, i) => (
      <view key={r} testID={`detail-self-${r}`} style={{ abs: [LEFT + i * STEP, 284], w: CELL, h: 240 }}>
        <view style={{ abs: [0, 0], w: CELL, h: 240, blur: r }}>
          <Detail h={240} />
        </view>
      </view>
    ))}
  </view>
), { group: "Materials/Blur test", size: [1280, 560] });

// ---------------------------------------------------------------- cases

const SCROLL_ROWS = Array.from({ length: 4 }, (_, i) => i);

// `scroll`: where the scroller is (points from its top; -1 its end), moved by the knob in the
// frame that draws the change: test/blur-scroll.mjs checks that the bar shows it in that frame.
export const Cases = entry("Blur test: scroller, popup, clip, fractions, nesting", () => {
  const k = useKnobs({ scroll: knob<number>(-1, [-1, 0, 20, 40, 120, 300]) });
  const scroller = useRef<HostNode>(null);
  useLayoutEffect(() => {
    if (!scroller.current) return;
    if (k.scroll >= 0) native.scrollTo(scroller.current, 0, k.scroll);
    else native.show(scroller.current, "end");
  }, [k.scroll]);
  return (
  <view className="relative" style={{ w: 1280, h: 640 }}>
    <Label at={[LEFT, 4]}>bar over a scroller (at its end)</Label>
    <view testID="case-scroll" style={{ abs: [LEFT, 24], w: CELL, h: 280 }}>
      <scroll ref={scroller} testID="case-scroller" initialScroll="end" scrollBar={false} style={{ abs: [0, 0], w: CELL, h: 280 }}>
        <view className="flex flex-col" style={{ w: CELL }}>
          {SCROLL_ROWS.map((i) => <view key={i} className="relative" style={{ w: CELL, h: 200 }}><Detail /></view>)}
          {/* The scroller's end: a red band then a black and white edge, under the bar when scrolled to the end. */}
          <view className="bg-red-500" style={{ w: CELL, h: 60 }} />
          <view className="relative" style={{ w: CELL, h: 220 }}><Edge w={CELL} h={220} /></view>
        </view>
      </scroll>
      <view testID="case-scroll-bar" className="bg-white/10" style={{ abs: [0, 0], w: CELL, h: 60, bblur: 8 }} />
    </view>

    <Label at={[LEFT + STEP, 4]}>popup in the overlay layer, 30 pt</Label>
    <view testID="case-popup" style={{ abs: [LEFT + STEP, 24], w: CELL, h: 280 }}>
      <Detail h={280} />
      <view testID="case-popup-anchor" style={{ abs: [30, 30], w: 10, h: 10 }} />
      <view testID="case-popup-surface" className="rounded-xl bg-white/10" style={{ w: 180, h: 200, bblur: 30 }}
        overlay={{ anchor: "case-popup-anchor", side: "bottom", align: "start", gap: 0, passive: true }} />
    </view>

    <Label at={[LEFT + 2 * STEP, 4]}>inside a clipped rounded parent</Label>
    <view testID="case-clip" style={{ abs: [LEFT + 2 * STEP, 24], w: CELL, h: 280 }}>
      <view testID="case-clip-parent" className="rounded-[48px] overflow-hidden" style={{ abs: [20, 20], w: 200, h: 240 }}>
        <view style={{ abs: [-20, -20], w: CELL, h: 280 }}><Detail h={280} /></view>
        <view testID="case-clip-blur" className="bg-white/10" style={{ abs: [-20, -20], w: 140, h: 160, bblur: 8 }} />
      </view>
    </view>

    <Label at={[LEFT + 3 * STEP, 4]}>at fractional positions, 8 pt</Label>
    <view testID="case-frac" style={{ abs: [LEFT + 3 * STEP, 24], w: CELL, h: 280 }}>
      <Detail h={280} />
      <view testID="case-frac-blur" className="bg-white/10" style={{ abs: [20.5, 30.25], w: 150.5, h: 100.75, bblur: 8 }} />
      <view testID="case-frac-round" className="rounded-[40px] bg-white/10" style={{ abs: [30.33, 150.67], w: 180.25, h: 110.5, bblur: 20 }} />
    </view>

    <Label at={[LEFT + 4 * STEP, 4]}>a blurred popup over a blurred bar</Label>
    <view testID="case-nest" style={{ abs: [LEFT + 4 * STEP, 24], w: CELL, h: 280 }}>
      <Detail h={280} />
      <view testID="case-nest-bar" className="bg-white/10" style={{ abs: [0, 0], w: CELL, h: 60, bblur: 20 }}>
        <view testID="case-nest-anchor" style={{ abs: [60, 30], w: 10, h: 10 }} />
      </view>
      <view testID="case-nest-popup" className="rounded-xl bg-white/10" style={{ w: 160, h: 160, bblur: 30 }}
        overlay={{ anchor: "case-nest-anchor", side: "bottom", align: "start", gap: 0, passive: true }} />
    </view>

    {/* A parent drawn as one layer (opacity below 1): the blur reads what that layer has drawn
        so far, as CSS's backdrop root; here the detail is inside the same parent. */}
    <Label at={[LEFT, 324]}>inside a parent at 95% opacity, 8 pt</Label>
    <view testID="case-layer" className="opacity-95" style={{ abs: [LEFT, 344], w: CELL, h: 280 }}>
      <Detail h={280} />
      <view testID="case-layer-blur" className="bg-white/10" style={{ abs: [20, 20], w: 200, h: 120, bblur: 8 }} />
    </view>
  </view>
  );
}, { group: "Materials/Blur test", size: [1280, 640] });
