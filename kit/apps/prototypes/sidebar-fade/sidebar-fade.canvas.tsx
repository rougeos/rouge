// Sidebar: scroll fade (compare), T149. The owner (2026-12-18): "a scroll-fade effect like we
// have in [the reference app] for a window sidebar". The sidebar's rows fade to transparent toward
// its top and bottom instead of meeting a hard edge: an alpha fade of the rows themselves, so over
// a translucent sidebar what is behind the window shows through the faded part. Beside each, the
// same window as it is today. On the opaque sidebar (the unified layout's chrome tone) and on a
// translucent sidebar material (the desktop example's material A, T127) over a colorful backdrop;
// light and dark follow the canvas's appearance.
//
// The live switches set the fade's sizes for the faded windows (the Sidebar's `scrollFade` prop);
// the entry's knobs set the same (`kit-canvas knobs fade=off length=... min=... reveal=...`).
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import type { ScrollPlace } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";
import {
  archive, clock, cloud, download, fileText, folder, hardDrive, house, image, inbox, send, star, trash,
} from "@rouge-kit/icons";
import {
  CONTINUOUS_CORNER_SPAN, SegmentedControl, Sidebar, TOOLBAR_INSET, WINDOW_CARD_RADIUS, WindowChromeContext, WindowContent, WindowFrame,
  type ScrollFadeSizes, type SidebarBarEnds, type SidebarSection,
} from "@rouge-kit/components";
import { Poster } from "../materials/poster.tsx";
import { chromeMaterial } from "../materials/desktop.ts";

//
// Types.
//

type Length = "12% to 40" | "12% to 24" | "20% to 60" | "40 flat";

//
// Constants.
//

const GROUP = "Components/Sidebar";
const W = 440, H = 400;

const ICONS = [house, clock, fileText, folder, download, inbox, star, send, archive, trash, hardDrive, cloud, image];
const NAMES = ["Favorites", "Projects", "Mailboxes", "Shared", "Locations", "Tags", "Archive"];
// Seven sections of seven rows: about 1,500 points of rows in a list of about 350, so the list
// scrolls well past both ends.
export const FADE_SECTIONS: SidebarSection[] = NAMES.map((title, s) => ({
  id: `s${s}`, title,
  items: Array.from({ length: 7 }, (_, i) => ({ id: `s${s}-r${i}`, label: `${title} ${i + 1}`, icon: ICONS[(s * 7 + i) % ICONS.length]! })),
}));

const LENGTHS: Record<Length, Pick<ScrollFadeSizes, "length" | "share">> = {
  "12% to 40": { length: 40, share: 0.12 },
  "12% to 24": { length: 24, share: 0.12 },
  "20% to 60": { length: 60, share: 0.2 },
  "40 flat": { length: 40, share: 1 },
};

// The scroll bar's ends on the faded sidebar (T298): on the content card's lines, as today, or
// inside its corners, at its radius or where its continuous corner meets the straight side.
const BAR_ENDS: { value: SidebarBarEnds; label: string }[] = [
  { value: "panel", label: "Lines" },
  { value: "panel-1", label: "Lines − 1" },
  { value: "panel-2", label: "Lines − 2" },
  { value: "radius", label: `Radius (${WINDOW_CARD_RADIUS})` },
  { value: "curve", label: `Curve (${WINDOW_CARD_RADIUS * CONTINUOUS_CORNER_SPAN})` },
];

//
// Props.
//

interface WinProps {
  readonly fade: ScrollFadeSizes | false;
  readonly barEnds: SidebarBarEnds;
  readonly topInset: number;
  readonly testID: string;
  readonly title: string;
  readonly at?: ScrollPlace;
}

interface PairProps {
  readonly fade: ScrollFadeSizes | false;
  readonly barEnds: SidebarBarEnds;
  readonly topInset: number;
  readonly id: string;
  readonly at?: ScrollPlace;
}

interface CompareProps {
  /** Where every list starts scrolled to. */
  readonly at?: ScrollPlace;
}

//
// Style.
//

const Note = tiwi.text`
  w-[900px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Caption = tiwi.text`
  text-xs
  font-semibold
  text-secondary
`;

const Line = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
`;

const Label = tiwi.text`
  w-24
  shrink-0
  text-xs
  text-secondary
`;

const Body = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  min-h-0
`;

// The pane: 4 points of room above the sidebar today; a faded sidebar takes that room inside its
// list (a content inset), so its pane has none and the list starts on the panel's top (T167).
const SidePane = tiwi.view`
  flex
  flex-col
  w-[200px]
  shrink-0
  h-full

  ${{
    fade: {
      off: "pt-1",
      on: "",
    },
  }}
`;

const Placeholder = tiwi.text`
  m-4
  text-xs
  text-tertiary
  whitespace-normal
`;

const PairRow = tiwi.view`
  flex
  flex-row
  gap-6
`;

const Stack = tiwi.view`
  flex
  flex-col
  gap-1.5
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-4
`;

const Controls = tiwi.view`
  flex
  flex-row
  gap-8
`;

const Backdrop = tiwi.view`
  relative
  p-6
  rounded-xl
  overflow-hidden
`;

//
// Component.
//

const Win: FC<WinProps> = props => {
  const { fade, barEnds, topInset, testID, title, at } = props;
  return (
    <WindowFrame title={title} layout="unified" width={W} height={H} testID={testID}>
      <Body role="none">
        <SidePane role="none" $fade={fade ? "on" : "off"}>
          <Sidebar label={title} sections={FADE_SECTIONS} defaultSelected="s2-r3" scrollFade={fade} barEnds={barEnds} topInset={topInset} initialScroll={at} testID={`${testID}-sidebar`} />
        </SidePane>
        <WindowContent testID={`${testID}-content`}><Placeholder>{fade ? "Scroll fade" : "Today"}</Placeholder></WindowContent>
      </Body>
    </WindowFrame>
  );
};

const Pair: FC<PairProps> = props => {
  const { fade, barEnds, topInset, id, at } = props;
  return (
    <PairRow>
      <Stack><Caption>Today</Caption><Win fade={false} barEnds={barEnds} topInset={topInset} testID={`${id}-today`} title="Today" at={at} /></Stack>
      <Stack><Caption>Scroll fade</Caption><Win fade={fade} barEnds={barEnds} topInset={topInset} testID={`${id}-fade`} title="Scroll fade" at={at} /></Stack>
    </PairRow>
  );
};

// The page, with every list starting at `at`: the three entries below show the fade at the top,
// in the middle and at the end without scrolling by hand (an off-screen render shows them too).
const Compare: FC<CompareProps> = props => {
  const { at } = props;
  const k = useKnobs({
    fade: knob<"on" | "off">("on", ["on", "off"]),
    length: knob<Length>("12% to 40", ["12% to 40", "12% to 24", "20% to 60", "40 flat"]),
    min: knob<number>(4, [0, 2, 4, 8]),
    reveal: knob<number>(96, [48, 96, 160]),
    bar: knob<SidebarBarEnds>("panel-2", ["panel", "panel-1", "panel-2", "radius", "curve"]),
    top: knob<number>(0, [4, 0, -4]),
  });
  const fade: ScrollFadeSizes | false = k.fade === "on" ? { ...LENGTHS[k.length], min: k.min, reveal: k.reveal } : false;
  return (
    <Page>
      <Controls>
        <Stack>
          <Line><Label>Fade</Label><SegmentedControl options={[{ value: "on", label: "On" }, { value: "off", label: "Off" }]} value={k.fade} onChange={(v) => setKnobs({ fade: v })} label="Fade" size="small" testID="sf-on" /></Line>
          <Line><Label>Full length</Label><SegmentedControl options={(Object.keys(LENGTHS) as Length[]).map((v) => ({ value: v, label: v }))} value={k.length} onChange={(v) => setKnobs({ length: v })} label="Full length" size="small" testID="sf-length" /></Line>
        </Stack>
        <Stack>
          <Line><Label>At rest</Label><SegmentedControl options={[0, 2, 4, 8].map((v) => ({ value: `${v}`, label: `${v}` }))} value={`${k.min}`} onChange={(v) => setKnobs({ min: Number(v) })} label="At rest" size="small" testID="sf-min" /></Line>
          <Line><Label>Grows over</Label><SegmentedControl options={[48, 96, 160].map((v) => ({ value: `${v}`, label: `${v}` }))} value={`${k.reveal}`} onChange={(v) => setKnobs({ reveal: Number(v) })} label="Grows over" size="small" testID="sf-reveal" /></Line>
          <Line><Label>Above Favorites</Label><SegmentedControl options={[{ value: "4", label: "Today (4)" }, { value: "0", label: "0" }, { value: "-4", label: "−4" }]} value={`${k.top}`} onChange={(v) => setKnobs({ top: Number(v) })} label="Above Favorites" size="small" testID="sf-top" /></Line>
          <Line><Label>Scroll bar ends</Label><SegmentedControl options={BAR_ENDS} value={k.bar} onChange={(v) => setKnobs({ bar: v })} label="Scroll bar ends" size="small" testID="sf-bar" /></Line>
        </Stack>
      </Controls>
      <Note>The reference app's numbers, the defaults: at each end the full fade is 12% of the list's height, at most 40 pt; resting at an end, the fade there is 4 pt (the first row is not visibly faded); scrolled away from it, the fade grows to full over the first 96 pt, on an ease-in-out curve of the offset, and the far end shrinks back to 4 pt over its last 96 pt. It follows the scroll frame for frame and never moves on its own. The rows themselves fade to transparent (an alpha mask, not a color laid over them): on the translucent sidebar, the backdrop shows through the faded rows. The scroll bar is not faded. A row the keyboard moves to stops clear of the full fade. Cost, measured on the software painter: nothing while still (no frame is drawn); while scrolling, about 0.2 ms more processor time per frame at scale 1 (1.74 against 1.55 ms) and about 1 ms more at scale 2 (2.38 against 1.40 ms), beside the same list without the fade. On the GPU the ramp is a few instructions per pixel in the clip the shader already runs, with no extra layer or pass.</Note>
      <Note>{`Scroll bar ends (T298), on the faded sidebar only: Lines: the thumb's top on the content card's top line and its bottom on the card's bottom line (today). Lines − 1 and Lines − 2: each end 1 or 2 pt inside those lines. Radius: each end ${WINDOW_CARD_RADIUS} pt further in, the card's corner radius (rounded-window-card: the window's ${WINDOW_CARD_RADIUS + TOOLBAR_INSET} pt radius less the ${TOOLBAR_INSET} pt toolbar inset), so the bar ends ${WINDOW_CARD_RADIUS} pt below the card's top and ${WINDOW_CARD_RADIUS + TOOLBAR_INSET} pt above the window's bottom. Curve: ${WINDOW_CARD_RADIUS * CONTINUOUS_CORNER_SPAN} pt in, where the card's continuous corner (${CONTINUOUS_CORNER_SPAN} radii long) meets its straight side: ${WINDOW_CARD_RADIUS * CONTINUOUS_CORNER_SPAN + TOOLBAR_INSET} pt above the window's bottom. One window radius applies (every window has the same), so these are the only values. Without the card (the divided layout) there are no corners beside the bar and its ends stay at 0. The window without the fade keeps its own ends. Above Favorites (T298): the faded list's content inset above its first row, the section title's 28 pt row (its text at the row's bottom): 4 pt today.`}</Note>
      <Caption>Opaque sidebar</Caption>
      <Pair fade={fade} barEnds={k.bar} topInset={k.top} id="sf-opaque" at={at} />
      <Caption>Translucent sidebar over a backdrop</Caption>
      <Backdrop style={{ w: 2 * W + 24 + 48, h: H + 48 + 24 }}>
        <Poster w={2 * W + 24 + 48} h={H + 48 + 24} seed={3} label="Scroll fade" />
        <WindowChromeContext.Provider value={{ material: chromeMaterial("a") }}>
          <Pair fade={fade} barEnds={k.bar} topInset={k.top} id="sf-material" at={at} />
        </WindowChromeContext.Provider>
      </Backdrop>
    </Page>
  );
};

const SIZE: [number, number] = [2 * W + 24 + 96, 2 * H + 520];
export const SidebarScrollFade = entry("Sidebar: scroll fade (compare)", () => <Compare />, { group: GROUP, size: SIZE });
export const SidebarScrollFadeMiddle = entry("Sidebar: scroll fade, scrolled to the middle", () => <Compare at={{ row: "s3-r0" }} />, { group: GROUP, size: SIZE });
export const SidebarScrollFadeEnd = entry("Sidebar: scroll fade, scrolled to the end", () => <Compare at="end" />, { group: GROUP, size: SIZE });
