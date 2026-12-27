// The proof that "today" in the spacing review (spacingReview.canvas.tsx) is the library (T454): its
// own controls on one page, the review's copies in the same places on another. The two pictures are
// compared pixel by pixel.
import { entry } from "@rouge-kit/canvas";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import {
  CodeView, Column, IconButton, List, Preview, Row, SearchField, SegmentedControl, Select, Sidebar, Table, TextArea, TextInput, Toolbar, ToolbarGroup, ToolbarSpace,
  ToolbarTitle, WindowContent, WindowFrame,
} from "@rouge-kit/components";
import {
  chevronLeft, chevronRight, clock, download, fileSpreadsheet, fileText, folder, folderPlus, image, layoutGrid, layoutList, music, panelLeft, share,
} from "@rouge-kit/icons";
import { CopyCodeView } from "./copyCodeView.tsx";
import { CopyField } from "./copyField.tsx";
import { CopyFiles } from "./copyFiles.tsx";
import { CopyList } from "./copyList.tsx";
import { CopySegments } from "./copySegments.tsx";
import { CopySelect } from "./copySelect.tsx";
import { CopySidebar } from "./copySidebar.tsx";
import { CopyTable } from "./copyTable.tsx";
import { CopyTextArea } from "./copyTextArea.tsx";
import { CopyToolbar } from "./copyToolbar.tsx";
import { FILES_ROWS, FILES_SELECTED, FILES_WIDTHS } from "./filesRows.ts";

//
// Constants.
//

const LAB = { group: "Lab/Spacing", hidden: true, background: "sunken" as const, padding: 24, size: [1240, 480] as [number, number] };

const SORTS = [{ value: "name", label: t`Name` }, { value: "date", label: t`Date` }, { value: "size", label: t`Size` }];

const FILES = [
  { id: "projects", icon: folder, name: "Projects", kind: "Folder", size: "--" },
  { id: "notes", icon: fileText, name: "Meeting Notes", kind: "Document", size: "14 KB" },
  { id: "figures", icon: fileSpreadsheet, name: "Quarterly Figures", kind: "Spreadsheet", size: "88 KB" },
  { id: "harbor", icon: image, name: "Harbor at Dusk", kind: "PNG Image", size: "2.4 MB" },
  { id: "theme", icon: music, name: "Opening Theme", kind: "MP3 Audio", size: "6.1 MB" },
];

//
// Style.
//

const Page = tiwi(Row)`
  items-start
  gap-6
`;

const Side = tiwi(Column)`
  gap-6
  items-start
  w-[560px]
`;

const Narrow = tiwi(Column)`
  w-[240px]
`;

const SidebarBox = tiwi(Column)`
  w-[280px]
  h-28
  rounded-lg
  corner-continuous
  bg-chrome
`;

const ListBox = tiwi(Column)`
  w-[280px]
  h-[78px]
  rounded-lg
  corner-continuous
  bg-surface-1
  ring-[0.5px]
  ring-line-1
`;

const ListRoom = tiwi(Column)`
  w-[280px]
`;

const TableBox = tiwi(Column)`
  w-[560px]
  h-[164px]
  rounded-lg
  corner-continuous
  bg-surface-1
  ring-[0.5px]
  ring-line-1
`;

const FilesBox = tiwi(TableBox)`
  h-[284px]
`;

// The first of a select's list is a row above it.
const SelectBox = tiwi(Column)`
  pt-10
  ps-4
`;

const TableRoom = tiwi(Column)`
  w-[560px]
`;

const CodeBox = tiwi(Column)`
  w-[520px]
`;

const SearchBox = tiwi(Column)`
  w-[150px]
`;

//
// Entries.
//

export const Library = entry("Spacing check: the library", () => (
  <Page>
    <Side>
      <Narrow><TextInput label={t`Name`} defaultValue="Quarterly Report" /></Narrow>
      <Narrow><TextArea label={t`Notes`} defaultValue="Figures for the third quarter, with the two corrections from Monday." /></Narrow>
      <SegmentedControl label={t`View`} defaultValue="grid" options={[{ value: "list", label: t`List` }, { value: "grid", label: t`Grid` }, { value: "columns", label: t`Columns` }]} />
      <TableBox>
        <Table label={t`Files`} rows={FILES} rowKey={file => file.id} defaultSelected={["notes"]} columns={[
          { id: "name", title: t`Name`, value: file => file.name, icon: file => file.icon },
          { id: "kind", title: t`Kind`, value: file => file.kind, width: 130 },
          { id: "size", title: t`Size`, value: file => file.size, width: 84, isNumeric: true },
        ]} />
      </TableBox>
    </Side>
    <Side>
      <SidebarBox>
        <Sidebar label={t`Places`} defaultSelected="documents" sections={[{ id: "favorites", title: t`Favorites`, items: [
          { id: "recents", icon: clock, label: t`Recents` },
          { id: "documents", icon: folder, label: t`Documents` },
          { id: "downloads", icon: download, label: t`Downloads`, badge: 3 },
        ] }]} />
      </SidebarBox>
      <ListBox>
        <List label={t`Files`} defaultSelected={["photos"]} items={[
          { id: "report", icon: fileText, title: t`Annual Report`, accessory: "2.4 MB" },
          { id: "photos", icon: image, title: t`Harbor at Dusk`, accessory: "1.1 GB" },
          { id: "theme", icon: music, title: t`Opening Theme`, accessory: "6.1 MB" },
        ]} />
      </ListBox>
      <WindowFrame title={t`Documents`} layout="unified" width={620} height={96} toolbar={
        <Toolbar label={t`Documents`}>
          <ToolbarGroup label={t`Navigation`}>
            <IconButton icon={panelLeft} label={t`Sidebar`} />
            <IconButton icon={chevronLeft} label={t`Back`} />
            <IconButton icon={chevronRight} label={t`Forward`} />
          </ToolbarGroup>
          <ToolbarTitle title={t`Documents`} subtitle={t`8 Items`} />
          <ToolbarSpace />
          <SegmentedControl label={t`View`} defaultValue="list" options={[{ value: "grid", label: t`Icons`, icon: layoutGrid, isIconOnly: true }, { value: "list", label: t`List`, icon: layoutList, isIconOnly: true }]} />
          <ToolbarGroup label={t`Actions`}>
            <IconButton icon={folderPlus} label={t`New Folder`} />
            <IconButton icon={share} label={t`Share`} />
          </ToolbarGroup>
          <SearchBox><SearchField variant="light" /></SearchBox>
        </Toolbar>
      }>
        <WindowContent isAlone />
      </WindowFrame>
      <CodeBox>
        <CodeView title="Rust" badge="Proposed" note="This interface is a proposal and is not built yet." language="plain" hasLineNumbers onCopy={() => true}
          code={"use kit_macros::tiwi;\n\npub Card = view \"p-3 rounded-xl\";"} />
      </CodeBox>
    </Side>
  </Page>
), LAB);

export const Copies = entry("Spacing check: the copies", () => (
  <Page>
    <Side>
      <Narrow><CopyField text={t`Quarterly Report`} size="regular" /></Narrow>
      <Narrow><CopyTextArea /></Narrow>
      <CopySegments size="regular" segments={[{ key: "list", label: t`List` }, { key: "grid", label: t`Grid` }, { key: "columns", label: t`Columns` }]} />
      <TableRoom><CopyTable rows={5} isNameOnly={false} /></TableRoom>
    </Side>
    <Side>
      <ListRoom><CopySidebar /></ListRoom>
      <ListRoom><CopyList /></ListRoom>
      <CopyToolbar />
      <CopyCodeView />
    </Side>
  </Page>
), LAB);

export const LibraryFiles = entry("Spacing check: the library's list", () => (
  <Preview>
    <Page>
      <FilesBox>
        <Table label={t`Files`} rows={FILES_ROWS} rowKey={file => file.name} defaultSelected={[FILES_SELECTED]} forceState={["focus"]} columns={[
          {
            id: "name", title: t`Name`, value: file => file.name, isIconFilled: true, icon: file => file.icon,
            iconTone: file => file.isFolder ? "accent" : "secondary", picture: file => file.picture,
          },
          { id: "modified", title: t`Modified`, value: file => file.modified, width: FILES_WIDTHS.modified },
          { id: "size", title: t`Size`, value: file => file.size, width: FILES_WIDTHS.size, isNumeric: true },
          { id: "kind", title: t`Kind`, value: file => file.kind, width: FILES_WIDTHS.kind },
        ]} />
      </FilesBox>
    </Page>
  </Preview>
), LAB);

export const LibrarySelects = entry("Spacing check: the library's selects", () => (
  <Preview>
    <Page>
      <SelectBox><Select label={t`Sort by`} options={SORTS} defaultValue="date" size="small" width={140} isInitiallyOpen testID="check-small" /></SelectBox>
      <SelectBox><Select label={t`Sort by`} options={SORTS} defaultValue="date" size="regular" width={140} isInitiallyOpen testID="check-regular" /></SelectBox>
      <SelectBox><Select label={t`Sort by`} options={SORTS} defaultValue="date" size="large" width={140} isInitiallyOpen testID="check-large" /></SelectBox>
    </Page>
  </Preview>
), LAB);

export const CopiesFiles = entry("Spacing check: the copies' list", () => (
  <Page>
    <TableRoom><CopyFiles /></TableRoom>
  </Page>
), LAB);

export const CopiesSelects = entry("Spacing check: the copies' selects", () => (
  <Page>
    <SelectBox><CopySelect size="small" /></SelectBox>
    <SelectBox><CopySelect size="regular" /></SelectBox>
    <SelectBox><CopySelect size="large" /></SelectBox>
  </Page>
), LAB);
