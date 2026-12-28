// The app grid launcher put to the owner (T204): four candidates over the desktop prototype, with
// made-up apps (apps.ts). The first entry is live: the Design, Apps, Open and Pointer knobs, the
// dock's Apps button, the keys and the pointer all work, and what was "opened" shows under the
// screen. The others lay the cases side by side, one screen an entry (a snapshot is at most about
// 1,100 pt tall): each candidate with each set of apps, a group open, a filtered grid, no match, a
// very long name and the screen's rounded corners. The research and the reasons are in
// kit/design/app-grid.md.
import { useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { APP_SETS, APP_SET_IDS, type AppSetId } from "./apps.ts";
import { LauncherScreen, type LauncherDesign } from "./launcherScreen.tsx";
import { strings } from "./strings.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

type Shown = "open" | "closed";
type Pointer = "off" | "on";

interface Case {
  readonly design: LauncherDesign;
  readonly set: AppSetId;
  readonly caption: string;
  readonly query?: string;
  readonly selected?: number;
  readonly folder?: string;
  readonly corners?: "r16";
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;

const DESIGNS: { value: LauncherDesign; label: string }[] = [
  { value: "full", label: "A: full screen" },
  { value: "panel", label: "B: panel" },
  { value: "overview", label: "C: overview" },
  { value: "list", label: "D: list" },
];

const SETS = APP_SET_IDS.map(id => ({ value: id, label: APP_SETS[id].label }));
const SHOWN: { value: Shown; label: string }[] = [{ value: "open", label: "Open" }, { value: "closed", label: "Closed" }];
const POINTER: { value: Pointer; label: string }[] = [{ value: "off", label: "Off" }, { value: "on", label: "Under the pointer" }];

const NAMES: Record<LauncherDesign, string> = { full: "A, full screen", panel: "B, panel over the dock", overview: "C, overview", list: "D, list" };

const NOTES = [
  "For the owner to choose (T204): how the desktop shows every installed app. Open it with the dock's Apps button (at the dock's start) or the Launcher switch above; a real shell adds a key. Arrows move the selection over rows and columns, Page Up and Page Down turn pages, Return opens (the app's name shows under the screen), typing filters, Backspace takes a letter back, Escape closes a group, then clears the text, then leaves; a press on empty space or outside the plate leaves. It appears without motion. Apps: made-up names, glyphs of our icon set on colored tiles (we have no app icons yet). Research and reasons: kit/design/app-grid.md.",
  "A (after Launchpad): the whole screen, menu bar and dock included, under the material (T061; it was frosted-1 and a 40 pt blur); a 240 pt field at the top; 7 by 5 cells a page (136 by 124, 80 pt icons, 16 and 12 pt apart); page dots; typing filters the grid in place. B (after Windows 11's Start and ChromeOS's launcher): a 544 by 476 plate of the popup material 8 pt above the dock, the windows untouched; 5 by 4 cells (96 by 88, 48 pt icons); a press outside leaves.",
  "C (after GNOME's overview): the screen under the menu bar, which stays, under A's material (GNOME's is always dark; ours follows the appearance); a 320 pt field over the grid as one surface; 6 by 4 cells a page (GNOME's choice on a 16:10 screen); typing replaces the grid with results headed Apps, where the quick launcher's files, arithmetic and units (T143) would follow. D (after KDE's Kickoff and macOS 26's Apps list): a 720 by 560 plate, the field on top with the keyboard in it, automatic categories in the library's sidebar, every app in the library's list (a template list: 150 apps cost the rows in view).",
  "Groups: one, Utilities, made by the system from nine utilities when there are six or more (Everyday and Loaded); its tile shows nine small icons; Return or a press opens it on a plate over the dimmed grid. Order: the system's apps first, then the rest alphabetically, the group last; a new app takes its alphabetical place (no arranging in this round). Pages, not scrolling, in A, B and C: only the page in view is built (35 tiles at most), so 150 apps need no list. The Pointer knob shows a tile under the pointer with a fill-1; off by default (the pointer never moves the keyboard's selection).",
];

const CASES: readonly Case[] = [
  { design: "full", set: "new", caption: "A, full screen: a new machine's twelve apps" },
  { design: "full", set: "everyday", caption: "A, full screen: an everyday machine (42 apps, the Utilities group last)" },
  { design: "full", set: "loaded", caption: "A, full screen: a loaded machine (148 apps, four pages of 35)" },
  { design: "full", set: "everyday", folder: "utilities", selected: 33, caption: "A, full screen: the Utilities group open over the dimmed grid" },
  { design: "full", set: "loaded", query: "ma", caption: "A, full screen: “ma” typed, the grid filtered in place, the first match selected" },
  { design: "full", set: "everyday", query: "pem", caption: "A, full screen: a very long name, cut with an ellipsis (its whole name is its accessible name)" },
  { design: "full", set: "everyday", corners: "r16", caption: "A, full screen, on a screen with 16 pt rounded corners: the grid stays clear of them" },
  { design: "panel", set: "new", caption: "B, panel over the dock: a new machine's twelve apps" },
  { design: "panel", set: "everyday", caption: "B, panel over the dock: an everyday machine (two pages)" },
  { design: "panel", set: "loaded", caption: "B, panel over the dock: a loaded machine (seven pages of 20)" },
  { design: "panel", set: "everyday", folder: "utilities", selected: 33, caption: "B, panel over the dock: the Utilities group open" },
  { design: "panel", set: "loaded", query: "ma", caption: "B, panel over the dock: “ma” typed" },
  { design: "overview", set: "new", caption: "C, overview: a new machine's twelve apps" },
  { design: "overview", set: "everyday", caption: "C, overview: an everyday machine (two pages)" },
  { design: "overview", set: "loaded", caption: "C, overview: a loaded machine (six pages of 24)" },
  { design: "overview", set: "loaded", query: "ma", caption: "C, overview: “ma” typed, the results in place of the grid" },
  { design: "overview", set: "loaded", query: "zzq", caption: "C, overview: no match" },
  { design: "list", set: "new", caption: "D, list: a new machine's twelve apps" },
  { design: "list", set: "everyday", caption: "D, list: an everyday machine" },
  { design: "list", set: "loaded", caption: "D, list: a loaded machine (148 apps in one list)" },
  { design: "list", set: "loaded", query: "ma", caption: "D, list: “ma” typed" },
];

//
// Props.
//

interface CaseScreenProps {
  readonly item: Case;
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

const Opened = tiwi.text`
  text-xs
  text-secondary
`;

const Note = tiwi.text`
  w-[392px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const Compare: FC = () => {
  const k = useKnobs({
    design: knob<LauncherDesign>("full", DESIGNS.map(d => d.value)),
    apps: knob<AppSetId>("everyday", APP_SET_IDS),
    shown: knob<Shown>("open", ["open", "closed"]),
    pointer: knob<Pointer>("off", ["off", "on"]),
  });
  const [opened, setOpened] = useState<string | undefined>(undefined);

  return (
    <Layout>
      <Main>
        <Controls>
          <Control>
            <ControlLabel>Design</ControlLabel>
            <SegmentedControl label="Design" options={DESIGNS} value={k.design} size="small" testID="grid-design" onChange={v => setKnobs({ design: v })} />
          </Control>
          <Control>
            <ControlLabel>Apps</ControlLabel>
            <SegmentedControl label="Apps" options={SETS} value={k.apps} size="small" testID="grid-apps" onChange={v => setKnobs({ apps: v })} />
          </Control>
          <Control>
            <ControlLabel>Launcher</ControlLabel>
            <SegmentedControl label="Launcher" options={SHOWN} value={k.shown} size="small" testID="grid-shown" onChange={v => setKnobs({ shown: v })} />
          </Control>
          <Control>
            <ControlLabel>Pointer</ControlLabel>
            <SegmentedControl label="Pointer" options={POINTER} value={k.pointer} size="small" isDisabled={k.design === "list"} testID="grid-pointer" onChange={v => setKnobs({ pointer: v })} />
          </Control>
        </Controls>
        <LauncherScreen
          key={`${k.design}-${k.apps}`}
          design={k.design}
          set={APP_SETS[k.apps]}
          isOpen={k.shown === "open"}
          hasWindows
          showsPointer={k.pointer === "on"}
          testID="grid"
          onToggle={isOpen => setKnobs({ shown: isOpen ? "open" : "closed" })}
          onOpen={app => {
            setOpened(app.name);
            setKnobs({ shown: "closed" });
          }}
        />
        <Opened testID="grid-opened">{opened === undefined ? `${NAMES[k.design]}: nothing opened yet` : strings.opened(opened)}</Opened>
      </Main>
      <Notes>
        {NOTES.map(n => <Note key={n}>{n}</Note>)}
      </Notes>
    </Layout>
  );
};

const CaseScreen: FC<CaseScreenProps> = props => {
  const { item } = props;

  return (
    <Main>
      <Caption>{item.caption}</Caption>
      <LauncherScreen
        design={item.design}
        set={APP_SETS[item.set]}
        isOpen
        corners={item.corners}
        initialQuery={item.query}
        initialSelected={item.selected}
        initialFolder={item.folder}
        testID="case"
        onToggle={() => {}}
        onOpen={() => {}}
      />
    </Main>
  );
};

export const AppGridCompare = entry("Desktop: app grid launcher (compare)", () => <Compare />,
  { group: GROUP, size: [1904, 1080], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

const caseEntry = (c: Case) => entry(`Desktop: app grid launcher, ${c.caption}`, () => <CaseScreen item={c} />,
  { group: GROUP, size: [1488, 978], padding: 24, background: "sunken" });

export const AppGridCase01 = caseEntry(CASES[0]!);
export const AppGridCase02 = caseEntry(CASES[1]!);
export const AppGridCase03 = caseEntry(CASES[2]!);
export const AppGridCase04 = caseEntry(CASES[3]!);
export const AppGridCase05 = caseEntry(CASES[4]!);
export const AppGridCase06 = caseEntry(CASES[5]!);
export const AppGridCase07 = caseEntry(CASES[6]!);
export const AppGridCase08 = caseEntry(CASES[7]!);
export const AppGridCase09 = caseEntry(CASES[8]!);
export const AppGridCase10 = caseEntry(CASES[9]!);
export const AppGridCase11 = caseEntry(CASES[10]!);
export const AppGridCase12 = caseEntry(CASES[11]!);
export const AppGridCase13 = caseEntry(CASES[12]!);
export const AppGridCase14 = caseEntry(CASES[13]!);
export const AppGridCase15 = caseEntry(CASES[14]!);
export const AppGridCase16 = caseEntry(CASES[15]!);
export const AppGridCase17 = caseEntry(CASES[16]!);
export const AppGridCase18 = caseEntry(CASES[17]!);
export const AppGridCase19 = caseEntry(CASES[18]!);
export const AppGridCase20 = caseEntry(CASES[19]!);
export const AppGridCase21 = caseEntry(CASES[20]!);
