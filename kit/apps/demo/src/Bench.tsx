// Measurement screen: 1,000 memoised rows from SQLite, not virtualised (to compare with the
// earlier proofs' one-row change in 1,000 rows). Rows count their renders.
import { memo } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { bumpBench } from "./db";

type Row = { id: number; label: string; value: number };
const g = globalThis as any;

const BenchRow = memo(function BenchRow({ row }: { row: Row }) {
  g.__benchRowRenders = (g.__benchRowRenders ?? 0) + 1;
  return (
    <view testID={`bench-${row.id}`} onPress={() => bumpBench(row.id)} className="flex items-center gap-3 h-6 px-3 hover:bg-raised">
      <text className="text-xs text-ink w-24">{row.label}</text>
      <text className="text-xs text-muted">{String(row.value)}</text>
    </view>
  );
});

export function Bench() {
  const rows = useLiveQuery<Row>("SELECT id, label, value FROM bench ORDER BY id", [], ["bench"]);
  return (
    <scroll testID="bench-list" className="grow min-h-0 rounded-xl bg-surface">
      {rows.map((r) => <BenchRow key={r.id} row={r} />)}
    </scroll>
  );
}
