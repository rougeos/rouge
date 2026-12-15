// Entry of the Solid bundle: opt/app/main.tsx's shape (database, OptApp modes, marks, probe) on the
// Solid port. opt/app/marks.ts and opt/app/probe.ts are reused as they are.
import { mark } from "../../app/marks"; // first, so its mark is the start of the bundle's evaluation
import { resolve } from "node:path";
import { createSignal, Match, Switch } from "solid-js";
import { render } from "./rune";
import { LiveDb, setDb } from "live-query";
import { migrate } from "../../../app/src/db";
import { App } from "./app/App";
import { FilterBench, Screen300 } from "./app/Heavy";

mark("bundle-evaluated");
const g = globalThis as any;

function OptApp(props: { initialTab?: string }) {
  const t = props.initialTab;
  const [mode, setMode] = createSignal(t === "filter" || t === "blank" || t === "s300" ? t : "app");
  g.__setMode = setMode;
  return (
    <Switch fallback={<App initialTab={t} />}>
      <Match when={mode() === "filter"}><view className="flex flex-col w-full h-full bg-canvas p-4"><FilterBench /></view></Match>
      <Match when={mode() === "s300"}><view className="flex flex-col w-full h-full bg-canvas p-4"><Screen300 /></view></Match>
      <Match when={mode() === "blank"}><view testID="blank" className="flex flex-col w-full h-full bg-canvas p-4" /></Match>
    </Switch>
  );
}

const path = resolve(process.env.DEMO_DB ?? "demo.db");
const db = await LiveDb.open(path);
migrate(db);
setDb(db);
db.watchExternal(path);
mark("db-ready");

render(() => <OptApp initialTab={process.env.DEMO_TAB} />);
mark("render-called");

if (process.env.RR_PROBE) (await import("../../app/probe")).startProbe(process.env.RR_PROBE);
