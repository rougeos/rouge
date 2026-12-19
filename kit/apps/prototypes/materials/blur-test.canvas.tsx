// Blur test screens (T061): does a blur draw, and does it draw right? Sharp, high-contrast
// content (a black and white edge, 1 pt stripes, a checker, small text, saturated blocks) under
// elements that blur what is behind them (`backdrop-blur-*`) or themselves (`blur-*`), at several
// radii. `packages/components/test/blur.mjs` reads the pixels of these entries' snapshots: the
// edge's spread against the Gaussian of each radius, the element's own edges and rounded corners,
// and the cases (a scroller, a popup, a clipped parent, fractional positions, nesting).
//
// The radii are given as a style value (`bblur`, `blur`): the same as the classes compile to, a
// Gaussian standard deviation in points (CSS `blur()`).
import { useLayoutEffect, useRef, type FC, type ReactNode } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const RADII = [0, 4, 8, 20, 30] as const;
const CELL = 240, STEP = 252, LEFT = 16;
const STRIPES = Array.from({ length: CELL / 2 }, (_, i) => i);
const CHECKER = Array.from({ length: (CELL / 12) * 4 }, (_, i) => i);
const BLOCKS = ["red", "orange", "yellow", "green", "blue", "violet"] as const;
// The rows of the backdrop's radii (the first entry).
const BY_RADIUS = [60, 30, 20, 8, 4, 0] as const;
const ROW_Y = [200, 330, 450, 560, 660, 760];
const SCROLL_ROWS = Array.from({ length: 4 }, (_, i) => i);

//
// Props.
//

interface LabelProps {
  readonly at: [number, number];
  readonly children: ReactNode;
}

interface EdgeProps {
  readonly w: number;
  readonly h: number;
}

interface DetailProps {
  readonly h?: number;
}

//
// Style.
//

const Block = tiwi.view`
  w-10
  h-full

  ${{
    hue: {
      red: "bg-red-500",
      orange: "bg-orange-500",
      yellow: "bg-yellow-400",
      green: "bg-green-500",
      blue: "bg-blue-600",
      violet: "bg-violet-600",
    },
  }}
`;

const LabelText = tiwi.text`
  text-xs
  text-secondary
`;

const EdgeLabel = tiwi.text`
  text-xs
  text-white
`;

const Half = tiwi.view`
  ${{
    tone: {
      black: "bg-black",
      white: "bg-white",
    },
  }}
`;

const DetailBox = tiwi.view`
  bg-white
`;

const Strip = tiwi.view`
  flex
  flex-row
`;

const StripeLine = tiwi.view`
  w-px
  h-12
  bg-black
`;

const StripeGap = tiwi.view`
  w-px
  h-12
`;

const Checker = tiwi.view`
  flex
  flex-row
  flex-wrap
`;

const CheckerCell = tiwi.view`
  size-3

  ${{
    tone: {
      black: "bg-black",
      white: "bg-white",
    },
  }}
`;

const Stack = tiwi.view`
  flex
  flex-col
`;

const DetailText = tiwi.text`
  text-xs
  text-black
`;

const Stage = tiwi.view`
  relative
`;

// White at 10%, over a blur of what is behind (`bblur`, in style), with its corner.
const Frost = tiwi.view`
  bg-white/10

  ${{
    corner: {
      none: "",
      lg: "rounded-lg",
      xl: "rounded-xl",
      xxl: "rounded-2xl",
      r40: "rounded-[40px]",
    },
    $defaultVariants: { corner: "none" },
  }}
`;

const RedBand = tiwi.view`
  bg-red-500
`;

const ClipParent = tiwi.view`
  rounded-[48px]
  overflow-hidden
`;

const Layer = tiwi.view`
  opacity-95
`;

//
// Component.
//

const Label: FC<LabelProps> = props => {
  const { at, children } = props;
  return <LabelText style={{ abs: at }}>{children}</LabelText>;
};

/** Black on the start half, white on the end half: one sharp vertical edge. */
const Edge: FC<EdgeProps> = props => {
  const { w, h } = props;
  return (
    <view style={{ abs: [0, 0], w, h }}>
      <Half $tone="black" style={{ abs: [0, 0], w: w / 2, h }} />
      <Half $tone="white" style={{ abs: [w / 2, 0], w: w / 2, h }} />
    </view>
  );
};

/** Fine detail, 240 pt wide and `h` tall: 1 pt stripes, a 12 pt checker, small text, saturated blocks. */
const Detail: FC<DetailProps> = props => {
  const { h = 200 } = props;
  return (
    <DetailBox style={{ abs: [0, 0], w: CELL, h, clip: true }}>
      <Strip style={{ abs: [0, 0], w: CELL, h: 48 }}>
        {STRIPES.map((i) => <Strip key={i}><StripeLine /><StripeGap /></Strip>)}
      </Strip>
      <Checker style={{ abs: [0, 48], w: CELL, h: 48 }}>
        {CHECKER.map((i) => <CheckerCell key={i} $tone={(Math.floor(i / 20) + i) % 2 ? "black" : "white"} />)}
      </Checker>
      <Stack style={{ abs: [6, 98], w: CELL - 12, h: 44 }}>
        <DetailText>The quick brown fox jumps 0123456789</DetailText>
        <DetailText>over the lazy dog. ABCDEFGHIJKLMNO</DetailText>
      </Stack>
      <Strip style={{ abs: [0, 144], w: CELL, h: h - 144 }}>
        {BLOCKS.map((c) => <Block key={c} $hue={c} />)}
      </Strip>
    </DetailBox>
  );
};

//
// Entries.
//

// ---------------------------------------------------------------- radius: the edge's spread

// One black and white edge down the whole entry, so every column under an element is the same
// colour from top to bottom: what a blur takes from above and below an element changes nothing,
// and each element reaches at least four radii either side of the edge.
export const BackdropRadius = entry("Blur test: backdrop blur by radius", () => (
  <Stage style={{ w: 1280, h: 900 }}>
    <Edge w={1280} h={900} />
    {BY_RADIUS.map((r, i) => {
      const half = Math.max(5 * r, 60);
      return (
        <view key={r}>
          <EdgeLabel style={{ abs: [16, ROW_Y[i] + 30] }}>{r ? `backdrop-blur ${r} pt` : "no blur"}</EdgeLabel>
          {/* No fill: what the element draws is the blur alone. */}
          <view testID={`edge-blur-${r}`} style={{ abs: [640 - half, ROW_Y[i]], w: 2 * half, h: 80, bblur: r }} />
        </view>
      );
    })}
  </Stage>
), { group: "Lab/Blur test", size: [1280, 900] });

// The element's own blur: a black and white panel blurred whole, the edge in its middle.
export const ElementRadius = entry("Blur test: element blur by radius", () => (
  <Stage style={{ w: 1280, h: 560 }}>
    {RADII.map((r, i) => (
      <view key={r}>
        <Label at={[16, 24 + i * 108 + 40]}>{r ? `blur ${r} pt` : "no blur"}</Label>
        <view testID={`self-blur-${r}`} style={{ abs: [320, 24 + i * 108], w: 640, h: 96, blur: r }}><Edge w={640} h={96} /></view>
      </view>
    ))}
  </Stage>
), { group: "Lab/Blur test", size: [1280, 560] });

// ---------------------------------------------------------------- over detail; of the element itself

export const OverDetail = entry("Blur test: over detail, and of the element", () => (
  <Stage style={{ w: 1280, h: 560 }}>
    {RADII.map((r, i) => <Label key={r} at={[LEFT + i * STEP, 4]}>{r ? `backdrop-blur ${r}, white 10%; strip: no blur` : "white 10%, no blur"}</Label>)}
    {RADII.map((r, i) => (
      <view key={r} testID={`detail-${r}`} style={{ abs: [LEFT + i * STEP, 24], w: CELL, h: 200 }}>
        <Detail />
        <Frost testID={`detail-blur-${r}`} $corner="xxl" style={{ abs: [12, 12], w: 176, h: 176, bblur: r }} />
        <Frost testID={`detail-strip-${r}`} $corner="lg" style={{ abs: [196, 12], w: 32, h: 176 }} />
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
  </Stage>
), { group: "Lab/Blur test", size: [1280, 560] });

// ---------------------------------------------------------------- cases

// `scroll`: where the scroller is (points from its top; -1 its end), moved by the knob in the
// frame that draws the change: test/blur-scroll.mjs checks that the bar shows it in that frame.
export const Cases = entry("Blur test: scroller, popup, clip, fractions, nesting", () => {
  const k = useKnobs({ scroll: knob<number>(-1, [-1, 0, 40, 60, 120, 300]) });
  const scroller = useRef<HostNode>(null);
  useLayoutEffect(() => {
    if (!scroller.current) return;
    if (k.scroll >= 0) native.scrollTo(scroller.current, 0, k.scroll);
    else native.show(scroller.current, "end");
  }, [k.scroll]);
  return (
  <Stage style={{ w: 1280, h: 640 }}>
    <Label at={[LEFT, 4]}>bar over a scroller (at its end)</Label>
    <view testID="case-scroll" style={{ abs: [LEFT, 24], w: CELL, h: 280 }}>
      <scroll ref={scroller} testID="case-scroller" initialScroll="end" scrollBar={false} style={{ abs: [0, 0], w: CELL, h: 280 }}>
        <Stack style={{ w: CELL }}>
          {SCROLL_ROWS.map((i) => <Stage key={i} style={{ w: CELL, h: 200 }}><Detail /></Stage>)}
          {/* The scroller's end: a red band then a black and white edge, under the bar when scrolled to the end. */}
          <RedBand style={{ w: CELL, h: 60 }} />
          <Stage style={{ w: CELL, h: 220 }}><Edge w={CELL} h={220} /></Stage>
        </Stack>
      </scroll>
      <Frost testID="case-scroll-bar" style={{ abs: [0, 0], w: CELL, h: 60, bblur: 8 }} />
    </view>

    <Label at={[LEFT + STEP, 4]}>popup in the overlay layer, 30 pt</Label>
    <view testID="case-popup" style={{ abs: [LEFT + STEP, 24], w: CELL, h: 280 }}>
      <Detail h={280} />
      <view testID="case-popup-anchor" style={{ abs: [30, 30], w: 10, h: 10 }} />
      <Frost testID="case-popup-surface" $corner="xl" style={{ w: 180, h: 200, bblur: 30 }}
        overlay={{ anchor: "case-popup-anchor", side: "bottom", align: "start", gap: 0, passive: true }} />
    </view>

    <Label at={[LEFT + 2 * STEP, 4]}>inside a clipped rounded parent</Label>
    <view testID="case-clip" style={{ abs: [LEFT + 2 * STEP, 24], w: CELL, h: 280 }}>
      <ClipParent testID="case-clip-parent" style={{ abs: [20, 20], w: 200, h: 240 }}>
        <view style={{ abs: [-20, -20], w: CELL, h: 280 }}><Detail h={280} /></view>
        <Frost testID="case-clip-blur" style={{ abs: [-20, -20], w: 140, h: 160, bblur: 8 }} />
      </ClipParent>
    </view>

    <Label at={[LEFT + 3 * STEP, 4]}>at fractional positions, 8 pt</Label>
    <view testID="case-frac" style={{ abs: [LEFT + 3 * STEP, 24], w: CELL, h: 280 }}>
      <Detail h={280} />
      <Frost testID="case-frac-blur" style={{ abs: [20.5, 30.25], w: 150.5, h: 100.75, bblur: 8 }} />
      <Frost testID="case-frac-round" $corner="r40" style={{ abs: [30.33, 150.67], w: 180.25, h: 110.5, bblur: 20 }} />
    </view>

    <Label at={[LEFT + 4 * STEP, 4]}>a blurred popup over a blurred bar</Label>
    <view testID="case-nest" style={{ abs: [LEFT + 4 * STEP, 24], w: CELL, h: 280 }}>
      <Detail h={280} />
      <Frost testID="case-nest-bar" style={{ abs: [0, 0], w: CELL, h: 60, bblur: 20 }}>
        <view testID="case-nest-anchor" style={{ abs: [60, 30], w: 10, h: 10 }} />
      </Frost>
      <Frost testID="case-nest-popup" $corner="xl" style={{ w: 160, h: 160, bblur: 30 }}
        overlay={{ anchor: "case-nest-anchor", side: "bottom", align: "start", gap: 0, passive: true }} />
    </view>

    {/* A parent drawn as one layer (opacity below 1): the blur reads what that layer has drawn
        so far, as CSS's backdrop root; here the detail is inside the same parent. */}
    <Label at={[LEFT, 324]}>inside a parent at 95% opacity, 8 pt</Label>
    <Layer testID="case-layer" style={{ abs: [LEFT, 344], w: CELL, h: 280 }}>
      <Detail h={280} />
      <Frost testID="case-layer-blur" style={{ abs: [20, 20], w: 200, h: 120, bblur: 8 }} />
    </Layer>
  </Stage>
  );
}, { group: "Lab/Blur test", size: [1280, 640] });
