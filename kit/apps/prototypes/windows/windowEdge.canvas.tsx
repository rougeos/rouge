// Window edge: an app window over another (compare), T622. The owner, on a laptop in light mode:
// "On the window with a title bar, the shadow does its job and it properly stands out from the
// window behind it. With the other window, that's not the case, and the two windows almost blend
// with one another at the top."
//
// Settled (2026-12-23): the double line, "in both light and dark", a black line outside the window
// and a light one inside. Open: how solid the outside line is in dark. The owner: "in light mode,
// the outer border has transparency. But not in dark mode. Is it like this on macOS? Explain the
// choice. Maybe give me options." Measured on macOS (kit/design/tokens.md, "Why dark is
// different"): faint in light, nearly solid in dark (98% on the window with focus).
//
// The switch on the page: today's edge, then three strengths of dark's outside line; a slider for
// each appearance goes between them. The hidden entries in Lab are the same scene, one for each
// choice, for pictures.
import type { FC } from "react";
import { entry, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { Column, Row, SegmentedControl, Slider } from "@rouge-kit/components";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";
import { EdgeScene } from "./edgeScene.tsx";
import type { EdgeOutline } from "./edgeWindow.tsx";

//
// Types.
//

/** What the switch shows; "custom" is a slider's own value, which no segment stands for. */
type Choice = "today" | "solid" | "softer" | "same" | "custom";

//
// Constants.
//

const OUTLINES = {
  solid: { light: 0.22, dark: 0.9 },
  softer: { light: 0.22, dark: 0.6 },
  same: { light: 0.22, dark: 0.22 },
} satisfies Record<string, EdgeOutline>;
const CHOICES: { value: Choice; label: Text }[] = [
  { value: "today", label: t`Today` },
  { value: "solid", label: t`Solid in Dark` },
  { value: "softer", label: t`Softer in Dark` },
  { value: "same", label: t`Same in Both` },
];
const DATA = { db: `${FILES}\n${MESSAGES}`, now: NOW };
const STILL = { ...DATA, group: "Lab/Fixtures", size: "content" as const, padding: 24, hidden: true };

//
// Style.
//

const Page = tiwi(Column)`
  w-[1000px]
  items-start
  gap-4
`;

const Controls = tiwi(Row)`
  items-center
  gap-6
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
  w-[120px]
`;

const ControlValue = tiwi.text`
  text-xs
  text-primary
  tabular-nums
  w-10
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

const WindowEdgeSwitch: FC = () => {
  const { isToday, light, dark } = useKnobs({ isToday: false, ...OUTLINES.solid });
  const lightPercent = Math.round(light * 100);
  const darkPercent = Math.round(dark * 100);

  function onChoose(choice: Choice) {
    if (choice === "today") setKnobs({ isToday: true });
    else if (choice !== "custom") setKnobs({ isToday: false, ...OUTLINES[choice] });
  }

  return (
    <Page>
      <Controls>
        <SegmentedControl label={t`Window edge`} options={CHOICES} value={isToday ? "today" : choiceOf({ light, dark })} testID="we-edge" onChange={onChoose} />
        <Control>
          <ControlName><Tr>Outer line, light</Tr></ControlName>
          <ControlSlider>
            <Slider label={t`Outer line's opacity in light`} value={light} min={0} max={1} step={0.01} size="small" testID="we-light" onChange={v => setKnobs({ isToday: false, light: v })} />
          </ControlSlider>
          <ControlValue><Tr>{lightPercent}%</Tr></ControlValue>
        </Control>
        <Control>
          <ControlName><Tr>Outer line, dark</Tr></ControlName>
          <ControlSlider>
            <Slider label={t`Outer line's opacity in dark`} value={dark} min={0} max={1} step={0.01} size="small" testID="we-dark" onChange={v => setKnobs({ isToday: false, dark: v })} />
          </ControlSlider>
          <ControlValue><Tr>{darkPercent}%</Tr></ControlValue>
        </Control>
      </Controls>
      <EdgeScene outline={isToday ? undefined : { light, dark }} testID="we" />
      <Note>
        <Tr>Two app windows with no title bar from the compositor, with the double line: black outside the window, light inside. The choices differ in dark only: the outer line at 90%, at 60%, or at light's 22%. Today: no line at all, in light or in dark. In dark, look at the front window's top edge over the sidebar behind it, then over the wallpaper on the right.</Tr>
      </Note>
    </Page>
  );
};

//
// Helpers.
//

function choiceOf(outline: EdgeOutline): Choice {
  const is = (o: EdgeOutline) => o.light === outline.light && o.dark === outline.dark;
  return is(OUTLINES.solid) ? "solid" : is(OUTLINES.softer) ? "softer" : is(OUTLINES.same) ? "same" : "custom";
}

//
// Entries.
//

export const WindowEdgeEntry = entry("Window edge: an app window over another (compare)", () => <WindowEdgeSwitch />, {
  ...DATA, group: "Prototypes/Windows", size: "content", padding: 24,
});

export const EdgeToday = entry("Window edge: still, today", () => <EdgeScene testID="we-today" />, STILL);
export const EdgeSolid = entry("Window edge: still, solid in dark", () => <EdgeScene outline={OUTLINES.solid} testID="we-solid" />, STILL);
export const EdgeSofter = entry("Window edge: still, softer in dark", () => <EdgeScene outline={OUTLINES.softer} testID="we-softer" />, STILL);
export const EdgeSame = entry("Window edge: still, same in both", () => <EdgeScene outline={OUTLINES.same} testID="we-same" />, STILL);
