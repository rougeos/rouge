// Rows that open (T1661), over the kind of data Task Manager lists: an app with more than one
// process opens to show each. The first table is the one to try; the others are held still.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { calendar, clock, fileText, globe, mail, music, terminal, type Icon } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { Table, type TableColumn, type TableSort } from "./table.tsx";

//
// Constants.
//

interface Process {
  readonly id: string;
  readonly name: string;
  readonly icon: Icon;
  readonly cpu: number;
  readonly memory: number;
  readonly under?: readonly Process[];
}

const APPS: readonly Process[] = [
  {
    id: "browser", name: "Web Browser, 2 processes", icon: globe, cpu: 12.4, memory: 912,
    under: [
      { id: "browser-1", name: "Started 8:02 AM", icon: clock, cpu: 9.1, memory: 640 },
      { id: "browser-2", name: "Started 11:47 AM", icon: clock, cpu: 3.3, memory: 272 },
    ],
  },
  { id: "music", name: "Music", icon: music, cpu: 4.8, memory: 214 },
  {
    id: "editor", name: "Text Editor, 2 processes", icon: fileText, cpu: 1.9, memory: 188,
    under: [
      { id: "editor-1", name: "Started 9:14 AM", icon: clock, cpu: 1.6, memory: 121 },
      { id: "editor-2", name: "Started 2:30 PM", icon: clock, cpu: 0.3, memory: 67 },
    ],
  },
  { id: "mail", name: "Mail", icon: mail, cpu: 0.7, memory: 301 },
  { id: "calendar", name: "Calendar", icon: calendar, cpu: 0.1, memory: 96 },
];

// Two levels: an environment, its terminal, and what runs in it.
const DEEP: readonly Process[] = [
  {
    id: "environment", name: "Website Environment", icon: terminal, cpu: 22.0, memory: 1480,
    under: [
      {
        id: "shell", name: "Terminal", icon: terminal, cpu: 21.4, memory: 1360,
        under: [{ id: "server", name: "Preview Server", icon: globe, cpu: 21.0, memory: 1310 }],
      },
      { id: "notes", name: "Text Editor", icon: fileText, cpu: 0.6, memory: 120 },
    ],
  },
  { id: "mail", name: "Mail", icon: mail, cpu: 0.7, memory: 301 },
];

const rowKey = (row: Process) => row.id;
const childRows = (row: Process) => row.under;

const COLUMNS: readonly TableColumn<Process>[] = [
  { id: "name", title: "App", value: row => row.name, icon: row => row.icon, isIconFilled: true, isSortable: true },
  { id: "cpu", title: "CPU", value: row => `${row.cpu.toFixed(1)}%`, width: 90, isNumeric: true, isSortable: true },
  { id: "memory", title: "Memory", value: row => `${row.memory} MB`, width: 110, isNumeric: true, isSortable: true },
];

/** `rows` and the rows under each, every list of siblings in the order of `sort`. */
function sorted(rows: readonly Process[], sort: TableSort): readonly Process[] {
  const sign = sort.direction === "ascending" ? 1 : -1;
  const by = (a: Process, b: Process) =>
    sign * (sort.column === "cpu" ? a.cpu - b.cpu : sort.column === "memory" ? a.memory - b.memory : a.name.localeCompare(b.name));
  return [...rows].sort(by).map(row => (row.under ? { ...row, under: sorted(row.under, sort) } : row));
}

//
// Props.
//

interface StillProps {
  readonly caption: string;
  readonly rows: readonly Process[];
  readonly expanded: readonly string[];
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

const Caption = tiwi.text`
  text-[12px]
  text-secondary
`;

const Box = tiwi.view`
  w-[480px]
  h-[320px]
`;

const StillBox = tiwi.view`
  w-[480px]
  h-[252px]
`;

//
// Component.
//

const Live: FC = () => {
  const [sort, setSort] = useState<TableSort>({ column: "cpu", direction: "descending" });

  return (
    <Box>
      <Table label="Running apps" rows={sorted(APPS, sort)} rowKey={rowKey} childRows={childRows} columns={COLUMNS} sort={sort}
        isFramed testID="tro" onSort={setSort} />
    </Box>
  );
};

const Still: FC<StillProps> = props => {
  const { caption, rows, expanded, selected, testID } = props;

  return (
    <Column>
      <Caption>{caption}</Caption>
      <StillBox>
        <Table label="Running apps" rows={rows} rowKey={rowKey} childRows={childRows} columns={COLUMNS} expanded={expanded}
          selected={selected} forceState={["focus"]} isFramed testID={testID} />
      </StillBox>
    </Column>
  );
};

//
// Entries.
//

export const TableRowsThatOpen = entry("Table: rows that open", () => (
  <Sides>
    <Live />
    <Preview>
      <Stills>
        <Still caption="Closed" rows={APPS} expanded={[]} selected={["editor"]} testID="tro-shut" />
        <Still caption="Open, a Process Selected" rows={APPS} expanded={["browser"]} selected={["browser-2"]} testID="tro-open" />
        <Still caption="Two Levels" rows={DEEP} expanded={["environment", "shell"]} selected={["environment"]} testID="tro-deep" />
        <Still caption="No Row Can Open" rows={APPS.filter(row => !row.under)} expanded={[]} selected={["mail"]} testID="tro-flat" />
      </Stills>
    </Preview>
  </Sides>
), { group: "Components/List and Table", size: "content", padding: 24 });
