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

const rowKey = (app: App) => app.id;
const statusGroup = (app: App): TableGroup =>
  app.isInstalled ? { key: "installed", title: "Installed" } : { key: "uninstalled", title: "Uninstalled" };

const COLUMNS: readonly TableColumn<App>[] = [
  {
    id: "name", title: "Name", value: app => app.name, icon: () => appWindow, isSortable: true,
    iconTone: app => (app.isInstalled ? "accent" : "secondary"),
  },
  { id: "status", title: "Status", value: app => (app.isInstalled ? "Installed" : "Uninstalled · Data kept"), width: 170 },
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
  readonly testID: string;
}

//
// Style.
//

const Sides = tiwi(Row)`
  items-start
  gap-6
`;

const Stills = tiwi(Column)`
  gap-4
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
  w-[560px]
  h-[320px]
`;

const StillBox = tiwi.view`
  w-[560px]
  h-[276px]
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
  const { caption, rows, selected, testID } = props;

  return (
    <Column>
      <Caption>{caption}</Caption>
      <StillBox>
        <Table label="Apps" rows={rows} rowKey={rowKey} columns={COLUMNS} group={statusGroup} selected={selected}
          forceState={["focus"]} isFramed testID={testID} />
      </StillBox>
    </Column>
  );
};

//
// Entries.
//

export const TableGroups = entry("Table: groups", () => (
  <Sides>
    <Live />
    <Preview>
      <Stills>
        <Still caption="A Selection on Both Sides of a Heading" rows={APPS} selected={["settings", "music"]} testID="tgr-both" />
        <Still caption="Search Leaves One Group" rows={APPS.filter(app => app.name.startsWith("S"))} selected={[]} testID="tgr-found" />
        <Still caption="Search Hides a Group" rows={APPS.filter(app => app.name.startsWith("M") && app.isInstalled)} selected={[]} testID="tgr-one" />
      </Stills>
    </Preview>
  </Sides>
), { group: "Components/List and Table", size: "content", padding: 24 });
