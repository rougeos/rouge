// Heavier interactions for the optimisation round (opt/README.md): filtering and re-rendering
// 1,000 rows, and the first render of a screen of 300 components. Every component counts its
// executions in globalThis.__renders, so a renderer's work per interaction can be compared.
import { memo, useState } from "react";
import { useLiveQuery } from "live-query";
import { cn } from "../../app/src/cn";

const g = globalThis as any;
const count = (k: string) => { g.__renders = (g.__renders ?? 0) + 1; g.__rendersBy ??= {}; g.__rendersBy[k] = (g.__rendersBy[k] ?? 0) + 1; };

type Row = { id: number; label: string; value: number };

const FilterRow = memo(function FilterRow({ row }: { row: Row }) {
  count("FilterRow");
  return (
    <view testID={`f-${row.id}`} className="flex items-center gap-3 h-6 px-3 hover:bg-raised">
      <text className="text-xs text-ink w-24">{row.label}</text>
      <text className="text-xs text-muted">{String(row.value)}</text>
    </view>
  );
});

/** 1,000 rows from SQLite with a text filter held in React state (set by the probe). */
export function FilterBench() {
  count("FilterBench");
  const [q, setQ] = useState("");
  g.__setFilter = setQ;
  const rows = useLiveQuery<Row>("SELECT id, label, value FROM bench ORDER BY id", [], ["bench"]);
  const shown = q ? rows.filter((r) => r.label.includes(q)) : rows;
  return (
    <view className="flex flex-col grow min-h-0 gap-2">
      <text testID="filter-count" className="text-xs text-muted">{`${shown.length} of ${rows.length} rows`}</text>
      <scroll testID="filter-list" className="grow min-h-0 rounded-xl bg-surface">
        {shown.map((r) => <FilterRow key={r.id} row={r} />)}
      </scroll>
    </view>
  );
}

function Badge({ n }: { n: number }) {
  count("Badge");
  return (
    <view className={cn("px-1.5 rounded-md", n % 3 === 0 ? "bg-accent-soft" : "bg-raised")}>
      <text className="text-[11px] text-ink">{String(n)}</text>
    </view>
  );
}

function Label({ text }: { text: string }) {
  count("Label");
  return <text className="text-xs text-ink grow truncate">{text}</text>;
}

function Tile({ i }: { i: number }) {
  count("Tile");
  return (
    <view testID={`tile-${i}`} className="flex items-center gap-2 h-7 w-44 px-2 rounded-lg bg-surface border border-line">
      <Badge n={i} />
      <Label text={`Tile number ${i}`} />
    </view>
  );
}

/** 100 tiles of three components each: 300 component executions on first render. */
export function Screen300() {
  const cols = [];
  for (let c = 0; c < 4; c++) {
    const tiles = [];
    for (let i = c * 25; i < c * 25 + 25; i++) tiles.push(<Tile key={i} i={i} />);
    cols.push(<view key={c} className="flex flex-col gap-1">{tiles}</view>);
  }
  return <view testID="s300" className="flex gap-1.5">{cols}</view>;
}
