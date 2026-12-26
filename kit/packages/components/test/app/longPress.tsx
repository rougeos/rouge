// A press held still (`onLongPress`), for test/long_press.py (T872): on a part of a template list's
// row, as an emoji's cell is, and on an element outside a list, where it opens a panel under the
// pointer that is still down. The readout holds every call since the last clear, in order.
import { useRef, useState, type FC } from "react";
import { native, render, TemplateList, type Fields, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "../../src/index.ts";

//
// Types.
//

interface Rec {
  readonly key: string;
}

//
// Constants.
//

const CELL = 60;
const RECORDS: readonly Rec[] = Array.from({ length: 100 }, (_, i) => ({ key: `r${i}` }));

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

const List = tiwi(TemplateList<Rec>)`
  w-[180px]
  h-[240px]
`;

const Cell = tiwi.view`
  w-[60px]
  h-[60px]
  bg-gray-200
`;

const Box = tiwi.view`
  w-[60px]
  h-[60px]
  bg-gray-300
`;

const Panel = tiwi(Column)`
  w-[200px]
  bg-gray-400
`;

const PanelBody = tiwi.view`
  w-full
  h-[60px]
`;

const Readout = tiwi.text`
  text-xs
  truncate
`;

//
// Component.
//

const App: FC = () => {
  const [calls, setCalls] = useState<readonly string[]>([]);
  const [isOpen, setOpen] = useState(false);
  const list = useRef<HostNode>(null);

  const called = (name: string) => setCalls((all) => [...all, name]);
  // Made once for the list's life, so it reads nothing that changes.
  const row = (r: Fields<Rec>) => (
    <Row>
      <Cell testID={`${r.key}-both`} role="button" aria-label="both" onPress={() => called(`press ${r.key}`)} onLongPress={() => called(`held ${r.key}`)} />
      <Cell testID={`${r.key}-press`} role="button" aria-label="press" onPress={() => called(`press-only ${r.key}`)} />
      <Cell testID={`${r.key}-held`} aria-label="held" onLongPress={() => called(`held-only ${r.key}`)} />
    </Row>
  );

  // In the panel while it is open: a modal panel leaves the rest of the window out of the tree.
  const readout = <Readout testID="calls" role="status" aria-label={`calls=${calls.join(",")}`}>calls</Readout>;

  return (
    <Layout>
      <Row>
        <Box testID="clear" role="button" aria-label="clear" onPress={() => { native.show(list.current!, "start"); setOpen(false); setCalls([]); }} />
        <Box testID="box" role="button" aria-label="box" onPress={() => called("press box")} onLongPress={() => { called("held box"); setOpen(true); }} />
      </Row>
      <List testID="list" listRef={list} items={RECORDS} keyField="key" rowHeight={CELL} row={row} />
      {isOpen ? (
        <Panel testID="panel" role="dialog" aria-label="panel" overlay={{ anchor: "box", side: "bottom", align: "start", gap: -50, modal: true }}
          onDismiss={() => { called("dismiss"); setOpen(false); }}>
          <PanelBody testID="panel-body" role="button" aria-label="body" onPress={() => called("press panel")} />
          {readout}
        </Panel>
      ) : readout}
    </Layout>
  );
};

render(<App />);
