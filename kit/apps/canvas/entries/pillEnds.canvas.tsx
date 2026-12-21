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

const PRESETS = [
  { name: "Half circle", smoothing: 0 },
  { name: "Moderate", smoothing: 0.5 },
  { name: "Strong", smoothing: 1 },
] as const;

// Today's end: a superellipse of the half height with this exponent (2^1.1), running the half height.
const TODAY_EXPONENT = 2.14;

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
  items-end
  gap-6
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

const PillEndsPage: FC = () => {
  const k = useKnobs({
    mode: knob<Mode>("linked", MODES.map(m => m.value)),
    smoothing: knob<number>(0.5),
    run: knob<number>(1.5),
    exponent: knob<number>(3),
    zoom: knob<string>("2", ZOOMS.map(z => z.value)),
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
      </Knobs>
      {SIZES.map((s, i) => (
        <Block key={s.name}>
          <Title>{`${s.name}: the new end runs ${(end.run * s.h * 0.5).toFixed(1)} pt along the edge, today's ${(s.h * 0.5).toFixed(0)} pt (exponent ${TODAY_EXPONENT})`}</Title>
          <Caption>1×</Caption>
          <Pills w={s.w} h={s.h} end={end} isZoomed={false} testID={`pe-${i}-1x`} />
          <Caption>{`${zoom}×`}</Caption>
          <Pills w={s.w * zoom} h={s.h * zoom} end={end} isZoomed testID={`pe-${i}-zoom`} />
        </Block>
      ))}
    </Page>
  );
};

//
// Entries.
//

export const PillEnds = entry("Pill ends (compare)", () => <PillEndsPage />, { group: "Foundations/Shapes", size: "content", background: "sunken" });
