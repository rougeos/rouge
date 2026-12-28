// A pill's end, today's beside the bar's (T347). The owner, 2026-12-21, in the system overlays
// round: "I'm not fully satisfied with the shape of the pill though, the rounded corners are still
// too sharp (nor enough curvature continuity), and they could be a little more elongated." And on
// 2026-12-22, settling the round: "Let's go with 0.25 for the bigger black pills. Let's keep what
// we had before for the rest." So the bar's black pills take `corner-smoothing-bar-pill` (each end
// runs 1.25 times the half height along the edge, with exponent 2.5 there), and every other pill
// keeps `rounded-full` as it was. The pills are the overlay's (232 by 44 pt) and the now-playing
// item's in the bar (200 by 28 pt), at their size and at twice it.
import { type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";

//
// Constants.
//

const SIZES = [
  { name: "The overlay's pill, 232 × 44 pt", w: 232, h: 44 },
  { name: "The now-playing item's pill in the bar, 200 × 28 pt", w: 200, h: 28 },
] as const;

const ZOOM = 2;

//
// Props.
//

interface PillsProps {
  readonly w: number;
  readonly h: number;
  // Zoomed: the bar's pill and both outlines only (today's is in the outlines), to fit the stage.
  // The pills keep their ids in the frame's tree (no role), for test/pill-ends.mjs.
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

const Block = tiwi(Column)`
  gap-3
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Cells = tiwi(Row)`
  items-start
  gap-8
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

const TodayPill = tiwi.view`
  rounded-full
  corner-continuous
  bg-black
`;

const BarPill = tiwi(TodayPill)`
  corner-smoothing-bar-pill
`;

const Overlay = tiwi.view`
  relative
`;

const TodayOutline = tiwi.view`
  absolute
  top-0
  left-0
  rounded-full
  corner-continuous
  border
  border-line-3
`;

const BarOutline = tiwi(TodayOutline)`
  border-blue-500
  corner-smoothing-bar-pill
`;

//
// Component.
//

// One size at one zoom: today's end, the bar's, and both outlines over each other.
const Pills: FC<PillsProps> = props => {
  const { w, h, isZoomed, testID } = props;

  return (
    <Cells>
      {!isZoomed && (
        <Cell>
          <Caption>Today (rounded-full)</Caption>
          <Backdrop>
            <TodayPill testID={`${testID}-today`} style={{ w, h }} />
          </Backdrop>
        </Cell>
      )}
      <Cell>
        <Caption>The bar's (corner-smoothing-bar-pill)</Caption>
        <Backdrop>
          <BarPill testID={`${testID}-bar`} style={{ w, h }} />
        </Backdrop>
      </Cell>
      <Cell>
        <Caption>Outlines: today grey, the bar's blue</Caption>
        <Backdrop>
          <Overlay role="none" style={{ w, h }}>
            <TodayOutline role="none" testID={`${testID}-outline-today`} style={{ w, h }} />
            <BarOutline role="none" testID={`${testID}-outline-bar`} style={{ w, h }} />
          </Overlay>
        </Backdrop>
      </Cell>
    </Cells>
  );
};

const PillEndsPage: FC = () => (
  <Page>
    <Note>{`What to look at: where each end leaves the straight edges. Today's end runs half the pill's height along the edge and bends almost at once, nearly a half circle. The bar's runs 1.25 times as far and starts to bend gently, its curvature growing from nothing; its tip keeps the half circle's roundness. Only the bar's black pills take it; every other pill keeps today's end.`}</Note>
    {SIZES.map((s, i) => (
      <Block key={s.name}>
        <Title>{`${s.name}: the bar's end runs ${(1.25 * s.h * 0.5).toFixed(1)} pt along the edge, today's ${(s.h * 0.5).toFixed(0)} pt`}</Title>
        <Caption>1×</Caption>
        <Pills w={s.w} h={s.h} isZoomed={false} testID={`pe-${i}-1x`} />
        <Caption>{`${ZOOM}×`}</Caption>
        <Pills w={s.w * ZOOM} h={s.h * ZOOM} isZoomed testID={`pe-${i}-zoom`} />
      </Block>
    ))}
  </Page>
);

//
// Entries.
//

export const PillEnds = entry("Pill ends (compare)", () => <PillEndsPage />, { group: "Foundations/Shapes", size: "content", background: "sunken" });
