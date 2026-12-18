// example:start
import { useMemo, useState, type FC } from "react";
import { Table, type TableColumn, type TableSort } from "@rouge-kit/components";
import { fileText, folder } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

interface Doc {
  readonly id: string;
  readonly name: string;
  readonly kind: "folder" | "file";
  readonly size: number;
}

//
// Constants.
//

const DOCS: Doc[] = [
  { id: "1", name: "Invoices", kind: "folder", size: 0 },
  { id: "2", name: "Budget.numbers", kind: "file", size: 182 },
  { id: "3", name: "Notes.txt", kind: "file", size: 4 },
  { id: "4", name: "Report.pdf", kind: "file", size: 2310 },
];

const COLUMNS: TableColumn<Doc>[] = [
  { id: "name", title: "Name", value: (d) => d.name, icon: (d) => (d.kind === "folder" ? folder : fileText), isSortable: true },
  { id: "size", title: "Size", value: (d) => (d.kind === "folder" ? "--" : `${d.size} KB`), width: 90, isNumeric: true, isSortable: true },
];

//
// Style.
//

const Frame = tiwi.view`
  w-96
  h-44
`;

//
// Component.
//

export const Documents: FC = () => {
  const [sort, setSort] = useState<TableSort>({ column: "name", direction: "ascending" });
  const [selected, setSelected] = useState<string[]>([]);
  const rows = useMemo(() => {
    const sorted = [...DOCS].sort((a, b) => (sort.column === "size" ? a.size - b.size : a.name.localeCompare(b.name)));
    return sort.direction === "ascending" ? sorted : sorted.reverse();
  }, [sort]);

  return (
    <Frame>
      <Table
        label="Documents"
        rows={rows}
        rowKey={(d) => d.id}
        columns={COLUMNS}
        sort={sort}
        onSort={setSort}
        selectionMode="multiple"
        selected={selected}
        onSelectionChange={setSelected}
        isFramed
      />
    </Frame>
  );
};
// example:end
