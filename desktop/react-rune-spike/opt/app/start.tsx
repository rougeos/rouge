// The optimisation round's app: the proof's app unchanged, plus two heavier screens
// (opt/app/Heavy.tsx). `start()` opens the database and renders; main.tsx calls it at once, the
// start-up snapshot (opt/snapshot) calls it after deserialising.
import { resolve } from "node:path";
import { useState } from "react";
import { render } from "rune-react";
import { LiveDb, setDb } from "live-query";
import { App } from "../../app/src/App";
import { migrate } from "../../app/src/db";
import { FilterBench, Screen300 } from "./Heavy";
import { startProbe } from "./probe";
import { mark } from "./marks";

const g = globalThis as any;

function OptApp({ initialTab }: { initialTab?: string }) {
  const [mode, setMode] = useState(initialTab === "filter" || initialTab === "blank" || initialTab === "s300" ? initialTab : "app");
  g.__setMode = setMode;
  if (mode === "filter") return <view className="flex flex-col w-full h-full bg-canvas p-4"><FilterBench /></view>;
  if (mode === "s300") return <view className="flex flex-col w-full h-full bg-canvas p-4"><Screen300 /></view>;
  if (mode === "blank") return <view testID="blank" className="flex flex-col w-full h-full bg-canvas p-4" />;
  return <App initialTab={initialTab} />;
}

// An async function rather than top-level await, so the same entry also builds as a classic
// script (JavaScriptCore's embedding API evaluates scripts, not modules).
export async function start() {
  const path = resolve(process.env.DEMO_DB ?? "demo.db");
  const db = await LiveDb.open(path);
  migrate(db);
  setDb(db);
  db.watchExternal(path);
  mark("db-ready");

  render(<OptApp initialTab={process.env.DEMO_TAB} />);
  mark("render-called");

  if (process.env.RR_PROBE) startProbe(process.env.RR_PROBE);
}
