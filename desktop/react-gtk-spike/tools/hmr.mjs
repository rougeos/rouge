// Hot-reload measurement, the same three edits as the React-on-Blitz proof (its
// tools/hmr-measure.mjs), on the database-driven task screen. Needs the app under `gtkx dev`
// with FRAME_LOG=1 (tools/dev.sh) and the virtual pointer (tools/vp.sh). Types a draft into
// the "New task" field (component state), then applies the edits one at a time to
// src/app/Tasks.tsx in the working copy; for each, reports save-to-frame time and whether the
// draft survived. Restores the file at the end.
//   node tools/hmr.mjs RUN_LABEL >> results/hmr.jsonl
import { readFileSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";

const here = new URL(".", import.meta.url).pathname;
const appDir = process.env.APP_DIR ?? `${process.env.HOME}/rgtk/app`;
const file = `${appDir}/src/app/Tasks.tsx`;
const log = "/tmp/rgtk-dev.log";
const label = process.argv[2] ?? "run";
const original = readFileSync(file, "utf8");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const T = { encoding: "utf8", timeout: 40000 };
const at = (...a) => execFileSync(`${here}run.sh`, ["-t", "30", "--", "python3", "-W", "ignore", `${here}atspi.py`, ...a], T);
const shot = (name) => execFileSync(`${here}run.sh`, ["-t", "20", "--", "grim", "-g", "0,0 800x600", `${here}../results/${name}.png`], T);
const frames = () =>
    readFileSync(log, "utf8")
        .split("\n")
        .filter((l) => l.startsWith('{"event":"commit-frame"'))
        .map((l) => JSON.parse(l));
const draftNow = () => JSON.parse(at("find", "task-new"))?.text ?? null;

const edits = [
    {
        kind: "style",
        from: '<GtkLabel cssClasses={["h2"]} halign={Gtk.Align.START}>',
        to: '<GtkLabel cssClasses={["h2"]} halign={Gtk.Align.START} style={{ color: "#c2185b", letterSpacing: 2 }}>',
    },
    { kind: "event-handler logic", from: "addTask(title);", to: "addTask(title.toUpperCase());" },
    {
        kind: "state shape (new hook)",
        from: '    const [draft, setDraft] = useState("");',
        to: '    const [draft, setDraft] = useState("");\n    const [hint] = useState("Enter adds a task");',
        extra: [[">\n                Tasks\n", ">\n                {`Tasks · ${hint}`}\n"]],
    },
];

const results = [];
try {
    at("clickxy", "223", "35"); // Tasks tab
    await sleep(500);
    at("clickxy", "360", "140"); // New task field
    at("type", "draft kept?");
    await sleep(800);
    let text = original;
    for (const [i, e] of edits.entries()) {
        const before = frames().length;
        text = text.replace(e.from, e.to);
        for (const [a, b] of e.extra ?? []) text = text.replace(a, b);
        if (text === readFileSync(file, "utf8")) throw new Error(`edit ${e.kind} did not apply`);
        const saved = Date.now();
        writeFileSync(file, text);
        let f;
        for (let t = 0; t < 400 && !f; t++) {
            await sleep(10);
            f = frames().slice(before).find((x) => x.at >= saved);
        }
        await sleep(600);
        const draft = draftNow();
        shot(`step3-hmr-${label}-${i + 1}`);
        const r = {
            run: label,
            edit: e.kind,
            saveToFrameMs: f ? f.at - saved : null,
            draftAfter: draft,
            statePreserved: draft === "draft kept?",
            load: readFileSync("/proc/loadavg", "utf8").split(" ").slice(0, 3).join(" "),
        };
        results.push(r);
        console.log(JSON.stringify(r));
        await sleep(1200);
    }
    // Did the handler change take effect? Add a task; it should arrive upper-cased.
    at("clickxy", "360", "140");
    at("key", "End");
    at("type", " x");
    at("key", "Return");
    await sleep(800);
    shot(`step3-hmr-${label}-handler-effect`);
} finally {
    writeFileSync(file, original);
}
