// T1611: the window title's size and its gap to the subtitle, in our standard window, for the
// owner to choose. Goes, with title-trial.ts, once they have.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { chevronLeft, chevronRight, fileSpreadsheet, fileText, folder, folderPlus, galleryVertical, image, layoutGrid, layoutList, maximize, share, zoomIn, zoomOut, type Icon as IconData } from "@rouge-kit/icons";
import { TitleTrialContext, type TitleTrial } from "./title-trial.ts";
import { WindowFrame } from "./windowFrame.tsx";
import { WindowContent } from "./windowContent.tsx";
import { IconButton } from "./iconButton.tsx";
import { JoinedButtons } from "./joinedButtons.tsx";
import { SearchField } from "./searchField.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { Sidebar } from "./sidebar.tsx";
import { Table, type TableColumn } from "./table.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { SECTIONS } from "./Sidebar.canvas.tsx";

//
// Types.
//

type Doc = { id: string; name: string; modified: string; size: string; icon: IconData };

//
// Constants.
//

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
];

const COLUMNS: TableColumn<Doc>[] = [
  { id: "name", title: "Name", value: f => f.name, icon: f => f.icon },
  { id: "modified", title: "Date Modified", value: f => f.modified, width: 120 },
  { id: "size", title: "Size", value: f => f.size, width: 70, isNumeric: true },
];

const GAPS = [6, 8, 10] as const;
const SIZES = [13, 14, 15] as const;

const ROWS_OF_GRID: readonly { size: TitleTrial["size"]; subtitle: TitleTrial["subtitle"] }[] = [
  { size: 13, subtitle: 11 },
  { size: 14, subtitle: 11 },
  { size: 15, subtitle: 11 },
  { size: 15, subtitle: 12 },
];

//
// Props.
//

interface BarWindowProps {
  readonly width: number;
  readonly title: string;
  readonly subtitle: string | undefined;
  readonly id: string;
}

interface LabeledProps {
  readonly label: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-4
  p-6
`;

const Choices = tiwi.view`
  flex
  flex-row
  items-center
  gap-4
`;

const Line = tiwi.view`
  flex
  flex-row
  items-start
  gap-4
`;

const Block = tiwi.view`
  flex
  flex-col
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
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

const Labeled: FC<LabeledProps> = props => {
  const { label, children } = props;
  return (
    <Block>
      <Caption>{label}</Caption>
      {children}
    </Block>
  );
};

// The standard window's bar alone: a control each side of the title, over an empty content panel.
const BarWindow: FC<BarWindowProps> = props => {
  const { width, title, subtitle, id } = props;
  return (
    <WindowFrame title={title} layout="unified" width={width} height={76} testID={id} toolbar={(
      <Toolbar label={title}>
        <JoinedButtons label="Navigation">
          <IconButton icon={chevronLeft} label="Back" />
          <IconButton icon={chevronRight} label="Forward" isDisabled />
        </JoinedButtons>
        <ToolbarTitle title={title} subtitle={subtitle} testID={`${id}-title`} />
        <ToolbarSpace />
        <IconButton icon={share} label="Share" />
      </Toolbar>
    )}>
      <WindowContent isAlone />
    </WindowFrame>
  );
};

const FilesWindow: FC = () => (
  <WindowFrame title="Documents" layout="unified" width={860} height={240} testID="files" toolbar={(
    <Toolbar label="Documents">
      <JoinedButtons label="Navigation">
        <IconButton icon={chevronLeft} label="Back" />
        <IconButton icon={chevronRight} label="Forward" isDisabled />
      </JoinedButtons>
      <ToolbarTitle title="Documents" subtitle="12 items, 1 selected" testID="files-title" />
      <ToolbarSpace />
      <SegmentedControl label="View" options={VIEWS} defaultValue="list" />
      <IconButton icon={folderPlus} label="New Folder" />
      <IconButton icon={share} label="Share" />
      <SearchBox><SearchField variant="light" /></SearchBox>
    </Toolbar>
  )}>
    <Body role="none">
      <SidePane role="none">
        <Sidebar label="Places" sections={SECTIONS.slice(0, 2)} defaultSelected="documents" />
      </SidePane>
      <WindowContent>
        <TablePane role="none">
          <Table label="Documents" columns={COLUMNS} rows={ROWS} rowKey={f => f.id} defaultSelected={["d2"]} />
        </TablePane>
      </WindowContent>
    </Body>
  </WindowFrame>
);

const PreviewWindow: FC = () => (
  <WindowFrame title="Harbor at Dusk.jpg" layout="unified" width={420} height={76} testID="preview" toolbar={(
    <Toolbar label="Harbor at Dusk.jpg">
      <ToolbarTitle title="Harbor at Dusk.jpg" subtitle="3024 × 2016 · 42%" testID="preview-title" />
      <ToolbarSpace />
      <JoinedButtons label="Zoom">
        <IconButton icon={zoomOut} label="Zoom Out" />
        <IconButton icon={zoomIn} label="Zoom In" />
      </JoinedButtons>
      <IconButton icon={maximize} label="Zoom to Fit" />
    </Toolbar>
  )}>
    <WindowContent isAlone />
  </WindowFrame>
);

const Compare: FC = () => {
  const [size, setSize] = useState<TitleTrial["size"]>(13);
  const [gap, setGap] = useState<TitleTrial["gap"]>(6);
  const [subtitle, setSubtitle] = useState<TitleTrial["subtitle"]>(11);

  return (
    <Page>
      <Choices>
        <Caption>Gap</Caption>
        <SegmentedControl label="Gap" options={GAPS.map(v => ({ value: String(v), label: v === 6 ? "6 (today)" : String(v) }))} value={String(gap)} onChange={v => setGap(Number(v) as TitleTrial["gap"])} testID="gap" />
        <Caption>Title</Caption>
        <SegmentedControl label="Title size" options={[{ value: "13", label: "13 (today)" }, { value: "14", label: "14" }, { value: "15", label: "15" }]} value={String(size)} onChange={v => setSize(Number(v) as TitleTrial["size"])} testID="size" />
        <Caption>Subtitle</Caption>
        <SegmentedControl label="Subtitle size" options={[{ value: "11", label: "11 (today)" }, { value: "12", label: "12" }]} value={String(subtitle)} onChange={v => setSubtitle(Number(v) as TitleTrial["subtitle"])} testID="subtitle" />
      </Choices>
      <TitleTrialContext.Provider value={{ size, gap, subtitle }}>
        <FilesWindow />
        <Line>
          <PreviewWindow />
          <Labeled label="A long title, cut">
            <BarWindow width={300} title="Quarterly planning notes for the harbor office" subtitle="128 items" id="long" />
          </Labeled>
          <Labeled label="No subtitle">
            <BarWindow width={300} title="Documents" subtitle={undefined} id="alone" />
          </Labeled>
        </Line>
        <Line>
          {SIZES.map(v => (
            <Labeled key={v} label={`Only a title (38 pt bar), ${v}`}>
              <TitleTrialContext.Provider value={{ size: v, gap, subtitle }}>
                <WindowFrame title="Documents" layout="unified" width={300} height={76} testID={`bare-${v}`}>
                  <WindowContent isAlone />
                </WindowFrame>
              </TitleTrialContext.Provider>
            </Labeled>
          ))}
        </Line>
      </TitleTrialContext.Provider>
      {ROWS_OF_GRID.map(row => (
        <Line key={`${row.size}-${row.subtitle}`}>
          {GAPS.map(g => (
            <Labeled key={g} label={`Title ${row.size}, subtitle ${row.subtitle}, gap ${g}`}>
              <TitleTrialContext.Provider value={{ size: row.size, subtitle: row.subtitle, gap: g }}>
                <BarWindow width={300} title="Documents" subtitle="12 items" id={`grid-${row.size}-${row.subtitle}-${g}`} />
              </TitleTrialContext.Provider>
            </Labeled>
          ))}
        </Line>
      ))}
    </Page>
  );
};

//
// Entries.
//

export const TitleAndSubtitle = entry("Window: title and subtitle (compare)", () => <Compare />, { group: "Patterns/Toolbar", size: "content", background: "sunken" });
