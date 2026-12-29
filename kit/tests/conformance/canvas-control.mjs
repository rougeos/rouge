// Conformance of the canvas's control API (kit/apps/canvas/AGENTS.md): starts a headless canvas
// on the canvas's own entries and a scratch folder, drives every request through the JS module
// and the command line, and checks the answers. Linux, with sway. Prints one JSON line per check
// ({name, ok, detail}) and exits 1 if any failed.
//
//   node tests/conformance/canvas-control.mjs
import { mkdirSync, mkdtempSync, writeFileSync, readFileSync, readdirSync, copyFileSync, rmSync, existsSync, statSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import { Canvas, canvas, startHeadless, stopHeadless, runDir, waits } from "@rouge-kit/canvas/control";
import { readPng } from "@rouge-kit/inspect/png";
import { inspectClient } from "@rouge-kit/inspect";

const KIT = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const CLI = join(KIT, "packages", "canvas", "node", "cli.mjs");
// Not under kit/tests/, which dev mode does not watch, and inside kit/ so that the scratch entry
// resolves the workspace's packages; build/ is gitignored.
mkdirSync(join(KIT, "build"), { recursive: true });
const SCRATCH = mkdtempSync(join(KIT, "build", "canvas-control-"));
const PROBE = join(SCRATCH, "probe.canvas.tsx");
const OUT = join(KIT, "tests", "results", "canvas-control-test");

let failed = 0;
function check(name, ok, detail = {}) {
  if (!ok) failed++;
  console.log(JSON.stringify({ name: `canvas-control.${name}`, ok: !!ok, detail }));
}
async function attempt(name, f) {
  try { await f(); } catch (e) { check(name, false, { error: String(e.message ?? e).slice(0, 400) }); }
}
const near = (a, b, tol = 0.01) => Math.abs(a - b) <= tol;
const pngSize = (p) => { const i = readPng(p); return [i.width, i.height]; };
// The command line's own stderr is read by the checks; its waits that ran out are passed on.
const kit = (...args) => {
  const p = spawnSync(process.execPath, [CLI, ...args, "--folder", join(KIT, "apps", "canvas"), "--folder", SCRATCH], { cwd: KIT, encoding: "utf8" });
  for (const line of (p.stderr ?? "").split("\n")) if (line.startsWith("WAIT ")) console.error(line);
  return p;
};
const { atRest } = waits();

rmSync(OUT, { recursive: true, force: true });
mkdirSync(OUT, { recursive: true });
copyFileSync(join(KIT, "tests", "conformance", "fixtures", "control.canvas.txt"), PROBE);
const folders = [join(KIT, "apps", "canvas"), SCRATCH];

let t0 = Date.now();
// Its window's trace is on, for the last check to say how its closing went (T712).
process.env.KIT_TRACE_WINDOW = "1";
const rec = await startHeadless({ folders });
delete process.env.KIT_TRACE_WINDOW;
const c = await canvas({ folders });
check("start", rec && rec.mode === "agent", { ms: Date.now() - t0, name: rec?.name });

try {
  await attempt("status", async () => {
    const s = await c.status();
    check("status", s.mode === "agent" && Array.isArray(s.frameSize) && s.scale === 1, { frameSize: s.frameSize, scale: s.scale });
  });

  await attempt("entries", async () => {
    const r = await c.entries();
    check("entries", r.entries.length >= 19 && r.entries.some((e) => e.title === "Probe") && r.fileErrors.length === 0, { count: r.entries.length });
    // A hidden entry (a fixture: the demo's Button, opened below) is listed, and says so.
    const button = r.entries.find((e) => e.id.endsWith("demo.canvas.tsx#Buttons"));
    check("entries.hidden-listed", button?.hidden === true && r.entries.find((e) => e.title === "Probe")?.hidden === false, { button });
  });

  // Health: every entry file loaded; one that cannot (a package that does not exist) is listed
  // with its message, written to the log as an entry-error line, and makes `health` exit 1.
  await attempt("health", async () => {
    const h = await c.health();
    check("health.ok", h.ok && h.failed.length === 0 && h.entries >= 19 && h.files >= 3, h);
    // Whether an assistive client reads is the test session's to say (tests/lib/session.sh: off
    // unless started with `assistive`, or turned on since); the window reports what it found.
    let want = false;
    try { want = readFileSync(join(process.env.SESS_STATE ?? "", "assistive"), "utf8").trim() === "on"; } catch {}
    check("health.assistive", h.assistive === want, { assistive: h.assistive, session: want ? "on" : "off" });
    const BAD = join(SCRATCH, "missing.canvas.tsx");
    writeFileSync(BAD, `import { nothing } from "@rouge-kit/no-such-package";\nimport { entry } from "@rouge-kit/canvas";\nexport const Missing = entry("Missing", () => <view>{String(nothing)}</view>, { group: "Control" });\n`);
    let bad;
    for (let i = 0; i < 40; i++) { bad = await c.health(); if (bad.failed.length) break; await new Promise((r) => setTimeout(r, 100)); }
    const p = kit("health");
    const logFile = join(runDir(), rec.name, "canvas.log");
    await new Promise((r) => setTimeout(r, 400)); // the log is written every 250 ms
    const logged = readFileSync(logFile, "utf8").split("\n").filter((l) => l.includes('"entry-error"') && l.includes("missing.canvas.tsx"));
    check("health.failure", !bad.ok && bad.failed.some((f) => f.file.endsWith("missing.canvas.tsx") && /no-such-package/.test(f.message))
      && p.status === 1 && /FAILED TO LOAD/.test(p.stdout) && logged.length >= 1,
      { failed: bad.failed.map((f) => [f.file, f.message.slice(0, 120)]), exit: p.status, logged: logged.length });
    rmSync(BAD);
    let back;
    for (let i = 0; i < 40; i++) { back = await c.health(); if (back.ok) break; await new Promise((r) => setTimeout(r, 100)); }
    check("health.recovers", back.ok, back);
  });

  // Loaded entry files deleted under the running canvas, as a checkout deletes them: one alone, and
  // one in the same moment as another entry file changes (whose update re-reads the list). Their
  // entries leave the list and nothing is reported as failed (once, the canvas kept two deleted
  // files and reported them failed to load until it was restarted).
  await attempt("deleted-file", async () => {
    const wait = async (ok) => { let h; for (let i = 0; i < 80; i++) { h = await c.health(); if (ok(h)) return h; await new Promise((r) => setTimeout(r, 100)); } return h; };
    const file = (name, title) => `import { entry } from "@rouge-kit/canvas";\nexport const A = entry("${title} A", () => <view />, { group: "Control" });\nexport const B = entry("${title} B", () => <view />, { group: "Control" });\n`;
    const GONE = join(SCRATCH, "gone.canvas.tsx"), GONE2 = join(SCRATCH, "gone-too.canvas.tsx"), KEPT = join(SCRATCH, "kept.canvas.tsx");
    for (const [i, cases] of [[0, "alone"], [1, "with a change"]]) {
      const before = (await wait((h) => h.ok)).entries;
      const gone = i ? GONE2 : GONE;
      writeFileSync(gone, file(gone, `Gone ${i}`));
      if (i) writeFileSync(KEPT, file(KEPT, "Kept"));
      const added = await wait((h) => h.entries >= before + (i ? 4 : 2));
      await c.open(`Control/Gone ${i} A`); // loaded and shown, so the deletion removes a module in use
      await c.open(i ? "Control/Kept A" : "Control/Probe");
      rmSync(gone);
      if (i) writeFileSync(KEPT, file(KEPT, "Kept") + "// changed\n");
      const after = await wait((h) => h.entries === added.entries - 2);
      await new Promise((r) => setTimeout(r, 1500)); // a late failure would show by now
      const settled = await c.health();
      check(`deleted-file.${cases.replace(/ /g, "-")}`, added.entries === before + (i ? 4 : 2) && after.entries === added.entries - 2 && settled.ok && settled.failed.length === 0 && settled.entries === after.entries,
        { before, added: added.entries, after: after.entries, settled: { ok: settled.ok, entries: settled.entries, failed: settled.failed } });
    }
    rmSync(KEPT);
    await wait((h) => h.ok);
  });

  // An entry file added under the running canvas stays listed across later updates: of another
  // entry file, twice, and of the canvas's own components, which remounts the canvas (once, the
  // remount read the list given at launch, and the file dropped out with health still ok: T192).
  // And health says when an entry file on disk is not listed.
  await attempt("added-file", async () => {
    const wait = async (ok) => { let h; for (let i = 0; i < 80; i++) { h = await c.health(); if (ok(h)) return h; await new Promise((r) => setTimeout(r, 100)); } return h; };
    const ADDED = join(SCRATCH, "added.canvas.tsx"), OTHER = join(SCRATCH, "other.canvas.tsx");
    const AGENT = join(KIT, "apps", "canvas", "src", "agentCanvas.tsx");
    const agent = readFileSync(AGENT, "utf8");
    const file = (title) => `import { entry } from "@rouge-kit/canvas";\nexport const A = entry("${title}", () => <view />, { group: "Control" });\n`;
    const has = async (title) => (await c.entries()).entries.some((e) => e.title === title);
    writeFileSync(OTHER, file("Other"));
    for (let i = 0; i < 80 && !(await has("Other")); i++) await new Promise((r) => setTimeout(r, 100));
    const before = await wait((h) => h.ok && (h.unlisted ?? []).length === 0);
    writeFileSync(ADDED, file("Added"));
    const added = await wait((h) => h.entries === before.entries + 1);
    const steps = [];
    try {
      for (const [name, f, text] of [["entry", OTHER, file("Other") + "// one\n"], ["entry again", OTHER, file("Other") + "// two\n"], ["canvas", AGENT, agent + "// T192\n"]]) {
        writeFileSync(f, text);
        await new Promise((r) => setTimeout(r, 1000)); // the update lands, and any remount after it
        const h = await c.health();
        const listed = await has("Added");
        steps.push({ name, listed, ok: h.ok, files: h.files, unlisted: h.unlisted });
      }
    } finally { writeFileSync(AGENT, agent); }
    check("added-file.stays-listed", added.entries === before.entries + 1 && steps.every((s) => s.listed && s.ok && s.files === before.files + 1),
      { before: before.entries, added: added.entries, steps });
    // Health compares the list with the entry files on disk (`unlisted`): with the fault above,
    // the canvas step reports added.canvas.tsx there and health is not ok.
    rmSync(ADDED);
    rmSync(OTHER);
    const back = await wait((h) => h.ok && h.files === before.files - 1);
    check("added-file.removed", back.ok && back.entries === before.entries - 1, { entries: back.entries, files: back.files });
  });

  // A Rust code example, read by the examples' pages as text (`?raw`), saved under the running
  // canvas: its page shows the new text, by the watcher's own update, and health stays ok (once,
  // the save was compiled as a script and reported as a build error until a restart: T196). The
  // Rust listing is as tall as its lines, so three lines more in the part shown make it taller.
  await attempt("raw-example", async () => {
    const RS = join(KIT, "crates", "kit-macros", "examples", "cards.rs");
    const rs = readFileSync(RS, "utf8");
    let h, missed, before, grown, waited;
    // The listing's height, read on the renderer's own socket, which only reads what is drawn:
    // any request to the canvas (`health`, `measure`) first tells Vite of a save its watcher has
    // not reported, and would bring the change itself (T1890).
    const ins = inspectClient(rec.inspect);
    const height = async () => (await ins.call({ op: "layout" })).elements.find((e) => e.id === "example-styling-rust")?.rect[3];
    try {
      await c.open("Code examples/Styling");
      before = await height();
      writeFileSync(RS, rs.replace("// example:start\n", "// example:start\n// one\n// two\n// three\n"));
      // The limit is one that a slow runner does not reach, and is paid only when this is red.
      const t = Date.now();
      while (!((grown = await height()) > before) && Date.now() - t < 30000) await new Promise((r) => setTimeout(r, 100));
      waited = Date.now() - t;
      h = await c.health();
      missed = c.last?.sync?.missed ?? [];
    } finally { writeFileSync(RS, rs); ins.close(); }
    const after = await c.health().catch((e) => ({ ok: false, error: e.message }));
    check("raw-example", h.ok && !h.build && grown > before && missed.length === 0 && after.ok,
      { ok: h.ok, build: h.build?.slice(0, 200), before, grown, waited, missed, after: after.ok });
  });

  // The window is fitted to the stage, its margins of 24 included, whatever its size: a stage
  // smaller than kit's default window minimum (420 by 400), then a larger one (T410).
  const windowOf = async () => (await inspectClient(rec.inspect).call({ op: "layout" })).window;
  await attempt("fit.small", async () => {
    const r = await c.open("Control/Probe");
    const w = await windowOf();
    check("fit.small", r.frameSize.join() === "200,100" && w.join() === "248,148", { frame: r.frameSize, window: w });
  });
  await attempt("fit.grown", async () => {
    const r = await c.open("Lab/Fixtures/Demo button");
    const w = await windowOf();
    check("fit.grown", w.join() === "528,288", { frame: r.frameSize, window: w });
  });

  await attempt("open", async () => {
    const r = await c.open("Lab/Fixtures/Demo button");
    check("open", r.entry.title === "Demo button" && r.frameSize[0] === 480 && r.frameSize[1] === 240, { entry: r.entry.title, frame: r.frameSize });
    const bad = await c.open("No such entry").then(() => null, (e) => e);
    check("open.unknown", bad && /no entry/i.test(bad.message), { error: bad?.message });
  });

  await attempt("shot", async () => {
    const r = await c.shot("entry", { out: join(OUT, "entry.png") });
    // `entry` is what the entry drew (here the variants grid), inside the 480×240 frame.
    check("shot.entry", existsSync(r.path) && pngSize(r.path).join() === r.size.join() && r.size[0] <= 480 && r.size[1] <= 240 && r.size[0] > 300, { size: r.size });
    const s = await c.shot("stage", { out: join(OUT, "stage.png") });
    check("shot.stage", s.size.join() === "480,240", { size: s.size });
    const cell = await c.shot("cell=Primary/Rest", { scale: 2, pad: 0, out: join(OUT, "cell.png") });
    check("shot.cell-scale-2", cell.size.join() === "240,64" && cell.scale === 2, { size: cell.size, bounds: cell.target.points });
    const mag = await c.shot("cell=Primary/Rest", { scale: 2, pad: 0, magnify: 4, out: join(OUT, "cell-x4.png") });
    check("shot.magnify", pngSize(mag.path).join() === "960,256", { size: pngSize(mag.path) });
    const both = await c.shot("cell=Primary/Rest", { pad: 4, appearance: "both", out: join(OUT, "cell-both.png") });
    check("shot.both", both.appearance.join() === "light,dark" && both.size[0] > 2 * 128 && both.size[1] === 40, { size: both.size });
    const over = await c.shot("cell=Primary/Rest >> role=button", { pad: 4, magnify: 4, overlays: ["bounds", "padding", "center", "baseline", "ink", "rulers"], out: join(OUT, "overlays.png") });
    check("shot.overlays", existsSync(over.path) && over.target.id && over.target.matches === 1, { size: over.size, id: over.target.id });
    const rect = await c.shot("rect=10,10,40,20", { out: join(OUT, "rect.png") });
    check("shot.rect", rect.size.join() === "40,20", { size: rect.size });
    const byText = await c.shot("text=Save >> nth=2", { pad: 2 });
    check("shot.text-nth", byText.target.matches >= 6, { matches: byText.target.matches });
    const st = await c.status();
    check("shot.restores-scale", st.scale === 1, { scale: st.scale });
  });

  await attempt("find", async () => {
    const r = await c.find("role=button");
    const named = await c.find('role=button name="Save"');
    check("find", r.matches === 6 && named.matches === 6 && r.all.length === 6, { matches: r.matches });
  });

  await attempt("measure", async () => {
    const m = await c.measure("cell=Primary/Rest >> role=button", { scale: 2 });
    const okStyle = m.style.height === 32 && JSON.stringify(m.style.padding) === "[0,12,0,12]" && m.style.radius === 10;
    const okInk = m.ink?.box && Math.abs(m.ink.offCenter.x) <= 0.5 && Math.abs(m.ink.offCenter.y) <= 0.5;
    // A cap top of null (no font metrics) fails: `null < baseline` would read it as zero.
    const okText = m.text?.length === 1 && m.text[0].baseline > m.bounds.points[1] && typeof m.text[0].capTop === "number" && m.text[0].capTop < m.text[0].baseline;
    check("measure", okStyle && okInk && okText && m.bounds.device[3] === 64 && m.path.endsWith("view[button]") && m.font.size === 14,
      { style: { h: m.style.height, padding: m.style.padding, radius: m.style.radius }, ink: m.ink?.offCenter, text: m.text?.[0], grid: m.bounds.onPixelGrid });
    check("measure.pixel-grid", m.bounds.onPixelGrid.left === true && m.bounds.onPixelGrid.top === true, { grid: m.bounds.onPixelGrid });
  });

  await attempt("relate", async () => {
    const r = await c.relate("cell=Primary/Rest >> role=button", "cell=Danger/Rest >> role=button");
    check("relate", near(r.edges.left.points, 0) && r.gap.vertical?.points > 0 && near(r.centers.x.points, 0), { gap: r.gap, left: r.edges.left });
  });

  await attempt("sample", async () => {
    const s = await c.sample("cell=Primary/Rest >> role=button", "#ffffff");
    const k = await c.contrast("cell=Primary/Rest >> role=button");
    check("sample", /^#[0-9a-f]{6}$/.test(s.color) && s.contrast >= 1, { color: s.color, contrast: s.contrast });
    check("contrast", k.ink && k.background && k.contrast > 1, k);
  });

  await attempt("baseline-diff", async () => {
    await c.baseline("primary-rest", "cell=Primary/Rest", { pad: 2 });
    const same = await c.compare("cell=Primary/Rest", "primary-rest", { pad: 2 });
    check("diff.same", same.same === true && same.pixels === 0, same);
    await c.state("cell=Primary/Rest >> role=button", ["press"]);
    const pressed = await c.compare("cell=Primary/Rest", "primary-rest", { pad: 2, out: join(OUT, "pressed-diff.png") });
    check("state.press-paints", pressed.same === false && pressed.pixels > 50 && existsSync(pressed.path), { pixels: pressed.pixels, box: pressed.box });
    const listed = await c.overrides();
    check("overrides.lists-states", listed.length === 1 && listed[0].states.includes("press"), listed);
    await c.state("cell=Primary/Rest >> role=button", { press: false });
    const back = await c.compare("cell=Primary/Rest", "primary-rest", { pad: 2 });
    check("state.clear", back.same === true && (await c.overrides()).length === 0, { pixels: back.pixels });
    // Hover, on the probe (the demo's pieces have no hover styles): `hover:bg-danger`.
    await c.open("Control/Probe");
    const rest = await c.measure("#probe", { ink: false });
    await c.state("#probe", ["hover"]);
    const hov = await c.measure("#probe", { ink: false });
    check("state.hover", hov.style.fill && hov.style.fill !== rest.style.fill, { rest: rest.style.fill, hover: hov.style.fill });
    await c.state("#probe", { hover: false });
    await c.open("Lab/Fixtures/Demo button");
    const plain = "cell=Plain/Rest >> role=button";
    await c.state(plain, { hover: false });
    await c.baseline("plain-rest", "cell=Plain/Rest", { pad: 4 });
    await c.state(plain, ["focus"]);
    const ring = await c.compare("cell=Plain/Rest", "plain-rest", { pad: 4 });
    const listedFocus = await c.overrides();
    check("state.focus-visible", !ring.same && ring.pixels > 50 && listedFocus[0]?.states.includes("focus"), { pixels: ring.pixels, overrides: listedFocus });
    await c.reset();
    const a = join(OUT, "a.png"), b = join(OUT, "b.png");
    await c.shot("cell=Primary/Rest", { out: a });
    await c.shot("cell=Danger/Rest", { out: b });
    const d = await c.diff(a, b, { out: join(OUT, "ab-diff.png") });
    check("diff.files", !d.same && d.pixels > 100 && d.box.length === 4, { pixels: d.pixels, box: d.box });
  });

  await attempt("sheet", async () => {
    const r = await c.sheet(undefined, { out: join(OUT, "sheet.png") });
    check("sheet", r.rows.join() === "Plain,Primary,Danger" && r.columns.join() === "Rest,Disabled" && r.appearances.join() === "light,dark" && existsSync(r.path), { rows: r.rows, columns: r.columns, size: r.size });
    const st = await c.status();
    check("sheet.restores-appearance", st.settings.dark === false, {});
  });

  await attempt("override", async () => {
    const before = await c.find("cell=Primary/Rest >> role=button");
    await c.try("cell=Primary/Rest >> role=button", "px-2.5");
    const after = await c.find("cell=Primary/Rest >> role=button");
    check("override.classes", near(before.points[2] - after.points[2], 4, 0.05), { before: before.points[2], after: after.points[2] });
    const bad = await c.try("cell=Primary/Rest >> role=button", "px-bogus").then(() => null, (e) => e);
    check("override.error", bad && /px-bogus/.test(bad.message), { error: bad?.message });
    await c.try("cell=Primary/Rest >> role=button", "h-8 px-1", { replace: true });
    const rep = await c.measure("cell=Primary/Rest >> role=button", { ink: false });
    check("override.replace", rep.style.radius === undefined && JSON.stringify(rep.style.padding) === "[0,4,0,4]", { style: rep.style });
    await c.reset();
    const reset = await c.find("cell=Primary/Rest >> role=button");
    check("override.reset", near(reset.points[2], before.points[2]) && (await c.overrides()).length === 0, { width: reset.points[2] });
  });

  await attempt("source", async () => {
    const s = await c.source("cell=Primary/Rest >> role=button");
    const ui = readFileSync(join(KIT, "apps", "demo", "src", "button.tsx"), "utf8").split("\n");
    const used = ui.findIndex((l) => l.trim() === "<ButtonBox") + 1, decl = ui.findIndex((l) => l.startsWith("const ButtonBox")) + 1;
    check("source", s.component?.usedAt.file === "apps/demo/src/button.tsx" && s.component.usedAt.line === used && s.component.declaredAt?.line === decl,
      { usedAt: s.component?.usedAt, declaredAt: s.component?.declaredAt, expected: [used, decl] });
    const f = await c.find(`src=button.tsx:${used}`);
    check("source.find-by-line", f.matches === 6, { matches: f.matches });
  });

  await attempt("knobs", async () => {
    await c.open("Control/Probe");
    const k = await c.knobs();
    check("knobs.schema", k.schema.label?.value === "Probe" && k.schema.fail?.value === false, k);
    await c.knobs({ label: "Changed" });
    const n = await c.node("#probe-label");
    check("knobs.set", n.text === "Changed", { text: n.text });
    await c.knobs({ fail: true });
    check("knobs.entry-error", /fails on purpose/.test(c.last.entryError ?? ""), { entryError: c.last.entryError });
    await c.knobs({ fail: false });
  });

  await attempt("hot-update", async () => {
    await c.open("Control/Probe");
    const src = readFileSync(PROBE, "utf8");
    const times = [];
    for (const [cls, h] of [["h-10", 40], ["h-12", 48], ["h-8", 32]]) {
      writeFileSync(PROBE, src.replace(/h-8 w-32/, `${cls} w-32`));
      const t = Date.now();
      const r = await c.shot("#probe", { pad: 0 });
      times.push(Date.now() - t);
      if (r.size[1] !== h) throw new Error(`after saving ${cls}, the probe is ${r.size[1]} high, not ${h}`);
    }
    // The second save comes within 50 ms of the first's report, and the watcher drops it: told to
    // Vite by the server, not waited for (3 s once, unseen: T419).
    check("hot-update", times.every((t) => t < 1500), { saveToPictureMs: times });
    writeFileSync(PROBE, src.replace(/h-8 w-32/, "h-banana w-32"));
    const e = await c.shot("#probe").then(() => null, (x) => x);
    check("hot-update.class-error", e?.kind === "build" && /h-banana/.test(e.message) && /probe\.canvas\.tsx:\d+/.test(e.message), { error: e?.message?.slice(0, 160) });
    writeFileSync(PROBE, src + "\nexport const Oops = (\n");
    const e2 = await c.shot("#probe").then(() => null, (x) => x);
    check("hot-update.syntax-error", e2?.kind === "build", { error: e2?.message?.slice(0, 160) });
    writeFileSync(PROBE, src);
    const ok = await c.shot("#probe", { pad: 0 });
    check("hot-update.recovers", ok.size[1] === 32, { size: ok.size });
    await c.try("#probe", "h-12");
    writeFileSync(PROBE, src.replace("w-32", "w-32 "));
    await c.sync();
    check("hot-update.clears-overrides", (await c.overrides()).length === 0, {});
    writeFileSync(PROBE, src);
  });

  // The design tokens hot-reload: a saved kit/design/theme.css recompiles every style that uses
  // the token, and the drawn picture shows the new value (a light-dark colour, then a radius).
  // The file is put back afterwards.
  await attempt("theme", async () => {
    await c.open("Control/Probe");
    await c.knobs({ wide: false });
    const THEME = join(KIT, "design", "theme.css");
    const orig = readFileSync(THEME, "utf8");
    const ACCENT = "--color-accent: var(--chosen-accent, light-dark(#f0b100, #d08700));";
    const RADIUS = "--radius-lg: 10px;";
    if (!orig.includes(ACCENT) || !orig.includes(RADIUS)) throw new Error("theme.css no longer has the tokens this check edits");
    const pixels = async () => {
      const r = await c.shot("#probe", { pad: 0, scale: 1 });
      const img = readPng(r.path);
      return { middle: img.at(4, Math.floor(img.height / 2)), corner: img.at(0, 0) };
    };
    const red = (p) => p[0] > 230 && p[1] < 30 && p[2] < 30;
    try {
      const before = await pixels();
      let t = Date.now();
      writeFileSync(THEME, orig.replace(ACCENT, "--color-accent: light-dark(#ff0000, #ff0000);"));
      const colour = await pixels();
      const colourMs = Date.now() - t;
      check("theme.colour", !red(before.middle) && red(colour.middle), { before: before.middle, after: colour.middle, saveToPictureMs: colourMs });
      t = Date.now();
      writeFileSync(THEME, orig.replace(ACCENT, "--color-accent: light-dark(#ff0000, #ff0000);").replace(RADIUS, "--radius-lg: 0px;"));
      const square = await pixels();
      check("theme.radius", !red(before.corner) && red(square.corner), { before: before.corner, after: square.corner, saveToPictureMs: Date.now() - t });
    } finally {
      writeFileSync(THEME, orig);
      await c.sync();
    }
    const back = await pixels();
    check("theme.restored", !red(back.middle), { middle: back.middle });
  });

  // Motion, through `drawn`: a change the entry's own code makes animates; what the control API
  // changes lands at once; a forced press does not move or scale the control.
  await attempt("motion", async () => {
    await c.open("Control/Probe");
    await c.knobs({ wide: false });
    const w = (s) => s.bounds?.[2];
    const knob = await c.drawn("#probe", { for: 500, during: { op: "knobs", set: { wide: true } } });
    const mid = knob.samples.map(w).filter((x) => x > 128.5 && x < 159.5);
    check("motion.drawn-samples-app-motion", knob.end.bounds[2] === 160 && mid.length >= 2,
      { samples: knob.samples.length, between: mid.slice(0, 8), end: knob.end.bounds });
    await c.knobs({ wide: false });
    const tried = await c.drawn("#probe", { for: 400, during: { op: "override", target: "#probe", classes: "w-40" } });
    const tmid = tried.samples.map(w).filter((x) => x > 128.5 && x < 159.5);
    check("motion.override-lands-at-once", tried.end.bounds[2] === 160 && tmid.length === 0,
      { widths: [...new Set(tried.samples.map(w))], end: tried.end.bounds });
    await c.reset();

    await c.open("Lab/Fixtures/Demo button");
    const btn = "cell=Primary/Rest >> role=button";
    const rest = await c.drawn(btn);
    const edge = [rest.bounds[0] + 5, rest.bounds[1] + rest.bounds[3] / 2]; // on the fill, beside the label
    const restColour = (await c.sample(edge)).color;
    const pressed = await c.drawn(btn, { for: 300, during: { op: "state", target: btn, states: ["press"] } });
    const moved = pressed.samples.filter((s) => JSON.stringify(s.bounds) !== JSON.stringify(rest.bounds) || s.scale !== rest.scale || s.moving);
    const heldColour = (await c.sample(edge)).color;
    await c.state(btn, { press: false });
    const back = (await c.sample(edge)).color;
    // The pressed fill is the theme's accent-active token (light appearance), read from the theme.
    const token = /--color-accent-active:[^;]*?light-dark\((#[0-9a-fA-F]{6})/.exec(readFileSync(join(KIT, "design/theme.css"), "utf8"))?.[1]?.toLowerCase();
    check("motion.press-stays-put", moved.length === 0 && JSON.stringify(pressed.end.bounds) === JSON.stringify(rest.bounds) && heldColour === token && back === restColour,
      { rest: rest.bounds, moved: moved.slice(0, 3), colours: [restColour, heldColour, back], accentActive: token });
  });

  // A field's text and a button's label, same font and line height, sit at the same place: each
  // centred in its box to a quarter of a device pixel at scale 2.
  await attempt("text-placement", async () => {
    await c.open("Lab/Fixtures/Demo field");
    const empty = await c.measure("cell=Empty/ >> kind=input", { scale: 2 });
    const filled = await c.measure("cell=Filled/ >> kind=input", { scale: 2 });
    await c.open("Lab/Fixtures/Demo button");
    const button = await c.measure("cell=Primary/Rest >> role=button", { scale: 2 });
    const plain = await c.measure("cell=Plain/Rest >> role=button", { scale: 2 });
    const ys = [empty, filled, button, plain].map((m) => m.ink?.offCenter?.y);
    check("text-placement.field-and-button", ys.every((y) => y != null && Math.abs(y) <= 0.25),
      { offCenterY_px: { fieldEmpty: ys[0], fieldFilled: ys[1], buttonPrimary: ys[2], buttonPlain: ys[3] } });
  });

  await attempt("cli", async () => {
    await c.open("Lab/Fixtures/Demo button");
    let p = kit("measure", "cell=Primary/Rest >> role=button", "--json");
    const j = JSON.parse(p.stdout);
    check("cli.json", p.status === 0 && j.result?.style?.height === 32 && j.sync && typeof j.ms === "number", { status: p.status, stderr: p.stderr.slice(0, 300) });
    p = kit("shot", "cell=Primary/Rest", "--magnify", "3", "--out", join(OUT, "cli.png"));
    check("cli.shot", p.status === 0 && p.stdout.includes("cli.png") && /360×96 px/.test(p.stdout), { out: p.stdout.trim().split("\n").slice(0, 2) });
    p = kit("find", "role=nothing");
    check("cli.error-exit", p.status === 1 && /nothing on the stage matches/.test(p.stderr), { stderr: p.stderr.trim() });
    p = kit("stage", "--live");
    check("cli.live-needs-a-live-canvas", p.status === 1 && /no canvas|not running|open/i.test(p.stderr), { stderr: p.stderr.trim() });
  });

  await attempt("stage", async () => {
    let r = await c.stage({ appearance: "dark", scale: 2, background: "checker", size: "320x200" });
    check("stage.set", r.settings.dark === true && r.scale === 2 && r.frameSize.join() === "320,200" && r.settings.background === "checker", { settings: r.settings, scale: r.scale, frame: r.frameSize });
    const s = await c.shot("stage", { pad: 0 });
    check("stage.shot-follows", s.size.join() === "640,400" && s.appearance.join() === "dark", { size: s.size });
    r = await c.stage({ appearance: "light", scale: 1, background: "preferred", size: "preferred" });
    check("stage.reset", r.scale === 1 && r.settings.dark === false, {});
  });

  // The owner's kind of canvas (here started headless): looking is allowed, changing it needs live.
  await attempt("live", async () => {
    const lf = [join(KIT, "apps", "canvas")];
    const lrec = await startHeadless({ folders: lf, live: true });
    try {
      const look = new Canvas(lrec);
      const before = await look.status();
      const shot = await look.shot("stage", { out: join(OUT, "live.png") });
      const refused = await look.stage({ appearance: "dark" }).then(() => null, (e) => e);
      const refusedState = await look.state("role=button", ["press"]).then(() => null, (e) => e);
      const after = await look.status();
      look.close();
      check("live.look-only", before.mode === "live" && existsSync(shot.path) && /--live/.test(refused?.message ?? "") && /--live/.test(refusedState?.message ?? "") && after.settings.dark === before.settings.dark,
        { refused: refused?.message, overrides: after.overrides });
      const live = await canvas({ folders: lf, live: true });
      const r = await live.stage({ appearance: "dark" });
      await live.stage({ appearance: "light" });
      live.close();
      check("live.with-flag", r.settings.dark === true, {});
    } finally {
      await stopHeadless(lrec);
    }
  });
  // An entry that draws outside its stage on purpose (magnified eight times, and a box wider than
  // the window) stays inside it, in the owner's kind of canvas (sidebar and toolbar) at 1200x760:
  // in a picture of the whole window, no pixel of its colour lies outside the stage's bounds.
  await attempt("stage-clips", async () => {
    const dir = mkdtempSync(join(KIT, "build", "canvas-overflow-"));
    writeFileSync(join(dir, "overflow.canvas.tsx"), [
      `import { entry } from "@rouge-kit/canvas";`,
      `export const Overflow = entry("Overflow", () => (`,
      `  <view className="flex flex-col gap-2">`,
      `    <view className="w-[600px] h-24 mt-24 bg-[#ff00ff] scale-200"><text className="text-sm">Magnified</text></view>`,
      `    <view className="w-[3000px] h-4 mt-24 bg-[#ff00ff]" />`,
      `  </view>`,
      `), { group: "Control", size: "content" });`,
      ``].join("\n"));
    const lrec = await startHeadless({ folders: [dir], live: true, size: "1200x760" });
    const live = await canvas({ folders: [dir], live: true });
    const ins = inspectClient(lrec.inspect);
    try {
      await live.open("Control/Overflow");
      await atRest("canvas-control.stage-clips-idle", ins);
      const find = (n, id) => n.id === id ? n : (n.children ?? []).reduce((f, k) => f ?? find(k, id), null);
      const tree = await ins.call({ op: "tree" });
      const stage = find(tree, "canvas-stage");
      const pic = join(OUT, "stage-clips.png");
      await ins.call({ op: "snapshot", path: pic });
      const img = readPng(pic);
      const k = img.width / tree.bounds[2];
      const [sx, sy, sw, sh] = stage.bounds.map((v) => v * k);
      let outside = 0, inside = 0;
      for (let y = 0; y < img.height; y++) for (let x = 0; x < img.width; x++) {
        const [r, g, b] = img.at(x, y);
        if (!(r > 200 && g < 60 && b > 200)) continue;
        if (x >= sx - 1 && x < sx + sw + 1 && y >= sy - 1 && y < sy + sh + 1) inside++; else outside++;
      }
      check("stage-clips", inside > 0 && outside === 0, { stage: stage.bounds, scale: k, inside, outside, picture: pic });
    } finally {
      ins.close();
      live.close();
      await stopHeadless(lrec);
      rmSync(dir, { recursive: true, force: true });
    }
  });
  // Last: the canvas's window closed as a person closes it (sway's polite close). The control
  // server's socket and session record go as the process ends (onClosing; T432), not later. A
  // failure says how the closing went, since the log goes with the session (T712): everything the
  // canvas said from the close on, when each file went, what the process's threads were in once it
  // took longer than usual (150 ms; 41 to 65 in 62 runs), and whether the machine itself stood
  // still (this loop's longest gap, the kernel's own count of time stalled).
  await attempt("close", async () => {
    const xdg = join(rec.dir, "xdg");
    const swaysock = readdirSync(xdg).map((f) => join(xdg, f)).find((f) => /sway-ipc\..*\.sock$/.test(f));
    const logFile = join(rec.dir, "canvas.log");
    const record = join(runDir(), `${rec.name}.json`);
    const logged = statSync(logFile).size;
    const read = (f) => { try { return readFileSync(f, "utf8"); } catch { return ""; } };
    // Microseconds in which some task waited, since the machine started: /proc/pressure, where it is.
    const stalled = () => Object.fromEntries(["cpu", "io", "memory"].map((k) => [k, Number(/^some .*total=(\d+)/m.exec(read(`/proc/pressure/${k}`))?.[1] ?? NaN)]));
    // Each thread that is not simply asleep, and the main one: its name, its state, what it waits in.
    const threads = () => {
      const task = `/proc/${rec.pid}/task`;
      let tids = [];
      try { tids = readdirSync(task); } catch {}
      return tids.map((tid) => {
        const [, name, state] = /^\d+ \((.*)\) (\S)/s.exec(read(join(task, tid, "stat"))) ?? [];
        return state && (state !== "S" || Number(tid) === rec.pid) ? `${name} ${state} ${read(join(task, tid, "wchan")) || "?"}` : null;
      }).filter(Boolean);
    };
    const before = stalled();
    const t = Date.now();
    const kill = spawnSync("swaymsg", ["kill"], { env: { ...process.env, SWAYSOCK: swaysock }, encoding: "utf8" });
    const alive = () => { try { process.kill(rec.pid, 0); return true; } catch { return false; } };
    const went = {}, waits = [];
    let last = Date.now(), gap = 0;
    while (alive() && Date.now() - t < 5000) {
      const ms = Date.now() - t;
      if (went.record === undefined && !existsSync(record)) went.record = ms;
      if (went.socket === undefined && !existsSync(rec.control)) went.socket = ms;
      if (ms > 150 && waits.length < 20) waits.push({ ms, threads: threads() });
      await new Promise((r) => setTimeout(r, 20));
      gap = Math.max(gap, Date.now() - last);
      last = Date.now();
    }
    const ms = Date.now() - t;
    const said = readFileSync(logFile).subarray(logged).toString("utf8").split("\n").filter(Boolean);
    const log = said.filter((l) => l.includes('"control-closed"'));
    const gone = kill.status === 0 && !alive() && !existsSync(rec.control) && !existsSync(record) && log.some((l) => l.includes("closing (closed)"));
    const after = stalled();
    check("close.socket-gone", gone, { swaymsg: kill.status, ended: !alive(), ms, socket: existsSync(rec.control), record: existsSync(record), log: log.slice(-1),
      ...(gone ? {} : { closed_at: t, went, waits, longest_gap_ms: gap, stalled_us: Object.fromEntries(Object.keys(after).map((k) => [k, after[k] - before[k]])), said: said.slice(-30) }) });
  });
} finally {
  c.close();
  await stopHeadless(rec);
  rmSync(SCRATCH, { recursive: true, force: true });
}
process.exit(failed ? 1 : 0);
