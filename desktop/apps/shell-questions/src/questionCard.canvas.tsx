// The dialog of an app's first start (T1734) over a plain desktop. The dialog is the one that ships;
// the app and what it asks for are made up, and nothing is saved.
import { useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Button, Column, Preview, Row, SegmentedControl } from "@rouge-kit/components";
import { approvedIconFakes, approvedIconFile } from "@rouge-kit/components/canvas-icons";
import { Fakes, fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { folderWord } from "./folderChoice.ts";
import { QuestionCard } from "./questionCard.tsx";
import type { AskedFolder } from "@rouge-kit/system";
import type { QuestionView } from "./questionFlow.ts";
import { useQuestionIcon } from "./useQuestionIcon.ts";

//
// Types.
//

type Behind = "bright" | "dark";

interface FolderCase {
  readonly title: string;
  readonly folders?: readonly AskedFolder[];
  readonly reason?: string;
  readonly isUpdate?: boolean;
  readonly isRunning?: boolean;
  /** The system takes one answer for all of the folders, as one from before T3235 does. */
  readonly isOneSwitch?: boolean;
}

//
// Constants.
//

const BEHIND_CHOICES: { value: Behind; label: string }[] = [
  { value: "bright", label: "Bright Wallpaper" },
  { value: "dark", label: "Dark Wallpaper" },
];

const ALLOWED = ["files", "camera", "notifications"];
const VIEW: QuestionView = {
  question: {
    number: "1",
    kind: "first",
    id: "Photos",
    name: "Photos",
    nameFrom: "source",
    source: "Flathub",
    maker: "confirmed",
    publisher: "example.org",
    risks: [],
    isRunning: false,
    permissions: [
      { word: "files", isOn: true },
      { word: "camera", isOn: true, reason: "To take pictures for your albums" },
      { word: "notifications", isOn: true },
    ],
  },
  isAsked: false,
  isSaid: false,
  reached: 0,
  isDefault: true,
  allowed: new Set(ALLOWED),
  isFailed: false,
  drawing: 0,
};

const write = (...names: string[]): AskedFolder[] => names.map(name => ({ name, level: "write" }));
const read = (...names: string[]): AskedFolder[] => names.map(name => ({ name, level: "read" }));

const FOLDER_CASES: readonly FolderCase[] = [
  { title: "All folders, as today" },
  { title: "One folder", folders: write("xdg-download") },
  { title: "Two folders", folders: write("xdg-documents", "xdg-download") },
  { title: "Three folders", folders: write("xdg-documents", "xdg-download", "~/files/Projects") },
  { title: "Five folders", folders: write("xdg-documents", "xdg-download", "~/files/Projects", "xdg-pictures", "xdg-music") },
  { title: "One, only seen", folders: read("xdg-download") },
  { title: "Five, only seen", folders: read("xdg-documents", "xdg-download", "xdg-pictures", "xdg-videos", "xdg-desktop") },
  { title: "All, only seen", folders: read("files") },
  { title: "Some only seen", folders: [...read("xdg-documents"), ...write("xdg-download")] },
  { title: "Many, some only seen", folders: [...read("xdg-documents"), ...write("xdg-download"), ...read("xdg-pictures", "xdg-videos"), ...write("xdg-music")] },
  { title: "One changed, the rest seen", folders: [...write("xdg-download"), ...read("files")] },
  { title: "A folder inside another", folders: write("xdg-documents/Zoom") },
  { title: "Inside one that is only seen", folders: [...read("xdg-documents"), ...write("xdg-documents/Zoom")] },
  { title: "A folder of the app’s naming", folders: write("~/files/Games") },
  { title: "A very long name", folders: write("xdg-documents/Everything this application has ever exported for you") },
  { title: "Another script", folders: write("xdg-documents/مستنداتي الخاصة", "xdg-pictures/家族の写真") },
  { title: "A name that imitates our words", folders: write("xdg-download/x” in Documents. Read files in “y") },
  { title: "With the app’s reason", folders: write("xdg-pictures"), reason: "To save the albums you export" },
  { title: "New folders and long names", folders: [
    ...write("~/files/Photographs from the family reunion in Lisbon"), ...read("xdg-documents/Everything this application has ever exported for you"),
    { name: "xdg-videos/Photos and recordings from every device you own", level: "write", willBeMade: true },
  ] },
  { title: "Eight folders, the list scrolls", folders: [...write("xdg-documents", "xdg-download", "~/files/Projects"), ...read("xdg-pictures", "xdg-music"), ...write("xdg-desktop"), { name: "xdg-videos", level: "write", willBeMade: true }, ...write("~/files/Scans")] },
  { title: "Older system: one folder", folders: write("xdg-download"), isOneSwitch: true },
  { title: "Older system: two folders", folders: [...write("xdg-download"), ...read("xdg-documents")], reason: "To save the albums you export", isOneSwitch: true },
  { title: "Older system: eight folders", folders: [...write("xdg-documents", "xdg-download", "~/files/Projects"), ...read("xdg-pictures", "xdg-music"), ...write("xdg-desktop"), { name: "xdg-videos", level: "write", willBeMade: true }, ...write("~/files/Scans")], isOneSwitch: true },
  { title: "Older system: a long name", folders: [...write("~/files/Photographs from the family reunion in Lisbon"), { name: "xdg-videos/Photos and recordings from every device you own", level: "write", willBeMade: true }], isOneSwitch: true },
  { title: "Running app", folders: write("xdg-download"), isRunning: true },
  { title: "A new version asks for more", folders: write("xdg-documents"), isUpdate: true },
];

const viewOf = (c: FolderCase): QuestionView => ({
  ...VIEW,
  allowed: new Set([...ALLOWED, ...(c.folders ?? []).map(folder => folderWord(folder.name))]),
  question: {
    ...VIEW.question,
    kind: c.isUpdate ? "update" : "first",
    isRunning: c.isRunning === true,
    permissions: c.isUpdate
      ? [{ word: "files", isOn: true, folders: c.folders, takesEachFolder: c.isOneSwitch !== true }]
      : [{ word: "files", isOn: true, folders: c.folders, takesEachFolder: c.isOneSwitch !== true, reason: c.reason }, { word: "camera", isOn: true }, { word: "notifications", isOn: true }],
  },
});

//
// Props.
//

interface DeskProps {
  readonly view: QuestionView;
  readonly behind: Behind;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Screen = tiwi(Column)`
  w-[1280px]
  h-[800px]
  items-center
  justify-center
  rounded-[16px]
  corner-continuous
  overflow-hidden
  bg-linear-to-br

  ${{
    bright: `
      from-[#fdf3c4]
      via-[#f7c9d8]
      to-[#bfe3f7]
    `,
    dark: `
      from-[#101820]
      via-[#2a1f3d]
      to-[#3b2418]
    `,
  }}
`;

const Sheet = tiwi(Row)`
  flex-wrap
  items-start
  gap-6
  w-[1650px]
`;

const Case = tiwi(Column)`
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Controls = tiwi(Row)`
  flex-wrap
  items-center
  gap-4
`;

//
// Component.
//

const Desk: FC<DeskProps> = props => {
  const { view, behind } = props;
  const [isAsking, setIsAsking] = useState(true);
  const [allowed, setAllowed] = useState<ReadonlySet<string>>(view.allowed);
  const change = (word: string, isAllowed: boolean) => setAllowed(now => new Set(isAllowed ? [...now, word] : [...now].filter(w => w !== word)));
  const end = () => setIsAsking(false);

  return (
    <Screen role="none" $bright={behind === "bright"} $dark={behind === "dark"}>
      <Fakes fakes={[...approvedIconFakes(), fake(useQuestionIcon, () => ({ icon: approvedIconFile("Photos") }))]}>
        {isAsking
          ? <QuestionCard view={{ ...view, allowed }} onChange={change} onAnswer={end} onRefuse={end} onClose={end} onMove={() => {}} />
          : <Button onPress={() => setIsAsking(true)}>Ask Again</Button>}
      </Fakes>
    </Screen>
  );
};

//
// Entries.
//

export const FirstDialog = entry("App’s first dialog", () => {
  const k = useKnobs({ behind: knob<Behind>("bright", ["bright", "dark"]) });
  return (
    <Preview>
      <Page>
        <Desk view={VIEW} behind={k.behind} />
        <Controls role="none">
          <SegmentedControl label="Behind" size="small" options={BEHIND_CHOICES} value={k.behind} onChange={v => setKnobs({ behind: v })} />
        </Controls>
      </Page>
    </Preview>
  );
}, { group: "Desktop/Questions", size: "content" });

export const FolderDialog = entry("App’s first dialog: folders", () => {
  const titles = FOLDER_CASES.map(c => c.title);
  const k = useKnobs({ asks: knob(titles[1]!, titles), behind: knob<Behind>("bright", ["bright", "dark"]) });
  const shown = FOLDER_CASES.find(c => c.title === k.asks) ?? FOLDER_CASES[0]!;
  return (
    <Preview>
      <Page>
        <Desk key={shown.title} view={viewOf(shown)} behind={k.behind} />
        <Controls role="none">
          <SegmentedControl label="Behind" size="small" options={BEHIND_CHOICES} value={k.behind} onChange={v => setKnobs({ behind: v })} />
        </Controls>
      </Page>
    </Preview>
  );
}, { group: "Desktop/Questions", size: "content" });

export const FolderCases = entry("App’s first dialog: every folder case", () => (
  <Preview>
    <Fakes fakes={[...approvedIconFakes(), fake(useQuestionIcon, () => ({ icon: approvedIconFile("Photos") }))]}>
      <Sheet role="none">
        {FOLDER_CASES.filter(c => c.isOneSwitch !== true).map(c => (
          <Case key={c.title} role="none">
            <Caption>{c.title}</Caption>
            <QuestionCard view={viewOf(c)} onChange={() => {}} onAnswer={() => {}} onRefuse={() => {}} onClose={() => {}} onMove={() => {}} />
          </Case>
        ))}
      </Sheet>
    </Fakes>
  </Preview>
), { group: "Desktop/Questions", size: [1650, 2350] });

export const OlderSystemCases = entry("App’s first dialog: one answer for all folders", () => (
  <Preview>
    <Fakes fakes={[...approvedIconFakes(), fake(useQuestionIcon, () => ({ icon: approvedIconFile("Photos") }))]}>
      <Sheet role="none">
        {FOLDER_CASES.filter(c => c.isOneSwitch === true).map(c => (
          <Case key={c.title} role="none">
            <Caption>{c.title}</Caption>
            <QuestionCard view={viewOf(c)} onChange={() => {}} onAnswer={() => {}} onRefuse={() => {}} onClose={() => {}} onMove={() => {}} />
          </Case>
        ))}
      </Sheet>
    </Fakes>
  </Preview>
), { group: "Desktop/Questions", size: [1420, 1150] });
