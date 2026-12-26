import { resolve } from "node:path";
import { render } from "@rouge-kit/react";
import { LiveDb, setDb } from "@rouge-kit/live-query";
import { App } from "./app";
import { migrate } from "./db";

const path = resolve(process.env.DEMO_DB ?? "demo.db");
const db = await LiveDb.open(path, { isShared: true }); // the checks write to it from another process
migrate(db);
setDb(db);
db.watchExternal(path);

render(<App initialTab={process.env.DEMO_TAB} />);

// Measurement hooks for the benchmarks (tests/bench), only when asked for.
if (process.env.DEMO_PROBE) (await import("./probe")).startProbe(process.env.DEMO_PROBE);
