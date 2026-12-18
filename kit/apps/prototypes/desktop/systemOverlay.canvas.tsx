// The system change overlay put to the owner (T194): where the desktop shows a change made from the
// keyboard or a device (volume, brightness, a microphone's mute, a new output, caps lock), and in
// what box. The first entry is the whole screen of the desktop prototype, its windows behind, with
// one candidate and one change at a time; the other two set every change in every box over a
// bright and a dark wallpaper, so that the pictures hold them all (two entries, because a
// snapshot is at most about 1,100 pt tall). The values are made up.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import { arrowBigUpDash, eject, headphones, keyboard, micOff, sun, volume1, volume2, volumeX } from "@rouge-kit/icons";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { Desktop } from "./Desktop.tsx";
import { SystemOverlay, type SystemOverlayDesign } from "./systemOverlay.tsx";
import { strings } from "./strings.ts";
import { Poster } from "../materials/material.tsx";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

/** A candidate: its box and its place on the screen. */
type Candidate = "top" | "bottom" | "square" | "bar";

type ChangeId = "volume-low" | "volume-mid" | "volume-full" | "muted" | "brightness" | "keyboard" | "microphone" | "output" | "caps" | "eject";

interface Change {
  readonly value: ChangeId;
  /** Its name in the switch. */
  readonly label: string;
  readonly icon: IconData;
  readonly level: number | undefined;
  readonly text: string | undefined;
  readonly isMuted?: boolean;
  readonly announcement: string;
}

//
// Constants.
//

const S = strings.overlay;

const CANDIDATES: { value: Candidate; label: string }[] = [
  { value: "top", label: "A: pill, top" },
  { value: "bottom", label: "B: pill, bottom" },
  { value: "square", label: "C: classic square" },
  { value: "bar", label: "D: in the menu bar" },
];

const DESIGN: Record<Candidate, SystemOverlayDesign> = { top: "pill", bottom: "pill", square: "square", bar: "bar" };

// Levels on the keys' 16 steps: 4, 9 and 16 of them.
const CHANGES: Change[] = [
  { value: "volume-low", label: "Volume 25%", icon: volume1, level: 4 / 16, text: undefined, announcement: S.volume(S.percent(4 / 16)) },
  { value: "volume-mid", label: "56%", icon: volume2, level: 9 / 16, text: undefined, announcement: S.volume(S.percent(9 / 16)) },
  { value: "volume-full", label: "100%", icon: volume2, level: 1, text: undefined, announcement: S.volume(S.percent(1)) },
  { value: "muted", label: "Muted", icon: volumeX, level: 9 / 16, text: undefined, isMuted: true, announcement: S.volumeMuted },
  { value: "brightness", label: "Brightness", icon: sun, level: 12 / 16, text: undefined, announcement: S.brightness(S.percent(12 / 16)) },
  { value: "keyboard", label: "Keyboard light", icon: keyboard, level: 6 / 16, text: undefined, announcement: S.keyboardBrightness(S.percent(6 / 16)) },
  { value: "microphone", label: "Mic muted", icon: micOff, level: undefined, text: S.microphoneOff, announcement: S.microphoneOffSaid },
  { value: "output", label: "Output", icon: headphones, level: 7 / 16, text: S.headphones, announcement: S.output(S.headphones, S.percent(7 / 16)) },
  { value: "caps", label: "Caps Lock", icon: arrowBigUpDash, level: undefined, text: S.capsLockOn, announcement: S.capsLockOnSaid },
  { value: "eject", label: "Eject", icon: eject, level: undefined, text: S.discEjected, announcement: S.discEjectedSaid },
];

const CHANGE_OPTIONS = CHANGES.map(c => ({ value: c.value, label: c.label }));

const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;

// The strips of every change: five cells a row, two rows.
const STRIP_W = 1280;
const STRIP_PAD = 24;
const STRIP_GAP = 16;
const CELL_H: Record<SystemOverlayDesign, number> = { pill: 44, square: 200, bar: 28 };

const CASES_NOTE = "Every change in every box, over a bright and a dark part of a wallpaper (the poster of the Materials entries, and the same under a near-black veil). A and B are the same pill in two places; D is shown in a slice of the menu bar; C, the classic square, has an entry of its own. The first entry has the places and the numbers.";

const NOTES = [
  "For the owner to choose (T194): what the desktop shows when a value changes from the keyboard or a device. One design for every change: an icon, a level when the change has one, a short label when the icon alone would not say it (a new output's name, Microphone Off, Caps Lock On, Disc Ejected). Muted keeps the level, faint, so that the step it returns to shows. All four sit on the popup material (frosted-2 over the 30 pt popup blur, a line-1 hairline), with the primary ink for the icon and the label and the opaque inverse ink for the level over a fill-4 track. Light and dark follow the appearance (D on the canvas); the two \"every change\" entries set each change over a bright and a dark wallpaper.",
  "A, pill under the menu bar, at its end, as macOS since version 26: 232 by 44 pt, a full radius, 8 pt under the bar and from the screen's edge, below the status items whose values it shows; an 18 pt icon, a 170 by 4 pt level, a 13 pt label over it; the menu shadow. B, the same pill centered 12 pt above the dock, where GNOME and Windows 11 put theirs, near the keyboard on a laptop and clear of the menu bar's menus and of notifications at the top end. C, the classic square of the older macOS: 200 by 200 pt, radius 20, centered, its bottom 140 pt above the screen's; a 96 pt icon over a level of 16 segments (8 by 6 pt, 2 apart, one a key step) or a 14 pt label; the floating panel's shadow. D (ours, after the phone's volume that grows out of its edge and the menu bar's own status items): a capsule 24 pt tall that takes the place of the status items in the menu bar, 2 pt from its top and 6 from its end; a 14 pt icon, the 13 pt label in line, an 88 by 4 pt level. D draws nothing over the windows, but over a full screen app without a menu bar it would need the bar to come down, and it is the smallest to read at a glance.",
  "How long it stays: 1.5 s after the last change, for all four (GNOME's 1,500 ms; the classic macOS one stayed about as long), then it is gone at once. While a key repeats, or a key is pressed again before then, the overlay stays where it is: the level moves to the new step in place, the icon follows the level (the speaker's waves), the 1.5 s start again from the last change, and nothing appears again or restarts. A change of another kind (brightness after volume) replaces the content in the same box. It appears and disappears without motion (a fade, if the owner asks for one, would be 100 ms in and out, as GNOME's). Nothing changes on hover, it never takes the focus or a press (the pointer goes through to what is under it), and it is shown on the display with the pointer.",
  "Icons from our set, as near as it has: a keyboard for the keyboard's light (no keyboard with a light), an arrow over a bar for caps lock. The muted speaker, the sun, the microphone with a slash, the headphones and eject exist. Assistive technology hears the change as a status (\"Volume, 56%\"), never a control.",
];

//
// Props.
//

interface CasesProps {
  readonly designs: readonly SystemOverlayDesign[];
  readonly note: string | undefined;
}

interface StripProps {
  readonly design: SystemOverlayDesign;
  readonly isDark: boolean;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-6
`;

const Main = tiwi(Column)`
  gap-3
`;

const Notes = tiwi(Column)`
  w-[392px]
  gap-3
`;

const Controls = tiwi(Column)`
  gap-1.5
`;

const Control = tiwi(Row)`
  items-center
  gap-2
`;

const ControlLabel = tiwi.text`
  w-16
  shrink-0
  text-xs
  text-secondary
`;

const Screen = tiwi.view`
  relative
  w-[1440px]
  h-[900px]
  overflow-hidden
`;

// Each candidate's place on the 1440 by 900 screen: the menu bar is 28 pt, the dock's top 68 pt
// above the screen's bottom.
const Place = tiwi.view`
  absolute

  ${{
    at: {
      top: `
        top-[36px]
        end-2
      `,
      bottom: `
        bottom-20
        start-[604px]
      `,
      square: `
        bottom-[140px]
        start-[620px]
      `,
      bar: `
        top-0.5
        end-1.5
      `,
    },
  }}
`;

const Note = tiwi.text`
  w-[392px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const CasesLayout = tiwi(Column)`
  gap-3
`;

const CasesNote = tiwi.text`
  enter-fade
  w-[1280px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const StripBox = tiwi.view`
  relative
  w-[1280px]
  overflow-hidden
  rounded-xl
  corner-continuous
`;

// The wallpaper's dark part: the poster under a near-black veil.
const Veil = tiwi.view`
  bg-neutral-950/80
`;

const Cells = tiwi(Row)`
  flex-wrap
  items-center
  gap-4
  p-6
`;

// D's cells: a slice of the menu bar, its material over the wallpaper.
const BarSlice = tiwi(Row)`
  w-[232px]
  h-7
  items-center
  justify-end
  pe-1.5
  bg-frosted-2
  backdrop-blur-popup
`;

//
// Component.
//

const Strip: FC<StripProps> = props => {
  const { design, isDark } = props;
  const rows = Math.ceil(CHANGES.length / 5);
  const h = STRIP_PAD * 2 + rows * CELL_H[design] + (rows - 1) * STRIP_GAP;
  const overlay = (c: Change) => (
    <SystemOverlay
      key={c.value}
      design={design}
      announcement={c.announcement}
      icon={c.icon}
      level={c.level}
      label={c.text}
      isMuted={c.isMuted}
      testID={`overlay-${design}-${isDark ? "dark" : "bright"}-${c.value}`}
    />
  );

  return (
    <StripBox style={{ h }}>
      <Poster w={STRIP_W} h={h} seed={isDark ? 6 : 8} label="" />
      {isDark ? <Veil style={{ abs: [0, 0], w: STRIP_W, h }} /> : null}
      <Cells style={{ abs: [0, 0], w: STRIP_W, h }}>
        {CHANGES.map(c => (design === "bar" ? <BarSlice key={c.value} role="none">{overlay(c)}</BarSlice> : overlay(c)))}
      </Cells>
    </StripBox>
  );
};

const Compare: FC = () => {
  const [candidate, setCandidate] = useState<Candidate>("top");
  const [changeId, setChangeId] = useState<ChangeId>("volume-mid");
  const change = CHANGES.find(c => c.value === changeId) ?? CHANGES[0]!;

  return (
    <Layout>
      <Main>
        <Controls>
          <Control>
            <ControlLabel>Design</ControlLabel>
            <SegmentedControl label="Design" options={CANDIDATES} value={candidate} size="small" testID="overlay-design" onChange={setCandidate} />
          </Control>
          <Control>
            <ControlLabel>Change</ControlLabel>
            <SegmentedControl label="Change" options={CHANGE_OPTIONS} value={changeId} size="small" testID="overlay-change" onChange={setChangeId} />
          </Control>
        </Controls>
        <Screen>
          <Desktop layout="bar-and-dock" testID="overlay-desktop" />
          <Place role="none" $at={candidate}>
            <SystemOverlay
              design={DESIGN[candidate]}
              announcement={change.announcement}
              icon={change.icon}
              level={change.level}
              label={change.text}
              isMuted={change.isMuted}
              testID="overlay"
            />
          </Place>
        </Screen>
      </Main>
      <Notes>
        {NOTES.map(n => <Note key={n}>{n}</Note>)}
      </Notes>
    </Layout>
  );
};

const Cases: FC<CasesProps> = props => {
  const { designs, note } = props;

  return (
    <CasesLayout>
      {note === undefined ? null : <CasesNote>{note}</CasesNote>}
      {designs.map(design => (
        <Column key={design} className="gap-1.5">
          <Caption>{design === "pill" ? "A and B: the pill" : design === "square" ? "C: the classic square" : "D: in the menu bar"}</Caption>
          <Strip design={design} isDark={false} />
          <Strip design={design} isDark />
        </Column>
      ))}
    </CasesLayout>
  );
};

export const SystemOverlayCompare = entry("Desktop: system change overlay (compare)", () => <Compare />,
  { group: GROUP, size: [1904, 1040], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const SystemOverlayCases = entry("Desktop: system change overlay, every change in A, B and D (compare)", () => <Cases designs={["pill", "bar"]} note={CASES_NOTE} />,
  { group: GROUP, size: [1328, 760], padding: 24, background: "sunken" });

export const SystemOverlaySquares = entry("Desktop: system change overlay, every change in C (compare)", () => <Cases designs={["square"]} note={undefined} />,
  { group: GROUP, size: [1328, 1040], padding: 24, background: "sunken" });
