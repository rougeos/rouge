// T1601: the options for one text size in a window's toolbar and sidebar, in whole windows, for
// the owner to choose. Goes, with TextSizesContext, once they have.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { chevronLeft, chevronRight, fileSpreadsheet, fileText, folder, folderPlus, galleryVertical, image, layoutGrid, layoutList, share, type Icon as IconData } from "@rouge-kit/icons";
import { TextSizesContext, type TextSizes } from "./scale.ts";
import { WindowFrame } from "./windowFrame.tsx";
import { WindowContent } from "./windowContent.tsx";
import { IconButton } from "./iconButton.tsx";
import { JoinedButtons } from "./joinedButtons.tsx";
import { SearchField } from "./searchField.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { Sidebar } from "./sidebar.tsx";
import { Table, type TableColumn } from "./table.tsx";
import { Button } from "./button.tsx";
import { Select } from "./select.tsx";
import { Dialog } from "./dialog.tsx";
import { TextInput } from "./textInput.tsx";
import { Preview } from "./preview.tsx";
import type { SidebarSection } from "./sidebar.tsx";
import { Messages } from "../../../apps/prototypes/messages/messages.tsx";
import { FIXTURE, NOW } from "../../../apps/prototypes/messages/fixture.ts";
import { Poster } from "../../../apps/prototypes/materials/poster.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { SECTIONS } from "./Sidebar.canvas.tsx";

//
// Types.
//

type Doc = { id: string; name: string; modified: string; size: string; icon: IconData };
type Shown = "all" | TextSizes;

//
// Constants.
//

const OPTIONS: Record<TextSizes, string> = {
  today: "Today: toolbar 14, sidebar 13",
  toolbar13: "A: the toolbar at 13 (dialogs keep 14)",
  sidebar14: "B: the sidebar and the title at 14",
  large13: "C: every large control at 13, dialogs too",
};

const NAMES: Record<TextSizes, string> = { today: "Today", toolbar13: "A", sidebar14: "B", large13: "C" };

// C is A wherever there is no dialog, so it is only drawn where there is one.
const WINDOWS: readonly TextSizes[] = ["today", "toolbar13", "sidebar14"];
const DIALOGS: readonly TextSizes[] = ["today", "toolbar13", "large13"];

const VIEWS = [
  { value: "grid", label: "Icons", icon: layoutGrid, isIconOnly: true },
  { value: "list", label: "List", icon: layoutList, isIconOnly: true },
  { value: "gallery", label: "Gallery", icon: galleryVertical, isIconOnly: true },
];

const ROWS: Doc[] = [
  { id: "d1", name: "Annual Report", modified: "Dec 24, 2026", size: "2.4 MB", icon: fileText },
  { id: "d2", name: "Budget", modified: "Dec 21, 2026", size: "88 KB", icon: fileSpreadsheet },
  { id: "d3", name: "Contracts", modified: "Dec 18, 2026", size: "--", icon: folder },
  { id: "d4", name: "Harbor at Dusk", modified: "Dec 12, 2026", size: "6.1 MB", icon: image },
  { id: "d5", name: "Meeting Notes", modified: "Nov 30, 2026", size: "14 KB", icon: fileText },
  { id: "d6", name: "Projects", modified: "Nov 27, 2026", size: "--", icon: folder },
  { id: "d7", name: "Schedule", modified: "Nov 8, 2026", size: "31 KB", icon: fileSpreadsheet },
];

const COLUMNS: TableColumn<Doc>[] = [
  { id: "name", title: "Name", value: f => f.name, icon: f => f.icon },
  { id: "modified", title: "Date Modified", value: f => f.modified, width: 120 },
  { id: "size", title: "Size", value: f => f.size, width: 70, isNumeric: true },
];

const GERMAN_PLACES: SidebarSection[] = [
  { id: "fav", title: "Favoriten", items: [
    { id: "home", label: "Benutzerordner", icon: folder },
    { id: "recents", label: "Zuletzt verwendet", icon: fileText },
    { id: "documents", label: "Dokumente", icon: fileText },
    { id: "downloads", label: "Heruntergeladene Dateien", icon: folder, badge: 3 },
    { id: "shared", label: "Für mich freigegebene Ordner", icon: folder, badge: 128 },
  ] },
];

// The same toolbar in English and in German, whose labels are the longer ones.
const WORDS = {
  en: {
    title: "Documents", newFolder: "New Folder", share: "Share", view: "View", icons: "Icons", list: "List", columns: "Columns",
    sort: "Sort By", sorted: "Date Modified", byName: "Name", places: SECTIONS.slice(0, 2), name: "Name", modified: "Date Modified", size: "Size",
  },
  de: {
    title: "Dokumente", newFolder: "Neuer Ordner", share: "Bereitstellen", view: "Darstellung", icons: "Symbole", list: "Liste", columns: "Spalten",
    sort: "Sortieren nach", sorted: "Änderungsdatum", byName: "Name", places: GERMAN_PLACES, name: "Name", modified: "Änderungsdatum", size: "Größe",
  },
};

//
// Props.
//

interface FilesWindowProps {
  readonly id: string;
  readonly height: number;
}

interface ControlsWindowProps {
  readonly id: string;
  readonly language: keyof typeof WORDS;
}

interface DeskProps {
  readonly height: number;
  readonly children: ReactNode;
}

interface OptionsProps {
  readonly options: readonly TextSizes[];
  readonly render: (value: TextSizes) => ReactNode;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-5
  p-6
`;

const Grid = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-4
  w-[1632px]
`;

const Labeled = tiwi.view`
  flex
  flex-col
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

// A piece of wallpaper for a window's material to sit on, the window 24 in from its edges.
const Wallpaper = tiwi.view`
  relative
  w-[808px]
  p-6
`;

const DialogRow = tiwi.view`
  flex
  flex-row
  gap-4
`;

const DialogStage = tiwi.view`
  relative
  w-[480px]
  h-[280px]
  bg-surface-1
`;

const SearchBox = tiwi.view`
  w-[140px]
  shrink
`;

const Body = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  min-h-0
`;

const SidePane = tiwi.view`
  flex
  flex-col
  w-[200px]
  shrink-0
  h-full
`;

const TablePane = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
`;

//
// Component.
//

const Desk: FC<DeskProps> = props => {
  const { height, children } = props;
  return (
    <Wallpaper>
      <Poster w={808} h={height + 48} seed={8} label="" />
      {children}
    </Wallpaper>
  );
};

// The Files prototype's window (apps/prototypes/files), narrower.
const FilesWindow: FC<FilesWindowProps> = props => {
  const { id, height } = props;
  return (
    <WindowFrame title="Documents" layout="unified" width={760} height={height} testID={`${id}-window`} toolbar={(
      <Toolbar label="Documents">
        <JoinedButtons label="Navigation">
          <IconButton icon={chevronLeft} label="Back" testID={`${id}-back`} />
          <IconButton icon={chevronRight} label="Forward" isDisabled />
        </JoinedButtons>
        <ToolbarTitle title="Documents" subtitle="7 items" testID={`${id}-title`} />
        <ToolbarSpace />
        <SegmentedControl label="View" options={VIEWS} defaultValue="list" testID={`${id}-view`} />
        <IconButton icon={folderPlus} label="New Folder" />
        <IconButton icon={share} label="Share" />
        <SearchBox><SearchField variant="light" testID={`${id}-search`} /></SearchBox>
      </Toolbar>
    )}>
      <Body role="none">
        <SidePane role="none">
          <Sidebar label="Places" sections={SECTIONS.slice(0, 2)} defaultSelected="documents" testID={`${id}-sidebar`} />
        </SidePane>
        <WindowContent>
          <TablePane role="none">
            <Table label="Documents" columns={COLUMNS} rows={ROWS} rowKey={f => f.id} defaultSelected={["d2"]} testID={`${id}-table`} />
          </TablePane>
        </WindowContent>
      </Body>
    </WindowFrame>
  );
};

const ControlsWindow: FC<ControlsWindowProps> = props => {
  const { id, language } = props;
  const w = WORDS[language];
  const columns: TableColumn<Doc>[] = [
    { id: "name", title: w.name, value: f => f.name, icon: f => f.icon },
    { id: "modified", title: w.modified, value: f => f.modified, width: 130 },
    { id: "size", title: w.size, value: f => f.size, width: 84, isNumeric: true },
  ];
  return (
    <WindowFrame title={w.title} layout="unified" width={760} height={380} testID={`${id}-window`} toolbar={(
      <Toolbar label={w.title}>
        <ToolbarTitle title={w.title} testID={`${id}-title`} />
        <ToolbarSpace />
        <Button variant="light" testID={`${id}-new`}>{w.newFolder}</Button>
        <Button variant="light" testID={`${id}-share`}>{w.share}</Button>
        <SegmentedControl label={w.view} options={[{ value: "icons", label: w.icons }, { value: "list", label: w.list }, { value: "columns", label: w.columns }]} defaultValue="list" testID={`${id}-view`} />
        <Select label={w.sort} options={[{ value: "modified", label: w.sorted }, { value: "name", label: w.byName }]} defaultValue="modified" testID={`${id}-sort`} />
      </Toolbar>
    )}>
      <Body role="none">
        <SidePane role="none">
          <Sidebar label={w.title} sections={w.places} defaultSelected="documents" testID={`${id}-sidebar`} />
        </SidePane>
        <WindowContent>
          <TablePane role="none">
            <Table label={w.title} columns={columns} rows={ROWS} rowKey={f => f.id} defaultSelected={["d2"]} testID={`${id}-table`} />
          </TablePane>
        </WindowContent>
      </Body>
    </WindowFrame>
  );
};

/** The options side by side, or one alone at the same place, to flip between them. */
const Options: FC<OptionsProps> = props => {
  const { options, render } = props;
  const [shown, setShown] = useState<"all" | TextSizes>("all");
  return (
    <Page>
      <SegmentedControl
        label="Shown"
        options={[{ value: "all", label: "Side by Side" }, ...options.map(value => ({ value, label: NAMES[value] }))]}
        value={shown}
        onChange={v => setShown(v as "all" | TextSizes)}
      />
      <Grid>
        {options.filter(value => shown === "all" || value === shown).map(value => (
          <Labeled key={value}>
            <Caption>{OPTIONS[value]}</Caption>
            <TextSizesContext.Provider value={value}>{render(value)}</TextSizesContext.Provider>
          </Labeled>
        ))}
      </Grid>
    </Page>
  );
};

//
// Entries.
//

const SETTINGS = { group: "Patterns/Toolbar", size: "content", background: "sunken" } as const;

export const TextSizeFiles = entry("Window: text sizes (compare)", () => (
  <Options options={WINDOWS} render={v => <Desk height={380}><FilesWindow id={v} height={380} /></Desk>} />
), SETTINGS);

export const TextSizeControls = entry("Window: text sizes (compare): buttons and a select", () => (
  <Options options={WINDOWS} render={v => <Desk height={380}><ControlsWindow id={v} language="en" /></Desk>} />
), SETTINGS);

export const TextSizeGerman = entry("Window: text sizes (compare): German", () => (
  <Options options={WINDOWS} render={v => <Desk height={380}><ControlsWindow id={v} language="de" /></Desk>} />
), SETTINGS);

export const TextSizeMessages = entry("Window: text sizes (compare): Messages", () => (
  <Options options={WINDOWS} render={v => <Desk height={380}><Messages width={760} height={380} testID={`messages-${v}`} /></Desk>} />
), { ...SETTINGS, db: FIXTURE, now: NOW });

export const TextSizeDialog = entry("Window: text sizes (compare): a dialog", () => (
  <Options options={DIALOGS} render={v => (
    <DialogRow>
      <Desk height={232}><FilesWindow id={v} height={232} /></Desk>
      <Preview>
        <DialogStage>
          <Dialog title="Rename" description="Names may use any character but a slash." confirmLabel="Rename" onConfirm={() => {}} onCancel={() => {}} testID={`dialog-${v}`}>
            <TextInput label="Name" defaultValue="Quarterly report" testID={`dialog-${v}-name`} />
          </Dialog>
        </DialogStage>
      </Preview>
    </DialogRow>
  )} />
), SETTINGS);
