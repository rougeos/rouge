// Lists shown with one row first in view, for the check of `{ top }` in `native.show` and
// `initialScroll` (test/list_top.py, T874). The rows have three heights and the lists a padding
// above them, so a place worked out from `rowHeight` would be wrong. One list has no fade, one
// fades, one is built with the window at its place and one is built there later.
import { useLayoutEffect, useRef, useState, type FC } from "react";
import { native, render, TemplateList, type Fields, type HostNode, type ScrollPlace } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "../../src/index.ts";

//
// Types.
//

interface Rec {
  readonly key: string;
  readonly kind: "plain" | "tall" | "header";
}

//
// Constants.
//

const ROW_HEIGHT = 28;

const kindOf = (i: number): Rec["kind"] => (i % 10 === 0 ? "header" : i % 3 === 1 ? "tall" : "plain");
const recordsOf = (prefix: string, count: number): readonly Rec[] => Array.from({ length: count }, (_, i) => ({ key: `${prefix}${i}`, kind: kindOf(i) }));

const RECORDS = recordsOf("k", 300);
const MORE_RECORDS = [...recordsOf("n", 60), ...RECORDS];

/** What each button shows, and in which list. */
const PLACES: Readonly<Record<string, { readonly list: "plain" | "faded"; readonly place: ScrollPlace }>> = {
  "plain-far": { list: "plain", place: { top: "k120" } },
  "plain-back": { list: "plain", place: { top: "k30" } },
  "plain-in-view": { list: "plain", place: { top: "k32" } },
  "plain-first": { list: "plain", place: { top: "k0" } },
  "plain-last": { list: "plain", place: { top: "k299" } },
  "plain-none": { list: "plain", place: { top: "nobody" } },
  "faded-far": { list: "faded", place: { top: "k120" } },
  "faded-back": { list: "faded", place: { top: "k30" } },
  "faded-inset": { list: "faded", place: { top: "k50", inset: 8 } },
  "faded-first": { list: "faded", place: { top: "k0" } },
};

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
  w-10
  h-6
  bg-gray-300
`;

const Lists = tiwi(Row)`
  gap-3
`;

const List = tiwi(TemplateList<Rec>)`
  w-[140px]
  h-[300px]
  pt-3

  ${{
    fades: `scroll-fade`,
  }}
`;

const Line = tiwi(Row)`
  w-full
  px-2

  ${{
    kind: {
      plain: `h-7`,
      tall: `h-20`,
      header: `h-12`,
    },
  }}
`;

const Name = tiwi.text`
  text-sm
`;

//
// Component.
//

const rowOf = (list: string) => (r: Fields<Rec>) => (
  <Line testID={`${list}-${r.key}`} $kind={r.kind.is("plain", "tall", "header")}>
    <Name>{r.key}</Name>
  </Line>
);

const plainRow = rowOf("p");
const fadedRow = rowOf("f");
const builtRow = rowOf("b");
const openedRow = rowOf("o");

const App: FC = () => {
  const [hasMore, setHasMore] = useState(false);
  const [isOpen, setOpen] = useState(false);
  const plain = useRef<HostNode>(null);
  const faded = useRef<HostNode>(null);
  const records = hasMore ? MORE_RECORDS : RECORDS;

  // With the commit that puts 60 rows above it.
  useLayoutEffect(() => {
    if (hasMore && faded.current) {
      native.show(faded.current, { top: "k30" });
    }
  }, [hasMore]);

  const show = (id: string) => {
    const { list, place } = PLACES[id]!;
    native.show((list === "plain" ? plain : faded).current!, place);
  };

  return (
    <Layout>
      <Buttons>
        {Object.keys(PLACES).map((id) => (
          <Button key={id} testID={id} role="button" aria-label={id} onPress={() => show(id)} />
        ))}
        <Button testID="add" role="button" aria-label="add" onPress={() => setHasMore(true)} />
        <Button testID="open" role="button" aria-label="open" onPress={() => setOpen(true)} />
      </Buttons>
      <Name testID="count" aria-label={String(records.length)}>{records.length}</Name>
      <Lists>
        <List testID="plain" listRef={plain} items={RECORDS} keyField="key" rowHeight={ROW_HEIGHT} row={plainRow} />
        <List $fades testID="faded" listRef={faded} items={records} keyField="key" rowHeight={ROW_HEIGHT} row={fadedRow} />
        <List $fades testID="built" initialScroll={{ top: "k90" }} items={RECORDS} keyField="key" rowHeight={ROW_HEIGHT} row={builtRow} />
        {isOpen ? <List $fades testID="opened" initialScroll={{ top: "k90" }} items={RECORDS} keyField="key" rowHeight={ROW_HEIGHT} row={openedRow} /> : null}
      </Lists>
    </Layout>
  );
};

render(<App />);
