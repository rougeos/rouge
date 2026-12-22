// Buttons on a material, the look the owner chose and the library's default since (T185; owner, 2026-12-18:
// "Let's do a test of a new style of button just for when used on transclucent material that has
// a solid white background. Maybe even raised a little (like the segmented selected state), and
// have a canvas show it with the files app."). The Files window with its chrome in the desktop's
// material (since 2026-12-22 the one the owner settled in T061) over a light and a dark part of a wallpaper, and under it a
// strip of buttons at each size and in every state, on the same material.
//
// The second round (owner, 2026-12-22: "I kind of like the solid raised version for light mode,
// but the black version looks bad with the strong black outline around it. We need to go back to
// the drawing board for the dark mode version before I approve any change. Can you check how
// macOS did it before liquid glass?"): dark candidates were shown, and the owner chose A ("I like
// the A style for dark mode. The segmented control also needs to be updated."); then, for light
// over the opaque window chrome a real window draws until the blur lands, white buttons on a gray
// chrome ("changing the solid shade of the window background so that we can keep on using white
// buttons"). What macOS did is in the entry's first note, with its sources: Apple's WWDC 2020
// session "Adopt the new look of macOS" and WWDC 2018 session "Introducing Dark Mode", a
// browser engine's public bug report on macOS 11's toolbar buttons, and a public dump of AppKit's
// system colors on macOS 12. Nothing of Apple's (no picture, no code) is copied here.
//
// The owner approved it on 2026-12-22 ("Ok. Ship it."): it is what a button, an icon button,
// joined buttons and the segmented control look like on any window's material
// (packages/components/src/material-context.ts, set by the window frame). The Files windows get it
// from their frame; the rows and the strip, drawn outside a window, set the context themselves,
// and the last row shows the same controls off the material, where nothing changed.
// test/material-buttons.mjs (packages/components) measures the rows' fills, shadows and rings.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { chevronLeft, chevronRight, share, folderPlus } from "@rouge-kit/icons";
import {
  Button, Column, IconButton, JoinedButtons, Preview, Row, SegmentedControl, WindowChromeContext,
  type ControlSize, type ForcedState,
} from "@rouge-kit/components";
// The library's own context, which no app sets (the window frame does): this entry draws the rows
// outside a window.
import { OnMaterial } from "../../../packages/components/src/material-context.ts";
import { Files } from "../files/files.tsx";
import { FIXTURE, NOW } from "../files/fixture.ts";
import { material } from "./material.ts";
import { Poster } from "./poster.tsx";

//
// Constants.
//

// The material the owner settled on 2026-12-22 (T061, D226): white at 80% in light, #1e1e1e at 76%
// in dark, over a 30 pt blur with the backdrop's saturation raised 2.4 times; and the window's
// content area in dark at #040404. Values copied from kit/t061-frost until its tokens land.
const MATERIAL = material({ l: "#ffffff", d: "#1e1e1e" }, { l: 0.8, d: 0.76 }, 30, 2.4);
const CONTENT = { fill: { l: "#ffffff", d: "#040404" } };
// What a real window's chrome draws until the compositor blurs behind windows (T530): the material
// made opaque over the content (owner, 2026-12-22, T061: "The material, opaque."), white in light
// and #181818 in dark (#1e1e1e at 76% over #040404); then, for the white buttons to stand out,
// three grays in light (owner, 2026-12-22, T185: "changing the solid shade of the window
// background so that we can keep on using white buttons").
type Behind = "white" | "f5" | "ec" | "e5" | "blurred";
const CHROMES: { value: Behind; label: string; paint: { fill: { l: string; d: string } } }[] = [
  { value: "white", label: "White (as in T061)", paint: { fill: { l: "#ffffff", d: "#181818" } } },
  { value: "f5", label: "#f5f5f5", paint: { fill: { l: "#f5f5f5", d: "#181818" } } },
  { value: "ec", label: "#ececec (today's chrome)", paint: { fill: { l: "#ececec", d: "#181818" } } },
  { value: "e5", label: "#e5e5e5", paint: { fill: { l: "#e5e5e5", d: "#181818" } } },
];
const BEHIND: { value: Behind; label: string }[] = [
  ...CHROMES.map(c => ({ value: c.value, label: c.label })),
  { value: "blurred", label: "Blurred (after T530)" },
];

const VIEWS: { value: string; label: string }[] = [
  { value: "icons", label: "Icons" },
  { value: "list", label: "List" },
  { value: "columns", label: "Columns" },
];

const SIZES: ControlSize[] = ["small", "regular", "large"];

const STATES: { key: string; name: string; force?: ForcedState[]; isOn?: boolean; isDisabled?: boolean }[] = [
  { key: "rest", name: "Rest" },
  { key: "pressed", name: "Pressed", force: ["press"] },
  { key: "on", name: "On", isOn: true },
  { key: "open", name: "Open", force: ["open"] },
  { key: "disabled", name: "Disabled", isDisabled: true },
  { key: "focus", name: "Focus", force: ["focus"] },
];

const SCENE_W = 900;
const SCENE_H = 380;
const STRIP_W = 1400;
const STRIP_H = 240;
const ROW_W = 1520;
const ROW_H = 52;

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

const Candidates = tiwi(Column)`
  gap-4
`;

const Candidate = tiwi(Row)`
  items-start
  gap-4
`;

const CandidateText = tiwi(Column)`
  w-[240px]
  gap-1
`;

const CandidateName = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const CandidateLine = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const StateRow = tiwi(Row)`
  items-center
  h-full
  px-4
`;

const StateCell = tiwi(Row)`
  w-[212px]
  items-center
`;

const StateNames = tiwi(Row)`
  ps-[256px]
`;

const StateName = tiwi.text`
  w-[212px]
  ps-4
  text-xs
  text-secondary
`;

//
// Component.
//

export const ButtonsOnMaterial: FC = () => {
  const [behind, setBehind] = useState<Behind>("e5");
  const chrome = CHROMES.find(c => c.value === behind)?.paint ?? MATERIAL;
  const isBlurred = behind === "blurred";

  const scene = (isDark: boolean) => (
    <Column className="gap-1.5">
      <Caption>{isDark ? "Over the wallpaper's dark part" : "Over the wallpaper's light part"}</Caption>
      <Scene style={{ w: SCENE_W, h: SCENE_H }}>
        <Poster w={SCENE_W} h={SCENE_H} seed={isDark ? 6 : 8} label="" />
        {isDark ? <Veil style={{ abs: [0, 0], w: SCENE_W, h: SCENE_H }} /> : null}
        <view style={{ abs: [40, 30] }}>
          <WindowChromeContext.Provider value={{ material: chrome, contentFill: CONTENT }}>
            <Files width={820} height={320} testID={isDark ? "bom-files-dark" : "bom-files-light"} />
          </WindowChromeContext.Provider>
        </view>
      </Scene>
    </Column>
  );

  // One row of states at the regular size, on a chrome's paint, on the material or off it. The
  // test ids name the row and the state, for test/material-buttons.mjs.
  const states = (row: string, isOnMaterial: boolean, paint: { fill: { l: string; d: string } }) => (
    <Strip style={{ w: ROW_W, h: ROW_H }} testID={`bom-row-${row}`}>
      <view style={{ abs: [0, 0], w: ROW_W, h: ROW_H, fill: paint.fill }}>
        <OnMaterial.Provider value={isOnMaterial}>
          <Preview>
            <StateRow>
              {STATES.map(state => (
                <StateCell key={state.name}>
                  <Controls>
                    <Button variant="light" isDisabled={state.isDisabled} forceState={state.force} testID={`bom-${row}-${state.key}-edit`}>Edit</Button>
                    <IconButton icon={folderPlus} label={`New Folder, ${state.name}`} isChecked={state.isOn} isDisabled={state.isDisabled} forceState={state.force} testID={`bom-${row}-${state.key}-icon`} />
                    <IconButton icon={share} label={`Share, ${state.name}`} isBare isChecked={state.isOn} isDisabled={state.isDisabled} forceState={state.force} testID={`bom-${row}-${state.key}-bare`} />
                    <JoinedButtons label={`Back and Forward, ${state.name}`} testID={`bom-${row}-${state.key}-joined`}>
                      <IconButton icon={chevronLeft} label="Back" isChecked={state.isOn} isDisabled={state.isDisabled} forceState={state.force} />
                      <IconButton icon={chevronRight} label="Forward" isDisabled={state.isDisabled} />
                    </JoinedButtons>
                  </Controls>
                </StateCell>
              ))}
              <SegmentedControl label="View" options={VIEWS} defaultValue="list" testID={`bom-${row}-segmented`} />
            </StateRow>
          </Preview>
        </OnMaterial.Provider>
      </view>
    </Strip>
  );

  return (
    <Layout>
        <Note>How macOS drew this before its glass redesign (public sources only; what is documented, observed or our reading is said). Big Sur to Sequoia (11 to 15): toolbar buttons show no bezel at rest, it comes back under the pointer, and a control with text keeps a stroke border; the toolbar has no material behind its items, it is the window's own tone (documented: Apple, WWDC 2020, "Adopt the new look of macOS"). Each state is "a different degree of semi-transparent gray fill", with no border (observed on macOS 11 in a browser engine's public bug report). Mojave and Catalina (10.14, 10.15) drew a bezel at rest. In dark, from 10.14 on: controls are slightly translucent, so the desktop's tint shows through them, and a press brightens instead of darkening, "generally true of all of the controls"; the dark outline and the light rim are the window's, not a control's (documented: Apple, WWDC 2018, "Introducing Dark Mode"). AppKit's color for "the flat surfaces of a control" is opaque white in light and white at 24.7% in dark (measured by a third party: a public dump of the system colors on macOS 12). So: in light an opaque white surface, as the raised look; in dark a translucent white one, never an opaque gray, and no dark ring round a control. Our reading, not measured: a faint lighter top edge and a soft short shadow under a 10.14 or 10.15 bezel; a toggle on in a toolbar keeps the pressed fill.</Note>
        <Note>The background: what a real window's chrome draws until the compositor blurs behind windows is the material made opaque (T061), white in light and #181818 in dark, with the content at #040404 in dark. White buttons do not show on a white chrome, so three grays are tried for the chrome in light, today's #ececec among them; the buttons stay white. The gray is for now only: it is judged again when the compositor blurs behind windows (T530). "Blurred" shows the material as it will be after T530: white at 80% in light, #1e1e1e at 76% in dark, over a 30 pt blur with the backdrop's colors raised 2.4 times. The switch sets the Files windows and the strip of every size; the rows show one chrome each.</Note>
        <SegmentedControl label="Behind the window" options={BEHIND} value={behind} testID="bom-behind" onChange={setBehind} />
        <Note>The look, the owner's choice (A), the default on a window's material since. Light: white, one opaque rung darker when pressed (#e6e6e6), with a short shadow in place of shadow-xs (0 0.5 1 black 25%), and no edge ("The shadow is enough."). Dark: white at 25% over the chrome, 35% pressed, open and on, 45% on and pressed; a 0.5 pt white top edge at 15% and the same shadow; no ring (the first trial's outline was shadow-xs's dark ring, 0.5 pt of black at 60%). The segmented control: today's track in light with its selected segment white and the 3D edge; in dark the track drawn as an A button and the selected segment white at 20% over it, no ring. Nothing on hover; disabled fades the whole control; the ring is keyboard focus.</Note>
        <StateNames>
          {STATES.map(state => <StateName key={state.name}>{state.name}</StateName>)}
          <StateName>Segmented</StateName>
        </StateNames>
        <Candidates>
          {CHROMES.map(c => (
            <Candidate key={c.value}>
              <CandidateText>
                <CandidateName>{c.label}</CandidateName>
                <CandidateLine>{c.value === "white" ? "The chrome as settled in T061: white buttons on white" : "A's white buttons on this chrome in light; #181818 in dark"}</CandidateLine>
              </CandidateText>
              {states(c.value, true, c.paint)}
            </Candidate>
          ))}
          <Candidate>
            <CandidateText>
              <CandidateName>Off the material</CandidateName>
              <CandidateLine>The window's content, a popover or a dialog: today's translucent fills, unchanged, here on #ececec</CandidateLine>
            </CandidateText>
            {states("off", false, CHROMES[2]!.paint)}
          </Candidate>
        </Candidates>
        <Scenes>
          {scene(false)}
          {scene(true)}
        </Scenes>
        <Caption>Every size and state, on the same material over the light part</Caption>
        <Strip style={{ w: STRIP_W, h: STRIP_H }}>
          <Poster w={STRIP_W} h={STRIP_H} seed={3} label="" />
          <OnMaterial.Provider value={true}>
          <StripContent style={{ abs: [0, 0], w: STRIP_W, h: STRIP_H, fill: chrome.fill, bblur: isBlurred ? MATERIAL.bblur : 0, bsat: isBlurred ? MATERIAL.bsat : 1 }}>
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
          </OnMaterial.Provider>
        </Strip>
        <Note>The first round (T185). Buttons on a translucent material: today's translucent fills (fill-2 at rest, fill-4 pressed), or an opaque fill, white in light as the segmented control's selected segment and #6a6a6a in dark (the selected segment's own fill made opaque: fill-4 over the track's fill-2 over the dark window tone #262626; fill-4 over the window tone alone, #565656, is the dark material's own tone over a light wallpaper, 1.06 to 1), or the same raised by the selected segment's own shadow and edge (shadow-xs: a 1 pt shadow at 5% in light; at 30% with a half-point edge at 60% in dark). Pressed and open are one opaque rung darker in light (#e6e6e6, fill-3 over white) and lighter in dark (#7b7b7b), at once, with no change on hover; a toggle on is that rung at rest. Joined buttons are one solid shape, their separator (line-2) and their members' presses drawn over it. It applies to the toolbar's text and icon buttons, filled or bare, and joined buttons; the accent and danger variants, the segmented control and the search field keep their look. Switch between light and dark with the canvas's appearance.</Note>
        <Note>Solid buttons take the primary ink for their icon or label (T180's proposal): on white the secondary ink is 5.3 to 1 and reads, but on the dark fill it is 3.0 to 1, under the 3 to 1 a control needs, where the primary is 4.8; and the selected segment they copy has its label in the primary ink. Measured at scale 2 on New Folder, the fill against the material just above it, today's and solid. Light appearance, over the light part: 1.18 and 1.46 to 1; over the dark part: 1.16 and 1.81. Dark appearance, over the light part: 1.21 and 1.44; over the dark part: 1.40 and 2.33. Look out of step beside the solid buttons, unchanged here: the search field's translucent fill, a select's trigger, and the base and bare text buttons. As proposed then, the look is now the surface's own, not a variant each caller picks: a context the window's frame sets on its chrome (material-context.ts), read by buttons, joined buttons and the segmented control.</Note>
    </Layout>
  );
};

export const ButtonsOnMaterialEntry = entry("Buttons on a material: solid and raised (try)", () => <ButtonsOnMaterial />,
  { group: "Lab/Materials", size: "content", background: "sunken", db: FIXTURE, now: NOW });
