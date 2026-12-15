// Node's user-land start-up snapshot with React, the reconciler, the Tailwind runtime and the app
// already evaluated, in the any-thread design (one isolate: user-land snapshots are for the main
// isolate, not workers). At start the deserialised main loads the addon, starts Rune on its
// thread and renders. Built by opt/snapshot/build.sh; run by opt/snapshot/run.sh.
import v8 from "node:v8";
import { start } from "../app/start";
import { mark } from "../app/marks";

v8.startupSnapshot.setDeserializeMainFunction(() => {
  mark("worker-start");
  process.env.RR_LAUNCHED_AT = String(Date.now());
  const [w, h] = (process.env.RR_SIZE ?? "1000x760").split("x").map(Number);
  const runeArgs = (process.env.RR_RUNE_ARGS ?? "").split(" ").filter(Boolean);
  const { createRequire } = process.getBuiltinModule("node:module") as typeof import("node:module");
  const host = createRequire(process.cwd() + "/")(process.env.RUNE_REACT_ADDON!);
  (globalThis as any).__runeReactHost = host;
  host.runOnThread(process.env.RR_TITLE ?? "React on Rune", w, h, runeArgs);
  mark("bundle-evaluated");
  start();
});
