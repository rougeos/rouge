// A program that offers what is dragged and hears of its own drags (`onOfferStart`, `onOfferEnd`;
// test/drag_own.py; T2903). Each is a line on its log, and so is each request that reaches it on
// the socket OWN_SOCK, as a dock's would. The row `d` goes from the table while it is dragged, and
// the table with the row `e`; the second window closes while its thing is dragged. BUSY_MS: the
// program's own code is held for that long, again and again.
import { useEffect, useRef, useState, type FC } from "react";
import { createServer } from "node:net";
import { rmSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { render, Window, type Offer } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { file } from "@rouge-kit/icons";
import { Column, IconGrid, List, Row, Table, type ListItem, type TableColumn } from "../../src/index.ts";

//
// Constants.
//

const HERE = dirname(process.env.DRAG_FILE ?? "/nowhere/dragged.txt");
const SOCKET = process.env.OWN_SOCK;
const BUSY = Number(process.env.BUSY_MS ?? 0);
const KEYS = ["a", "b", "c", "d", "e", "f"];
const CHOSEN = ["c", "a"];
const COLUMNS: readonly TableColumn<string>[] = [{ id: "name", title: "Name", value: (key) => `Row ${key}` }];
const FILES: readonly ListItem[] = ["a", "b"].map((key) => ({ id: key, title: `List ${key}`, offer: { files: [join(HERE, `l-${key}`)] } }));

const names = (files: readonly string[] | undefined) => (files ?? []).map((path) => basename(path)).join(",");
const note = (line: string) => console.error(`own: ${line} at ${Date.now()}`);

if (SOCKET) {
  rmSync(SOCKET, { force: true });
  createServer((from) => {
    let said = "";
    from.on("data", (chunk) => (said += chunk));
    from.on("end", () => note(`request ${names(JSON.parse(said))}`));
  }).listen(SOCKET);
}

if (BUSY > 0) {
  setInterval(() => {
    const start = Date.now();
    while (Date.now() - start < BUSY);
  }, BUSY + 20);
}

//
// Style.
//

const Page = tiwi(Column)`
  p-2
  gap-2
  w-full
  h-full
  bg-surface-1
`;

const TableBox = tiwi(Column)`
  h-48
`;

const GridBox = tiwi(Column)`
  h-28
`;

const FilesBox = tiwi(Column)`
  h-24
`;

const Thing = tiwi.view`
  w-24
  h-12
  bg-surface-2
`;

const Buttons = tiwi(Row)`
  gap-2
`;

const Open = tiwi.view`
  w-16
  h-8
  bg-surface-2
`;

//
// Component.
//

const App: FC = () => {
  const [rows, setRows] = useState<readonly string[]>(KEYS);
  const [hasTable, setTable] = useState(true);
  const [hasSecond, setSecond] = useState(false);
  const [selected, setSelected] = useState<readonly string[]>(CHOSEN);
  const [dragged, setDragged] = useState("");
  // Whether the next drag of the row `f` takes it out of view.
  const isFar = useRef(true);
  const again = (far: boolean) => {
    isFar.current = far;
    setRows(KEYS);
    setDragged("");
  };
  const onOfferStart = (offer: Offer, drag: number) => {
    note(`start ${drag} ${names(offer.files)}`);
    setDragged(names(offer.files));
  };
  const onOfferEnd = (isDropped: boolean, drag: number) => note(`end ${drag} ${isDropped ? "dropped" : "canceled"}`);
  useEffect(() => {
    const timer = setTimeout(() => {
      if (dragged === "t-d") setRows((was) => was.filter((key) => key !== "d"));
      if (dragged === "t-e") setTable(false);
      // As many rows above it as take it far out of view.
      if (dragged === "t-f" && isFar.current) setRows((was) => [...Array.from({ length: 200 }, (_, i) => `n${i}`), ...was]);
      if (dragged === "w-thing") setSecond(false);
    }, 600);
    return () => clearTimeout(timer);
  }, [dragged]);
  return (
    <>
      <Window onClose={() => process.exit(0)}>
        <Page>
          <Thing testID="thing" offer={{ files: [join(HERE, "v-thing")] }} onOfferStart={onOfferStart} onOfferEnd={onOfferEnd} />
          <Buttons>
            <Open testID="open" onPress={() => setSecond(true)} />
            <Open testID="near" onPress={() => again(false)} />
            <Open testID="far" onPress={() => again(true)} />
            <Open testID="mute" offer={{ files: [join(HERE, "v-mute")] }} />
          </Buttons>
          <TableBox>
            {hasTable ? (
              <Table label="Table" rows={rows} rowKey={(key) => key} columns={COLUMNS} selected={selected} offer={(key) => ({ files: [join(HERE, `t-${key}`)] })}
                testID="table" onSelectionChange={setSelected} onOfferStart={onOfferStart} onOfferEnd={onOfferEnd} />
            ) : null}
          </TableBox>
          <GridBox>
            <IconGrid label="Grid" items={["a", "b"]} itemKey={(key) => key} title={(key) => `Icon ${key}`} icon={() => file} iconSize={48}
              offer={(key) => ({ files: [join(HERE, `g-${key}`)] })} testID="grid" onOfferStart={onOfferStart} onOfferEnd={onOfferEnd} />
          </GridBox>
          <FilesBox>
            <List label="Files" items={FILES} testID="files" onOfferStart={onOfferStart} onOfferEnd={onOfferEnd} />
          </FilesBox>
        </Page>
      </Window>
      {hasSecond ? (
        <Window id="second" initialSize={{ width: 240, height: 160 }} onClose={() => setSecond(false)}>
          <Page>
            <Thing testID="second" offer={{ files: [join(HERE, "w-thing")] }} onOfferStart={onOfferStart} onOfferEnd={onOfferEnd} />
          </Page>
        </Window>
      ) : null}
    </>
  );
};

render(<App />);
