// Buttons on a material: solid and raised, a trial for the owner (T185; owner, 2026-12-18:
// "Let's do a test of a new style of button just for when used on transclucent material that has
// a solid white background. Maybe even raised a little (like the segmented selected state), and
// have a canvas show it with the files app."). The Files window with its chrome in the desktop's
// material (materialsDesktop.tsx, candidate A) over a light and a dark part of a wallpaper, and under it a
// strip of buttons at each size and in every state, on the same material. The switch sets
// ButtonSurfaceContext for this entry only; nothing else changes until the owner chooses.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { chevronLeft, chevronRight, share, folderPlus } from "@rouge-kit/icons";
import {
  Button, ButtonSurfaceContext, Column, IconButton, JoinedButtons, Preview, Row, SegmentedControl, WindowChromeContext,
  type ButtonSurface, type ControlSize, type ForcedState,
} from "@rouge-kit/components";
import { Files } from "../files/files.tsx";
import { FIXTURE, NOW } from "../files/fixture.ts";
import { chromeMaterial } from "./desktop.ts";
import { Poster } from "./poster.tsx";

//
// Constants.
//

const SURFACES: { value: ButtonSurface; label: string }[] = [
  { value: "today", label: "Today's" },
  { value: "solid", label: "Solid" },
  { value: "raised", label: "Solid, raised" },
];

const SIZES: ControlSize[] = ["small", "regular", "large"];

const STATES: { name: string; force?: ForcedState[]; isOn?: boolean; isDisabled?: boolean }[] = [
  { name: "Rest" },
  { name: "Pressed", force: ["press"] },
  { name: "On", isOn: true },
  { name: "Open", force: ["open"] },
  { name: "Disabled", isDisabled: true },
  { name: "Focus", force: ["focus"] },
];

const SCENE_W = 900;
const SCENE_H = 380;
const STRIP_W = 1400;
const STRIP_H = 240;

//
// Style.
//

const Layout = tiwi(Column)`
  gap-5
  p-6
`;

const Note = tiwi.text`
  w-[1560px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Scenes = tiwi(Row)`
  items-center
  gap-6
`;

const Scene = tiwi.view`
  relative
  overflow-hidden
  rounded-xl
  corner-continuous
`;

// The wallpaper's dark part: the poster under a near-black veil.
const Veil = tiwi.view`
  bg-neutral-950/80
`;

const Strip = tiwi.view`
  relative
  overflow-hidden
  rounded-xl
  corner-continuous
`;

const StripContent = tiwi(Column)`
  gap-4
  p-5
`;

const StripRow = tiwi(Row)`
  items-start
  gap-6
`;

const SizeLabel = tiwi.text`
  w-[56px]
  pt-1
  text-xs
  text-secondary
`;

const Cell = tiwi(Column)`
  items-center
  gap-1.5
`;

const Controls = tiwi(Row)`
  items-center
  gap-2
`;

//
// Component.
//

export const ButtonsOnMaterial: FC = () => {
  const [surface, setSurface] = useState<ButtonSurface>("today");
  const paint = chromeMaterial("a");

  const scene = (isDark: boolean) => (
    <Column className="gap-1.5">
      <Caption>{isDark ? "Over the wallpaper's dark part" : "Over the wallpaper's light part"}</Caption>
      <Scene style={{ w: SCENE_W, h: SCENE_H }}>
        <Poster w={SCENE_W} h={SCENE_H} seed={isDark ? 6 : 8} label="" />
        {isDark ? <Veil style={{ abs: [0, 0], w: SCENE_W, h: SCENE_H }} /> : null}
        <view style={{ abs: [40, 30] }}>
          <WindowChromeContext.Provider value={{ material: paint }}>
            <Files width={820} height={320} testID={isDark ? "bom-files-dark" : "bom-files-light"} />
          </WindowChromeContext.Provider>
        </view>
      </Scene>
    </Column>
  );

  return (
    <ButtonSurfaceContext.Provider value={surface}>
      <Layout>
        <Note>For the owner to try (T185). Buttons on a translucent material: today's translucent fills (fill-2 at rest, fill-4 pressed), or an opaque fill, white in light as the segmented control's selected segment and #6a6a6a in dark (the selected segment's own fill made opaque: fill-4 over the track's fill-2 over the dark window tone #262626; fill-4 over the window tone alone, #565656, is the dark material's own tone over a light wallpaper, 1.06 to 1), or the same raised by the selected segment's own shadow and edge (shadow-xs: a 1 pt shadow at 5% in light; at 30% with a half-point edge at 60% in dark). Pressed and open are one opaque rung darker in light (#e6e6e6, fill-3 over white) and lighter in dark (#7b7b7b), at once, with no change on hover; a toggle on is that rung at rest. Joined buttons are one solid shape, their separator (line-2) and their members' presses drawn over it. It applies to the toolbar's text and icon buttons, filled or bare, and joined buttons; the accent and danger variants, the segmented control and the search field keep their look. Switch between light and dark with the canvas's appearance.</Note>
        <Note>Solid buttons take the primary ink for their icon or label (T180's proposal): on white the secondary ink is 5.3 to 1 and reads, but on the dark fill it is 3.0 to 1, under the 3 to 1 a control needs, where the primary is 4.8; and the selected segment they copy has its label in the primary ink. Measured at scale 2 on New Folder, the fill against the material just above it, today's and solid. Light appearance, over the light part: 1.18 and 1.46 to 1; over the dark part: 1.16 and 1.81. Dark appearance, over the light part: 1.21 and 1.44; over the dark part: 1.40 and 2.33. Look out of step beside the solid buttons, unchanged here: the segmented control's track (its selected segment already is the solid look), the search field's translucent fill, and the light text button's fill where an app keeps it translucent. A name for the day it is real: not a variant each caller picks, but the surface's own: a control context the window's chrome sets when it is a material (a value such as "material" beside today's "plain"), read by buttons, joined buttons and, later, the search field and the segmented track, so that the same toolbar looks right on an opaque bar and on a material.</Note>
        <SegmentedControl label="Buttons on a material" options={SURFACES} value={surface} testID="bom-surface" onChange={setSurface} />
        <Scenes>
          {scene(false)}
          {scene(true)}
        </Scenes>
        <Caption>Every size and state, on the same material over the light part</Caption>
        <Strip style={{ w: STRIP_W, h: STRIP_H }}>
          <Poster w={STRIP_W} h={STRIP_H} seed={3} label="" />
          <StripContent style={{ abs: [0, 0], w: STRIP_W, h: STRIP_H, fill: paint.fill, bblur: paint.bblur, bsat: paint.bsat }}>
            <Preview>
              <Column className="gap-4">
                {SIZES.map(size => (
                  <StripRow key={size}>
                    <SizeLabel>{size}</SizeLabel>
                    {STATES.map(state => (
                      <Cell key={state.name}>
                        <Controls>
                          <Button variant="light" size={size} isDisabled={state.isDisabled} forceState={state.force}>Edit</Button>
                          <IconButton icon={folderPlus} label={`New Folder, ${state.name}`} size={size} isChecked={state.isOn} isDisabled={state.isDisabled} forceState={state.force} />
                          <IconButton icon={share} label={`Share, ${state.name}`} size={size} isBare isChecked={state.isOn} isDisabled={state.isDisabled} forceState={state.force} />
                          <JoinedButtons label={`Back and Forward, ${state.name}`} size={size}>
                            <IconButton icon={chevronLeft} label="Back" isChecked={state.isOn} isDisabled={state.isDisabled} forceState={state.force} />
                            <IconButton icon={chevronRight} label="Forward" isDisabled={state.isDisabled} />
                          </JoinedButtons>
                        </Controls>
                        <Caption>{state.name}</Caption>
                      </Cell>
                    ))}
                  </StripRow>
                ))}
              </Column>
            </Preview>
          </StripContent>
        </Strip>
      </Layout>
    </ButtonSurfaceContext.Provider>
  );
};

export const ButtonsOnMaterialEntry = entry("Buttons on a material: solid and raised (try)", () => <ButtonsOnMaterial />,
  { group: "Lab/Materials", size: "content", background: "sunken", db: FIXTURE, now: NOW });
