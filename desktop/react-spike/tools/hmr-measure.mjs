// Hot-reload measurement on the database-driven task screen. Needs `tools/run-app.sh dev`.
// Types a draft into the "New task" field (component state), then applies three edits to
// app/Tasks.tsx one at a time, and for each reports save-to-frame time (from tools/dev.mjs)
// and whether the draft survived. Restores the file at the end.
import { readFileSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";

const file = new URL("../app/Tasks.tsx", import.meta.url).pathname;
const log = "/tmp/react-spike-app.log";
const original = readFileSync(file, "utf8");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const T = { encoding: "utf8", timeout: 40000 }; // a stuck step fails instead of hanging
const drive = (...a) => execFileSync("node", [new URL("./drive.mjs", import.meta.url).pathname, ...a], T);
const tree = () => JSON.parse(execFileSync("node", [new URL("./agent.mjs", import.meta.url).pathname, "tree"], T));
const find = (n, id) => (n?.id === id ? n : (n?.children ?? []).map((c) => find(c, id)).find(Boolean) ?? null);
const hmrLines = () => readFileSync(log, "utf8").split("\n").filter((l) => l.includes('"event":"hmr"'));

const edits = [
  {
    kind: "style/layout",
    from: "<h2>Tasks</h2>",
    to: '<h2 style={{ color: "#c2185b", letterSpacing: 2 }}>Tasks</h2>',
  },
  {
    kind: "event-handler logic",
    from: "addTask(title);",
    to: "addTask(title.toUpperCase());",
  },
  {
    kind: "state shape (new hook)",
    from: '  const [draft, setDraft] = useState("");',
    to: '  const [draft, setDraft] = useState("");\n  const [hint] = useState("Enter adds a task");',
    extra: [["<h2>Tasks</h2>", "<h2>Tasks</h2>"], ['<h2 style={{ color: "#c2185b", letterSpacing: 2 }}>Tasks</h2>', '<h2 style={{ color: "#c2185b", letterSpacing: 2 }}>Tasks · {hint}</h2>']],
  },
];

const results = [];
try {
  drive("click", "tab-tasks");
  drive("click", "task-new");
  drive("type", "draft kept?");
  await sleep(800);
  let text = original;
  for (const [i, e] of edits.entries()) {
    const before = hmrLines().length;
    text = text.replace(e.from, e.to);
    for (const [a, b] of e.extra ?? []) text = text.replace(a, b);
    writeFileSync(file, text);
    let line;
    for (let t = 0; t < 200 && !line; t++) {
      await sleep(50);
      line = hmrLines()[before];
    }
    await sleep(400);
    const draft = find(tree(), "task-new")?.value;
    drive("shot", `step4-hmr-${i + 1}`);
    const r = { edit: e.kind, ...(line ? JSON.parse(line) : { error: "no hmr event" }), draftAfter: draft, statePreserved: draft === "draft kept?" };
    results.push(r);
    console.log(JSON.stringify(r));
    await sleep(1500);
  }
  // Prove the handler change took effect: add a task, which should arrive upper-cased.
  drive("click", "task-new");
  drive("key", "End");
  drive("type", " x");
  drive("key", "Return");
  await sleep(1000);
  drive("shot", "step4-hmr-handler-effect");
} finally {
  writeFileSync(file, original);
}
