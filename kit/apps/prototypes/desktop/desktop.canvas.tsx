// The desktop shell prototype on the canvas: the two layouts put to the owner (Q149 (b) and
// (c)), each a whole screen with Files and Messages as windows. Neither is the shell yet. Each
// entry gets a fresh database from both apps' fixtures when it is opened.
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Preview, SegmentedControl } from "@rouge-kit/components";
import { Desktop } from "./desktop.tsx";
import { BAR_FITS, CORNER_CHOICES, barFrame, type BarFit, type BarMetrics, type CornerChoice } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;
const OPTIONS = { group: GROUP, size: [1488, 984] as [number, number], padding: 24, background: "sunken" as const, db: FIXTURE, now: NOW };

// The screen's corners to try (T133, screen-corners.ts): the bar's first item is the app's name,
// its last the clock, each a 13 / 18 line 16 pt from the bar's ends.
export const DESKTOP_BAR: BarMetrics = { w: 1440, h: 28, pad: 16, firstH: 18, lastH: 18 };

//
// Style.
//

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[1440px]
`;

const ScreenBox = tiwi.view`
  w-[1440px]
  h-[900px]
  overflow-hidden
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const Controls = tiwi.view`
  flex
  flex-row
  flex-wrap
  items-center
  gap-4
`;

const Control = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

//
// Entries.
//

export const BarAndDock = entry("Desktop: global menu bar and dock (compare)", () => {
  const k = useKnobs({
    corners: knob<CornerChoice>("square", CORNER_CHOICES.map((c) => c.value)),
    topBar: knob<BarFit>("clear", BAR_FITS.map((c) => c.value)),
  });
  return (
    <Page>
      <ScreenBox>
        <ScreenMask corner={k.corners} w={1440} h={900}>
          <Desktop layout="bar-and-dock" barFrame={barFrame(k.corners, k.topBar, DESKTOP_BAR)} testID="bar" />
        </ScreenMask>
      </ScreenBox>
      <Note>The focused app's menus in a bar at the top of the screen, the running apps in a dock at the bottom, the window controls at the top start, as on a Mac. Press a window to focus it, the background to focus none; Files' File and Go menus work.</Note>
      <Controls>
        <Control>
          <Label>Screen corners</Label>
          <SegmentedControl options={CORNER_CHOICES} value={k.corners} onChange={(v) => setKnobs({ corners: v })} label="Screen corners" size="small" testID="bar-corners-radius" />
        </Control>
        <Control>
          <Label>Top bar</Label>
          <SegmentedControl options={BAR_FITS} value={k.topBar} onChange={(v) => setKnobs({ topBar: v })} label="Top bar" size="small" isDisabled={k.corners === "square"} testID="bar-corners-bar" />
        </Control>
      </Controls>
    </Page>
  );
}, { ...OPTIONS, size: [1488, 1024] });

export const Taskbar = entry("Desktop: menus in the window and a taskbar (compare)", () => (
  <Page>
    <ScreenBox><Desktop layout="taskbar" testID="task" /></ScreenBox>
    <Note>Each app's menus in a row under its title bar, the apps, status and clock in a taskbar at the bottom, the window controls at the top end, as on Windows and many Linux desktops. The same menus as the other layout, from one definition.</Note>
  </Page>
), OPTIONS);

export const BarMenuOpen = entry("Desktop: a menu bar menu open", () => (
  <Page>
    <ScreenBox><Preview><Desktop layout="bar-and-dock" initialFocus="files" openMenu="File" showsFocusedOnly testID="barmenu" /></Preview></ScreenBox>
    <Note>Files' File menu open from the global menu bar (the Files window alone): rows of 24 pt, a regular control's height, as in every menu; shortcuts in the secondary text tone. While a menu is open, the pointer on another title opens that menu in its place with no press, and Left and Right move to the menu before or after, as on a Mac; with none open, the pointer over the titles opens nothing. A press on the open menu's title closes it.</Note>
  </Page>
), OPTIONS);
