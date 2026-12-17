// Every kind of list, changed (test/lists.py, T044): rows added, removed and moved, a row moved
// from one group to another, the lists remounted and given a new key. Each change is a button
// the check presses through the inspect interface (no pointer), so a list can be gliding from a
// flick while it changes. Nothing here asks for motion, except the last list, the control: every
// other change should land in one frame.
//
// Rows are named by key: `<kind>-<key>` (test ids), "Item 7" or "New 2" (accessible names), so
// the check can tell a row drawn in its own place from a row drawn with another's content.
import { useState } from "react";
import { render, TemplateList, VirtualList } from "@rouge-kit/react";
import { fileText } from "@rouge-kit/icons";
import { List, Sidebar, Table, type ListItem, type SidebarSection, type TableColumn } from "../../src/index.ts";

const N = 40;
const H = 28;
/** Two groups: the first 20 rows, and the rest. A flat list shows them one after the other. */
interface Data { a: string[]; b: string[]; added: number }
const initial = (): Data => ({
  a: Array.from({ length: N / 2 }, (_, i) => `i${i}`),
  b: Array.from({ length: N / 2 }, (_, i) => `i${i + N / 2}`),
  added: 0,
});
const name = (k: string) => (k.startsWith("n") ? `New ${k.slice(1)}` : `Item ${k.slice(1)}`);

function moveIn(xs: string[], from: number, to: number): string[] {
  const out = [...xs];
  const [k] = out.splice(from, 1);
  out.splice(Math.min(to, out.length), 0, k);
  return out;
}

/** The changes, each applied to the whole order (both groups), as indices into it. */
const OPS: Record<string, (d: Data) => Data> = {
  "add-top": (d) => ({ ...d, a: [`n${d.added}`, ...d.a], added: d.added + 1 }),
  "add-mid": (d) => { const a = [...d.a]; a.splice(12, 0, `n${d.added}`); return { ...d, a, added: d.added + 1 }; },
  "add-end": (d) => ({ ...d, b: [...d.b, `n${d.added}`], added: d.added + 1 }),
  // Three rows at once: near the top, the middle and the end.
  remove: (d) => ({ ...d, a: d.a.filter((_, i) => i !== 1 && i !== 12), b: d.b.filter((_, i) => i !== d.b.length - 3) }),
  // The rows added before (the check adds two first): a row that came in, then leaves.
  "remove-new": (d) => ({ ...d, a: d.a.filter((k) => !k.startsWith("n")), b: d.b.filter((k) => !k.startsWith("n")) }),
  // A keyed reorder of the whole order: a row from near the top to the middle, one from lower
  // down to near the top (the groups keep their sizes).
  move: (d) => {
    const all = moveIn(moveIn([...d.a, ...d.b], 1, 14), 25, 3);
    return { ...d, a: all.slice(0, d.a.length), b: all.slice(d.a.length) };
  },
  // From one group to the other, as a task changes list: a row of the first group to the start
  // of the second, one of the second into the first.
  regroup: (d) => {
    const a = [...d.a], b = [...d.b];
    const [x] = a.splice(2, 1);
    const [y] = b.splice(3, 1);
    a.splice(4, 0, y);
    b.unshift(x);
    return { ...d, a, b };
  },
};

interface Rec { key: string; name: string; head: boolean }
const records = (d: Data): Rec[] => [
  { key: "ga", name: "Group A", head: true }, ...d.a.map((k) => ({ key: k, name: name(k), head: false })),
  { key: "gb", name: "Group B", head: true }, ...d.b.map((k) => ({ key: k, name: name(k), head: false })),
];

const COLUMNS: TableColumn<{ key: string }>[] = [{ id: "name", title: "Name", value: (r) => name(r.key) }];

function Box({ children }: { children: React.ReactNode }) {
  return <view className="flex flex-col w-[170px] h-[260px] bg-surface-2 rounded-lg">{children}</view>;
}

function Lists({ d, k }: { d: Data; k: number }) {
  const flat = [...d.a, ...d.b];
  const items: ListItem[] = flat.map((x) => ({ id: x, title: name(x), icon: fileText }));
  const sections: SidebarSection[] = [
    { id: "ga", title: "Group A", items: d.a.map((x) => ({ id: x, label: name(x), icon: fileText })) },
    { id: "gb", title: "Group B", items: d.b.map((x) => ({ id: x, label: name(x), icon: fileText })) },
  ];
  return (
    <view className="flex flex-row gap-3">
      <Box>
        {/* Plain keyed children of a scrolling view, in two groups. */}
        <scroll key={`plain-${k}`} testID="plain-scroll" className="grow min-h-0 w-full">
          <view className="flex flex-col w-full">
            {records(d).map((r) => (
              <text key={r.key} testID={`plain-${r.key}`} aria-label={r.name} className="w-full px-2 text-sm" style={{ h: H, shrink: 0 }}>{r.name}</text>
            ))}
          </view>
        </scroll>
      </Box>
      <Box>
        <VirtualList key={`virt-${k}`} testID="virt" className="grow min-h-0 w-full" items={flat} rowHeight={H} getKey={(x) => x}
          renderRow={(x) => <text testID={`virt-${x}`} aria-label={name(x)} className="w-full px-2 text-sm" style={{ h: H }}>{name(x)}</text>} />
      </Box>
      <Box>
        {/* The template list, with the group headers as rows. */}
        <TemplateList key={`tmpl-${k}`} testID="tmpl" className="grow min-h-0 w-full" items={records(d)} keyField="key" rowHeight={H}
          row={(r) => <text testID={`tmpl-${r.key}`} aria-label={r.name} className="w-full px-2 text-sm" style={{ h: H }}>{r.name}</text>} />
      </Box>
      <Box><List key={`list-${k}`} testID="list" label="List" items={items} /></Box>
      <Box><Table key={`table-${k}`} testID="table" label="Table" rows={flat.map((x) => ({ key: x }))} rowKey={(r) => r.key} columns={COLUMNS} /></Box>
      <Box><Sidebar key={`side-${k}`} testID="side" label="Sidebar" sections={sections} /></Box>
      <Box>
        {/* The control: rows that ask for motion (they move on layout and fade in and out), so
            the check is seen to catch what it looks for. */}
        <scroll key={`ctrl-${k}`} testID="ctrl-scroll" className="grow min-h-0 w-full">
          <view className="flex flex-col w-full">
            {records(d).map((r) => (
              <view key={r.key} testID={`ctrl-${r.key}`} aria-label={r.name} layout className="w-full px-2 enter-fade exit-fade" style={{ h: H, shrink: 0 }}>
                <text className="text-sm">{r.name}</text>
              </view>
            ))}
          </view>
        </scroll>
      </Box>
    </view>
  );
}

function App() {
  const [d, setD] = useState(initial);
  // `remount`: the lists' parent is replaced (a new key above them); `rekey`: each list's own key.
  const [parent, setParent] = useState(0);
  const [own, setOwn] = useState(0);
  const [done, setDone] = useState("");
  const op = (name: string, f: () => void) => (
    <view key={name} testID={`do-${name}`} role="button" aria-label={name} focusable={false} className="px-1 text-xs"
      onPress={() => { f(); setDone(name); }}><text>{name}</text></view>
  );
  return (
    <view className="flex flex-col gap-3 p-4 bg-surface-1 w-full h-full">
      <view key={`parent-${parent}`} className="flex flex-col">
        <Lists d={d} k={own} />
      </view>
      <view className="flex flex-row gap-2">
        {Object.entries(OPS).map(([n, f]) => op(n, () => setD(f)))}
        {op("remount", () => setParent((p) => p + 1))}
        {op("rekey", () => setOwn((p) => p + 1))}
        {op("reset", () => setD(initial()))}
        <text testID="out-done" role="status" aria-label={`done=${done}`} className="text-xs">{`done=${done}`}</text>
      </view>
    </view>
  );
}

render(<App />);
