// opt/app/Heavy.tsx in Solid: the 1,000-row filter screen and the 300-component screen, with the
// same testIDs and the same per-component execution counter (globalThis.__renders).
import { createMemo, createSignal, For } from "solid-js";
import { liveQuery } from "../live";
import { cn } from "../../../../app/src/cn";

const g = globalThis as any;
const count = (k: string) => { g.__renders = (g.__renders ?? 0) + 1; g.__rendersBy ??= {}; g.__rendersBy[k] = (g.__rendersBy[k] ?? 0) + 1; };

type Row = { id: number; label: string; value: number };

function FilterRow(props: { row: Row }) {
  count("FilterRow");
  return (
    <view testID={`f-${props.row.id}`} className="flex items-center gap-3 h-6 px-3 hover:bg-raised">
      <text className="text-xs text-ink w-24">{props.row.label}</text>
      <text className="text-xs text-muted">{String(props.row.value)}</text>
    </view>
  );
}

/** 1,000 rows from SQLite with a text filter held in a signal (set by the probe). */
export function FilterBench() {
  count("FilterBench");
  const [q, setQ] = createSignal("");
  g.__setFilter = setQ;
  const rows = liveQuery<Row>("SELECT id, label, value FROM bench ORDER BY id", [], ["bench"]);
  const shown = createMemo(() => (q() ? rows.filter((r) => r.label.includes(q())) : rows));
  return (
    <view className="flex flex-col grow min-h-0 gap-2">
      <text testID="filter-count" className="text-xs text-muted">{`${shown().length} of ${rows.length} rows`}</text>
      <scroll testID="filter-list" className="grow min-h-0 rounded-xl bg-surface">
        <For each={shown()}>{(r) => <FilterRow row={r} />}</For>
      </scroll>
    </view>
  );
}

function Badge(props: { n: number }) {
  count("Badge");
  return (
    <view className={cn("px-1.5 rounded-md", props.n % 3 === 0 ? "bg-accent-soft" : "bg-raised")}>
      <text className="text-[11px] text-ink">{String(props.n)}</text>
    </view>
  );
}

function Label(props: { text: string }) {
  count("Label");
  return <text className="text-xs text-ink grow truncate">{props.text}</text>;
}

function Tile(props: { i: number }) {
  count("Tile");
  return (
    <view testID={`tile-${props.i}`} className="flex items-center gap-2 h-7 w-44 px-2 rounded-lg bg-surface border border-line">
      <Badge n={props.i} />
      <Label text={`Tile number ${props.i}`} />
    </view>
  );
}

/** 100 tiles of three components each: 300 component executions on first render. */
export function Screen300() {
  const cols = [0, 1, 2, 3].map((c) => (
    <view className="flex flex-col gap-1">{Array.from({ length: 25 }, (_, k) => <Tile i={c * 25 + k} />)}</view>
  ));
  return <view testID="s300" className="flex gap-1.5">{cols}</view>;
}
