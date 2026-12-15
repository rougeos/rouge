// app/src/Bench.tsx in Solid: 1,000 rows from SQLite, not virtualised; rows count their runs.
import { For } from "solid-js";
import { liveQuery } from "../live";
import { bumpBench } from "../../../../app/src/db";

type Row = { id: number; label: string; value: number };
const g = globalThis as any;

function BenchRow(props: { row: Row }) {
  g.__benchRowRenders = (g.__benchRowRenders ?? 0) + 1;
  return (
    <view testID={`bench-${props.row.id}`} onPress={() => bumpBench(props.row.id)} className="flex items-center gap-3 h-6 px-3 hover:bg-raised">
      <text className="text-xs text-ink w-24">{props.row.label}</text>
      <text className="text-xs text-muted">{String(props.row.value)}</text>
    </view>
  );
}

export function Bench() {
  const rows = liveQuery<Row>("SELECT id, label, value FROM bench ORDER BY id", [], ["bench"]);
  return (
    <scroll testID="bench-list" className="grow min-h-0 rounded-xl bg-surface">
      <For each={rows}>{(r) => <BenchRow row={r} />}</For>
    </scroll>
  );
}
