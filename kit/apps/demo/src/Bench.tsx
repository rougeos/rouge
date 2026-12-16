// Measurement screen: 1,000 memoised rows from SQLite, not virtualised (to compare with the
// earlier proofs' one-row change in 1,000 rows). Rows count their renders.
import { memo } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { tiwi } from "@rouge-kit/style";
import { bumpBench } from "./db";

type Row = { id: number; label: string; value: number };
const g = globalThis as any;

const RowBox = tiwi.view`flex items-center gap-3 h-6 px-3 hover:bg-raised`;
const RowLabel = tiwi.text`text-xs text-ink w-24`;
const RowValue = tiwi.text`text-xs text-muted`;
const List = tiwi.scroll`grow min-h-0 rounded-xl bg-surface`;

const BenchRow = memo(function BenchRow({ row }: { row: Row }) {
  g.__benchRowRenders = (g.__benchRowRenders ?? 0) + 1;
  return (
    <RowBox testID={`bench-${row.id}`} onPress={() => bumpBench(row.id)}>
      <RowLabel>{row.label}</RowLabel>
      <RowValue>{String(row.value)}</RowValue>
    </RowBox>
  );
});

export function Bench() {
  const rows = useLiveQuery<Row>("SELECT id, label, value FROM bench ORDER BY id", [], ["bench"]);
  return (
    <List testID="bench-list">
      {rows.map((r) => <BenchRow key={r.id} row={r} />)}
    </List>
  );
}
