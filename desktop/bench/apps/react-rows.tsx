// Benchmark entry for the React spike: the spike's own app (app/main.tsx), plus, when
// BENCH_ROWS=N is set, N single-row updates to the task list driven from inside the process.
// The React spike's live queries do not see writes from other processes, so the change that
// the other candidates receive through SQLite from outside is made here through the app's own
// database layer instead. Copied into the spike's app/ folder and bundled by
// desktop/bench/build-react.mjs.
import "./main.tsx";
import { tasks } from "./schema.ts";

const g = globalThis as any;
const n = Number(process.env.BENCH_ROWS ?? 0);
if (n > 0) {
  const interval = Number(process.env.BENCH_INTERVAL_MS ?? 100);
  const delay = Number(process.env.BENCH_DELAY_MS ?? 3000);
  let i = 0;
  const step = () => {
    if (i === 0) console.log(JSON.stringify({ event: "rows-start" }));
    i++;
    g.__appDb.update(tasks, (i % 10) + 1, { title: `Task ${(i % 10) + 1}, edit ${i}` });
    if (i < n) setTimeout(step, interval);
    else setTimeout(() => console.log(JSON.stringify({ event: "rows-end", updates: n })), interval);
  };
  setTimeout(step, delay);
}
