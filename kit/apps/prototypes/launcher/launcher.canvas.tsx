// The quick launcher put to the owner (T143; research and reasons in kit/design/launcher.md). The
// first entry is the live launcher over the desktop prototype, in one of three forms: typing
// filters the made-up apps and files at once, the arrows move the selection, Return opens (the
// row opened is named beside the screen), Escape clears and then closes. The next entries set the
// cases side by side, two to an entry (a snapshot is at most about 1,100 pt tall), and the last
// shows the rule on late answers frame by frame. The values are made up; calculations and
// conversions are computed (compute.ts).
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { search } from "@rouge-kit/icons";
import { Button, Column, Icon, Row, SegmentedControl } from "@rouge-kit/components";
import { Desktop } from "../desktop/desktop.tsx";
import { FIXTURE as FILES_DB, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES_DB } from "../messages/fixture.ts";
import { LauncherPanel } from "./launcherPanel.tsx";
import type { LauncherDesign } from "./launcherResults.tsx";
import { answerFor, itemsOf, useLauncher, type EmptyShows, type LauncherAnswer, type Opened } from "./useLauncher.ts";
import { appSection, fileSection } from "./search.ts";
import { strings } from "./strings.ts";

//
// Types.
//

type Late = "now" | "late";

interface CaseSpec {
  readonly title: string;
  readonly text: string;
  readonly emptyShows: EmptyShows;
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES_DB}\n${MESSAGES_DB}`;

const DESIGNS: { value: LauncherDesign; label: string }[] = [
  { value: "center", label: "A: panel in the middle" },
  { value: "menu", label: "B: from the bar's search item" },
  { value: "top", label: "C: bar under the menu bar" },
];

const EMPTY_OPTIONS: { value: EmptyShows; label: string }[] = [
  { value: "nothing", label: "Nothing" },
  { value: "recent", label: "Recent apps" },
];

const LATE_OPTIONS: { value: Late; label: string }[] = [
  { value: "now", label: "With the apps" },
  { value: "late", label: "150 ms later" },
];

/** The late knob's delay: the worst the index service may take, and more (D175 says 10 ms). */
const LATE_MS = 150;

const NOTES = [
  "For the owner to choose (T143, Q168): the quick launcher's form and behavior. Type to search the made-up apps (about 40) and files (about 330); calculations (12*(3+4), 2^10, 15% of 80) and conversions (10 km in mi, 72 f, 3 cups to ml, 5 gb in mb) are computed. Down and Up move the selection, Tab and Shift-Tab (or Command-Down and Up) jump between sections, Return opens, Command-Return shows a file in Files, Return on a calculation copies it, Escape clears and then closes. The opened row is named above the screen. A press on a row opens it.",
  "A, in the middle, as Spotlight from 2014 to 2024: 680 pt wide, its top 180 pt down, a 56 pt field with 22 pt text, results on the left and the selected row's preview on the right, a fixed height once there are results, so the panel does not change size while typing. B, hanging from a search item at the menu bar's end, as Spotlight from 2005 to 2013: 440 pt, the section names in a column at the start, 24 pt rows: the smallest and the closest to a menu. C, a bar under the middle of the menu bar, as KRunner's default and Alfred's place: 640 pt, two-line rows of 44 pt, growing down with its rows.",
  "The rule on late answers: with \"Files arrive\" at 150 ms later, the apps are shown at once and the files 150 ms after. They are only ever added under the rows already there, the selection is a row and not a place, and the keys act on the list on screen: move to the third row, wait, press Return, and the third row you saw is the one opened. While a source has not answered, nothing is said under the field (no \"No Results\" that a late file would contradict).",
  "Before anything is typed: the field alone (our recommendation), or the recent apps with nothing selected, so that Return on an empty field opens nothing. One character finds apps only; files from two characters (D175). Nothing changes under the pointer: rows do not highlight on hover, so the pointer resting where the panel appears can never move the selection (launcher.md, \"Hover\"). No motion: the panel appears whole in its first frame and grows without animation.",
];

const CASES: readonly CaseSpec[] = [
  { title: "Nothing typed: the field alone", text: "", emptyShows: "nothing" },
  { title: "Nothing typed: the recent apps, none selected", text: "", emptyShows: "recent" },
  { title: "One character: \"m\" (apps only)", text: "m", emptyShows: "nothing" },
  { title: "A clear best match: \"calen\"", text: "calen", emptyShows: "nothing" },
  { title: "Apps and files: \"pro\"", text: "pro", emptyShows: "nothing" },
  { title: "A calculation: \"12*(3+4)/2\"", text: "12*(3+4)/2", emptyShows: "nothing" },
  { title: "A conversion: \"10 km in mi\"", text: "10 km in mi", emptyShows: "nothing" },
  { title: "No result: \"zzqx\"", text: "zzqx", emptyShows: "nothing" },
  { title: "A very long name: \"quarterly planning\"", text: "quarterly planning", emptyShows: "nothing" },
  { title: "Many results: \"re\" (30 files, then one row for the rest)", text: "re", emptyShows: "nothing" },
];

//
// Props.
//

interface LiveProps {
  readonly design: LauncherDesign;
  readonly emptyShows: EmptyShows;
  readonly late: Late;
  readonly onOpen: (opened: Opened) => void;
  readonly onClose: () => void;
}

interface SearchItemProps {
  readonly isOpen: boolean;
  readonly onPress: () => void;
}

interface CasePairProps {
  readonly cases: readonly CaseSpec[];
}

interface StillProps {
  readonly design: LauncherDesign;
  readonly text: string;
  readonly answer: LauncherAnswer;
  readonly selectedId: string | undefined;
  readonly testID: string;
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

const Note = tiwi.text`
  w-[392px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Controls = tiwi(Column)`
  gap-1.5
`;

const Control = tiwi(Row)`
  items-center
  gap-2
`;

const ControlLabel = tiwi.text`
  w-32
  shrink-0
  text-xs
  text-secondary
`;

const Readout = tiwi.text`
  text-xs
  text-secondary
`;

const Screen = tiwi.view`
  relative
  w-[1440px]
  h-[900px]
  overflow-hidden
`;

// Each candidate's place on the 1440 by 900 screen, under a 28 pt menu bar.
const Place = tiwi.view`
  absolute

  ${{
    at: {
      center: `
        top-[180px]
        start-[380px]
      `,
      menu: `
        top-7
        end-1
      `,
      top: `
        top-7
        start-[400px]
      `,
    },
  }}
`;

// B's search item at the menu bar's end, after the clock: open while its menu is (as a menu title).
const SearchItemBox = tiwi(Row)`
  h-6
  w-7
  items-center
  justify-center
  rounded-md
  corner-continuous

  ${{
    open: "bg-fill-2",
  }}
`;

const CasesLayout = tiwi(Column)`
  gap-3
`;

const CaseBlock = tiwi(Column)`
  gap-1.5
`;

const CaseRow = tiwi(Row)`
  items-start
  gap-3
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

// A slice of the wallpaper under each still, with a strip of the menu bar for B and C.
const Wallpaper = tiwi.view`
  relative
  overflow-hidden
  rounded-xl
  corner-continuous
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]

  ${{
    design: {
      center: "w-[704px]",
      menu: "w-[464px]",
      top: "w-[664px]",
    },
  }}
`;

// A case's slice: the tallest panel (C with a full list, 28 + 441) and a margin.
const CaseWallpaper = tiwi(Wallpaper)`
  h-[476px]
`;

const LateWallpaper = tiwi(Wallpaper)`
  h-[520px]
`;

const BarStrip = tiwi.view`
  absolute
  top-0
  start-0
  end-0
  h-7
  bg-frosted-2
  backdrop-blur-popup
  border-b-hairline
  border-line-1
`;

const StillPlace = tiwi.view`
  absolute

  ${{
    at: {
      center: `
        top-3
        start-3
      `,
      menu: `
        top-7
        start-3
      `,
      top: `
        top-7
        start-3
      `,
    },
  }}
`;

// Four frames of 464 pt, 8 apart: 1,880 pt, inside the stage's 1,904 less 12 a side.
const LateRow = tiwi(Row)`
  items-start
  gap-2
`;

// A frame's caption: the panel's width, wrapping, so that four frames fit side by side.
const LateCaption = tiwi.text`
  w-[464px]
  h-9
  text-xs
  text-secondary
  whitespace-normal
`;

const LateNote = tiwi.text`
  w-[1880px]
  text-xs
  text-tertiary
  whitespace-normal
`;

//
// Component.
//

const SearchItem: FC<SearchItemProps> = props => {
  const { isOpen, onPress } = props;

  return (
    <SearchItemBox role="button" aria-label={strings.search} aria-expanded={isOpen} focusable={false} testID="launcher-search-item" $open={isOpen} onPress={onPress}>
      <Icon icon={search} size={16} stroke={1.75} />
    </SearchItemBox>
  );
};

const Live: FC<LiveProps> = props => {
  const { design, emptyShows, late, onOpen, onClose } = props;
  const launcher = useLauncher({ emptyShows, fileDelayMs: late === "late" ? LATE_MS : 0, onOpen, onClose });

  return (
    <Place role="none" $at={design}>
      <LauncherPanel
        design={design}
        text={launcher.text}
        answer={launcher.answer}
        selectedId={launcher.selectedId}
        shouldAutoFocus
        testID="launcher"
        onChangeText={launcher.setText}
        onKey={launcher.onKey}
        onPress={launcher.openRow}
      />
    </Place>
  );
};

// The desktop behind shows the Files window alone: with the Messages window there, the launcher's
// field taking the focus in the first frame made the Messages thread lay out again a few frames
// later (found by the first-frame check, T143; the Messages prototype's to look at).
const Compare: FC = () => {
  const [design, setDesign] = useState<LauncherDesign>("center");
  const [emptyShows, setEmptyShows] = useState<EmptyShows>("nothing");
  const [late, setLate] = useState<Late>("now");
  const [isOpen, setIsOpen] = useState(true);
  const [opened, setOpened] = useState<Opened | undefined>(undefined);
  const open = (o: Opened) => {
    setOpened(o);
    setIsOpen(false);
  };
  const said = opened ? `${strings.action[opened.action]}: ${opened.item.title} (row ${opened.row} of answer ${opened.seq})` : "Nothing opened yet";

  return (
    <Layout>
      <Main>
        <Controls>
          <Control>
            <ControlLabel>Design</ControlLabel>
            <SegmentedControl label="Design" options={DESIGNS} value={design} size="small" testID="launcher-design" onChange={setDesign} />
          </Control>
          <Control>
            <ControlLabel>Empty field shows</ControlLabel>
            <SegmentedControl label="Empty field shows" options={EMPTY_OPTIONS} value={emptyShows} size="small" testID="launcher-empty" onChange={setEmptyShows} />
          </Control>
          <Control>
            <ControlLabel>Files arrive</ControlLabel>
            <SegmentedControl label="Files arrive" options={LATE_OPTIONS} value={late} size="small" testID="launcher-late" onChange={setLate} />
          </Control>
          <Control>
            <ControlLabel>Launcher</ControlLabel>
            <Button size="small" isDisabled={isOpen} testID="launcher-open" onPress={() => setIsOpen(true)}>Open Launcher</Button>
            <Readout testID="launcher-opened">{said}</Readout>
          </Control>
        </Controls>
        <Screen>
          <Desktop layout="bar-and-dock" initialFocus="files" showsFocusedOnly statusEnd={design === "menu" ? <SearchItem isOpen={isOpen} onPress={() => setIsOpen(!isOpen)} /> : undefined} testID="launcher-desktop" />
          {isOpen ? <Live key={design} design={design} emptyShows={emptyShows} late={late} onOpen={open} onClose={() => setIsOpen(false)} /> : null}
        </Screen>
      </Main>
      <Notes>
        {NOTES.map(n => <Note key={n}>{n}</Note>)}
      </Notes>
    </Layout>
  );
};

const Still: FC<StillProps> = props => {
  const { design, text, answer, selectedId, testID } = props;
  const nothing = () => undefined;

  return (
    <LauncherPanel
      design={design}
      text={text}
      answer={answer}
      selectedId={selectedId}
      testID={testID}
      onChangeText={nothing}
      onKey={nothing}
      onPress={nothing}
    />
  );
};

const CasePair: FC<CasePairProps> = props => {
  const { cases } = props;

  return (
    <CasesLayout>
      {cases.map((c, k) => {
        const answer = answerFor(1, c.text, c.emptyShows, 0);
        const selectedId = c.text === "" ? undefined : itemsOf(answer.sections)[0]?.id;
        return (
          <CaseBlock key={c.title}>
            <Caption>{c.title}</Caption>
            <CaseRow>
              {DESIGNS.map((d) => (
                <CaseWallpaper key={d.value} role="none" $design={d.value}>
                  {d.value === "center" ? null : <BarStrip role="none" />}
                  <StillPlace role="none" $at={d.value}>
                    <Still design={d.value} text={c.text} answer={answer} selectedId={selectedId} testID={`case-${k}-${d.value}`} />
                  </StillPlace>
                </CaseWallpaper>
              ))}
            </CaseRow>
          </CaseBlock>
        );
      })}
    </CasesLayout>
  );
};

// The rule on late answers, frame by frame, in B: "re" typed, Down pressed twice; the files'
// answer 150 ms later; Return. Then what the rule forbids, for comparison.
const LateFrames: FC = () => {
  const text = "re";
  const apps = appSection(text)!;
  const files = fileSection(text)!;
  const first: LauncherAnswer = { seq: 3, query: text, sections: [apps], isComplete: false };
  const second: LauncherAnswer = { ...first, sections: [apps, files], isComplete: true };
  const forbidden: LauncherAnswer = { ...first, sections: [{ ...files, items: files.items.slice(0, 2) }, apps], isComplete: true };
  const third = apps.items[2]!.id;
  const frames: { title: string; answer: LauncherAnswer; selected: string; id: string }[] = [
    { title: "1. \"re\" typed (answer 3), Down twice: the third row", answer: first, selected: third, id: "late-1" },
    { title: "2. 150 ms later: the files join under the apps", answer: second, selected: third, id: "late-2" },
    { title: `3. Return opens ${apps.items[2]!.title}, row 3 of answer 3`, answer: second, selected: third, id: "late-3" },
    { title: "Forbidden: a late answer put above moves another row under the selection", answer: forbidden, selected: apps.items[0]!.id, id: "late-bad" },
  ];

  return (
    <CasesLayout>
      <LateNote>
        The rule (the owner, through D175): the list on screen when a key is pressed is the list the key acts on. Late rows are only added under the rows shown, the selection is a row and not a place, and Return names the answer and the row it opened. The last frame is what GNOME's overview can do (a provider higher in the order answers late and takes the first place) and what the owner saw Siri do: it is drawn only to show what the rule prevents.
      </LateNote>
      <LateRow>
        {frames.map((f) => (
          <CaseBlock key={f.id}>
            <LateCaption>{f.title}</LateCaption>
            <LateWallpaper role="none" $design="menu">
              <BarStrip role="none" />
              <StillPlace role="none" $at="menu">
                <Still design="menu" text={text} answer={f.answer} selectedId={f.selected} testID={f.id} />
              </StillPlace>
            </LateWallpaper>
          </CaseBlock>
        ))}
      </LateRow>
    </CasesLayout>
  );
};

export const LauncherCompare = entry("Desktop: quick launcher (compare)", () => <Compare />,
  { group: GROUP, size: [1904, 1060], padding: 24, background: "sunken", db: FIXTURE, now: NOW, moving: ["launcher-field"] });

export const LauncherCasesEmpty = entry("Desktop: quick launcher, nothing typed (compare)", () => <CasePair cases={CASES.slice(0, 2)} />,
  { group: GROUP, size: [1904, 1060], padding: 24, background: "sunken" });

export const LauncherCasesTyping = entry("Desktop: quick launcher, one character and a best match (compare)", () => <CasePair cases={CASES.slice(2, 4)} />,
  { group: GROUP, size: [1904, 1060], padding: 24, background: "sunken" });

export const LauncherCasesMixed = entry("Desktop: quick launcher, apps with files and a calculation (compare)", () => <CasePair cases={CASES.slice(4, 6)} />,
  { group: GROUP, size: [1904, 1060], padding: 24, background: "sunken" });

export const LauncherCasesNone = entry("Desktop: quick launcher, a conversion and no result (compare)", () => <CasePair cases={CASES.slice(6, 8)} />,
  { group: GROUP, size: [1904, 1060], padding: 24, background: "sunken" });

export const LauncherCasesLong = entry("Desktop: quick launcher, a long name and many results (compare)", () => <CasePair cases={CASES.slice(8, 10)} />,
  { group: GROUP, size: [1904, 1060], padding: 24, background: "sunken" });

export const LauncherLate = entry("Desktop: quick launcher, a late answer (compare)", () => <LateFrames />,
  { group: GROUP, size: [1904, 700], padding: 12, background: "sunken" });
