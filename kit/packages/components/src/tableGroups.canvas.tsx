// Groups under headings (T1960), over Files' Applications: the apps of an account by whether they are
// installed. The first table is the one to try; the others are held still.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { appWindow } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Checkbox } from "./checkbox.tsx";
import { Column } from "./column.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { Table, type TableColumn, type TableGroup, type TableSort } from "./table.tsx";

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
  readonly headingHeight?: number;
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
  const { caption, rows, selected, height, headingHeight, testID } = props;

  return (
    <Column>
      <Caption>{caption}</Caption>
      {/* The header's 28 pt, the 8 pt above and below the rows, and the frame's hairlines. */}
      <StillBox style={{ h: height + 45 }}>
        <Table label="Apps" rows={rows} rowKey={rowKey} columns={COLUMNS} group={statusGroup} selected={selected} headingHeight={headingHeight}
          forceState={["focus"]} isFramed testID={testID} />
      </StillBox>
    </Column>
  );
};

//
// Entries.
//

export const TableGroups = entry("Table: groups", () => (
  <Entry>
    <Sides>
      <Live />
      <Preview>
        <Sides>
          <Still caption="32 pt Headings (the Pick)" rows={FEW} selected={["settings", "music"]} height={176} testID="tgr-32" />
          <Still caption="24 pt Headings" rows={FEW} selected={["settings", "music"]} height={168} headingHeight={24} testID="tgr-24" />
        </Sides>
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
