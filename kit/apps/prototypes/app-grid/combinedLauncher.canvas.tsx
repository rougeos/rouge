// The combined launcher put to the owner (T219): the app grid's panel (T204's B) with the quick
// launcher's large field and results (T143), over the desktop prototype. The first entry is live:
// the Opened from, Apps, Files, Selection and Open switches, the dock's Apps button, the keys and
// the pointer all work, and what was opened shows under the screen. The others lay the cases out,
// one screen an entry. The reasons are in kit/design/app-grid.md, "The combined launcher".
import { useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { strings as launcherStrings } from "../launcher/strings.ts";
import { APP_SETS, APP_SET_IDS, type AppSetId } from "./apps.ts";
import { CombinedScreen } from "./combinedScreen.tsx";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

/** Where it was opened from: the dock's button, a key, or a key with a dock that hides itself. */
type From = "dock" | "key" | "hidden";
type Late = "now" | "late";
type Selection = "none" | "first";
type Shown = "open" | "closed";

interface Case {
  readonly set: AppSetId;
  readonly caption: string;
  readonly from?: From;
  readonly query?: string;
  readonly selected?: number;
  readonly folder?: string;
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;

const FROM: { value: From; label: string }[] = [
  { value: "dock", label: "The dock's button" },
  { value: "key", label: "A key" },
  { value: "hidden", label: "A key, the dock hidden" },
];
const SETS = APP_SET_IDS.map(id => ({ value: id, label: APP_SETS[id].label }));
const LATE: { value: Late; label: string }[] = [{ value: "now", label: "With the apps" }, { value: "late", label: "150 ms late" }];
const SELECTION: { value: Selection; label: string }[] = [{ value: "none", label: "Nothing selected" }, { value: "first", label: "The first app selected" }];
const SHOWN: { value: Shown; label: string }[] = [{ value: "open", label: "Open" }, { value: "closed", label: "Closed" }];

const NOTES = [
  "For the owner (T219): the app grid's panel B with the quick launcher's search, as the owner asked after seeing both: one panel to find an app or a file, a little like Windows' Start. Open it with the dock's Apps button or the Launcher switch. The field has the keyboard as soon as it opens: type at once. Nothing typed: the apps in pages, as B. Typed: the quick launcher's results in place of the grid (apps first, then files; arithmetic and units on top; one character finds apps only). Research and reasons: kit/design/app-grid.md, “The combined launcher”.",
  "Keys. Nothing typed: nothing is selected, so Return opens nothing (the Selection switch tries the other way); Down, Left or Right enter the grid at the page's first app, the arrows move over it, Up from its top row goes back to the field; Page Up and Page Down turn pages; Return opens; Escape closes a group, then the launcher. Typed: Up and Down move in the results, Tab between sections, Left and Right move the caret; Return opens (a calculation is copied); Escape clears the text, back to the grid. A press outside leaves.",
  "Its size: 560 by 488, the same with the grid and with the results, so nothing jumps while typing: the field 56 pt with 22 pt text (the quick launcher's A), a hairline, then 432 pt for 5 by 4 cells (96 by 88, 48 pt icons) and the page dots, or the results list at the same height. Its place: from the dock's button, centered 8 pt above the dock; from a key, or with a dock that hides itself (drawn here without the dock), in the middle of the screen. No motion; nothing changes under the pointer.",
];

const CASES: readonly Case[] = [
  { set: "new", caption: "nothing typed, a new machine's twelve apps, nothing selected" },
  { set: "everyday", caption: "nothing typed, an everyday machine (42 apps, two pages)" },
  { set: "loaded", caption: "nothing typed, a loaded machine (148 apps, seven pages of 20)" },
  { set: "everyday", selected: 0, caption: "after Down: the first app selected, the caret still in the field" },
  { set: "loaded", query: "m", caption: "one character: apps only, the first selected" },
  { set: "loaded", query: "ma", caption: "“ma”: apps, then files, in place of the grid at the same size" },
  { set: "everyday", query: "2+2*3", caption: "a calculation: one row, Return copies it" },
  { set: "everyday", query: "zzqx", caption: "no result" },
  { set: "everyday", folder: "utilities", selected: 33, caption: "the Utilities group open" },
  { set: "everyday", from: "key", caption: "opened by a key: in the middle of the screen" },
  { set: "everyday", from: "hidden", query: "ma", caption: "a dock that hides itself (drawn without it): in the middle of the screen" },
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
  w-20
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
  text-tertiary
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
    from: knob<From>("dock", FROM.map(f => f.value)),
    apps: knob<AppSetId>("everyday", APP_SET_IDS),
    files: knob<Late>("now", ["now", "late"]),
    selection: knob<Selection>("none", ["none", "first"]),
    shown: knob<Shown>("open", ["open", "closed"]),
  });
  const [opened, setOpened] = useState<string | undefined>(undefined);

  return (
    <Layout>
      <Main>
        <Controls>
          <Control>
            <ControlLabel>Opened from</ControlLabel>
            <SegmentedControl label="Opened from" options={FROM} value={k.from} size="small" testID="combined-from" onChange={v => setKnobs({ from: v })} />
          </Control>
          <Control>
            <ControlLabel>Apps</ControlLabel>
            <SegmentedControl label="Apps" options={SETS} value={k.apps} size="small" testID="combined-apps" onChange={v => setKnobs({ apps: v })} />
          </Control>
          <Control>
            <ControlLabel>Files</ControlLabel>
            <SegmentedControl label="Files" options={LATE} value={k.files} size="small" testID="combined-files" onChange={v => setKnobs({ files: v })} />
          </Control>
          <Control>
            <ControlLabel>Selection</ControlLabel>
            <SegmentedControl label="Selection" options={SELECTION} value={k.selection} size="small" testID="combined-selection" onChange={v => setKnobs({ selection: v })} />
          </Control>
          <Control>
            <ControlLabel>Launcher</ControlLabel>
            <SegmentedControl label="Launcher" options={SHOWN} value={k.shown} size="small" testID="combined-shown" onChange={v => setKnobs({ shown: v })} />
          </Control>
        </Controls>
        <CombinedScreen
          key={`${k.apps}-${k.selection}-${k.from}`}
          set={APP_SETS[k.apps]}
          place={k.from === "dock" ? "dock" : "middle"}
          hasDock={k.from !== "hidden"}
          isOpen={k.shown === "open"}
          hasWindows
          shouldSelectFirst={k.selection === "first"}
          fileDelayMs={k.files === "late" ? 150 : 0}
          isLive
          testID="combined"
          onDockButton={() => setKnobs(k.shown === "open" ? { shown: "closed" } : { shown: "open", from: "dock" })}
          onClose={() => setKnobs({ shown: "closed" })}
          onOpen={(name, action) => {
            setOpened(`${launcherStrings.action[action]}: ${name}`);
            setKnobs({ shown: "closed" });
          }}
        />
        <Opened testID="combined-opened">{opened ?? "Nothing opened yet"}</Opened>
      </Main>
      <Notes>
        {NOTES.map(n => <Note key={n}>{n}</Note>)}
      </Notes>
    </Layout>
  );
};

const CaseScreen: FC<CaseScreenProps> = props => {
  const { item } = props;
  const from = item.from ?? "dock";

  return (
    <Main>
      <Caption>{`Combined launcher: ${item.caption}`}</Caption>
      <CombinedScreen
        set={APP_SETS[item.set]}
        place={from === "dock" ? "dock" : "middle"}
        hasDock={from !== "hidden"}
        isOpen
        fileDelayMs={0}
        initialQuery={item.query}
        initialSelected={item.selected}
        initialFolder={item.folder}
        testID="case"
        onDockButton={() => {}}
        onClose={() => {}}
        onOpen={() => {}}
      />
    </Main>
  );
};

export const CombinedLauncherCompare = entry("Desktop: combined launcher (compare)", () => <Compare />,
  { group: GROUP, size: [1904, 1080], padding: 24, background: "sunken", db: FIXTURE, now: NOW, moving: ["combined-launcher-field"] });

const caseEntry = (c: Case) => entry(`Desktop: combined launcher, ${c.caption}`, () => <CaseScreen item={c} />,
  { group: GROUP, size: [1488, 978], padding: 24, background: "sunken" });

export const CombinedLauncherCase01 = caseEntry(CASES[0]!);
export const CombinedLauncherCase02 = caseEntry(CASES[1]!);
export const CombinedLauncherCase03 = caseEntry(CASES[2]!);
export const CombinedLauncherCase04 = caseEntry(CASES[3]!);
export const CombinedLauncherCase05 = caseEntry(CASES[4]!);
export const CombinedLauncherCase06 = caseEntry(CASES[5]!);
export const CombinedLauncherCase07 = caseEntry(CASES[6]!);
export const CombinedLauncherCase08 = caseEntry(CASES[7]!);
export const CombinedLauncherCase09 = caseEntry(CASES[8]!);
export const CombinedLauncherCase10 = caseEntry(CASES[9]!);
export const CombinedLauncherCase11 = caseEntry(CASES[10]!);
