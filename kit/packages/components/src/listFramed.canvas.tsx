// The framed list (list.tsx, `variant="framed"`; T2834): a box to choose one from, over made-up
// apps, printers and accounts, in light and dark. Right to left: the snapshots with `--locale he`.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { printer } from "@rouge-kit/icons";
import { Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { approvedIconFakes, approvedIconFile, type ApprovedApp } from "../canvas/approvedIcons.ts";
import { Column } from "./column.tsx";
import { List, type ListItem, type ListSection } from "./list.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";

//
// Constants.
//

const ICONS: readonly ApprovedApp[] = ["Notes", "Photos", "Mail", "Browser", "Videos", "Files", "Messages", "Music"];
const app = (id: string, title: string, at: number): ListItem => ({ id, title, app: { icon: approvedIconFile(ICONS[at % ICONS.length]!) } });

const PREVIEW: ListItem = { ...app("preview", "Preview", 1), accessory: "Your default" };
const FEW: readonly ListSection[] = [
  { id: "suggested", title: "Suggested", items: [app("books", "Books", 0), PREVIEW] },
];
const TWO: readonly ListSection[] = [
  { id: "suggested", title: "Suggested", items: [app("books", "Books", 0), PREVIEW, app("quill", "Quill", 2)] },
  { id: "empty", title: "A section with no items", items: [] },
  { id: "others", title: "Other Apps", note: "File type not listed", items: [app("browser", "Browser", 3), app("player", "Player", 4)] },
];
const MANY: readonly ListItem[] = Array.from({ length: 150 }, (_, i) => app(`app${i + 1}`, `Example ${i + 1}`, i));

const LONG_ID = "org.example.averylongpartofanid.averylongpartofanid.App";
const HARD: readonly ListSection[] = [{
  id: "suggested",
  title: "Suggested",
  items: [
    app("long", "The Extraordinarily Long Name of an Example Application for All", 0),
    { ...app(LONG_ID, LONG_ID, 1), titleCut: "middle" },
    { ...app("copy", "Photo Studio", 2), accessory: LONG_ID, accessoryCut: "middle" },
    { ...app("german", "Fotostudio", 3), accessory: "org.beispiel.Fotobearbeitungsprogramm.Testfassung.App2", accessoryCut: "middle" },
    { ...app("shut", "Cannot Be Chosen", 4), accessory: "Not available", isDisabled: true },
    { id: "nameless", title: "An app with no icon", app: { icon: undefined } },
  ],
}];

const HEBREW: readonly ListSection[] = [
  { id: "suggested", title: "מוצעים", items: [app("books", "ספרים", 0), { ...app("preview", "תצוגה מקדימה", 1), accessory: "ברירת המחדל שלך" }] },
  { id: "others", title: "יישומים אחרים", note: "סוג הקובץ אינו ברשימה", items: [app("copy", "Photo Studio", 2), { ...app("shut", "דפדפן", 3), isDisabled: true }] },
];

const PRINTERS: readonly ListItem[] = [
  { id: "hall", title: "Hall Printer", icon: printer },
  { id: "study", title: "Study Printer", icon: printer, accessory: "Offline", isDisabled: true },
  { id: "office", title: "Office Printer", icon: printer, accessory: "Your default" },
];

//
// Props.
//

interface SheetProps {
  readonly appearance: "light" | "dark";
}

interface ChooserProps {
  readonly items?: readonly ListItem[];
  readonly sections?: readonly ListSection[];
  readonly chosen?: string;
  readonly testID: string;
}

//
// Style.
//

const Sheet = tiwi(Column)`
  gap-4
  p-5
  w-[360px]
  bg-surface-1
`;

const Both = tiwi(Row)`
  items-start
`;

//
// Component.
//

const Chooser: FC<ChooserProps> = props => {
  const { items, sections, chosen, testID } = props;
  const [selected, setSelected] = useState(chosen === undefined ? [] : [chosen]);

  return sections ? (
    <List variant="framed" label="Apps" sections={sections} selected={selected} reveal={chosen} testID={testID} onSelectionChange={setSelected} onOpen={setSelected} />
  ) : (
    <List variant="framed" label="Printers" items={items!} selected={selected} reveal={chosen} testID={testID} onSelectionChange={setSelected} />
  );
};

const FewSheet: FC<SheetProps> = props => {
  const { appearance } = props;

  return (
    <Sheet appearance={appearance}>
      <Chooser sections={FEW} chosen="preview" testID={`few-${appearance}`} />
      <Chooser sections={TWO} chosen="preview" testID={`two-${appearance}`} />
      <Chooser items={MANY} chosen="app40" testID={`many-${appearance}`} />
    </Sheet>
  );
};

const HardSheet: FC<SheetProps> = props => {
  const { appearance } = props;

  return (
    <Sheet appearance={appearance}>
      <Chooser sections={HARD} chosen="copy" testID={`hard-${appearance}`} />
      <Chooser items={PRINTERS} chosen="office" testID={`printers-${appearance}`} />
      <Preview>
        <List variant="framed" label="Accounts" items={PRINTERS} forceState={["focus"]} testID={`focused-${appearance}`} />
      </Preview>
      <List variant="framed" label="Accounts" items={[]} emptyText="No Accounts" testID={`none-${appearance}`} />
    </Sheet>
  );
};

const HebrewSheet: FC<SheetProps> = props => {
  const { appearance } = props;

  return (
    <Sheet appearance={appearance}>
      <Chooser sections={HEBREW} chosen="preview" testID={`hebrew-${appearance}`} />
    </Sheet>
  );
};

//
// Entries.
//

const SETTINGS = { group: "Components/List and Table", size: "content" } as const;

export const FramedListFewAndMany = entry("List, framed: few rows, headings, 150", () => (
  <Fakes fakes={approvedIconFakes()}>
    <Both><FewSheet appearance="light" /><FewSheet appearance="dark" /></Both>
  </Fakes>
), SETTINGS);

export const FramedListHardCases = entry("List, framed: long names, one that cannot be chosen, icons", () => (
  <Fakes fakes={approvedIconFakes()}>
    <Both><HardSheet appearance="light" /><HardSheet appearance="dark" /></Both>
  </Fakes>
), SETTINGS);

export const FramedListRightToLeft = entry("List, framed: right to left", () => (
  <Fakes fakes={approvedIconFakes()}>
    <Both><HebrewSheet appearance="light" /><HebrewSheet appearance="dark" /></Both>
  </Fakes>
), SETTINGS);
