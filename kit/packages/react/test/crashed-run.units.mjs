// A crashed run in real user units (T2075): an app on the real reconciler and a fake native host, each
// run a unit named as the app's own, with `kit-react did-not-start` as its ExecStopPost. Needs a person's
// service manager, so it is no part of `npm test`: the unit job of kit.yml runs it on the runner itself.
//   node packages/react/test/crashed-run.units.mjs
// Prints a PASS or FAIL line a check and a last line with the counts; status 1 on any failure.
import { build } from "esbuild";
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { readRecord, runsFolder, unitName } from "../node/runs.mjs";

const ID = "com.example.Crashed";
const UNIT = unitName(ID);
const CLI = fileURLToPath(new URL("../../cli/node/cli.mjs", import.meta.url));
mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.units-", import.meta.url)));
const OUT = join(dir, "out.jsonl");
const folder = runsFolder(process.env, ID);
if (!folder) throw new Error("no XDG_RUNTIME_DIR: run this in a session with a service manager");

/** The app, one run of it: what it does is SCENE's words, in order. */
const app = `
import { appendFileSync } from "node:fs";
import { createElement as h } from "react";
let send;
const elements = new Map();
globalThis.__kitHost = {
  connect(cb) { send = cb; },
  apply(json) { for (const [op, node, , props] of JSON.parse(json).ops) if (op === "c" && props?.window?.id != null) elements.set(props.window.id, node); },
  request() { return "true"; },
  closingDone() {},
  dropBytes() {},
};
const { crashedRun, currentRun, forgetCrash, onClosing, render, Window } = await import(${JSON.stringify(join(dir, "react.mjs"))});
const say = line => appendFileSync(process.env.OUT, JSON.stringify(line) + "\\n");
const drawn = () => new Promise(done => setTimeout(done, 100));
let ids = [];
const show = () => render(ids.map(id => h(Window, { key: id, id, title: id, onClose: () => {} })));
say({ run: currentRun() ?? null });
let scene = process.env.SCENE;
// A unit that the manager starts again: the second word list is the next run's.
if (scene.includes("|")) {
  const { readFileSync } = await import("node:fs");
  scene = scene.split("|")[readFileSync(process.env.OUT, "utf8").split('"run"').length - 2] ?? "exit:0";
}
for (const word of scene.split(" ")) {
  const [name, value] = word.split(":");
  if (name === "show") { ids = value.split(","); show(); await drawn(); }
  else if (name === "close") { send(JSON.stringify({ t: "windowclosed", root: elements.get(value) })); await drawn(); }
  else if (name === "read") say({ crashed: crashedRun() ?? null });
  else if (name === "forget") forgetCrash(value === "other" ? "another run" : crashedRun()?.run);
  else if (name === "segv") process.kill(process.pid, "SIGSEGV");
  else if (name === "abort") process.abort();
  else if (name === "kill") process.kill(process.pid, "SIGKILL");
  else if (name === "exit") process.exit(Number(value));
  else if (name === "segv-as-it-closes") { onClosing(() => process.kill(process.pid, "SIGSEGV")); send(JSON.stringify({ t: "closing", reason: "quit" })); }
  else if (name === "memory") { const all = []; for (;;) all.push(Buffer.alloc(8 << 20, 1)); }
  else if (name === "wait") { say({ ready: true }); await new Promise(done => setTimeout(done, 60000)); }
  if (name === "segv") await new Promise(done => setTimeout(done, 5000));
}
process.exit(0);
`;
await build({
  entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
  outfile: join(dir, "react.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
writeFileSync(join(dir, "app.mjs"), app);

const said = () => (existsSync(OUT) ? readFileSync(OUT, "utf8").trim().split("\n").filter(Boolean).map(line => JSON.parse(line)) : []);
const ctl = (...args) => spawnSync("systemctl", ["--user", ...args], { encoding: "utf8" });
const pause = ms => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);

/** One start of the unit, to its end: what the app said, and the manager's words for the end. */
function start(scene, { properties = [], whileUp } = {}) {
  rmSync(OUT, { force: true });
  appendFileSync(OUT, "");
  ctl("reset-failed", UNIT);
  const args = [
    "--user", `--unit=${UNIT}`, "--quiet", ...(whileUp ? [] : ["--wait"]), "--collect",
    ...["Type=exec", "LimitCORE=0", `ExecStopPost=-${process.execPath} ${CLI} did-not-start ${ID}`, ...properties].map(p => `--property=${p}`),
    ...Object.entries({ KIT_APP_ID: ID, KIT_RUNS_WITHOUT_WINDOW: "1", OUT, SCENE: scene }).map(([k, v]) => `--setenv=${k}=${v}`),
    process.execPath, join(dir, "app.mjs"),
  ];
  const ran = spawnSync("systemd-run", args, { encoding: "utf8", timeout: 60_000 });
  whileUp?.();
  for (let i = 0; i < 200 && ["active", "activating", "deactivating"].includes(ctl("is-active", UNIT).stdout.trim()); i++) pause(100);
  return { lines: said(), runs: said().flatMap(l => ("run" in l ? [l.run] : [])), stderr: ran.stderr };
}

let passed = 0;
let failed = 0;
function check(name, got, want) {
  const is = isDeepStrictEqual(got, want);
  is ? passed++ : failed++;
  console.log(`${is ? "PASS" : "FAIL"} crashed-run.${name}${is ? "" : ` got ${JSON.stringify(got)} want ${JSON.stringify(want)}`}`);
}
const crash = () => readRecord(`${folder}/crash.json`) ?? null;
const clear = () => rmSync(folder, { recursive: true, force: true });
/** A run of `scene` from nothing: the record it leaves, its windows alone, or none. */
function ends(name, scene, windows, options) {
  clear();
  const { runs } = start(scene, options);
  check(`${name}.ran`, typeof runs[0], "string");
  check(name, crash(), windows && { run: runs[0], windows });
}

try {
  ends("segv", "show:a,b segv", ["a", "b"]);
  ends("abort", "show:a abort", ["a"]);
  ends("closed-window-left-out", "show:a,b close:b segv", ["a"]);
  ends("no-window-left", "show:a close:a segv", null);
  ends("kill", "show:a kill", null);
  ends("memory-limit", "show:a memory", null, { properties: ["MemoryMax=128M", "MemorySwapMax=0"] });
  ends("exit-1", "show:a exit:1", null);
  ends("quit", "show:a exit:0", null);
  ends("crash-as-it-closes", "show:a segv-as-it-closes", null);
  ends("stop", "show:a wait", null, {
    whileUp: () => {
      for (let i = 0; i < 300 && !said().some(l => l.ready); i++) pause(100);
      check("stop.was-up", said().some(l => l.ready), true);
      ctl("stop", UNIT);
    },
  });

  // Started again by the manager, with no window, and crashing again.
  clear();
  const twice = start("show:a,b segv|segv|exit:0", { properties: ["Restart=on-failure", "RestartSec=1"], whileUp: () => { for (let i = 0; i < 100 && said().filter(l => "run" in l).length < 3; i++) pause(100); } });
  check("restart.three-runs", new Set(twice.runs).size, 3);
  check("restart.first-crash-stays", crash(), { run: twice.runs[0], windows: ["a", "b"] });

  // The next runs, over the same record: read, another run forgotten, part of it opened, then forgotten.
  const record = { run: twice.runs[0], windows: ["a", "b"] };
  check("read", start("read forget:other read").lines.filter(l => "crashed" in l).map(l => l.crashed), [record, record]);
  start("show:a exit:0");
  check("partial-restore", crash(), record);
  check("forgotten", start("forget:it read").lines.filter(l => "crashed" in l).map(l => l.crashed), [null]);
} finally {
  ctl("stop", UNIT);
  ctl("reset-failed", UNIT);
  clear();
  rmSync(dir, { recursive: true, force: true });
}
console.log(`crashed-run: ${passed} passed, ${failed} failed`);
process.exit(failed === 0 && passed > 0 ? 0 : 1);
