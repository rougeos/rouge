// Pictures in a table's rows (test/table_pictures.py; T642): one table over 200 rows, the first of
// which have a picture of one flat color each, at a known shape, so that where a picture is drawn
// can be read from the tree and from the screen. Buttons: a picture arrives for a row that had none,
// another replaces a row's, one is taken away, one is released and its row sent again, the array a
// picture was made of is written over. Readouts: the records sent since the last press (counted in
// the batches), what a bad size answered, the selection.
import { useMemo, useState, type FC } from "react";
import { decodedImage, render, type DecodedImage } from "@rouge-kit/react";
import { file } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button, Table, type TableColumn } from "../../src/index.ts";

//
// Types.
//

interface Row {
  readonly id: string;
  readonly name: string;
}

type Color = readonly [number, number, number];

//
// Constants.
//

const ROWS: readonly Row[] = Array.from({ length: 200 }, (_, i) => ({ id: `r${i}`, name: `File ${i}` }));
const RED: Color = [224, 48, 48];
const GREEN: Color = [32, 160, 64];
const BLUE: Color = [48, 80, 224];
const CYAN: Color = [0, 176, 200];
const ORANGE: Color = [240, 128, 0];

const flat = (width: number, height: number, color: Color) => {
  const rgba = new Uint8Array(width * height * 4);
  for (let i = 0; i < rgba.length; i += 4) rgba.set([...color, 255], i);
  return { width, height, rgba };
};

const made = (pixels: { readonly width: number; readonly height: number; readonly rgba: Uint8Array }): DecodedImage => {
  const result = decodedImage(pixels);
  if (result.kind !== "decoded") throw new Error(`refused: ${result.kind}`);
  return result.image;
};

// Sizes that are not believed, and what each answers.
const REFUSED = [
  { width: 32, height: 32, rgba: new Uint8Array(32 * 31 * 4) },
  { width: 0, height: 0, rgba: new Uint8Array(0) },
  { width: -2, height: -2, rgba: new Uint8Array(16) },
  { width: 1.5, height: 4, rgba: new Uint8Array(24) },
  { width: NaN, height: 1, rgba: new Uint8Array(4) },
  { width: 8193, height: 1, rgba: new Uint8Array(8193 * 4) },
  { width: 65536, height: 65536, rgba: new Uint8Array(0) },
].map((p) => decodedImage(p).kind);

const SQUARE = flat(32, 32, GREEN);
// r5 has none (a row whose pixels were refused), nor has any row after r6.
const START: ReadonlyMap<string, DecodedImage> = new Map([
  ["r0", made(flat(32, 16, RED))],
  ["r1", made(flat(16, 32, BLUE))],
  ["r2", made(SQUARE)],
  ["r3", made(flat(2, 2, ORANGE))],
  ["r4", made(flat(64, 2, RED))],
  ["r6", made(flat(300, 200, CYAN))],
]);

// The records each batch sends, counted where it crosses to the native module.
const host = (globalThis as unknown as { __kitHost: { apply(batch: string): number } }).__kitHost;
const apply = host.apply;
let sent = 0;
host.apply = (batch) => {
  for (const op of JSON.parse(batch).ops) if (op[0] === "rd") sent += op[4].length;
  return apply(batch);
};

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-2
  p-4
  w-full
  h-full
  bg-white
`;

const Line = tiwi.view`
  flex
  flex-row
  gap-2
`;

const Pane = tiwi.view`
  flex
  flex-col
  w-[320px]
  h-[331px]
`;

const Readout = tiwi.text`
  text-xs
  truncate
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${value}`}>{id}</Readout>;
};

const App: FC = () => {
  const [pictures, setPictures] = useState(START);
  const [counted, setCounted] = useState(0);
  const [selected, setSelected] = useState<readonly string[]>([]);
  const columns = useMemo<readonly TableColumn<Row>[]>(() => [
    { id: "name", title: "Name", value: (r) => r.name, icon: () => file, picture: (r) => pictures.get(r.id) },
  ], [pictures]);
  const change = (id: string, picture: DecodedImage | undefined) => {
    sent = 0;
    setPictures((old) => {
      const next = new Map(old);
      if (picture) next.set(id, picture);
      else next.delete(id);
      return next;
    });
  };
  return (
    <Page>
      <Line>
        <Button testID="do-arrive" onPress={() => change("r7", made(flat(32, 16, BLUE)))}>Arrive</Button>
        <Button testID="do-replace" onPress={() => {
          pictures.get("r0")?.release();
          change("r0", made(flat(16, 32, ORANGE)));
        }}>Replace</Button>
        <Button testID="do-remove" onPress={() => change("r1", undefined)}>Remove</Button>
        <Button testID="do-release" onPress={() => {
          pictures.get("r3")?.release();
          sent = 0;
        }}>Release</Button>
        <Button testID="do-scribble" onPress={() => {
          SQUARE.rgba.fill(0);
          sent = 0;
          setPictures((old) => new Map(old));
        }}>Scribble</Button>
        <Button testID="do-count" onPress={() => setCounted(sent)}>Count</Button>
      </Line>
      <Pane>
        <Table
          className="grow"
          testID="p"
          label="Files"
          rows={ROWS}
          rowKey={(r) => r.id}
          columns={columns}
          selected={selected}
          onSelectionChange={setSelected}
        />
      </Pane>
      <Out id="out-sent" value={String(counted)} />
      <Out id="out-refused" value={REFUSED.join(",")} />
      <Out id="out-selected" value={selected.join(",")} />
    </Page>
  );
};

render(<App />);
