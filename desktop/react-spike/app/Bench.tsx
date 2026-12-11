import { memo } from "react";
import { from } from "../src/db/schema.ts";
import { useLiveQuery } from "../src/db/live.ts";
import { items } from "./schema.ts";

export function Bench() {
  const rows = useLiveQuery(from(items).orderBy("id").build());
  return (
    <div className="card grow">
      <h2>{rows.length} rows</h2>
      <div className="scroll" id="bench-list">
        {rows.map((r) => (
          <Item key={r.id} row={r} />
        ))}
      </div>
    </div>
  );
}

const Item = memo(function Item({ row }: { row: typeof items.$row }) {
  (globalThis as any).__itemRenders = ((globalThis as any).__itemRenders ?? 0) + 1;
  return (
    <div className="item">
      <span className="grow">{row.label}</span>
      <span className="badge">{row.n}</span>
    </div>
  );
});
