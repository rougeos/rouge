// One scrolling part at a time, each of the library's, for the check of what moves and what is at
// once as something is brought into view (test/reveal_moves.py, T2842): a scroll area, a list, a
// table, a grid of icons, the strip of thumbnails and a strip that scrolls sideways. A `now` button
// asks in the press's own handler, as a person does; a `later` one asks more than a second after
// its press, as a program does.
import { useLayoutEffect, useRef, useState, type FC } from "react";
import { native, render, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { fileText } from "@rouge-kit/icons";
import { Column, IconGrid, List, PageThumbnails, Row, Table, type PageShape, type TableColumn } from "../../src/index.ts";

//
// Constants.
//

const COUNT = 100;
const ITEMS = Array.from({ length: COUNT }, (_, n) => ({ id: `r${n}`, title: `Invoice ${n}` }));
const NOTHING: typeof ITEMS = [];
const COLUMNS: TableColumn<(typeof ITEMS)[number]>[] = [{ id: "name", title: "Name", value: row => row.title }];
const SHAPES = new Map<number, PageShape>([[1, { width: 3, height: 4 }]]);
const PICTURES = new Map<number, never>();
const KINDS = ["area", "list", "table", "grid", "thumbs", "strip", "nest"] as const;
/** A target by the button that asks for it: a near one, a far one, back to the start. */
const NEAR = 14;
const FAR = 80;
/** More than the time in which a move is taken for the answer to a press (backend `moves.rs`). */
const LATER = 1200;

type Kind = (typeof KINDS)[number];

//
// Style.
//

const Layout = tiwi(Column)`
  gap-3
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Buttons = tiwi(Row)`
  flex-wrap
  gap-1
`;

const Button = tiwi.view`
  w-16
  h-6
  bg-gray-300
`;

const Pane = tiwi(Column)`
  w-[200px]
  h-[240px]
  shrink-0
`;

// The strip of thumbnails takes its height from a row around it.
const Side = tiwi(Row)`
  w-[200px]
  h-[240px]
  shrink-0
`;

const Area = tiwi.scroll`
  w-[200px]
  h-[240px]
`;

const Strip = tiwi.scroll`
  w-[200px]
  h-10
  shrink-0
`;

// A sideways strip that is one row of a scroll area.
const Inner = tiwi.scroll`
  w-full
  h-6
  shrink-0
`;

const Line = tiwi.view`
  w-full
  h-6
  shrink-0
  bg-gray-200
`;

const Cell = tiwi.view`
  w-6
  h-full
  shrink-0
  bg-gray-200
`;

//
// Component.
//

const App: FC = () => {
  const [kind, setKind] = useState<Kind>("area");
  const [mount, setMount] = useState(0);
  const [isFed, setFed] = useState(true);
  const [target, setTarget] = useState<number>();
  const rows = useRef(new Map<number, HostNode>());

  useLayoutEffect(() => {
    const row = target === undefined ? undefined : rows.current.get(target);
    if (row && (kind === "area" || kind === "strip" || kind === "nest")) native.reveal(row);
  }, [target, mount]);

  const show = (next: Kind) => {
    setKind(next);
    setMount(n => n + 1);
    setFed(true);
    setTarget(undefined);
  };
  const later = (act: () => void, after = LATER) => () => void setTimeout(act, after);
  const items = isFed ? ITEMS : NOTHING;
  const reveal = target === undefined ? undefined : `r${target}`;
  const set = (n: number, node: HostNode | null) => {
    if (node) rows.current.set(n, node); else rows.current.delete(n);
  };

  // Each mount has testIDs of its own: a scroll area's place is kept by its key, which the testID is.
  return (
    <Layout>
      <Buttons>
        {KINDS.map(k => <Button key={k} testID={`show-${k}`} role="button" aria-label={`show ${k}`} onPress={() => show(k)} />)}
        <Button testID="now" role="button" aria-label="now" onPress={() => setTarget(NEAR)} />
        <Button testID="later-near" role="button" aria-label="later near" onPress={later(() => setTarget(NEAR))} />
        <Button testID="later-far" role="button" aria-label="later far" onPress={later(() => setTarget(FAR))} />
        <Button testID="later-two" role="button" aria-label="later two" onPress={() => { later(() => setTarget(NEAR))(); later(() => setTarget(NEAR + 8), LATER + 90)(); }} />
        {/* A new one of the same kind, built already showing a row far down. */}
        <Button testID="later-new" role="button" aria-label="later new" onPress={later(() => { setMount(n => n + 1); setTarget(FAR / 2); })} />
        {/* A new one with no rows, and then its rows with the row to show. */}
        <Button testID="later-fed" role="button" aria-label="later fed" onPress={() => {
          setMount(n => n + 1);
          setFed(false);
          setTarget(undefined);
          later(() => { setFed(true); setTarget(FAR / 2); })();
        }} />
      </Buttons>
      {kind === "area" ? (
        <Area key={mount} testID={`area${mount}`}>
          {items.map((item, n) => <Line key={item.id} testID={`area${mount}-r${n}`} ref={(node: HostNode | null) => set(n, node)} />)}
        </Area>
      ) : null}
      {/* The far target is a cell of a strip inside the area: `native.reveal` moves the area around
          the strip, not only the area nearest the cell. */}
      {kind === "nest" ? (
        <Area key={mount} testID={`nest${mount}`}>
          {items.map((item, n) => n === FAR
            ? <Inner key={item.id} testID={`nest${mount}-r${n}`} horizontal><Cell ref={(node: HostNode | null) => set(n, node)} /></Inner>
            : <Line key={item.id} testID={`nest${mount}-r${n}`} />)}
        </Area>
      ) : null}
      {kind === "strip" ? (
        <Strip key={mount} testID={`strip${mount}`} horizontal>
          {items.map((item, n) => <Cell key={item.id} testID={`strip${mount}-r${n}`} ref={(node: HostNode | null) => set(n, node)} />)}
        </Strip>
      ) : null}
      {kind === "list" ? <Pane key={mount}><List label="Invoices" items={items} reveal={reveal} testID={`list${mount}`} /></Pane> : null}
      {kind === "table" ? <Pane key={mount}><Table label="Invoices" rows={items} rowKey={row => row.id} columns={COLUMNS} reveal={reveal} testID={`table${mount}`} /></Pane> : null}
      {kind === "grid" ? <Pane key={mount}><IconGrid label="Invoices" items={items} itemKey={item => item.id} title={item => item.title} icon={() => fileText} reveal={reveal} testID={`grid${mount}`} /></Pane> : null}
      {kind === "thumbs" ? (
        <Side key={mount}>
          <PageThumbnails label="Pages" count={items.length} shapes={SHAPES} thumbnails={PICTURES} page={(target ?? 0) + 1} height={240} testID={`thumbs${mount}`} onChoose={page => setTarget(page - 1)} />
        </Side>
      ) : null}
    </Layout>
  );
};

render(<App />);
