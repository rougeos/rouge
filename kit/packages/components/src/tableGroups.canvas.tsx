// Groups under headings (T1960), over Files' Applications: the apps of an account by whether they are
// installed. The first table is the one to try; the others are held still.
//
// The "Headings:" entries are FOR THE COMPARISON ONLY (T1960, T2555; the owner, 2026-12-31: one
// heading style in the sidebar and over a table's groups). They go with section-heading.ts.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { appWindow, cloud, download, fileText, hardDrive, house, image, layoutGrid } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Checkbox } from "./checkbox.tsx";
import { Column } from "./column.tsx";
import { OnMaterial } from "./material-context.ts";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { SectionHeadingContext, type SectionHeadingLook } from "./section-heading.ts";
import { SegmentedControl, type SegmentOption } from "./segmentedControl.tsx";
import { Sidebar, type SidebarSection } from "./sidebar.tsx";
import { SplitView } from "./splitView.tsx";
import { Table, type TableColumn, type TableGroup, type TableSort } from "./table.tsx";
import { Toolbar, ToolbarTitle } from "./toolbar.tsx";
import { WindowFrame } from "./windowFrame.tsx";

//
// Constants.
//

interface App {
  readonly id: string;
  readonly name: string;
  readonly size: string;
  readonly isInstalled: boolean;
}

const APPS: readonly App[] = [
  { id: "calendar", name: "Calendar", size: "No data yet", isInstalled: true },
  { id: "files", name: "Files", size: "4 MB", isInstalled: true },
  { id: "mail", name: "Mail", size: "286 MB", isInstalled: true },
  { id: "notes", name: "Notes", size: "12 MB", isInstalled: true },
  { id: "radio", name: "Radio", size: "Unknown", isInstalled: true },
  { id: "settings", name: "Settings", size: "640 KB", isInstalled: true },
  { id: "music", name: "Music", size: "1.2 GB", isInstalled: false },
  { id: "sketch", name: "Sketchbook", size: "83 MB", isInstalled: false },
];

// Some of them, for the stills that compare the headings.
const FEW = APPS.filter(app => ["mail", "notes", "settings", "music", "sketch"].includes(app.id));

const PLACES: SidebarSection[] = [
  { id: "favorites", title: "Favorites", items: [
    { id: "home", label: "Home", icon: house },
    { id: "applications", label: "Applications", icon: layoutGrid },
    { id: "documents", label: "Documents", icon: fileText },
    { id: "downloads", label: "Downloads", icon: download },
    { id: "pictures", label: "Pictures", icon: image },
  ] },
  { id: "locations", title: "Locations", items: [
    { id: "disk", label: "Atlas 7", icon: hardDrive },
    { id: "cloud", label: "Cloud Drive", icon: cloud },
  ] },
];

// Enough to show two headings in each, small enough to set side by side.
const SIDE_PLACES: SidebarSection[] = PLACES.map(section => ({ ...section, items: section.items.slice(0, 2) }));
const SIDE_APPS = APPS.filter(app => ["mail", "notes", "music"].includes(app.id));
const SIDE_COLUMNS_TITLE = "Name";

const LOOKS: SegmentOption<SectionHeadingLook>[] = [
  { value: "today", label: "Today" },
  { value: "small", label: "Small and light" },
  { value: "mac", label: "Small and bold" },
  { value: "caps", label: "Capitals" },
  { value: "room", label: "More room" },
];

const SIZES: Readonly<Record<SectionHeadingLook, string>> = {
  today: "13 pt, as now",
  small: "12 pt",
  mac: "12 pt",
  caps: "12 pt",
  room: "13 pt, as now",
};

const APPEARANCES = ["light", "dark"] as const;

const rowKey = (app: App) => app.id;
const statusGroup = (app: App): TableGroup =>
  app.isInstalled ? { key: "installed", title: "Installed" } : { key: "uninstalled", title: "Uninstalled" };

const COLUMNS: readonly TableColumn<App>[] = [
  {
    id: "name", title: "Name", value: app => app.name, icon: () => appWindow, isSortable: true,
    iconTone: app => (app.isInstalled ? "accent" : "secondary"),
  },
  { id: "status", title: "Status", value: app => (app.isInstalled ? "Installed" : "Uninstalled · Data kept"), width: 160 },
  { id: "size", title: "App Data", value: app => app.size, width: 106, isNumeric: true },
];

/** By name, and with groups the installed apps first under either direction. */
function sorted(apps: readonly App[], sort: TableSort, isGrouped: boolean): readonly App[] {
  const sign = sort.direction === "ascending" ? 1 : -1;
  return [...apps].sort((a, b) => (isGrouped ? Number(b.isInstalled) - Number(a.isInstalled) : 0) || sign * a.name.localeCompare(b.name));
}

//
// Props.
//

interface StillProps {
  readonly caption: string;
  readonly rows: readonly App[];
  readonly selected: readonly string[];
  /** The rows' height in points, so that the box holds them and no more. */
  readonly height: number;
  readonly testID: string;
}

interface SideProps {
  readonly look: SectionHeadingLook;
  readonly name: string;
  readonly testID: string;
}

//
// Style.
//

const Sides = tiwi(Row)`
  items-start
  gap-6
`;

const Entry = tiwi(Column)`
  gap-6
`;

const Controls = tiwi(Row)`
  items-center
  gap-3
  pb-2
`;

const Caption = tiwi.text`
  text-[12px]
  text-secondary
`;

const Box = tiwi.view`
  w-[440px]
  h-[296px]
`;

const StillBox = tiwi.view`
  w-[440px]
`;

// The two appearances, close enough that both are in the preview's window at once.
const Sheets = tiwi(Column)`
  gap-2
`;

const Window = tiwi(Column)`
  items-center
  gap-3
`;

const Sheet = tiwi(Row)`
  items-start
  gap-2
  p-3
  rounded-xl
  corner-continuous
  bg-chrome
`;

const Side = tiwi(Column)`
  w-[196px]
  gap-1
`;

const SideName = tiwi.text`
  px-4
  text-xs
  font-medium
  text-primary
`;

const SidePlaces = tiwi.view`
  h-[168px]
`;

const SideTable = tiwi.view`
  h-[170px]
  rounded-lg
  corner-continuous
  overflow-hidden
  bg-surface-1
`;

//
// Component.
//

const Live: FC = () => {
  const [apps, setApps] = useState(APPS);
  const [sort, setSort] = useState<TableSort>({ column: "name", direction: "ascending" });
  const [isGrouped, setGrouped] = useState(true);
  const [selected, setSelected] = useState<readonly string[]>(["notes"]);
  const chosen = apps.find(app => app.id === selected[0]);
  const move = () => setApps(apps.map(app => (selected.includes(app.id) ? { ...app, isInstalled: !chosen?.isInstalled } : app)));

  return (
    <Column>
      <Controls>
        <Checkbox label="Group by Status" isChecked={isGrouped} onChange={setGrouped} testID="tgr-group" />
        <Button isDisabled={!chosen} testID="tgr-move" onPress={move}>{chosen?.isInstalled === false ? "Reinstall" : "Uninstall"}</Button>
      </Controls>
      <Box>
        <Table label="Apps" rows={sorted(apps, sort, isGrouped)} rowKey={rowKey} columns={COLUMNS} group={isGrouped ? statusGroup : undefined}
          sort={sort} selected={selected} isFramed testID="tgr" onSelectionChange={setSelected} onSort={setSort} />
      </Box>
    </Column>
  );
};

const Still: FC<StillProps> = props => {
  const { caption, rows, selected, height, testID } = props;

  return (
    <Column>
      <Caption>{caption}</Caption>
      {/* The header's 28 pt, the 8 pt above and below the rows, and the frame's hairlines. */}
      <StillBox style={{ h: height + 45 }}>
        <Table label="Apps" rows={rows} rowKey={rowKey} columns={COLUMNS} group={statusGroup} selected={selected}
          forceState={["focus"]} isFramed testID={testID} />
      </StillBox>
    </Column>
  );
};

/** A window as Files', with one look of heading in its sidebar and over its groups. */
const Headings: FC = () => {
  const [look, setLook] = useState<SectionHeadingLook>("today");
  const [sort, setSort] = useState<TableSort>({ column: "name", direction: "ascending" });
  const [selected, setSelected] = useState<readonly string[]>([]);

  return (
    <Window>
      <SegmentedControl label="Headings" options={LOOKS} value={look} onChange={setLook} />
      {/* Made anew on a change, since a sidebar's row is written once. */}
      <SectionHeadingContext key={look} value={look}>
        <WindowFrame title="Applications" layout="unified" width={760} height={420}
          toolbar={<Toolbar label="Applications"><ToolbarTitle title="Applications" subtitle={`${APPS.length} apps`} /></Toolbar>}>
          <SplitView testID="headings-split" panes={[
            { id: "places", label: "Sidebar", width: 190, minWidth: 160, isSidebar: true, content: <Sidebar label="Places" sections={PLACES} defaultSelected="applications" testID="headings-places" /> },
            { id: "apps", label: "Applications", minWidth: 360, content: (
              <Table label="Apps" rows={sorted(APPS, sort, true)} rowKey={rowKey} columns={COLUMNS} group={statusGroup}
                sort={sort} selected={selected} testID="headings-apps" onSelectionChange={setSelected} onSort={setSort} />
            ) },
          ]} />
        </WindowFrame>
      </SectionHeadingContext>
    </Window>
  );
};

/** One look, small: the sidebar over the table. */
const HeadingSide: FC<SideProps> = props => {
  const { look, name, testID } = props;

  return (
    <Side>
      <SideName>{name}</SideName>
      <SectionHeadingContext value={look}>
        <SidePlaces>
          <OnMaterial value>
            <Sidebar label={name} sections={SIDE_PLACES} testID={`${testID}-places`} />
          </OnMaterial>
        </SidePlaces>
        <SideTable>
          <Table label={name} rows={SIDE_APPS} rowKey={rowKey} group={statusGroup} testID={`${testID}-apps`}
            columns={[{ id: "name", title: SIDE_COLUMNS_TITLE, value: app => app.name, icon: () => appWindow }]} />
        </SideTable>
      </SectionHeadingContext>
    </Side>
  );
};

//
// Entries.
//

export const HeadingsInWindow = entry("Headings: sidebar and table", () => <Headings />,
  { group: "Components/List and Table", size: "content", padding: 24, center: true, background: "sunken" });

export const HeadingsSideBySide = entry("Headings: styles side by side", () => (
  <Sheets>
    {APPEARANCES.map(appearance => (
      <Sheet key={appearance} appearance={appearance}>
        {LOOKS.map(look => (
          <HeadingSide key={look.value} look={look.value} name={`${look.label} · ${SIZES[look.value]}`} testID={`side-${appearance}-${look.value}`} />
        ))}
      </Sheet>
    ))}
  </Sheets>
), { group: "Components/List and Table", size: "content", padding: 12, background: "sunken" });

export const TableGroups = entry("Table: groups", () => (
  <Entry>
    <Sides>
      <Live />
      <Preview>
        <Still caption="32 pt Headings" rows={FEW} selected={["settings", "music"]} height={176} testID="tgr-32" />
      </Preview>
    </Sides>
    <Preview>
      <Sides>
        <Still caption="Search Leaves One Row in Each" rows={APPS.filter(app => app.name.startsWith("S"))} selected={[]} height={104} testID="tgr-found" />
        <Still caption="Search Hides a Group" rows={APPS.filter(app => app.name === "Mail")} selected={[]} height={48} testID="tgr-one" />
      </Sides>
    </Preview>
  </Entry>
), { group: "Components/List and Table", size: "content", padding: 24 });
