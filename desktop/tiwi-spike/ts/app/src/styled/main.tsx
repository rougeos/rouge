import { resolve } from "node:path";
import { render } from "rune-react";
import { LiveDb, setDb } from "live-query";
import { App } from "./AppStyled";
import { migrate } from "../db";

const path = resolve(process.env.DEMO_DB ?? "demo.db");
const db = await LiveDb.open(path);
migrate(db);
setDb(db);
db.watchExternal(path);

render(<App initialTab={process.env.DEMO_TAB} />);

// Measurement hooks for dev/bench.py, only when asked for.
if (process.env.RR_PROBE) (await import("../probe")).startProbe(process.env.RR_PROBE);
