// Whether a window tells the desktop enough (T1568): after each step the screen's picture, made from
// what the app told, must be, to the byte, the picture after a frame told whole. The renderer hands the
// software card's frames over in shared memory, of which the compositor copies the told part and no other,
// so a part told too little keeps its old pixels.
//
//   node told_check.mjs OUT
//
// Runs where told_check.sh put it. The renderer must be built with the trial's switches: RUNE_TRIAL_WHOLE
// names a file while which exists a frame is told whole.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync, writeSync } from "node:fs";
import { connect } from "node:net";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const OUT = resolve(process.argv[2] ?? "told");
const COMPOSITOR = process.env.KIT_COMPOSITOR || "rouge-compositor";
const pause = ms => new Promise(done => setTimeout(done, ms));

mkdirSync(OUT, { recursive: true });
const runtime = mkdtempSync(join(process.env.XDG_RUNTIME_DIR ?? OUT, "told-"));
const socket = join(runtime, "told.control"), STEP = join(OUT, "step.json"), WHOLE = join(OUT, "whole");
rmSync(WHOLE, { force: true });

/** One request of the compositor. A picture's bytes follow its answer's line. */
function ask(request) {
  return new Promise((done, fail) => {
    let data = Buffer.alloc(0);
    const s = connect(socket, () => s.write(`${JSON.stringify(request)}\n`));
    s.setTimeout(20_000, () => (s.destroy(), fail(new Error(`no answer to ${request.cmd}`))));
    s.on("error", fail);
    s.on("data", d => {
      data = Buffer.concat([data, d]);
      const end = data.indexOf("\n");
      if (end < 0) return;
      const answer = JSON.parse(data.subarray(0, end));
      if (data.length - end - 1 < (answer.bytes ?? 0)) return;
      s.destroy();
      if (answer.ok) done({ ...answer, png: data.subarray(end + 1) });
      else fail(new Error(`${request.cmd}: ${answer.error}`));
    });
  });
}

async function until(what, ms, condition) {
  const end = Date.now() + ms;
  while (Date.now() < end) {
    if (condition()) return;
    await pause(30);
  }
  throw new Error(`waited ${ms} ms for ${what}`);
}

// A caret that does not blink: the two pictures of a step would otherwise differ by its phase.
mkdirSync(join(runtime, "config"));
writeFileSync(join(runtime, "config", "kdeglobals"), "[KDE]\nCursorBlinkRate=0\n");
const env = { ...process.env, XDG_RUNTIME_DIR: runtime, ROUGE_COMPOSITOR_TEST_INPUT: "1", XDG_CONFIG_HOME: join(runtime, "config"), XDG_CURRENT_DESKTOP: "KDE" };
delete env.DBUS_SESSION_BUS_ADDRESS;
delete env.WAYLAND_DISPLAY;
delete env.NOTIFY_SOCKET;
const log = openSync(join(OUT, "compositor.log"), "w");
const compositor = spawn(COMPOSITOR, ["--headless", "--size", "1200x800", "--scale", "2", "--socket", "told", "--control", "--no-shell-folders", "--wallpaper", "none"],
  { env, stdio: ["ignore", log, log] });
await until("the compositor's control socket", 20_000, () => existsSync(socket));

let n = 0;
let shown = {};
const trace = join(OUT, "app.trace");
/** The app shows what `change` adds to what it showed. */
async function show(change) {
  shown = { ...shown, ...change };
  n++;
  writeFileSync(STEP, JSON.stringify({ n, ...shown }));
  await until(`step ${n}`, 15_000, () => readFileSync(trace, "utf8").includes(`TOLD ${n}\n`));
}

writeFileSync(STEP, JSON.stringify({ n }));
const out = openSync(trace, "w");
const app = spawn(process.execPath, [join(HERE, "kit-react.mjs"), "start", "--bundle", "app.mjs"], {
  cwd: HERE, stdio: ["ignore", out, out],
  env: { ...env, WAYLAND_DISPLAY: "told", KIT_NEW_INSTANCE: "1", STEP_FILE: STEP, RUNE_TRIAL_WHOLE: WHOLE },
});

let window;
const at = async (fx, fy) => ask({ cmd: "test_motion", x: window.x + Math.round(window.width * fx), y: window.y + Math.round(window.height * fy) });
async function flick() {
  await at(0.75, 0.8);
  for (let i = 0; i < 6; i++) await ask({ cmd: "test_axis", source: "finger", dy: 17 });
  await ask({ cmd: "test_axis", source: "finger", stop_y: true });
}

const frames = async () => (await ask({ cmd: "frames" })).frames;
/** Waits until the desktop has drawn nothing for a while: every glide, transition and scroll bar is done. */
async function quiet() {
  let drawn = -1, since = Date.now();
  const end = since + 30_000;
  while (Date.now() - since < 1500) {
    if (Date.now() > end) throw new Error("the screen never came to rest");
    const now = (await frames()).drawn;
    if (now !== drawn) drawn = now, since = Date.now();
    await pause(100);
  }
}

const STEPS = [
  ["a block appears", () => show({ patch: 0 })],
  ["it changes colour", () => show({ isPatchDark: true })],
  ["it moves", () => show({ patch: 1 })],
  ["a second colour change", () => show({ isPatchDark: false })],
  ["the block goes", () => show({ patch: undefined })],
  ["typed text", () => show({ text: "a" })],
  ["more typed text", () => show({ text: "a longer line" })],
  ["text taken away", () => show({ text: "a long" })],
  ["the pointer over a button", () => at(0.45, 0.17)],
  ["the pointer gone from it", () => at(0.9, 0.95)],
  ["a shadow grows", () => show({ isRaised: true })],
  ["the shadow goes", () => show({ isRaised: false })],
  ["a picture replaced", () => show({ picture: 1 })],
  ["replaced again", () => show({ picture: 2 })],
  ["a sidebar closes", () => show({ isSideClosed: true })],
  ["the sidebar opens", () => show({ isSideClosed: false })],
  ...(process.env.TOLD_NO_LIST ? [] : [
    ["a list flicked", flick],
    ["flicked again", flick],
    ["typed text over a scrolled list", () => show({ text: "a longer line again" })],
    ["the pointer over a row of it", () => at(0.5, 0.9)],
    ["the pointer gone from the row", () => at(0.9, 0.05)],
  ]),
  ["a panel over the window", () => show({ isOver: true })],
  ["the panel closed", () => show({ isOver: false })],
  ["light to dark", () => show({ isDark: true })],
  ["dark to light", () => show({ isDark: false })],
  ["a scale of 1.5", () => ask({ cmd: "set_scale", scale: 1.5 })],
  ["a scale of 2", () => ask({ cmd: "set_scale", scale: 2 })],
];

let failed = 0, ran = 0, partly = 0;
try {
  await show({});
  window = (await ask({ cmd: "windows" })).windows.find(w => w.mapped);
  await quiet();
  let before = (await ask({ cmd: "picture" })).png;
  for (const [what, step] of STEPS) {
    // Into the app's own file, so that what it says can be told apart by step.
    writeSync(out, `STEP ${what}\n`);
    const counted = await frames();
    await step();
    await quiet();
    const now = await frames();
    const told = now.drawn > counted.drawn ? (100 * (now.damaged_px - counted.damaged_px)) / (now.drawn - counted.drawn) / (1200 * 800) : 0;
    const a = (await ask({ cmd: "picture" })).png;
    // The same content again, told whole: a change of a name, which draws nothing.
    writeFileSync(WHOLE, "");
    await show({ unseen: n });
    await quiet();
    // With no frame of the desktop's the two pictures would be one, whatever the app had told.
    if ((await frames()).drawn === now.drawn) throw new Error("the whole frame was not drawn");
    const b = (await ask({ cmd: "picture" })).png;
    rmSync(WHOLE);
    const isSame = a.equals(b);
    const isChanged = !b.equals(before);
    console.log(`${isSame && isChanged ? "ok  " : "FAIL"} ${what}: ${isSame ? "as told whole" : "NOT as told whole"}; the screen ${isChanged ? "changed" : "DID NOT CHANGE"}; ${told.toFixed(0)} % of the screen drawn a frame`);
    if (!isSame) writeFileSync(join(OUT, `${ran}-told.png`), a), writeFileSync(join(OUT, `${ran}-whole.png`), b);
    if (!isSame || !isChanged) failed++;
    if (told < 60) partly++;
    before = b;
    ran++;
  }
} catch (error) {
  console.log(`FAIL after ${ran} steps: ${error.message}`);
  console.log(readFileSync(trace, "utf8").trim().split("\n").slice(-8).join("\n"));
  failed++;
}
app.kill("SIGTERM");
compositor.kill("SIGTERM");
console.log(`${failed || ran < STEPS.length ? "FAIL" : "PASS"}: ${ran} of ${STEPS.length} steps, ${failed} failed, ${partly} told in part`);
process.exitCode = failed || ran < STEPS.length ? 1 : 0;
