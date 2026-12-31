// A folder of 10,000 files in a table or an icon grid, with and without `offer`, and a window that
// takes what is dragged from it (tests/bench/large_offer.py; T2888). VIEW is `table`, `grid` or
// `target`; OFFER `1` or `0`; the files are said to stand in DIR.
import { useLayoutEffect, useState, type FC } from "react";
import { render, type Dropped } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { file } from "@rouge-kit/icons";
import { join } from "node:path";
import { Column, IconGrid, Table, type TableColumn } from "../../src/index.ts";

//
// Constants.
//

const VIEW = process.env.VIEW ?? "table";
const DIR = process.env.DIR ?? "/nowhere";
const OFFER = process.env.OFFER ?? "0";
const kept = (key: string) => ({ files: [join(DIR, key)] });
const KEYS = Array.from({ length: 10_000 }, (_, i) => `IMG_${String(i).padStart(5, "0")}.jpg`);
const COLUMNS: readonly TableColumn<string>[] = [
  { id: "name", title: "Name", value: (key) => key },
  { id: "kind", title: "Kind", value: () => "Picture" },
];

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  bg-surface-1
`;

const Got = tiwi.text`
  text-primary
`;

//
// Component.
//

const Folder: FC = () => {
  const [selected, setSelected] = useState<readonly string[]>([KEYS[0]!]);
  useLayoutEffect(() => console.error(`bench: selected ${selected.length} ${selected[0]}`), [selected]);
  // `1`: written inline, a new function at every render. `kept`: the same function.
  const offer = OFFER === "1" ? (key: string) => ({ files: [join(DIR, key)] }) : OFFER === "kept" ? kept : undefined;
  return (
    <Page>
      {VIEW === "table"
        ? <Table label="Table" rows={KEYS} rowKey={(key) => key} columns={COLUMNS} selected={selected} offer={offer} shouldAutoFocus testID="table" onSelectionChange={setSelected} />
        : <IconGrid label="Grid" items={KEYS} itemKey={(key) => key} title={(key) => key} icon={() => file} iconSize={48} selected={selected} offer={offer} shouldAutoFocus testID="grid" onSelectionChange={setSelected} />}
    </Page>
  );
};

const Target: FC = () => {
  const [count, setCount] = useState(0);
  return (
    <Page takes={["files"]} onDrop={(dropped: Dropped) => {
      console.error(`bench: dropped ${dropped.files?.length}`);
      setCount(dropped.files?.length ?? 0);
    }}>
      <Got testID="got">{`got ${count}`}</Got>
    </Page>
  );
};

render(VIEW === "target" ? <Target /> : <Folder />);
