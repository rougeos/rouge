// A file browser's window for the spacing comparison (T454): the library's frame, toolbar
// controls and content card, with a copy of the sidebar's rows and of the table's header and rows
// whose spacing comes from the set in use (spacing-sets.ts). Today's set draws them as the library
// does (sidebar.tsx, table.tsx, toolbar.tsx); the frame's own measures (the lights, the 8 pt toolbar
// inset, the card's 8 pt inset) are the library's in every set.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import {
  Column, Icon, IconButton, Row, SearchField, SegmentedControl, Toolbar, ToolbarGroup, ToolbarSpace, ToolbarTitle,
  WindowContent, WindowFrame,
} from "@rouge-kit/components";
import {
  chevronLeft, chevronRight, clock, cloud, download, fileText, folder, folderPlus, house, image, layoutGrid, layoutList,
  monitor, panelLeft, share, trash,
} from "@rouge-kit/icons";
import { useSpacing } from "./spacing-sets.ts";

//
// Constants.
//

const VIEWS = [
  { value: "grid", label: t`Icons`, icon: layoutGrid, isIconOnly: true },
  { value: "list", label: t`List`, icon: layoutList, isIconOnly: true },
];

const PLACES = [
  { key: "recents", icon: clock, title: t`Recents` },
  { key: "home", icon: house, title: t`Home` },
  { key: "documents", icon: fileText, title: t`Documents` },
  { key: "downloads", icon: download, title: t`Downloads` },
  { key: "pictures", icon: image, title: t`Pictures` },
];

const LOCATIONS = [
  { key: "disk", icon: monitor, title: t`This Computer` },
  { key: "cloud", icon: cloud, title: t`Shared Drive` },
  { key: "trash", icon: trash, title: t`Trash` },
];

const FILES = [
  { key: "f1", icon: folder, name: t`Invoices`, kind: t`Folder`, size: t`--` },
  { key: "f2", icon: folder, name: t`Projects`, kind: t`Folder`, size: t`--` },
  { key: "f3", icon: fileText, name: t`Quarterly Report.pdf`, kind: t`PDF Document`, size: t`2.4 MB` },
  { key: "f4", icon: fileText, name: t`Meeting Notes.txt`, kind: t`Plain Text`, size: t`12 KB` },
  { key: "f5", icon: image, name: t`Cover.png`, kind: t`PNG Image`, size: t`860 KB` },
  { key: "f6", icon: fileText, name: t`Budget.ods`, kind: t`Spreadsheet`, size: t`48 KB` },
  { key: "f7", icon: image, name: t`Site Plan.jpg`, kind: t`JPEG Image`, size: t`3.1 MB` },
  { key: "f8", icon: fileText, name: t`Contract Draft.odt`, kind: t`Text Document`, size: t`96 KB` },
];

const SELECTED_PLACE = "documents";
const SELECTED_FILE = "f3";

//
// Style.
//

const ToolbarRow = tiwi(Row)`
  items-center
  grow
  h-full
`;

const SearchBox = tiwi.view`
  w-[160px]
  shrink
`;

const Body = tiwi(Row)`
  grow
  min-h-0
`;

// The unified layout: the sidebar on the window's chrome, no background or edge of its own.
const SidebarPane = tiwi(Column)`
  w-[200px]
  shrink-0
`;

const SidebarHeader = tiwi(Row)`
  items-end
  h-[28px]
  pb-1
`;

const SidebarHeaderText = tiwi.text`
  text-xs
  font-semibold
  text-tertiary
  truncate
`;

const SidebarRow = tiwi(Row)`
  h-[28px]
`;

const Pill = tiwi(Row)`
  items-center
  grow
  h-full
  rounded-md
  corner-continuous
  text-xs
  text-primary

  ${{
    selected: "bg-fill-3",
  }}
`;

const IconCell = tiwi(Row)`
  items-center
  justify-center
  h-full
  shrink-0
`;

const SidebarLabel = tiwi.text`
  grow
  min-w-0
  truncate
`;

const Table = tiwi(Column)`
  grow
  min-h-0
`;

const HeaderRow = tiwi(Row)`
  items-center
  h-[28px]
  shrink-0
  border-b
  border-line-0
`;

const HeaderTitle = tiwi.text`
  text-[12px]
  leading-[15px]
  text-secondary
  truncate
`;

const NameColumn = tiwi(Row)`
  items-center
  grow
  min-w-0
`;

const KindColumn = tiwi(Row)`
  items-center
  w-[130px]
  shrink-0
`;

const SizeColumn = tiwi(Row)`
  items-center
  justify-end
  w-[80px]
  shrink-0
`;

const Rows = tiwi(Column)`
  grow
  min-h-0
`;

const RowOuter = tiwi(Row)`
  h-[24px]
`;

const Band = tiwi(Row)`
  items-center
  grow
  h-full
  rounded-md
  corner-continuous

  ${{
    band: {
      even: "",
      odd: "bg-fill-1",
      selected: "bg-fill-3",
    },
  }}
`;

const CellText = tiwi.text`
  text-xs
  text-primary
  truncate

  ${{
    tone: {
      primary: "",
      secondary: "text-secondary",
    },
  }}
`;

const CellIcon = tiwi(Row)`
  items-center
  shrink-0
  text-secondary
`;

//
// Component.
//

export const SpacingWindow: FC = () => {
  const s = useSpacing();
  // The header's text over the rows' icons, as the library aligns them (sidebar.tsx, Header).
  const sidebarHeaderInset = s.rowInset + s.sidebarPad + (s.sidebarIconCell - 16) / 2;
  const cell = { pl: s.cellPad, pr: s.cellPad };
  const sidebarRow = (p: (typeof PLACES)[number]) => (
    <SidebarRow key={p.key} style={{ pl: s.rowInset, pr: s.rowInset }}>
      <Pill $selected={p.key === SELECTED_PLACE} style={{ pl: s.sidebarPad, pr: s.sidebarPad }}>
        <IconCell style={{ w: s.sidebarIconCell }}><Icon icon={p.icon} size={16} /></IconCell>
        <SidebarLabel style={{ ml: s.sidebarLabelLead }}>{p.title}</SidebarLabel>
      </Pill>
    </SidebarRow>
  );
  return (
    <WindowFrame title={t`Documents`} layout="unified" width={780} height={430} toolbar={
      <Toolbar label={t`Documents`}>
        <ToolbarRow style={{ gap: s.toolbarGap }}>
          <ToolbarGroup label={t`Navigation`}>
            <IconButton icon={panelLeft} label={t`Sidebar`} />
            <IconButton icon={chevronLeft} label={t`Back`} />
            <IconButton icon={chevronRight} label={t`Forward`} />
          </ToolbarGroup>
          <ToolbarTitle title={t`Documents`} subtitle={t`8 Items`} />
          <ToolbarSpace />
          <SegmentedControl label={t`View`} options={VIEWS} defaultValue="list" />
          <ToolbarGroup label={t`Actions`}>
            <IconButton icon={folderPlus} label={t`New Folder`} />
            <IconButton icon={share} label={t`Share`} />
          </ToolbarGroup>
          <SearchBox><SearchField variant="light" /></SearchBox>
        </ToolbarRow>
      </Toolbar>
    }>
      <Body>
        <SidebarPane>
          <SidebarHeader style={{ pl: sidebarHeaderInset, pr: s.rowInset }}><SidebarHeaderText><Tr>Places</Tr></SidebarHeaderText></SidebarHeader>
          {PLACES.map(sidebarRow)}
          <SidebarHeader style={{ pl: sidebarHeaderInset, pr: s.rowInset }}><SidebarHeaderText><Tr>Locations</Tr></SidebarHeaderText></SidebarHeader>
          {LOCATIONS.map(sidebarRow)}
        </SidebarPane>
        <WindowContent>
          <Table>
            <HeaderRow style={{ pl: s.rowInset, pr: s.rowInset }}>
              <NameColumn style={cell}><HeaderTitle><Tr>Name</Tr></HeaderTitle></NameColumn>
              <KindColumn style={cell}><HeaderTitle><Tr>Kind</Tr></HeaderTitle></KindColumn>
              <SizeColumn style={cell}><HeaderTitle><Tr>Size</Tr></HeaderTitle></SizeColumn>
            </HeaderRow>
            <Rows style={{ pt: s.tableEnds, pb: s.tableEnds }}>
              {FILES.map((f, i) => (
                <RowOuter key={f.key} style={{ pl: s.rowInset, pr: s.rowInset }}>
                  <Band $band={f.key === SELECTED_FILE ? "selected" : i % 2 ? "odd" : "even"}>
                    <NameColumn style={cell}>
                      <CellIcon style={{ mr: s.cellIconGap }}><Icon icon={f.icon} size={16} /></CellIcon>
                      <CellText>{f.name}</CellText>
                    </NameColumn>
                    <KindColumn style={cell}><CellText $tone="secondary">{f.kind}</CellText></KindColumn>
                    <SizeColumn style={cell}><CellText $tone="secondary">{f.size}</CellText></SizeColumn>
                  </Band>
                </RowOuter>
              ))}
            </Rows>
          </Table>
        </WindowContent>
      </Body>
    </WindowFrame>
  );
};
