// Window edge: an app window over another (compare), T622. The owner, on a laptop in light mode:
// "On the window with a title bar, the shadow does its job and it properly stands out from the
// window behind it. With the other window, that's not the case, and the two windows almost blend
// with one another at the top." An app window that draws its own header has no edge: its frame's
// hairline is off (windowFrame.tsx), the light window shadow has no outline (theme.css, dark's is
// black at 90%), and the shadow falls 18 pt down, so above the top edge it is a few levels of
// gray. A window with the compositor's title bar gets a hairline from the bar (barPiece.tsx).
//
// Today beside three candidates, in light and in dark (edgeScene.tsx, edgeWindow.tsx). Nothing
// outside this entry changes until the owner chooses. Knobs (the controls on the page set the
// same ones): outlineAlpha and outlineWidth (A), haloAlpha and haloBlur (C).
//
// The starting values, read off the snapshots at scale 1 and 2 (light): A at 1 pt and 10%, where
// the line first reads at both scales without looking drawn (14% and up reads as a border; 0.5 pt
// is half as dark at scale 1, a fraction of a pixel); C at 20% and 3 pt, where it first separates
// the two grays (12% is barely there).
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { t, Tr } from "@rouge-kit/intl";
import { Column, Row, SegmentedControl, Slider } from "@rouge-kit/components";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";
import { EdgeScene } from "./edgeScene.tsx";
import type { ShadowLayer } from "./edgeWindow.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Windows";

const OUTLINE_WIDTHS = [{ value: "0.5", label: t`0.5 pt` }, { value: "1", label: t`1 pt` }];

/** Black at `alpha`, as a shadow layer's color. */
const black = (alpha: number): string => `#000000${Math.round(alpha * 255).toString(16).padStart(2, "0")}`;

//
// Style.
//

// The four candidates two by two, each its name and its controls over its scene (920 pt wide, 16
// apart), so that the whole entry fits a snapshot's 1940 by 1100.
const Page = tiwi(Column)`
  w-[1856px]
  gap-5
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const Block = tiwi(Column)`
  gap-2
`;

const BlockHead = tiwi(Row)`
  items-center
  gap-6
  h-6
`;

const Head = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Control = tiwi(Row)`
  items-center
  gap-2
`;

const ControlName = tiwi.text`
  text-xs
  text-secondary
`;

const ControlSlider = tiwi.view`
  w-[160px]
`;

const ControlValue = tiwi.text`
  text-xs
  text-primary
  tabular-nums
  w-10
`;

const Line = tiwi(Row)`
  gap-4
`;

//
// Component.
//

const WindowEdgeCompare: FC = () => {
  const k = useKnobs({
    outlineAlpha: 0.1,
    outlineWidth: knob<"0.5" | "1">("1", ["0.5", "1"]),
    haloAlpha: 0.2,
    haloBlur: 3,
  });
  const outlinePercent = Math.round(k.outlineAlpha * 100);
  const haloPercent = Math.round(k.haloAlpha * 100);
  const haloBlur = k.haloBlur;
  // A and C change light only (edgeWindow.tsx): dark already has its outline (black at 90%).
  const outline: ShadowLayer = [0, 0, 0, Number(k.outlineWidth), black(k.outlineAlpha)];
  const halo: ShadowLayer = [0, 0, k.haloBlur, 0, black(k.haloAlpha)];

  return (
    <Page>
      <Note>
        <Tr>Three app windows that draw their own header (no title bar from the compositor), the active one in front: its top edge runs over the window behind (its sidebar, then its content), the wallpaper, and the header of a second window. Today, then three candidates for every window's edge. Light and dark follow the canvas's appearance.</Tr>
      </Note>
      <Note>
        <Tr>A window with the compositor's title bar already has a hairline along its top and sides: with A or C it gets the new layer outside that hairline as well (one line inside, a soft one outside, not two lines on top of each other); with B nothing changes for it, since B is that same hairline. In dark, A and C change nothing (dark already has a black outline at 90%); B adds the frame's light rim inside the edge, as a drawn frame has in dark.</Tr>
      </Note>
      <Line>
        <Block>
          <BlockHead><Head><Tr>Today</Tr></Head></BlockHead>
          <EdgeScene extraShadow={undefined} testID="we-today" />
        </Block>
        <Block>
          <BlockHead>
            <Head><Tr>A: an outline in the light shadow</Tr></Head>
            <Control>
              <ControlName><Tr>Opacity</Tr></ControlName>
              <ControlSlider>
                <Slider label={t`Outline opacity`} value={k.outlineAlpha} min={0} max={0.3} step={0.01} size="small" testID="we-outline-alpha" onChange={v => setKnobs({ outlineAlpha: v })} />
              </ControlSlider>
              <ControlValue><Tr>{outlinePercent}%</Tr></ControlValue>
            </Control>
            <Control>
              <ControlName><Tr>Width</Tr></ControlName>
              <SegmentedControl label={t`Outline width`} options={OUTLINE_WIDTHS} value={k.outlineWidth} size="small" testID="we-outline-width" onChange={v => setKnobs({ outlineWidth: v })} />
            </Control>
          </BlockHead>
          <EdgeScene extraShadow={outline} testID="we-outline" />
        </Block>
      </Line>
      <Line>
        <Block>
          <BlockHead><Head><Tr>B: the frame's own hairline</Tr></Head></BlockHead>
          <EdgeScene extraShadow={undefined} hasRing testID="we-ring" />
        </Block>
        <Block>
          <BlockHead>
            <Head><Tr>C: a second, tight shadow all round</Tr></Head>
            <Control>
              <ControlName><Tr>Opacity</Tr></ControlName>
              <ControlSlider>
                <Slider label={t`Tight shadow opacity`} value={k.haloAlpha} min={0} max={0.3} step={0.01} size="small" testID="we-halo-alpha" onChange={v => setKnobs({ haloAlpha: v })} />
              </ControlSlider>
              <ControlValue><Tr>{haloPercent}%</Tr></ControlValue>
            </Control>
            <Control>
              <ControlName><Tr>Blur</Tr></ControlName>
              <ControlSlider>
                <Slider label={t`Tight shadow blur`} value={k.haloBlur} min={1} max={8} step={0.5} size="small" testID="we-halo-blur" onChange={v => setKnobs({ haloBlur: v })} />
              </ControlSlider>
              <ControlValue><Tr>{haloBlur} pt</Tr></ControlValue>
            </Control>
          </BlockHead>
          <EdgeScene extraShadow={halo} testID="we-halo" />
        </Block>
      </Line>
    </Page>
  );
};

//
// Entries.
//

export const WindowEdgeCompareEntry = entry("Window edge: an app window over another (compare)", () => <WindowEdgeCompare />, {
  group: GROUP, size: "content", padding: 24, db: `${FILES}\n${MESSAGES}`, now: NOW,
});
