// The interface font, Inter against Noto Sans (T251, for the owner to choose): the same screens of
// our own components drawn in each, side by side or the whole stage in one, at real size.
//
// Preview scaffolding on its branch, not for landing as is: Noto Sans is registered beside Inter
// only when its file is in the checkout's untracked build/t251/fonts (packages/cli/node/fonts.mjs),
// and a column is put in it by an inline style, `family`, that no class can set.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import {
  chevronLeft, chevronRight, clock, download, fileText, folder, house, image, music, panelLeft, share, video,
} from "@rouge-kit/icons";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";
import { Button } from "./button.tsx";
import { IconButton } from "./iconButton.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { WindowFrame } from "./windowFrame.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { ToolbarGroup } from "./toolbarGroup.tsx";
import { Sidebar, type SidebarSection } from "./sidebar.tsx";
import { List, type ListItem } from "./list.tsx";
import { Table, type TableColumn } from "./table.tsx";
import { Dialog } from "./dialog.tsx";
import { Menu } from "./menu.tsx";
import type { MenuEntry } from "./menu-entry.ts";
import { TextInput } from "./textInput.tsx";
import { Select } from "./select.tsx";
import { Checkbox } from "./checkbox.tsx";
import { Switch } from "./switch.tsx";
import { Preview } from "./preview.tsx";

//
// Types.
//

type Mode = "side" | "inter" | "noto";

/** What a column shows: everything (with the note above), or one part of it alone (the hidden
 *  entries, for snapshots, whose window is shorter than the whole page). */
type Part = "all" | "screens" | "form" | "type";

type Process = { id: string; name: string; cpu: number; memory: number; threads: number; time: string };

//
// Constants.
//

const NOTO = "Noto Sans";

// Where the launcher found the interface fonts (KIT_FONT_INTERFACE): Noto Sans is drawn only when
// its file is among them; otherwise its family name would silently fall back to Inter.
const INTERFACE_FONTS = (globalThis as { process?: { env: Record<string, string | undefined> } }).process?.env.KIT_FONT_INTERFACE ?? "";
const HAS_NOTO = INTERFACE_FONTS.includes("NotoSans");

const MODES = [
  { value: "side" as const, label: "Side by Side" },
  { value: "inter" as const, label: "Inter" },
  { value: "noto" as const, label: "Noto Sans" },
];

const SECTIONS: SidebarSection[] = [
  { id: "fav", title: "Favorites", items: [
    { id: "home", label: "Home", icon: house },
    { id: "recents", label: "Recents", icon: clock },
    { id: "documents", label: "Documents", icon: fileText },
    { id: "downloads", label: "Downloads", icon: download, badge: 3 },
  ] },
  { id: "places", title: "Locations", items: [
    { id: "pictures", label: "Pictures", icon: image },
    { id: "archive", label: "Archive", icon: folder },
  ] },
];

const FILES: ListItem[] = [
  { id: "report", title: "Annual Report 2026", subtitle: "Edited Yesterday at 4:39 PM", icon: fileText, accessory: "2.4 MB" },
  { id: "photos", title: "Summer Photos", subtitle: "248 Items", icon: image, accessory: "1.1 GB" },
  { id: "music", title: "Recordings", subtitle: "12 Items", icon: music, accessory: "340 MB" },
  { id: "video", title: "Product Video", subtitle: "Shared With You", icon: video, accessory: "88 MB" },
  { id: "budget", title: "Budget (Final, Reviewed)", subtitle: "Edited Today", icon: fileText, accessory: "14 KB" },
];

const VIEWS = [
  { value: "icons", label: "Icons" },
  { value: "list", label: "List" },
  { value: "columns", label: "Columns" },
];

const FILE: MenuEntry[] = [
  { value: "new", label: "New Folder", shortcut: "Mod+Shift+N" },
  { value: "rename", label: "Rename", shortcut: "Enter" },
  { value: "duplicate", label: "Duplicate", shortcut: "Mod+D" },
  { separator: true },
  { group: "Share" },
  { value: "link", label: "Copy Link", shortcut: "Mod+Alt+C" },
  { value: "export", label: "Export…", isDisabled: true },
  { separator: true },
  { value: "delete", label: "Move to Trash", shortcut: "Mod+Backspace", isDestructive: true },
];

const FORMATS = [
  { value: "pdf", label: "PDF" },
  { value: "png", label: "PNG" },
  { value: "md", label: "Markdown" },
];

const LANGUAGES = [
  { value: "en", label: "English (United States)" },
  { value: "fr", label: "Français" },
  { value: "de", label: "Deutsch" },
];

const PROCESSES: Process[] = [
  { id: "p1", name: "Files", cpu: 12.4, memory: 418.2, threads: 24, time: "1:02:17" },
  { id: "p2", name: "Messages", cpu: 3.1, memory: 211.0, threads: 18, time: "0:47:09" },
  { id: "p3", name: "Compositor", cpu: 7.8, memory: 96.5, threads: 9, time: "3:11:40" },
  { id: "p4", name: "Indexer", cpu: 41.0, memory: 1088.7, threads: 64, time: "0:05:55" },
  { id: "p5", name: "Photos", cpu: 0.0, memory: 1.9, threads: 1, time: "0:00:01" },
];

const PROCESS_COLUMNS: TableColumn<Process>[] = [
  { id: "name", title: "Process", value: (p) => p.name },
  { id: "cpu", title: "% CPU", value: (p) => p.cpu.toFixed(1), width: 84, isNumeric: true },
  { id: "memory", title: "Memory", value: (p) => `${p.memory.toFixed(1)} MB`, width: 110, isNumeric: true },
  { id: "threads", title: "Threads", value: (p) => String(p.threads), width: 84, isNumeric: true },
  { id: "time", title: "CPU Time", value: (p) => p.time, width: 100, isNumeric: true },
];

const SIZES = [
  { size: "xs" as const, name: "xs 13 / 16" },
  { size: "sm" as const, name: "sm 14 / 17" },
  { size: "base" as const, name: "base 16 / 20" },
  { size: "lg" as const, name: "lg 18 / 21" },
  { size: "xl" as const, name: "xl 20 / 24" },
];

const WEIGHTS = [
  { weight: "normal" as const, name: "Regular 400" },
  { weight: "medium" as const, name: "Medium 500" },
  { weight: "semibold" as const, name: "Semibold 600" },
  { weight: "bold" as const, name: "Bold 700" },
];

const SENTENCE = "Move the quarterly report to the shared folder before Friday.";

const TELLS = [
  "1 l I | il1 Il1 | 0 O o | rn m | a g e | 6 9 8 B",
  "“Double” ‘single’ \"straight\" 'ones' — – - … ? ! & @ # % * ( ) [ ] { } / \\",
  "0123456789  1,234,567.89  $12.50  €8,99  £3  10:45 AM  23:59  ½ ¾  ×÷±",
  "Ångström · Çà et là · Größe · Ñandú · Ελληνικά · Кириллица",
];

// A line in Korean and one in Thai with digits and punctuation, to see which font draws the
// characters Inter has inside them: the fallback order, then each fallback alone, then Inter.
const RUN_LINES = [
  "회의는 2026년 12월 23일 10:45에 시작합니다 (3층, 회의실 B).",
  "ประชุมวันที่ 23 ธันวาคม 2026 เวลา 10:45 น. (ห้อง B)",
];

const RUN_FAMILIES = [
  { name: "Order: Inter, Inter Thai, Pretendard", family: "Inter Variable, Inter Thai Looped, Pretendard Variable" },
  { name: "Pretendard alone", family: "Pretendard Variable" },
  { name: "Inter Thai alone", family: "Inter Thai Looped" },
  { name: "Inter alone (the window's)", family: undefined },
];

// Characters that Japanese and Chinese share and draw differently, to see which language's forms
// a line gets: with kana in it, with none, and a Chinese sentence.
const HAN_LINES = [
  { name: "Japanese with kana", text: "骨を直す 角 海 設定を開く" },
  { name: "The same characters, no kana", text: "骨 直 角 海 設定" },
  { name: "A Chinese sentence", text: "请直接输入骨角海的设置" },
];

const HAN_FAMILIES = [
  { name: "Inter, the rest chosen by the text (today's rule)", family: undefined },
  { name: "Pretendard JP in the one order", family: "Inter Variable, Pretendard JP Variable" },
  { name: "Noto Sans JP in the one order", family: "Inter Variable, Noto Sans JP" },
];

//
// Props.
//

interface FontCompareProps {
  readonly defaultMode: Mode;
  readonly part: Part;
}

interface SpecimenProps {
  readonly font: "inter" | "noto";
  readonly part: Part;
}

interface FontColumnProps {
  readonly font: "inter" | "noto";
  readonly children: ReactNode;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-5
`;

const Header = tiwi(Column)`
  gap-2
  w-[1240px]
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const Columns = tiwi(Row)`
  items-start
  gap-10
`;

const Stack = tiwi(Column)`
  gap-6
  w-[600px]
`;

const ColumnTitle = tiwi.text`
  text-xs
  font-semibold
  text-secondary
`;

const Missing = tiwi.text`
  text-sm
  text-danger
  whitespace-normal
  w-[600px]
`;

const WindowBody = tiwi(Row)`
  h-full
`;

const SidebarPane = tiwi(Column)`
  w-[180px]
  h-full
  bg-surface-2
  border-r
  border-line-0
`;

const ListPane = tiwi(Column)`
  grow
  h-full
`;

const Overlays = tiwi(Row)`
  items-start
  gap-4
`;

const DialogStage = tiwi.view`
  relative
  w-[420px]
  h-[330px]
`;

const MenuStage = tiwi(Column)`
  items-start
  gap-2
  h-[330px]
`;

const Form = tiwi(Column)`
  w-[600px]
  px-4
  rounded-xl
  corner-continuous
  bg-fill-1
`;

const FormRow = tiwi(Row)`
  items-center
  justify-between
  min-h-11
  py-1.5
  border-b
  border-line-0
`;

const LastFormRow = tiwi(Row)`
  items-center
  justify-between
  min-h-11
  py-1.5
`;

const FieldBox = tiwi.view`
  w-[260px]
`;

const TableBox = tiwi(Column)`
  w-[600px]
  h-[164px]
`;

const Specimen = tiwi(Column)`
  gap-3
`;

const SizeBlock = tiwi(Column)`
  gap-1
`;

const Weights = tiwi(Row)`
  gap-4
`;

const Sample = tiwi.text`
  text-primary
  whitespace-normal

  ${{
    size: {
      xs: "text-xs",
      sm: "text-sm",
      base: "text-base",
      lg: "text-lg",
      xl: "text-xl",
    },
    weight: {
      normal: "font-normal",
      medium: "font-medium",
      semibold: "font-semibold",
      bold: "font-bold",
    },
    $defaultVariants: { size: "xs", weight: "normal" },
  }}
`;

const Tabular = tiwi(Sample)`
  tabular-nums
`;

const Runs = tiwi(Column)`
  gap-2
  p-6
`;

//
// Component.
//

/** A column in one font: Inter is the window's own (nothing set), Noto Sans is named. */
const FontColumn: FC<FontColumnProps> = props => {
  const { font, children } = props;
  return <Stack style={font === "noto" ? { family: NOTO } : undefined}>{children}</Stack>;
};

const FilesWindow: FC = () => (
  <WindowFrame
    title="Documents"
    width={600}
    height={330}
    toolbar={
      <Toolbar label="Documents">
        <ToolbarGroup label="Navigation">
          <IconButton icon={panelLeft} label="Sidebar" />
          <IconButton icon={chevronLeft} label="Back" />
          <IconButton icon={chevronRight} label="Forward" isDisabled />
        </ToolbarGroup>
        <ToolbarTitle title="Documents" subtitle="12 Items" />
        <ToolbarSpace />
        <SegmentedControl label="View" options={VIEWS} defaultValue="list" />
        <Button icon={share}>Share</Button>
      </Toolbar>
    }
  >
    <WindowBody>
      <SidebarPane>
        <Sidebar label="Places" sections={SECTIONS} defaultSelected="documents" />
      </SidebarPane>
      <ListPane>
        <List label="Files" items={FILES} defaultSelected={["photos"]} />
      </ListPane>
    </WindowBody>
  </WindowFrame>
);

const Screens: FC = () => (
  <>
    <FilesWindow />
    <Overlays>
      <DialogStage>
        <Dialog title="Export" description="“Quarterly Report” will be saved as a copy in Documents." confirmLabel="Export" onConfirm={() => {}} onCancel={() => {}}>
          <TextInput label="File Name" defaultValue="Quarterly Report" />
          <Select label="Format" options={FORMATS} defaultValue="pdf" />
          <Checkbox isInitiallyChecked>Include comments</Checkbox>
        </Dialog>
      </DialogStage>
      <MenuStage>
        <Menu label="File" entries={FILE} onAction={() => {}} isInitiallyOpen trigger={<Button>File</Button>} />
      </MenuStage>
    </Overlays>
  </>
);

const SettingsAndTable: FC = () => (
  <>
    <Form>
      <FormRow>
        <Text>Computer Name</Text>
        <FieldBox><TextInput label="Computer Name" defaultValue="Studio Laptop" /></FieldBox>
      </FormRow>
      <FormRow>
        <Text>Language</Text>
        <Select label="Language" options={LANGUAGES} defaultValue="en" width={260} />
      </FormRow>
      <FormRow>
        <Switch isInitiallyChecked>Wi-Fi</Switch>
      </FormRow>
      <FormRow>
        <Switch>Bluetooth</Switch>
      </FormRow>
      <FormRow>
        <Switch isInitiallyChecked>Install Updates Automatically</Switch>
      </FormRow>
      <LastFormRow>
        <Text>Appearance</Text>
        <SegmentedControl label="Appearance" defaultValue="auto" options={[{ value: "light", label: "Light" }, { value: "dark", label: "Dark" }, { value: "auto", label: "Auto" }]} />
      </LastFormRow>
    </Form>
    <TableBox>
      <Table label="Processes" rows={PROCESSES} rowKey={(p) => p.id} columns={PROCESS_COLUMNS} defaultSelected={["p3"]} isFramed />
    </TableBox>
  </>
);

const TypeSpecimen: FC = () => (
  <Specimen>
    {SIZES.map((s) => (
      <SizeBlock key={s.size}>
        <Sample $size={s.size}>{`${s.name}: ${SENTENCE}`}</Sample>
        <Weights>
          {WEIGHTS.map((w) => <Sample key={w.weight} $size={s.size} $weight={w.weight}>{w.name}</Sample>)}
        </Weights>
      </SizeBlock>
    ))}
    {TELLS.map((line) => <Sample key={line} $size="base">{line}</Sample>)}
    <Tabular $size="base">Tabular: 1,111.11  8,888.88  4,070.00</Tabular>
    <Sample $size="xl" $weight="semibold">1 l I  0 O  a g  “Quotes”</Sample>
  </Specimen>
);

const Specimens: FC<SpecimenProps> = props => {
  const { font, part } = props;
  return (
    <FontColumn font={font}>
      <ColumnTitle>{font === "inter" ? "Inter 4.1" : "Noto Sans 2.015"}</ColumnTitle>
      {part === "all" || part === "screens" ? <Screens /> : undefined}
      {part === "all" || part === "form" ? <SettingsAndTable /> : undefined}
      {part === "all" || part === "type" ? <TypeSpecimen /> : undefined}
    </FontColumn>
  );
};

/** Which font draws the digits and punctuation inside a Korean or a Thai line. */
const FallbackRuns: FC = () => (
  <Runs>
    {RUN_FAMILIES.map((f) => (
      <Column key={f.name} style={f.family ? { family: f.family } : undefined}>
        <ColumnTitle>{f.name}</ColumnTitle>
        {RUN_LINES.map((line) => <Sample key={line} $size="xl">{line}</Sample>)}
      </Column>
    ))}
  </Runs>
);

/** Which language's forms Han characters take, by the text around them and by the order. */
const HanRuns: FC = () => (
  <Runs>
    {HAN_FAMILIES.map((f) => (
      <Column key={f.name} style={f.family ? { family: f.family } : undefined}>
        <ColumnTitle>{f.name}</ColumnTitle>
        {HAN_LINES.map((line) => <Sample key={line.name} $size="xl">{line.text}</Sample>)}
      </Column>
    ))}
  </Runs>
);

const FontCompare: FC<FontCompareProps> = props => {
  const { defaultMode, part } = props;
  const [mode, setMode] = useState<Mode>(defaultMode);
  return (
    <Preview>
      <Page>
        {part === "all" ? (
          <Header>
            <SegmentedControl label="Font" options={MODES} value={mode} onChange={setMode} />
            <Note>Inter 4.1, the interface font today (kit/fonts): its variable file, so every weight from 100 to 900 is drawn at its own weight, and an optical-size axis the renderer follows by text size. Latin, Greek and Cyrillic only.</Note>
            <Note>Noto Sans 2.015, from the Noto project's release (SIL Open Font License 1.1; not in the repository): its slim variable file, weights 400 to 700, which covers every weight drawn here (the release's full variable file goes from 100 to 900). The image ships Noto Sans today as separate files, Thin, Light, Regular, Medium, Bold and Black, with no SemiBold (more weights are queued on the base system's side): there, text at 600 (dialog titles, headers, badges) would draw Bold until then.</Note>
            <Note>Sizes and line heights are the same in both columns: our tokens, set from Inter's lines as macOS measures them (D98). Nothing is corrected per font, so what differs is the fonts' own. Their x-heights are under 2% apart (Inter 0.546 em, Noto Sans 0.536 em), so no matched-size switch: at 13 pt it would be 0.13 pt. This note and the switch stay in Inter in every mode, so that nothing below them moves when you flip.</Note>
          </Header>
        ) : undefined}
        {!HAS_NOTO ? (
          <Missing>Noto Sans was not found, so it is not drawn: the preview looks for build/t251/fonts/NotoSans[wght].ttf in the checkout it runs from (untracked; the Noto project's NotoSans-v2.015 release, unhinted/slim-variable-ttf). Without the file its column would silently be Inter.</Missing>
        ) : undefined}
        <Columns>
          {mode !== "noto" ? <Specimens font="inter" part={part} /> : undefined}
          {mode !== "inter" && HAS_NOTO ? <Specimens font="noto" part={part} /> : undefined}
        </Columns>
      </Page>
    </Preview>
  );
};

//
// Entries.
//

const TITLE = "Interface font: Inter and Noto Sans (compare)";

export const InterfaceFont = entry(TITLE, () => <FontCompare defaultMode="side" part="all" />, {
  group: "Foundations/Type", size: "content", keywords: ["font", "noto", "inter"],
});

// For snapshots, whose window is shorter than the page and cannot press the switch: each part
// alone, side by side and in each font, without the note.
const HIDDEN = { group: "Foundations/Type", size: "content", hidden: true } as const;

export const SideScreens = entry(`${TITLE}, side by side, screens`, () => <FontCompare defaultMode="side" part="screens" />, HIDDEN);
export const SideForm = entry(`${TITLE}, side by side, form and table`, () => <FontCompare defaultMode="side" part="form" />, HIDDEN);
export const SideType = entry(`${TITLE}, side by side, type`, () => <FontCompare defaultMode="side" part="type" />, HIDDEN);
export const InterScreens = entry(`${TITLE}, Inter only, screens`, () => <FontCompare defaultMode="inter" part="screens" />, HIDDEN);
export const InterType = entry(`${TITLE}, Inter only, type`, () => <FontCompare defaultMode="inter" part="type" />, HIDDEN);
export const NotoScreens = entry(`${TITLE}, Noto Sans only, screens`, () => <FontCompare defaultMode="noto" part="screens" />, HIDDEN);
export const NotoType = entry(`${TITLE}, Noto Sans only, type`, () => <FontCompare defaultMode="noto" part="type" />, HIDDEN);
export const FallbackRunsEntry = entry(`${TITLE}, fallback runs`, () => <FallbackRuns />, HIDDEN);
export const HanRunsEntry = entry(`${TITLE}, Han by language`, () => <HanRuns />, HIDDEN);
