// The frost's design round (T061): the four surfaces the choice is about (a popup menu over a
// picture, a toolbar over scrolling content, a sidebar over content, the desktop's menu bar and
// dock), each over something lively, under one switch that paints all of them with today's
// materials or a candidate. Three sliders tune the selected candidate (its tint's opacity, its blur
// and the backdrop's saturation); each candidate keeps its own tuning when the switch moves, and
// Reset gives it back its values from material.ts. Light and dark are the canvas's appearance.
// "Windows" shows the Materials desktop instead (materialsDesktop.tsx): two windows that move by
// their title bars, their frames in the candidate (today's windows are opaque), the menu bar and
// the dock in it too, under the same switch and sliders; there a last slider darkens the windows'
// content area in dark (surface-1, #121212 today), which no other view uses.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { Button, Column, Row, SegmentedControl } from "@rouge-kit/components";
import { FROST_LOOKS, FROST_PHRASES, CONTENT_DARK, CONTENT_DARK_START, FROST_CHOSEN, FROST_START, frostPaint, frostValues, liftOf, liftTone, opaqueOver, type FrostBehind, type FrostLook, type FrostTunings, type FrostView, type FrostValues } from "./frost-round.ts";
import { FrostSlider } from "./frostSlider.tsx";
import { FrostScene } from "./frostScene.tsx";
import { FrostMenu } from "./frostMenu.tsx";
import { FrostToolbar } from "./frostToolbar.tsx";
import { FrostSidebar } from "./frostSidebar.tsx";
import { FrostMenuBar } from "./frostMenuBar.tsx";
import { MaterialsDesktop } from "./materialsDesktop.tsx";

//
// Constants.
//

const TINT_MIN = 0.3, TINT_MAX = 1;
const clamp = (v: number) => Math.min(TINT_MAX, Math.max(TINT_MIN, v));

const BEHIND: { value: FrostBehind; label: Text }[] = [
  { value: "blurred", label: t`Blurred (needs the compositor)` },
  { value: "gray", label: t`Not blurred: today's gray` },
  { value: "opaque", label: t`Not blurred: the material, opaque` },
];
const TODAY_CHROME = { fill: { l: "#ececec", d: "#262626" } };

const VIEWS: { value: FrostView; label: Text }[] = [
  { value: "surfaces", label: t`Surfaces` },
  { value: "windows", label: t`Windows` },
];

//
// Props.
//

interface FrostRoundProps {
  readonly defaultLook: FrostLook;
  readonly defaultView: FrostView;
  readonly defaultBehind: FrostBehind;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-5
  w-[1200px]
`;

const Controls = tiwi(Row)`
  items-center
  gap-4
`;

const Phrase = tiwi.text`
  grow
  text-[13px]
  text-secondary
`;

const Tuners = tiwi(Row)`
  items-end
  gap-6
`;

const Behind = tiwi(Row)`
  items-center
  gap-3
  pb-3
`;

const BehindLabel = tiwi.text`
  text-[13px]
  font-semibold
  text-primary
`;

const Scenes = tiwi(Row)`
  flex-wrap
  gap-6
`;

//
// Component.
//

export const FrostRound: FC<FrostRoundProps> = props => {
  const { defaultLook, defaultView, defaultBehind } = props;
  const [look, setLook] = useState(defaultLook);
  const [view, setView] = useState(defaultView);
  const [behind, setBehind] = useState(defaultBehind);
  const [tunings, setTunings] = useState<FrostTunings>(FROST_CHOSEN);
  const [contentLift, setContentLift] = useState(CONTENT_DARK_START);

  const candidate = look === "today" ? undefined : look;
  const isToday = candidate === undefined;
  // Under Today the sliders rest, disabled, at today's menu's values.
  const current = frostValues(look, tunings, "menu");
  const tune = (change: (values: FrostValues, start: FrostValues) => FrostValues) => {
    if (candidate !== undefined) {
      setTunings((all) => ({ ...all, [candidate]: change(all[candidate], FROST_START[candidate]) }));
    }
  };
  // The tint's slider moves the light value; the dark one keeps its distance from it, as measured.
  const onTint = (light: number) => tune((v, start) => ({ ...v, tint: { l: light, d: clamp(light + start.tint.d - start.tint.l) } }));

  // The dark tone's slider lifts (or deepens) the dark tint's color from material.ts's.
  const onDarkTone = (lift: number) => tune((v, start) => ({ ...v, base: { ...v.base, d: liftTone(start.base.d, lift) } }));

  const contentDark = liftTone(CONTENT_DARK, contentLift);
  const content = { l: "#ffffff", d: contentDark };
  // The windows' chrome: the material over the wallpaper, or opaque as a real window draws today.
  const chrome = behind === "blurred" ? frostPaint(look, tunings, "menuBar")
    : behind === "gray" ? TODAY_CHROME : opaqueOver(frostValues(look, tunings, "menuBar"), content);
  const darkTone = current.base.d;
  const darkLift = candidate === undefined ? 0 : liftOf(darkTone, FROST_START[candidate].base.d);
  const tintLight = Math.round(current.tint.l * 100);
  const tintDark = Math.round(current.tint.d * 100);
  const blur = current.blur;
  const saturation = current.saturation.toFixed(2);

  return (
    <Layout>
      <Controls>
        <SegmentedControl label={t`Material`} options={FROST_LOOKS} value={look} testID="frost-look" onChange={setLook} />
        <Phrase testID="frost-phrase">{FROST_PHRASES[look]}</Phrase>
        <SegmentedControl label={t`Show`} options={VIEWS} value={view} testID="frost-view" onChange={setView} />
      </Controls>
      <Tuners>
        <FrostSlider label={t`Tint`} reading={t`${tintLight}% (dark ${tintDark}%)`} value={current.tint.l} min={TINT_MIN} max={TINT_MAX} step={0.01}
          isDisabled={isToday} testID="frost-tint" onChange={onTint} />
        <FrostSlider label={t`Blur`} reading={t`${blur} pt`} value={blur} min={0} max={60} step={1}
          isDisabled={isToday} testID="frost-blur" onChange={(b) => tune((v) => ({ ...v, blur: b }))} />
        <FrostSlider label={t`Saturation`} reading={t`${saturation}×`} value={current.saturation} min={1} max={2.6} step={0.05}
          isDisabled={isToday} testID="frost-saturation" onChange={(s) => tune((v) => ({ ...v, saturation: s }))} />
        <FrostSlider label={t`Dark tone`} reading={darkTone} value={darkLift} min={-16} max={48} step={1}
          isDisabled={isToday} testID="frost-dark-tone" onChange={onDarkTone} />
        <FrostSlider label={t`Content, dark`} reading={contentDark} value={contentLift} min={-18} max={8} step={1}
          testID="frost-content-dark" onChange={setContentLift} />
        <Button size="small" isDisabled={isToday} testID="frost-reset" onPress={() => tune((_, start) => start)}>
          <Tr>Reset</Tr>
        </Button>
      </Tuners>
      {view === "windows" ? (
        <Column>
          <Behind>
            <BehindLabel><Tr>Behind the window</Tr></BehindLabel>
            <SegmentedControl label={t`Behind the window`} options={BEHIND} value={behind} isDisabled={isToday} testID="frost-behind" onChange={setBehind} />
          </Behind>
          <MaterialsDesktop bar={frostPaint(look, tunings, "menuBar")} hasPlainChrome={isToday} windowPaint={chrome}
            contentFill={{ fill: content }} shouldHideSwitches />
        </Column>
      ) : (
        <Scenes>
          <FrostScene title={t`A popup menu over a picture`} testID="frost-scene-menu">
            <FrostMenu paint={frostPaint(look, tunings, "menu")} />
          </FrostScene>
          <FrostScene title={t`A toolbar over scrolling content`} testID="frost-scene-toolbar">
            <FrostToolbar paint={frostPaint(look, tunings, "toolbar")} />
          </FrostScene>
          <FrostScene title={t`A sidebar over content`} testID="frost-scene-sidebar">
            <FrostSidebar paint={frostPaint(look, tunings, "sidebar")} />
          </FrostScene>
          <FrostScene title={t`The desktop's menu bar and dock`} testID="frost-scene-menubar">
            <FrostMenuBar paint={frostPaint(look, tunings, "menuBar")} />
          </FrostScene>
        </Scenes>
      )}
    </Layout>
  );
};
