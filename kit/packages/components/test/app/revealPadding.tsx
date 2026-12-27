// Scroll areas whose content has padding, for the check that bringing the first or the last row
// into view keeps that padding in sight (test/reveal_padding.py, T1628): 12 points around the rows,
// given by a box that holds them inside the area (`held`), by the area itself (`own`), and by a box
// in an area that scrolls sideways (`side`). And a template list and a virtual list padded the same (`list`,
// `virtual`), an area
// too short for a row and the padding twice (`tight`), and `held` taken to an offset it is given.
import { useRef, type FC } from "react";
import { native, render, TemplateList, VirtualList, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "../../src/index.ts";

//
// Constants.
//

const ROWS = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
const AREAS = ["held", "own", "side"] as const;
const RECORDS = ROWS.map((n) => ({ id: String(n) }));
/** Few enough that every row of the virtual list is built wherever it is. */
const FEW = ROWS.slice(0, 6);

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

const Held = tiwi.scroll`
  w-[200px]
  h-[96px]
  shrink-0
`;

const Own = tiwi.scroll`
  w-[200px]
  h-[96px]
  shrink-0
  py-3
`;

const Side = tiwi.scroll`
  w-[200px]
  h-10
  shrink-0
`;

const List = tiwi(TemplateList<{ id: string }>)`
  w-[200px]
  h-[96px]
  shrink-0
  py-3
`;

const Virtual = tiwi(VirtualList<number>)`
  w-[200px]
  h-[96px]
  shrink-0
  py-3
`;

const Tight = tiwi.scroll`
  w-[200px]
  h-8
  shrink-0
  py-3
`;

const Down = tiwi(Column)`
  py-3
`;

const Across = tiwi(Row)`
  px-3
`;

const Line = tiwi.view`
  h-6
  shrink-0
  bg-gray-300
`;

const Cell = tiwi.view`
  w-16
  h-10
  shrink-0
  bg-gray-300
`;

//
// Component.
//

const App: FC = () => {
  const rows = useRef(new Map<string, HostNode>());
  const held = useRef<HostNode>(null);
  const list = useRef<HostNode>(null);
  const keep = (key: string) => (node: HostNode | null) => {
    if (node) rows.current.set(key, node); else rows.current.delete(key);
  };
  const lines = (area: string) => ROWS.map((n) => <Line key={n} testID={`${area}-${n}`} ref={keep(`${area}-${n}`)} />);

  return (
    <Layout>
      <Buttons>
        {AREAS.flatMap((area) => [9, 0].map((n) => (
          <Button key={`${area}-${n}`} testID={`show-${area}-${n}`} role="button" aria-label={`show ${area} ${n}`}
            onPress={() => native.reveal(rows.current.get(`${area}-${n}`)!)} />
        )))}
        {[9, 0].map((n) => (
          <Button key={`list-${n}`} testID={`show-list-${n}`} role="button" aria-label={`show list ${n}`}
            onPress={() => native.show(list.current!, { visible: String(n) })} />
        ))}
        {[5, 0].map((n) => (
          <Button key={`virtual-${n}`} testID={`show-virtual-${n}`} role="button" aria-label={`show virtual ${n}`}
            onPress={() => native.reveal(rows.current.get(`virtual-${n}`)!)} />
        ))}
        <Button testID="show-tight-5" role="button" aria-label="show tight 5" onPress={() => native.reveal(rows.current.get("tight-5")!)} />
        <Button testID="offset-held" role="button" aria-label="offset held" onPress={() => native.show(held.current!, { offset: 30 })} />
      </Buttons>
      <Held testID="held" ref={held}>
        <Down>{lines("held")}</Down>
      </Held>
      <Own testID="own">{lines("own")}</Own>
      <Side testID="side" horizontal>
        <Across>
          {ROWS.map((n) => <Cell key={n} testID={`side-${n}`} ref={keep(`side-${n}`)} />)}
        </Across>
      </Side>
      <List testID="list" listRef={list} items={RECORDS} keyField="id" rowHeight={24} row={(r) => <Line testID={`list-${r.id}`} />} />
      <Virtual testID="virtual" items={FEW} rowHeight={24} getKey={(n) => n}
        renderRow={(n) => <Line testID={`virtual-${n}`} ref={keep(`virtual-${n}`)} />} />
      <Tight testID="tight">{lines("tight")}</Tight>
    </Layout>
  );
};

render(<App />);
