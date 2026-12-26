// What an app's own frame costs, by its steps, from React to the picture (T1568): tests/bench/app_frame/
// main.tsx is the app, tests/bench/app_frame.sh builds it, starts this and packs it for a machine with no
// checkout.
//
// Every case runs in a headless compositor of its own (--headless), so that a window of 5120x2880 needs no
// screen that large and nothing is put into the session it is started from. It draws on the machine's card
// where there is a real one. The headless screen refreshes 60 times a second: a step's time is what it is,
// the frames are half as many as at 120.
//
//   node app_frame.mjs OUT [--sizes 1200x800,2560x1600,5120x2880] [--scenes mover,...] [--rounds 3]
//                          [--ms 3000] [--input] [--hz 60] [--fast-core]
//
//   --hz                the headless screen's rate
//   --fast-core         FOR T1586 ONLY: each case with KIT_FAST_CORE off, drawing and both, by turns and then
//                       backwards, and one table of the three at the end
//
//   --input             the flick, the typing and the resize are driven by input to our own compositor
//                       (test_input); without it the app makes the changes itself, and there is no resize
//   KIT_ADDON           a native module built with the feature `frame-profile`
//   KIT_COMPOSITOR      else the machine's rouge-compositor
//   RUNE_CPU_FIRST=off  on a machine with no card: the app draws with the software GPU, which has a frame log
//
// Each step is read over all the frames of all the rounds: the middle, the 95th and 99th of a hundred and
// the largest, in ms, and how many took over 2 and over 4 ms. A run's first frames are told apart: they
// make what later ones use again, so the table leaves them out and a line of its own gives their largest.
//   react       from the change (or the list's word that other rows are in view) to the batch being written
//   encode      the batch written as text; apply: handed to the native module and decoded there
//   tree ...    the renderer's own steps of a frame, from its log: view, commit, layout, text, paint, apply
//   upload, record, submit, present, acquire   what it hands to the card, and the wait for a buffer
//   frame       all of the drawing thread's frame
//   card        the card's time a frame, from the kernel's record of the app's use of it (an average)
import { spawn } from "node:child_process";
import { closeSync, existsSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { connect } from "node:net";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const option = (name, otherwise) => (args.includes(`--${name}`) ? args[args.indexOf(`--${name}`) + 1] : otherwise);
const IS_INPUT = args.includes("--input");
const OUT = resolve(args[0]?.startsWith("--") ? "app-frame" : (args[0] ?? "app-frame"));
const SIZES = option("sizes", "1200x800,2560x1600,5120x2880").split(",");
const ROUNDS = Number(option("rounds", "3"));
const MEASURE_MS = Number(option("ms", "3000"));
const ALL = ["mover", "sidebar", "patch-10", "patch-30", "patch-50", "patch-70", "unseen", "flick", "typing", "video", ...(IS_INPUT ? ["flick-react", "resize"] : [])];
const SCENES = option("scenes", ALL.join(",")).split(",");
const HZ = Number(option("hz", "60"));
const MODES = args.includes("--fast-core") ? ["off", "drawing", "both"] : [""];
/** A slowest hundredth of fewer frames than this is one or two of them. */
const ENOUGH = 300;
const COMPOSITOR = process.env.KIT_COMPOSITOR || "rouge-compositor";
const SCALE = 2;
const TOO_LONG_MS = 60_000;
/** How many of a run's first frames are told apart. */
const FIRST = 4;

const pause = ms => new Promise(done => setTimeout(done, ms));
const now = () => Number(process.hrtime.bigint()) / 1e6;

mkdirSync(OUT, { recursive: true });
// A socket's path is short: beside the session's own where there is one.
const runtime = mkdtempSync(join(process.env.XDG_RUNTIME_DIR ?? OUT, "app-frame-"));

// ------------------------------------------------------------------ the desktop

function ask(socket, request) {
  return new Promise((done, fail) => {
    let text = "";
    const s = connect(socket, () => s.write(`${JSON.stringify(request)}\n`));
    s.setTimeout(5000, () => (s.destroy(), fail(new Error(`no answer to ${request.cmd}`))));
    s.on("error", fail);
    s.on("data", d => {
      text += d;
      if (!text.endsWith("\n")) return;
      s.destroy();
      const answer = JSON.parse(text);
      if (answer.ok) done(answer);
      else fail(new Error(`${request.cmd}: ${answer.error}`));
    });
  });
}

async function until(what, ms, condition) {
  const end = now() + ms;
  while (now() < end) {
    const value = await condition();
    if (value) return value;
    await pause(50);
  }
  throw new Error(`waited ${ms} ms for ${what}`);
}

async function desktop(size) {
  const name = "app-frame", log = openSync(join(OUT, `compositor-${size}.log`), "w");
  const env = { ...process.env, XDG_RUNTIME_DIR: runtime, ROUGE_COMPOSITOR_TEST_REFRESH: String(HZ), ...(IS_INPUT && { ROUGE_COMPOSITOR_TEST_INPUT: "1" }) };
  delete env.WAYLAND_DISPLAY;
  delete env.NOTIFY_SOCKET;
  const child = spawn(COMPOSITOR, ["--headless", "--size", size, "--scale", String(SCALE), "--socket", name, "--control", "--no-shell-folders", "--wallpaper", "none"],
    { env, stdio: ["ignore", log, log] });
  const socket = join(runtime, `${name}.control`);
  await until("the compositor's control socket", 20_000, () => existsSync(socket));
  const stop = async () => {
    const ended = new Promise(done => child.once("exit", done));
    child.kill("SIGTERM");
    await Promise.race([ended, pause(10_000).then(() => child.kill("SIGKILL"))]);
    closeSync(log);
  };
  return { name, socket, info: await ask(socket, { cmd: "info" }), ask: request => ask(socket, request), stop };
}

// ------------------------------------------------------------------ what the kernel says of the app

/** The card's time the process has used so far, ns; undefined where the driver does not tell. */
function cardNs(pid) {
  const clients = new Map();
  try {
    for (const fd of readdirSync(`/proc/${pid}/fdinfo`)) {
      let text;
      try {
        text = readFileSync(`/proc/${pid}/fdinfo/${fd}`, "utf8");
      } catch {
        continue; // Closed meanwhile.
      }
      const engines = [...text.matchAll(/^drm-engine-(?!capacity)[^:]+:\s+(\d+) ns/gm)];
      if (engines.length) clients.set(/^drm-client-id:\s+(\d+)/m.exec(text)?.[1] ?? fd, engines.reduce((sum, m) => sum + Number(m[1]), 0));
    }
  } catch {
    return undefined;
  }
  return clients.size ? [...clients.values()].reduce((a, b) => a + b, 0) : undefined;
}

/** The kind of processor a thread of the app was last on: its capacity, else its highest speed; undefined where
 * neither is told. */
function coreOf(pid, tid = pid) {
  try {
    const stat = readFileSync(`/proc/${pid}/task/${tid}/stat`, "utf8");
    const cpu = `/sys/devices/system/cpu/cpu${stat.slice(stat.lastIndexOf(")") + 2).split(" ")[36]}`;
    for (const [file, unit] of [["cpu_capacity", ""], ["cpufreq/cpuinfo_max_freq", " kHz"]]) {
      if (existsSync(`${cpu}/${file}`)) return `${Number(readFileSync(`${cpu}/${file}`, "utf8"))}${unit}`;
    }
  } catch {
    return undefined;
  }
  return undefined;
}

// ------------------------------------------------------------------ the input

/** The one window, in points, as the compositor has it. */
async function windowOf(d) {
  const { windows } = await d.ask({ cmd: "windows" });
  const w = windows.find(w => w.mapped);
  if (!w) throw new Error("the app has no window");
  return w;
}

/**
 * Input for as long as the app measures. Throws at anything the compositor refuses. A resize notes in
 * `sizes` what the window measures, and from when.
 */
async function drive(d, scene, stop, sizes) {
  const w = await windowOf(d);
  if (scene === "typing") {
    while (!stop.now) {
      await d.ask({ cmd: "test_key", code: 30 });
      await pause(33);
    }
  } else if (scene.startsWith("flick")) {
    // Over the list: the right part of the window, past the sidebar.
    await d.ask({ cmd: "test_motion", x: w.x + Math.round(w.width * 0.75), y: w.y + Math.round(w.height / 2) });
    while (!stop.now) {
      for (let i = 0; i < 8; i++) {
        await d.ask({ cmd: "test_axis", source: "finger", dy: 40 });
        await pause(8);
      }
      await d.ask({ cmd: "test_axis", source: "finger", stop_y: true });
      await pause(600);
    }
  } else if (scene === "resize") {
    // The bottom right corner, from just outside the window, dragged out and back.
    const frame = w.frame ?? w;
    let x, y, hit;
    for (const off of [2, 4, 1, 6, -1, -3]) {
      [x, y] = [frame.x + frame.width + off, frame.y + frame.height + off];
      hit = await d.ask({ cmd: "test_motion", x, y });
      if (hit.edges) break;
    }
    if (!hit.edges) throw new Error(`no grip at the window's corner: ${JSON.stringify({ x: w.x, y: w.y, width: w.width, height: w.height, frame: w.frame, pointer: hit })}`);
    await d.ask({ cmd: "test_button", x, y, state: "press" });
    let widest = w.width;
    for (let i = 0; !stop.now; i++) {
      const out = 1 - Math.abs((i % 120) - 60) / 60;
      await d.ask({ cmd: "test_motion", x: x + Math.round(w.width * 0.3 * out), y: y + Math.round(w.height * 0.3 * out) });
      const { width, height } = await windowOf(d);
      sizes.push({ ns: Number(process.hrtime.bigint()), width, height });
      widest = Math.max(widest, width);
      await pause(16);
    }
    await d.ask({ cmd: "test_button", x, y, state: "release" });
    if (widest <= w.width) throw new Error("the window did not grow");
  }
}

// ------------------------------------------------------------------ one run

async function run(d, size, scene, round, mode) {
  const [width, height] = size.split("x").map(v => Number(v) / SCALE);
  const [kind, patch] = scene.startsWith("patch") ? scene.split("-") : [scene];
  // A resize starts smaller than the screen, so that there is room to grow.
  const part = kind === "resize" ? 0.75 : 1;
  const base = join(OUT, `${size}-${scene}-${round}${mode && `-${mode}`}`);
  const fd = openSync(`${base}.trace`, "w");
  const child = spawn(process.execPath, [join(HERE, "kit-react.mjs"), "start", "--bundle", "app.mjs"], {
    cwd: HERE, stdio: ["ignore", fd, fd],
    env: {
      ...process.env, XDG_RUNTIME_DIR: runtime, WAYLAND_DISPLAY: d.name, KIT_NEW_INSTANCE: "1", KIT_TRACE: "1", RUNE_FRAME_LOG: `${base}.frames`,
      SCENE: kind, PATCH: patch ?? "", ...(mode && { KIT_FAST_CORE: mode }), W: String(Math.round(width * part)), H: String(Math.round(height * part)), INPUT: IS_INPUT ? "1" : "", MEASURE_MS: String(MEASURE_MS),
    },
  });
  const ended = new Promise(done => child.on("exit", (code, signal) => done(code ?? signal)));
  const timer = setTimeout(() => child.kill("SIGKILL"), TOO_LONG_MS);
  const said = what => readFileSync(`${base}.trace`, "utf8").includes(`APPFRAME {"what":"${what}"`);
  const sample = async () => ({ card: cardNs(child.pid), desktop: (await d.ask({ cmd: "frames" })).frames });
  const stop = { now: false }, cores = [], jsCores = [], sizes = [];
  let before, after, window, driving;
  try {
    await until("the app to begin", 30_000, () => said("begins") || child.exitCode !== null);
    window = await windowOf(d);
    before = await sample();
    const js = /kit fast core: javascript (\d+)/.exec(readFileSync(`${base}.trace`, "utf8"))?.[1];
    const watch = setInterval(() => {
      cores.push(coreOf(child.pid));
      if (js) jsCores.push(coreOf(child.pid, js));
    }, 100);
    driving = IS_INPUT ? drive(d, kind, stop, sizes) : Promise.resolve();
    driving.catch(() => {}); // Thrown again below, once the app has ended.
    await until("the app to end", MEASURE_MS + 20_000, () => said("ends") || child.exitCode !== null);
    clearInterval(watch);
    stop.now = true;
    after = await sample();
    await driving;
  } finally {
    stop.now = true;
    const code = await ended;
    clearTimeout(timer);
    closeSync(fd);
    if (code !== 0) console.log(`${size} ${scene}: the app ended with ${code}: ${readFileSync(`${base}.trace`, "utf8").trim().split("\n").slice(-5).join(" | ").slice(0, 600)}`);
  }
  const result = read(base, { before, after, window, cores, sizes });
  if (result && mode) {
    const said = [...readFileSync(`${base}.trace`, "utf8").matchAll(/^kit fast core: (\w+) \d+ (holds .*)$/gm)].map(m => `${m[1]} ${m[2]}`);
    if (said.length !== 2) throw new Error(`the module did not say what each thread holds: ${said.join("; ")}`);
    Object.assign(result, { said, jsCores: jsCores.filter(c => c !== undefined) });
  }
  // A scene that nothing moved measures nothing.
  // Where every frame is drawn whole (a card with its own memory) the renderer compares no frame with the
  // last, so it names no change.
  if (result && kind === "patch" && !result.changed && !result.isAllWhole) throw new Error("the patch changed nothing that is drawn");
  // A list of React's rows has no place to read: the rows it was asked for say that it moved.
  if (result && ((kind === "flick" && !result.report.scrolled) || (kind === "flick-react" && !result.asked) || (kind === "typing" && !result.report.typed))) throw new Error("the input did not arrive");
  return result;
}

/** What one run's files say: the time of each step of each frame, and the counts. */
function read(base, { before, after, window, cores, sizes }) {
  const lines = readFileSync(`${base}.trace`, "utf8").split("\n");
  const marks = {}, batches = [], asked = [];
  for (const line of lines) {
    if (line.startsWith("APPFRAME ")) {
      const mark = JSON.parse(line.slice(9));
      marks[mark.what] = mark;
    } else if (line.startsWith('{"event":"trace')) {
      const event = JSON.parse(line);
      // What makes the app change something by itself: other rows in view, or what was typed.
      if (event.event !== "trace-in") batches.push(event);
      else if (["range", "rows", "input"].includes(event.t)) asked.push(event.at);
    }
  }
  const { begins, ends } = marks;
  if (!begins || !ends) return undefined;
  const inside = batches.filter(b => b.at >= begins.at && b.at <= ends.at);
  // What a change took to the batch. The app's own change goes to the first batch after it. A batch that
  // answers an event is read from the last one before it: most events call for no batch.
  const react = inside.filter(b => b.event === "trace").map(b => b.handlerMs + b.renderMs + b.commitMs);
  let i = 0;
  for (const at of ends.changes) {
    while (i < inside.length && inside[i].at < at) i++;
    if (i === inside.length) break;
    react.push(inside[i++].at - at);
  }
  if (!ends.changes.length) {
    for (const batch of inside.filter(b => b.event === "trace-batch")) {
      const at = asked.findLast(at => at >= begins.at && at <= batch.at);
      if (at !== undefined) react.push(batch.at - at);
    }
  }
  // The renderer logs what the card draws, and no frame of its own processor renderer.
  if (!existsSync(`${base}.frames`)) throw new Error("no frame log: the window was drawn on the processor (with no card, run with RUNE_CPU_FIRST=off)");
  const frames = readFileSync(`${base}.frames`, "utf8").split("\n").flatMap(line => {
    try {
      const f = JSON.parse(line);
      return f.t >= begins.ns && f.t <= ends.ns ? [f] : [];
    } catch {
      return []; // The last one, cut.
    }
  });
  // Each frame's own window: a resize changes it.
  const pixels = f => {
    const { width, height } = sizes.findLast(size => size.ns <= f.t) ?? window;
    return width * height * SCALE * SCALE;
  };
  const damaged = f => (f.whole || !f.damage ? 100 : Math.min(100, (100 * f.damage.reduce((sum, [x0, y0, x1, y1]) => sum + (x1 - x0) * (y1 - y0), 0)) / pixels(f)));
  const later = frames.slice(FIRST);
  const ms = (key, of = later) => of.map(f => (f[key] ?? 0) / 1e6);
  const steps = of => ({
    "tree view": ms("view", of), "tree commit": ms("commit", of), "tree layout": ms("layout", of), "tree text": ms("text", of), "tree paint": ms("paint", of), "tree apply": ms("apply", of),
    upload: ms("upload", of), record: ms("encode", of), submit: ms("submit", of), present: ms("present", of), acquire: ms("acquire", of), frame: ms("total", of), "frame cpu": ms("cpu", of),
  });
  const times = {
    react, encode: inside.map(b => b.encodeMs), apply: inside.map(b => b.applyMs),
    ...steps(later),
  };
  const drawn = after.desktop.drawn - before.desktop.drawn;
  const js = key => ends.counted.js[key] - begins.counted.js[key], native = key => ends.counted.native[key] - begins.counted.native[key];
  const card = before.card === undefined || after.card === undefined || !frames.length ? undefined : (after.card - before.card) / 1e6 / frames.length;
  return {
    // Each frame's own work of the processor by step: the two waits for the card are left out.
    first: steps(frames.slice(0, FIRST)),
    work: later.map(f => ({ view: f.view, commit: f.commit, layout: f.layout, text: f.text, paint: f.paint, apply: f.apply, upload: f.upload, record: f.encode, submit: f.submit })),
    changed: frames.filter(f => f.change).length, isAllWhole: frames.length > 0 && frames.every(f => f.whole), asked: asked.filter(at => at >= begins.at && at <= ends.at).length, times, window: `${window.width}x${window.height}`, report: ends.report,
    frames: frames.length, seconds: (ends.ns - begins.ns) / 1e9,
    batches: js("commits"), ops: js("ops"), bytes: js("bytes"), views: native("views"), built: native("built"),
    nodes: frames.map(f => f.nodes), shaped: frames.map(f => f.shaped), instances: frames.map(f => f.instances),
    damage: frames.map(damaged), whole: frames.filter(f => f.whole || !f.damage).length, why: frames.map(f => f.whole).filter(Boolean),
    desktopPx: drawn && frames.length ? (after.desktop.damaged_px - before.desktop.damaged_px) / drawn / (sum(frames.map(pixels)) / frames.length) * 100 : undefined,
    card, cores: cores.filter(c => c !== undefined),
    hz: (frames.length - 1) / ((frames.at(-1)?.t - frames[0]?.t) / 1e9),
    drawnOn: /the window is drawn on: (?!pending)(.*)/.exec(lines.join("\n"))?.[1],
  };
}

// ------------------------------------------------------------------ the table

const sorted = list => [...list].sort((a, b) => a - b);
const at = (list, q) => sorted(list)[Math.min(list.length - 1, Math.floor(q * list.length))];
const round1 = (v, digits = 2) => (v === undefined || Number.isNaN(v) ? "not told" : v.toFixed(digits));
const sum = list => list.reduce((a, b) => a + b, 0);

function commonest(list) {
  const by = new Map();
  for (const v of list) by.set(v, (by.get(v) ?? 0) + 1);
  return [...by].sort((a, b) => b[1] - a[1]).map(([v, n]) => `${v} ${n}`).join(", ");
}

/** The rounds of one case, as lines. */
function table(size, scene, runs) {
  const lines = [`== ${size} ${scene}: window ${runs[0].window} points, ${sum(runs.map(r => r.frames))} frames in ${round1(sum(runs.map(r => r.seconds)), 1)} s, ${runs.length} rounds`];
  lines.push("   step             middle     95th     99th  largest      n   over 2   over 4");
  for (const step of Object.keys(runs[0].times)) {
    const all = runs.flatMap(r => r.times[step]);
    const cell = v => (all.length ? v.toFixed(2) : "-").padStart(8);
    const over = ms => String(all.filter(v => v > ms).length).padStart(8);
    lines.push(`   ${step.padEnd(14)}${cell(at(all, 0.5))} ${cell(at(all, 0.95))} ${cell(at(all, 0.99))} ${cell(at(all, 1))} ${String(all.length).padStart(6)} ${over(2)} ${over(4)}`);
  }
  const first = ["frame", "frame cpu", "tree layout", "tree text", "upload"].map(step => [step, runs.flatMap(r => r.first[step])]);
  lines.push(`   left out above, the first ${FIRST} frames of each round, their largest: ${first.map(([step, all]) => `${step} ${round1(at(all, 1))}`).join(", ")}`);
  const each = key => (sum(runs.map(r => r[key])) / Math.max(1, sum(runs.map(r => r.frames)))).toFixed(1);
  const middle = key => at(runs.flatMap(r => r[key]), 0.5);
  const cards = runs.map(r => r.card).filter(v => v !== undefined), desktop = runs.map(r => r.desktopPx).filter(v => v !== undefined);
  const why = runs.flatMap(r => r.why), damage = runs.flatMap(r => r.damage), cores = runs.flatMap(r => r.cores);
  // Which step makes the slow tail: the hundredth of the frames with the most work of the processor's own.
  const work = runs.flatMap(r => r.work), total = f => sum(Object.values(f)) / 1e6;
  const slow = [...work].sort((a, b) => total(b) - total(a)).slice(0, Math.max(1, Math.ceil(work.length / 100)));
  const mean = (list, key) => sum(list.map(f => f[key] ?? 0)) / list.length / 1e6;
  const steps = Object.keys(work[0]).map(k => [k, mean(slow, k), mean(work, k)]).sort((a, b) => b[1] - b[2] - (a[1] - a[2])).slice(0, 3);
  lines.push(`   the slowest hundredth (${slow.length} frames), where it is above an average frame: ${steps.map(([k, s, all]) => `${k} ${s.toFixed(2)} (${all.toFixed(2)})`).join(", ")}`);
  lines.push(
    `   a frame: ${each("batches")} batches, ${each("ops")} ops, ${each("bytes")} bytes, ${each("views")} views run, ${each("built")} elements built`,
    `   in the window (middle): ${middle("nodes")} nodes, ${middle("shaped")} texts shaped, ${middle("instances")} shapes handed to the card; nodes laid out again: not told`,
    `   drawn again: ${round1(at(damage, 0.5), 0)} % of the window (95th: ${round1(at(damage, 0.95), 0)} %), whole in ${sum(runs.map(r => r.whole))} frames${why.length ? ` (${commonest(why)})` : ""}`,
    `   the desktop was told of: ${desktop.length ? round1(sum(desktop) / desktop.length, 0) : "not told"} % of the window a frame`,
    `   card: ${cards.length ? round1(sum(cards) / cards.length) : "not told"} ms a frame; the drawing thread's core, by capacity: ${cores.length ? commonest(cores) : "not told"}`,
    `   drawn on: ${runs[0].drawnOn ?? "?"}; the input arrived: ${JSON.stringify(runs.at(-1).report)}`,
  );
  return lines;
}

/** The three side by side: a line a mode, with what each figure stands on. */
function threeTable(cases) {
  const lines = ["", `== the fast core, by turns, screen at ${HZ} Hz; ms; a 99th of under ${ENOUGH} is not given`];
  lines.push("   react: change to batch (JavaScript thread). work: a frame's processor steps, the card's waits left out. frame: all of it.");
  const cell = (list, q, min) => (list.length >= min && list.length ? at(list, q).toFixed(2) : "-").padStart(7);
  const figures = list => `${String(list.length).padStart(5)}${cell(list, 0.5, 1)}${cell(list, 0.99, ENOUGH)}`;
  lines.push(`   ${"case".padEnd(24)}${"mode".padEnd(9)}${"react: n middle 99th".padEnd(21)}${"work: n middle 99th".padEnd(21)}frame: n middle 99th`);
  for (const [key, runs] of cases) {
    const work = runs.flatMap(r => r.work).map(f => sum(Object.values(f)) / 1e6);
    const [name, mode] = key.split("/");
    lines.push(`   ${name.padEnd(24)}${mode.padEnd(9)}${figures(runs.flatMap(r => r.times.react)).padEnd(21)}${figures(work).padEnd(21)}${figures(runs.flatMap(r => r.times.frame))}`);
  }
  lines.push("", "== the kind of core (capacity or highest speed) each thread was last on, looked at every 100 ms, and what the kernel held");
  for (const [key, runs] of cases) {
    const cores = list => (list.length ? commonest(list).replace(/([^,]+) (\d+)(?=,|$)/g, "$1 ($2 looks)") : "not told");
    lines.push(`   ${key.padEnd(33)} drawing: ${cores(runs.flatMap(r => r.cores))}; javascript: ${cores(runs.flatMap(r => r.jsCores))}`);
    lines.push(`   ${"".padEnd(33)} ${commonest(runs.flatMap(r => r.said)).replace(/ (\d+)(?=,|$)/g, " in $1 runs")}; frames a second in the runs: ${runs.map(r => r.hz.toFixed(0)).join(" ")}`);
  }
  return lines;
}

const cases = new Map(), text = [];
const say = lines => (text.push(...lines), console.log(lines.join("\n")));
let failed = 0;
// By turns, so that what changes on the machine meanwhile falls on every case.
for (let round = 1; round <= ROUNDS; round++) {
  for (const size of SIZES) {
    const d = await desktop(size);
    const hz = d.info.output.refresh_mhz / 1000;
    // A compositor older than ROUGE_COMPOSITOR_TEST_REFRESH stays at 60.
    if (hz !== HZ) throw new Error(`the headless screen is at ${hz} Hz, not ${HZ}`);
    if (round === 1) say([`${size}: the compositor: ${d.info.backend}; its screen says ${hz} Hz`]);
    for (const scene of SCENES) {
      // The second of two rounds goes backwards, so that a machine that warms up favors none.
      for (const mode of round % 2 ? MODES : [...MODES].reverse()) {
        const result = await run(d, size, scene, round, mode).catch(error => void console.log(`${size} ${scene} ${mode}: ${error.message}`));
        const key = `${size} ${scene}${mode && `/${mode}`}`;
        if (result && result.frames) (cases.get(key) ?? cases.set(key, []).get(key)).push(result);
        else failed++;
      }
    }
    await d.stop();
  }
}
// Kept in the order of the first round, mode by mode.
const ordered = new Map([...cases].sort(([a], [b]) => a.split("/")[0].localeCompare(b.split("/")[0]) || MODES.indexOf(a.split("/")[1]) - MODES.indexOf(b.split("/")[1])));
if (MODES.length > 1) say(threeTable(ordered));
else for (const [key, runs] of cases) say(table(...key.split(" "), runs));
say([failed ? `FAIL: ${failed} runs gave nothing` : `PASS: 0 runs failed, ${cases.size} cases`]);
writeFileSync(join(OUT, "app-frame.txt"), `${text.join("\n")}\n`);
process.exitCode = failed ? 1 : 0;
