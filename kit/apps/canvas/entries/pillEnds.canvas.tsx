// A pill's end, today's beside a longer, smoother one (T347; the owner, 2026-12-21, in the system
// overlays round: "I'm not fully satisfied with the shape of the pill though, the rounded corners
// are still too sharp (nor enough curvature continuity), and they could be a little more
// elongated."). The new end is the style value `cornerSmoothing` (not final): each end runs `run`
// times half the pill's height along its long edge and leaves the edge with exponent `exponent`;
// one smoothing s gives run 1 + s and exponent 2 + 2s. The knobs set it live, linked by s or
// apart; the pills are the overlay's (232 by 44 pt) and the now-playing item's in the bar (28 pt
// high, about 200 wide).
import { type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, SegmentedControl, Slider } from "@rouge-kit/components";

//
// Types.
//

type Mode = (typeof MODES)[number]["value"];

type Other = (typeof OTHERS)[number];

interface End {
  readonly run: number;
  readonly exponent: number;
}

//
// Constants.
//

const SIZES = [
  { name: "The overlay's pill, 232 × 44 pt", w: 232, h: 44 },
  { name: "The now-playing item's pill in the bar, 200 × 28 pt", w: 200, h: 28 },
] as const;

const MODES = [
  { value: "linked", label: "Linked by smoothing" },
  { value: "apart", label: "Length and exponent apart" },
] as const;

const ZOOMS = [
  { value: "2", label: "2×" },
  { value: "4", label: "4×" },
] as const;

const SHOWS = [
  { value: "all", label: "All" },
  { value: "bar", label: "The bar's pills" },
  { value: "others", label: "Other pills" },
] as const;

const SHORTS = [
  { value: "eased", label: "Eased to a circle" },
  { value: "given", label: "As given" },
] as const;

const PRESETS = [
  { name: "Half circle", smoothing: 0 },
  { name: "Moderate", smoothing: 0.5 },
  { name: "Strong", smoothing: 1 },
] as const;

// Today's end: a superellipse of the half height with this exponent (2^1.1), running the half height.
const TODAY_EXPONENT = 2.14;

// The library's other pill-shaped things, at their real sizes (packages/components/src). None of
// them takes a style from its caller where its shape is drawn, so each is a stand-in: the same
// size, fill and content, drawn here. The thumb's shadow is left out: the round's patch does not
// reach a blurred shadow yet, so it would keep today's end.
const OTHERS = [
  { kind: "button", name: "Button, pill, regular", w: 76, h: 24, label: "Continue" },
  { kind: "button", name: "Button, pill, large", w: 88, h: 28, label: "Continue" },
  { kind: "track", name: "Switch's track, off and on", w: 38, h: 20, label: "" },
  { kind: "thumb", name: "Switch's thumb", w: 22, h: 16, label: "" },
  { kind: "slider", name: "Slider's track", w: 160, h: 4, label: "" },
  { kind: "badge", name: "List badge, one digit", w: 16, h: 16, label: "3" },
  { kind: "badge", name: "List badge, three digits", w: 28, h: 16, label: "128" },
  { kind: "plain", name: "A short pill, under three times its height", w: 40, h: 16, label: "" },
] as const;

// The outlines of the other pills are drawn at this zoom, to see the small ones.
const OTHERS_ZOOM = 4;

//
// Props.
//

interface PillsProps {
  readonly w: number;
  readonly h: number;
  readonly end: End;
  // Zoomed: the new pill and both outlines only (today's is in the outlines), to fit the stage.
  readonly isZoomed: boolean;
  readonly testID: string;
}

interface StandInProps {
  readonly item: Other;
  // The new end, or today's when absent.
  readonly smoothing?: readonly number[];
  readonly isOn: boolean;
  readonly testID: string;
}

interface OtherRowProps {
  readonly item: Other;
  readonly end: End;
  // Short pills eased to a circle, or given the end as set.
  readonly isEased: boolean;
  readonly testID: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
  p-2
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[880px]
`;

const Knobs = tiwi(Row)`
  flex-wrap
  items-end
  gap-6
  w-[1240px]
`;

const Knob = tiwi(Column)`
  gap-1
`;

const SliderKnob = tiwi(Column)`
  gap-1
  w-[200px]
`;

const Caption = tiwi.text`
  text-xs
  text-tertiary
`;

const Presets = tiwi(Row)`
  gap-2
`;

const Block = tiwi(Column)`
  gap-3
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Cells = tiwi(Row)`
  flex-wrap
  items-start
  gap-8
  w-[1240px]
`;

const Cell = tiwi(Column)`
  gap-2
`;

// What a pill sits on: the stage's own surface, so a black pill shows in both appearances.
const Backdrop = tiwi(Column)`
  items-center
  justify-center
  p-4
  rounded-lg
  bg-surface-1
`;

const Pill = tiwi.view`
  rounded-full
  corner-continuous
  bg-black
`;

const Outline = tiwi.view`
  absolute
  top-0
  left-0
  rounded-full
  corner-continuous
  border

  ${{
    tone: {
      today: `border-line-3`,
      new: `border-blue-500`,
    },
  }}
`;

const Overlay = tiwi.view`
  relative
`;

const OtherCells = tiwi(Row)`
  items-start
  gap-8
`;

// The stand-ins: the components' own fills and sizes (button.tsx, switch.tsx, slider.tsx, list.tsx).
const ButtonShape = tiwi(Row)`
  items-center
  justify-center
  rounded-full
  corner-continuous
  bg-fill-2
`;

const ButtonLabel = tiwi.text`
  text-primary

  ${{
    size: {
      regular: `text-[13px]`,
      large: `text-[14px]`,
    },
  }}
`;

const TrackShape = tiwi.view`
  relative
  rounded-full
  corner-continuous

  ${{
    state: {
      off: `bg-fill-4`,
      on: `bg-accent`,
    },
  }}
`;

const ThumbShape = tiwi.view`
  absolute
  rounded-full
  corner-continuous
  bg-knob
`;

const SliderShape = tiwi.view`
  rounded-full
  corner-continuous
  bg-fill-3
`;

const BadgeShape = tiwi(Row)`
  items-center
  justify-center
  rounded-full
  corner-continuous
  bg-accent
`;

const BadgeLabel = tiwi.text`
  text-on-accent
  font-semibold
  text-[11px]
  leading-[14px]
`;

const Switches = tiwi(Row)`
  gap-2
`;

//
// Component.
//

// One size at one zoom: today's end, the new one, and both outlines over each other.
const Pills: FC<PillsProps> = props => {
  const { w, h, end, isZoomed, testID } = props;
  const smoothing = [end.run, end.exponent];

  return (
    <Cells>
      {!isZoomed && (
        <Cell>
          <Caption>Today</Caption>
          <Backdrop>
            <Pill role="none" testID={`${testID}-today`} style={{ w, h }} />
          </Backdrop>
        </Cell>
      )}
      <Cell>
        <Caption>New</Caption>
        <Backdrop>
          <Pill role="none" testID={`${testID}-new`} style={{ w, h, cornerSmoothing: smoothing }} />
        </Backdrop>
      </Cell>
      <Cell>
        <Caption>Outlines: today grey, new blue</Caption>
        <Backdrop>
          <Overlay role="none" style={{ w, h }}>
            <Outline role="none" $tone="today" testID={`${testID}-outline-today`} style={{ w, h }} />
            <Outline role="none" $tone="new" testID={`${testID}-outline-new`} style={{ w, h, cornerSmoothing: smoothing }} />
          </Overlay>
        </Backdrop>
      </Cell>
    </Cells>
  );
};

// One of the other pills, with today's end or the new one.
const StandIn: FC<StandInProps> = props => {
  const { item, smoothing, isOn, testID } = props;
  const { w, h } = item;
  const style = smoothing ? { w, h, cornerSmoothing: smoothing } : { w, h };

  switch (item.kind) {
    case "button":
      return (
        <ButtonShape role="none" testID={testID} style={style}>
          <ButtonLabel $size={h === 24 ? "regular" : "large"}>{item.label}</ButtonLabel>
        </ButtonShape>
      );
    case "track":
      return (
        <TrackShape role="none" $state={isOn ? "on" : "off"} testID={testID} style={style}>
          <ThumbShape role="none" style={smoothing ? { abs: [isOn ? 14 : 2, 2], w: 22, h: 16, cornerSmoothing: smoothing } : { abs: [isOn ? 14 : 2, 2], w: 22, h: 16 }} />
        </TrackShape>
      );
    case "thumb":
      return (
        <TrackShape role="none" $state="off" style={{ w: 38, h: 20 }}>
          <ThumbShape role="none" testID={testID} style={{ abs: [2, 2], ...style }} />
        </TrackShape>
      );
    case "slider":
      return <SliderShape role="none" testID={testID} style={style} />;
    case "badge":
      return (
        <BadgeShape role="none" testID={testID} style={style}>
          <BadgeLabel>{item.label}</BadgeLabel>
        </BadgeShape>
      );
    case "plain":
      return <Pill role="none" testID={testID} style={style} />;
  }
};

// One of the other pills: today's end and the new one at their size, both outlines over each other
// at four times, and what the new end does on it.
const OtherRow: FC<OtherRowProps> = props => {
  const { item, end, isEased, testID } = props;
  // Eased: the smoothing is held by the shape's own proportion, s at most (long side / short
  // side - 1), the length and the exponent brought down together; a square keeps a true circle.
  // Done here for the round's stand-ins only (the backend does not know an element's size).
  const room = item.w / item.h - 1;
  const isHeld = isEased && end.run - 1 > room;
  const given = isHeld ? { run: 1 + room, exponent: 2 + ((end.exponent - 2) * room) / (end.run - 1) } : end;
  const smoothing = [given.run, given.exponent];
  const run = (end.run * item.h) / 2;
  const half = item.w / 2;
  const isClamped = run >= half;
  const straight = Math.max(0, item.w - 2 * run);
  const zw = item.w * OTHERS_ZOOM;
  const zh = item.h * OTHERS_ZOOM;
  const reading = isHeld
    ? item.w === item.h
      ? `as wide as high: eased to a true circle (length 1, exponent 2)`
      : `eased to length ${given.run.toFixed(2)} and exponent ${given.exponent.toFixed(2)}: the ends meet at the middle, no straight edge`
    : item.w === item.h
      ? `as wide as high: the end is held to half the width, so the circle becomes a rounded square, longer across than down (exponent ${end.exponent.toFixed(1)} across, 2 down)`
      : isClamped
        ? `the end would run ${run.toFixed(1)} pt, more than half the width (${half} pt): held to ${half} pt, the two ends meet and no straight edge is left`
        : `each end runs ${run.toFixed(1)} pt (today ${(item.h / 2).toFixed(0)}), leaving ${straight.toFixed(1)} pt of straight edge of ${item.w}`;

  return (
    <Block>
      <Title>{`${item.name}, ${item.w} × ${item.h} pt: ${reading}`}</Title>
      <OtherCells>
        <Cell>
          <Caption>Today</Caption>
          <Backdrop>
            {item.kind === "track" ? (
              <Switches>
                <StandIn item={item} isOn={false} testID={`${testID}-today`} />
                <StandIn item={item} isOn testID={`${testID}-today-on`} />
              </Switches>
            ) : <StandIn item={item} isOn={false} testID={`${testID}-today`} />}
          </Backdrop>
        </Cell>
        <Cell>
          <Caption>New</Caption>
          <Backdrop>
            {item.kind === "track" ? (
              <Switches>
                <StandIn item={item} smoothing={smoothing} isOn={false} testID={`${testID}-new`} />
                <StandIn item={item} smoothing={smoothing} isOn testID={`${testID}-new-on`} />
              </Switches>
            ) : <StandIn item={item} smoothing={smoothing} isOn={false} testID={`${testID}-new`} />}
          </Backdrop>
        </Cell>
        <Cell>
          <Caption>{`Outlines at ${OTHERS_ZOOM}×: today grey, new blue`}</Caption>
          <Backdrop>
            <Overlay role="none" style={{ w: zw, h: zh }}>
              <Outline role="none" $tone="today" testID={`${testID}-outline-today`} style={{ w: zw, h: zh }} />
              <Outline role="none" $tone="new" testID={`${testID}-outline-new`} style={{ w: zw, h: zh, cornerSmoothing: smoothing }} />
            </Overlay>
          </Backdrop>
        </Cell>
      </OtherCells>
    </Block>
  );
};

const PillEndsPage: FC = () => {
  const k = useKnobs({
    mode: knob<Mode>("linked", MODES.map(m => m.value)),
    // The owner's value for the bar's black pills (2026-12-22): smoothing 0.25.
    smoothing: knob<number>(0.25),
    run: knob<number>(1.25),
    exponent: knob<number>(2.5),
    zoom: knob<string>("2", ZOOMS.map(z => z.value)),
    show: knob<string>("all", SHOWS.map(s => s.value)),
    short: knob<string>("eased", SHORTS.map(s => s.value)),
  });
  const isLinked = k.mode === "linked";
  const end: End = isLinked ? { run: 1 + k.smoothing, exponent: 2 + 2 * k.smoothing } : { run: k.run, exponent: k.exponent };
  const zoom = Number(k.zoom);

  return (
    <Page>
      <Note>{`What to look at: where each end leaves the straight edges. Today's end runs half the pill's height along the edge (22 pt on the overlay's pill) and bends almost at once, nearly a half circle. The new one runs further along the edge and starts to bend gently, its curvature growing from nothing; its tip keeps the half circle's roundness. Linked, one smoothing sets both (the end runs 1 + s times the half height, with exponent 2 + 2s); apart, the length and the exponent move on their own. The outlines show the two curves over each other.`}</Note>
      <Knobs>
        <Knob>
          <Caption>Presets</Caption>
          <Presets>
            {PRESETS.map(p => (
              <Button key={p.name} size="small" testID={`pe-preset-${p.smoothing}`} onPress={() => setKnobs({ mode: "linked", smoothing: p.smoothing, run: 1 + p.smoothing, exponent: 2 + 2 * p.smoothing })}>{p.name}</Button>
            ))}
          </Presets>
        </Knob>
        <Knob>
          <Caption>Controls</Caption>
          <SegmentedControl label="Controls" options={[...MODES]} value={k.mode} size="small" testID="pe-mode" onChange={v => setKnobs({ mode: v, run: end.run, exponent: end.exponent })} />
        </Knob>
        <SliderKnob>
          <Caption>{`Smoothing: ${k.smoothing.toFixed(2)}`}</Caption>
          <Slider label="Smoothing" value={k.smoothing} min={0} max={1.5} step={0.05} size="small" isDisabled={!isLinked} testID="pe-smoothing" onChange={v => setKnobs({ smoothing: v })} />
        </SliderKnob>
        <SliderKnob>
          <Caption>{`Length: ${end.run.toFixed(2)} × the half height`}</Caption>
          <Slider label="Length" value={end.run} min={1} max={3} step={0.05} size="small" isDisabled={isLinked} testID="pe-run" onChange={v => setKnobs({ run: v })} />
        </SliderKnob>
        <SliderKnob>
          <Caption>{`Exponent at the edge: ${end.exponent.toFixed(2)}`}</Caption>
          <Slider label="Exponent" value={end.exponent} min={2} max={6} step={0.1} size="small" isDisabled={isLinked} testID="pe-exponent" onChange={v => setKnobs({ exponent: v })} />
        </SliderKnob>
        <Knob>
          <Caption>Zoom of the second row</Caption>
          <SegmentedControl label="Zoom" options={[...ZOOMS]} value={k.zoom} size="small" testID="pe-zoom" onChange={v => setKnobs({ zoom: v })} />
        </Knob>
        <Knob>
          <Caption>Show</Caption>
          <SegmentedControl label="Show" options={[...SHOWS]} value={k.show} size="small" testID="pe-show" onChange={v => setKnobs({ show: v })} />
        </Knob>
        <Knob>
          <Caption>Short pills</Caption>
          <SegmentedControl label="Short pills" options={[...SHORTS]} value={k.short} size="small" testID="pe-short" onChange={v => setKnobs({ short: v })} />
        </Knob>
      </Knobs>
      {k.show !== "others" && SIZES.map((s, i) => (
        <Block key={s.name}>
          <Title>{`${s.name}: the new end runs ${(end.run * s.h * 0.5).toFixed(1)} pt along the edge, today's ${(s.h * 0.5).toFixed(0)} pt (exponent ${TODAY_EXPONENT})`}</Title>
          <Caption>1×</Caption>
          <Pills w={s.w} h={s.h} end={end} isZoomed={false} testID={`pe-${i}-1x`} />
          <Caption>{`${zoom}×`}</Caption>
          <Pills w={s.w * zoom} h={s.h * zoom} end={end} isZoomed testID={`pe-${i}-zoom`} />
        </Block>
      ))}
      {k.show !== "bar" && <Title>Other pills with this end</Title>}
      {k.show !== "bar" && <Note>{`The library's other pill-shaped things, at their real sizes, with today's end and the new one, driven by the same controls. Each is a stand-in drawn here with the component's own size, fill and label (none of them yet takes the end from outside); the thumb is shown without its shadow. Short pills, as given: on a pill shorter than 1 + s times its height the end is held to half the width, the two ends meet, and the shape becomes an oval with flatter sides (the thumb from a smoothing of about 0.4, the three-digit badge from 0.75, the track from 0.9), and the one-digit badge, as wide as high, becomes a rounded square. Eased to a circle: each shape's smoothing is held to its own long side over its short side, less one, so the one-digit badge stays a true circle, the thumb and the three-digit badge get a gentler end, and a pill twice as long as high or longer gets the full value. The search field and the segmented control are not pills today (their corners are 9 pt on 24), so they are not here.`}</Note>}
      {k.show !== "bar" && OTHERS.map((o, i) => <OtherRow key={o.name} item={o} end={end} isEased={k.short === "eased"} testID={`pe-other-${i}`} />)}
    </Page>
  );
};

//
// Entries.
//

export const PillEnds = entry("Pill ends (compare)", () => <PillEndsPage />, { group: "Foundations/Shapes", size: "content", background: "sunken" });
