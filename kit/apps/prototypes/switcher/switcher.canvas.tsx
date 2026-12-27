// The round for the key that switches between apps and windows (T2208): one screen to play, and
// each state held still for its picture. A canvas window hears a key go down and never come up, so
// letting go of Command is a key and a button of its own here.
import { useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Button, SegmentedControl } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";
import { switchApps, type SwitchApp } from "./switch-apps.ts";
import { SCREEN_H, SCREEN_W, SwitcherDesktop, type SwitcherLook } from "./switcherDesktop.tsx";
import { useSwitcher, type SwitchHeld, type SwitchUnit } from "./useSwitcher.ts";

//
// Constants.
//

const GROUP = "Prototypes/Switcher";
const OPTIONS = { group: GROUP, size: [SCREEN_W, SCREEN_H] as [number, number], db: `${FILES}\n${MESSAGES}`, now: NOW };
const PLAY = { ...OPTIONS, size: [1488, 1052] as [number, number] };

const LOOKS: { value: SwitcherLook; label: string }[] = [{ value: "row", label: "A: a row of icons" }, { value: "list", label: "B: a list" }];
const UNITS: { value: SwitchUnit; label: string }[] = [{ value: "apps", label: "Apps (Command-Tab)" }, { value: "windows", label: "Windows (Alt-Tab on Windows)" }];
const COUNTS = [
  { value: "14", label: "14 apps" }, { value: "4", label: "4" }, { value: "20", label: "20" }, { value: "30", label: "30" },
  { value: "1", label: "1" }, { value: "0", label: "None" },
];
const KEYS = ["Tab", "ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Escape", "Enter", "`", "~"];

const FEW = switchApps(4);
const FULL = switchApps(14);
// Mail asks for the person and Photos does not answer.
const MARKED: readonly SwitchApp[] = FULL.map(a => (a.id === "mail" ? { ...a, mark: "asks" } : a.id === "photos" ? { ...a, mark: "stuck" } : a));
// Notes in front, with its two windows.
const NOTES_FRONT: readonly SwitchApp[] = [FULL[2]!, ...FULL.filter((_, i) => i !== 2)];
// Mail, which is on the second desktop, was used last.
const FROM_OTHER: readonly SwitchApp[] = [FULL[3]!, ...FULL.filter((_, i) => i !== 3)];
const STUCK_FRONT: readonly SwitchApp[] = [{ ...FULL[2]!, mark: "stuck" }, ...FULL.filter((_, i) => i !== 2)];

const shown = (index: number): SwitchHeld => ({ index, isShown: true });

//
// Props.
//

interface StillProps {
  readonly apps: readonly SwitchApp[];
  readonly look?: SwitcherLook;
  readonly unit?: SwitchUnit;
  readonly held?: SwitchHeld;
}

interface PlayedProps {
  readonly apps: readonly SwitchApp[];
  readonly look: SwitcherLook;
  readonly unit: SwitchUnit;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const ScreenBox = tiwi.view`
  overflow-hidden
`;

const Controls = tiwi.view`
  flex
  flex-row
  flex-wrap
  items-center
  gap-2
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[1440px]
`;

//
// Component.
//

const Still: FC<StillProps> = props => {
  const { apps, look = "row", unit = "apps", held } = props;
  const switcher = useSwitcher(apps, unit, held);
  return <SwitcherDesktop switcher={switcher} look={look} />;
};

const Played: FC<PlayedProps> = props => {
  const { apps, look, unit } = props;
  const switcher = useSwitcher(apps, unit, undefined);
  const { step, move, letGo, cancel, tap, cycleWindow } = switcher;
  const [down, setDown] = useState(false);
  const isDown = switcher.held !== undefined;
  // Up and Down go a line in the list; in the row they do nothing.
  const onKey = (e: { key: string; shift: boolean }) => {
    setDown(false);
    if (e.key === "Tab") {
      step(e.shift ? -1 : 1);
    } else if (e.key === "`" || e.key === "~") {
      if (!isDown) {
        cycleWindow(e.shift ? -1 : 1);
      }
    } else if (e.key === "Escape") {
      cancel();
    } else if (e.key === "Enter") {
      letGo();
    } else if (look === "row" ? e.key === "ArrowLeft" || e.key === "ArrowRight" : e.key === "ArrowUp" || e.key === "ArrowDown") {
      move(e.key === "ArrowLeft" || e.key === "ArrowUp" ? -1 : 1);
    }
  };

  return (
    <Page focusable autoFocus keys={KEYS} onKeyDown={onKey} role="group" aria-label="Try the switcher" testID="switcher-page">
      <Controls>
        <Button size="small" testID="play-tap" onPress={tap}>Tap ⌘Tab</Button>
        <Button size="small" testID="play-next" onPress={() => step(1)}>⌘Tab, keep ⌘ down</Button>
        <Button size="small" testID="play-previous" onPress={() => step(-1)}>⇧⌘Tab</Button>
        <Button size="small" testID="play-release" isDisabled={!isDown && !down} onPress={letGo}>Let go of ⌘</Button>
        <Button size="small" testID="play-escape" onPress={cancel}>Escape</Button>
        <Button size="small" testID="play-window" onPress={() => cycleWindow(1)}>⌘` (next window)</Button>
      </Controls>
      <ScreenBox style={{ w: SCREEN_W, h: SCREEN_H }}>
        <SwitcherDesktop switcher={switcher} look={look} />
      </ScreenBox>
      <Note>Keys, after a press on one of the buttons above the screen: Tab and Shift-Tab hold ⌘ and step; Return lets go of ⌘; Escape takes it back; the arrows move; ` goes to the next window of the app in front. The panel comes 150 ms after the first Tab. A press on an icon chooses it, a press outside the panel cancels, and the pointer resting on the panel changes nothing.</Note>
    </Page>
  );
};

//
// Entries.
//

export const Play = entry("Switcher: play it", () => {
  const k = useKnobs({
    look: knob<SwitcherLook>("row", LOOKS.map(o => o.value)),
    unit: knob<SwitchUnit>("apps", UNITS.map(o => o.value)),
    apps: knob("14", COUNTS.map(o => o.value)),
  });
  return (
    <Page>
      <Controls>
        <SegmentedControl options={LOOKS} value={k.look} onChange={v => setKnobs({ look: v })} label="Look" size="small" testID="play-look" />
        <SegmentedControl options={UNITS} value={k.unit} onChange={v => setKnobs({ unit: v })} label="What it goes between" size="small" testID="play-unit" />
        <SegmentedControl options={COUNTS} value={k.apps} onChange={v => setKnobs({ apps: v })} label="How many apps" size="small" testID="play-count" />
      </Controls>
      <Played key={`${k.apps}-${k.unit}`} apps={switchApps(Number(k.apps))} look={k.look} unit={k.unit} />
    </Page>
  );
}, PLAY);

export const TapBefore = entry("01 Before a quick tap", () => <Still apps={FULL} />, OPTIONS);
export const TapAfter = entry("02 After a quick tap: no panel", () => <Still apps={[FULL[1]!, FULL[0]!, ...FULL.slice(2)]} />, OPTIONS);

export const RowHeld = entry("03 A: held, the app used before", () => <Still apps={FULL} held={shown(1)} />, OPTIONS);
export const RowOn = entry("04 A: three steps further", () => <Still apps={FULL} held={shown(4)} />, OPTIONS);
export const RowBack = entry("05 A: Shift first, the last one", () => <Still apps={FULL} held={shown(13)} />, OPTIONS);
export const RowFew = entry("06 A: four apps", () => <Still apps={FEW} held={shown(1)} />, OPTIONS);
export const RowMany = entry("07 A: twenty apps", () => <Still apps={switchApps(20)} held={shown(17)} />, OPTIONS);
export const RowPast = entry("08 A: thirty apps, a second row", () => <Still apps={switchApps(30)} held={shown(25)} />, OPTIONS);
export const RowOne = entry("09 A: one app", () => <Still apps={switchApps(1)} held={shown(0)} />, OPTIONS);
export const None = entry("10 No app: nothing comes", () => <Still apps={[]} />, OPTIONS);
export const RowMarks = entry("11 A: one asks for you, one does not answer", () => <Still apps={MARKED} held={shown(3)} />, OPTIONS);
// The longest name, under the first tile and under the last.
const LONG = switchApps(30)[29]!;

export const Stuck = entry("12 The app in front does not answer: the key works", () => <Still apps={STUCK_FRONT} held={shown(1)} />, OPTIONS);

export const WindowFirst = entry("13 Two windows of one app", () => <Still apps={NOTES_FRONT} />, OPTIONS);
export const WindowNext = entry("14 After Command-`: the other one", () => (
  <Still apps={[{ ...NOTES_FRONT[0]!, windows: [...NOTES_FRONT[0]!.windows].reverse() }, ...NOTES_FRONT.slice(1)]} />
), OPTIONS);

export const OtherChosen = entry("15 A: choosing an app on another desktop", () => <Still apps={FULL} held={shown(3)} />, OPTIONS);
export const OtherThere = entry("16 Let go: its desktop comes", () => <Still apps={FROM_OTHER} />, OPTIONS);

export const ListHeld = entry("17 B, apps: held, the app used before", () => <Still apps={FULL} look="list" held={shown(1)} />, OPTIONS);
export const ListBack = entry("18 B, apps: Shift first, the last one", () => <Still apps={FULL} look="list" held={shown(13)} />, OPTIONS);
export const ListFew = entry("19 B, apps: four", () => <Still apps={FEW} look="list" held={shown(1)} />, OPTIONS);
export const ListPast = entry("20 B, apps: thirty, two columns", () => <Still apps={switchApps(30)} look="list" held={shown(25)} />, OPTIONS);
export const ListMarks = entry("21 B, apps: the marks", () => <Still apps={MARKED} look="list" held={shown(3)} />, OPTIONS);
export const ListWindows = entry("22 B, windows: Alt-Tab to a second window", () => <Still apps={NOTES_FRONT} look="list" unit="windows" held={shown(1)} />, OPTIONS);
export const RowWindows = entry("23 A, windows: Alt-Tab to a second window", () => <Still apps={NOTES_FRONT} unit="windows" held={shown(1)} />, OPTIONS);

export const LongFirst = entry("24 A: a long name under the first", () => <Still apps={[LONG, ...FULL.slice(0, 13)]} held={shown(0)} />, OPTIONS);
export const LongLast = entry("25 A: a long name under the last", () => <Still apps={[...FULL.slice(0, 13), LONG]} held={shown(13)} />, OPTIONS);
