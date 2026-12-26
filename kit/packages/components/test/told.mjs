// Whether a window drawn by the card tells the desktop enough, and no more than it needs (T1568).
//
// The same steps run twice under our compositor, side by side: told in part, and with every frame told
// whole (RUNE_WHOLE_FRAMES=1). The card here is a software one (lavapipe), whose frames go in shared
// memory, of which the compositor copies the told part and no other: a part told too little keeps its
// old pixels. So the screen at rest after each step must be, to the byte, the one told whole.
//
// - `told.STEP`: the screen changed and is the one told whole; a typed step told at most TYPING of the
//   window, a step scrolled by the wheel at most FLICK.
// - `told.control`: the run told whole tells the whole window on those same steps, so that the share
//   is shown to measure something. A share is of the window as the compositor has it, its title bar
//   included, which the app's surface does not cover: the whole surface reads a little under 100 %.
//
// The compositor's binary: KIT_COMPOSITOR, or target/compositor/rouge-compositor (without one, as
// painter.py says). The times printed are not judged.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, openSync, readFileSync, writeFileSync } from "node:fs";
import { connect } from "node:net";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const KIT = resolve(HERE, "../../..");
const COMPOSITOR = process.env.KIT_COMPOSITOR || join(KIT, "target/compositor/rouge-compositor");
const RESULTS = join(KIT, "tests/results/told");
const SCALE = 2;
const TYPING = 5, FLICK = 40, WHOLE = 90; // Percent of the window, a frame.
// How long nothing is drawn before a step counts as done: longer than the scroll bar's hold after the
// wheel (550 ms, design/theme.css), the longest silence with something still to come.
const QUIET_MS = 900;
const pause = ms => new Promise(done => setTimeout(done, ms));

/** One request of the compositor. A picture's bytes follow its answer's line. */
function ask(socket, request) {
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

/** A compositor and the app of its own, the steps, and what was seen after each. */
async function run(name, extra) {
  const started = Date.now();
  const runtime = mkdtempSync(join(tmpdir(), `told-${name}-`));
  const socket = join(runtime, "told.control"), stepFile = join(runtime, "step.json"), trace = join(runtime, "app.trace");
  // A caret that does not blink: the two pictures of a step would otherwise differ by its phase.
  mkdirSync(join(runtime, "config"));
  writeFileSync(join(runtime, "config/kdeglobals"), "[KDE]\nCursorBlinkRate=0\n");
  const env = {
    ...process.env, XDG_RUNTIME_DIR: runtime, ROUGE_COMPOSITOR_TEST_INPUT: "1", XDG_CURRENT_DESKTOP: "KDE",
    XDG_CONFIG_HOME: join(runtime, "config"), XDG_DATA_HOME: join(runtime, "data"), XDG_STATE_HOME: join(runtime, "state"),
  };
  delete env.DBUS_SESSION_BUS_ADDRESS;
  delete env.WAYLAND_DISPLAY;
  delete env.NOTIFY_SOCKET;
  const log = openSync(join(runtime, "compositor.log"), "w");
  const compositor = spawn(COMPOSITOR, ["--headless", "--size", "1200x800", "--scale", `${SCALE}`, "--renderer", "pixman", "--socket", "told", "--control", "--no-shell-folders", "--wallpaper", "none"],
    { env, stdio: ["ignore", log, log] });
  let app;
  const seen = [];
  try {
    await until("the compositor's control socket", 20_000, () => existsSync(socket));
    let n = 0;
    let shown = {};
    /** The app shows what `change` adds to what it showed. */
    const show = async change => {
      shown = { ...shown, ...change };
      n++;
      writeFileSync(stepFile, JSON.stringify({ n, ...shown }));
      await until(`step ${n} of the app`, 15_000, () => readFileSync(trace, "utf8").includes(`TOLD ${n}\n`));
    };
    writeFileSync(stepFile, JSON.stringify({ n }));
    const out = openSync(trace, "w");
    app = spawn(process.execPath, [join(KIT, "packages/cli/node/cli.mjs"), "start", "--bundle", "dist/told.mjs"], {
      cwd: join(HERE, "app"), stdio: ["ignore", out, out],
      env: { ...env, ...extra, WAYLAND_DISPLAY: "told", KIT_NEW_INSTANCE: "1", STEP_FILE: stepFile, RUNE_CPU_FIRST: "off" },
    });

    let window;
    const at = (fx, fy) => ask(socket, { cmd: "test_motion", x: window.x + Math.round(window.width * fx), y: window.y + Math.round(window.height * fy) });
    // A list is scrolled by a wheel's notches: a finger's glide does not end at the same place in every
    // run. The events carry their times, so that both runs' notches are the same distance apart.
    let clock = 1_000_000;
    const wheel = async () => {
      for (let i = 0; i < 3; i++) await ask(socket, { cmd: "test_axis", source: "wheel", dy: 15, v120_y: 120, time_us: (clock += 16_000) });
    };
    const frames = async () => (await ask(socket, { cmd: "frames" })).frames;
    const quiet = async () => {
      let drawn = -1, since = Date.now();
      const end = since + 20_000;
      while (Date.now() - since < QUIET_MS) {
        if (Date.now() > end) throw new Error("the screen never came to rest");
        const now = (await frames()).drawn;
        if (now !== drawn) drawn = now, since = Date.now();
        await pause(50);
      }
    };
    const picture = async () => (await ask(socket, { cmd: "picture" })).png;

    // [name, the step, what bounds its told part, what is done before it and not counted]
    const STEPS = [
      ["a block appears", () => show({ patch: 0 })],
      ["it changes color", () => show({ isPatchDark: true })],
      ["it moves", () => show({ patch: 1 })],
      ["a second color change", () => show({ isPatchDark: false })],
      ["the block goes", () => show({ patch: undefined })],
      ["typed text", () => show({ text: "a" }), "typing"],
      ["more typed text", () => show({ text: "a longer line" }), "typing"],
      ["text taken away", () => show({ text: "a long" }), "typing"],
      ["the pointer over a button", () => at(0.45, 0.17)],
      ["the pointer gone from it", () => at(0.9, 0.95)],
      ["a shadow grows", () => show({ isRaised: true })],
      ["the shadow goes", () => show({ isRaised: false })],
      ["a picture replaced", () => show({ picture: 1 })],
      ["replaced again", () => show({ picture: 2 })],
      ["a sidebar closes", () => show({ isSideClosed: true })],
      ["the sidebar opens", () => show({ isSideClosed: false })],
      // The pointer goes to the list first: its own frame would thin the scroll's share.
      ["a list scrolled", wheel, "flick", () => at(0.75, 0.8)],
      ["scrolled on", wheel, "flick"],
      ["typed text over a scrolled list", () => show({ text: "a longer line again" }), "typing"],
      ["the pointer over a row of it", () => at(0.5, 0.9)],
      ["the pointer gone from the row", () => at(0.9, 0.05)],
      ["a panel over the window", () => show({ isOver: true })],
      ["the panel closed", () => show({ isOver: false })],
      ["light to dark", () => show({ isDark: true })],
      ["dark to light", () => show({ isDark: false })],
      ["a scale of 1.5", () => ask(socket, { cmd: "set_scale", scale: 1.5 })],
      ["a scale of 2", () => ask(socket, { cmd: "set_scale", scale: SCALE })],
      ["the window hidden", () => show({ isHidden: true })],
      ["the window shown again", () => show({ isHidden: false })],
    ];

    await show({});
    window = (await ask(socket, { cmd: "windows" })).windows.find(w => w.mapped);
    const area = window.width * window.height * SCALE * SCALE;
    await quiet();
    let before = await picture();
    for (const [what, step, bound, ready] of STEPS) {
      if (ready) {
        await ready();
        await quiet();
        before = await picture();
      }
      const counted = await frames();
      await step();
      await quiet();
      const now = await frames();
      const after = await picture();
      const drawn = now.drawn - counted.drawn;
      seen.push({ what, bound, picture: after, isChanged: !after.equals(before), told: drawn ? (100 * (now.damaged_px - counted.damaged_px)) / drawn / area : 0, drawn });
      before = after;
    }
    return { seen, all: STEPS.length, seconds: (Date.now() - started) / 1000 };
  } catch (error) {
    const said = existsSync(trace) ? readFileSync(trace, "utf8").trim().split("\n").slice(-8).join("\n") : "";
    throw new Error(`the run ${name}, after ${seen.length} steps: ${error.message}\n${said}`);
  } finally {
    app?.kill("SIGTERM");
    compositor.kill("SIGTERM");
  }
}

let failed = 0;
const check = (name, isPassed, what) => {
  console.log(`${isPassed ? "PASS" : "FAIL"} ${name}: ${what}`);
  if (!isPassed) failed++;
};

if (!existsSync(COMPOSITOR)) {
  // The workflow leaves `required` beside it where it always builds it (T437).
  if (existsSync(join(KIT, "target/compositor/required"))) check("told.compositor", false, `no compositor at ${COMPOSITOR}, and this run must have one`);
  else console.log(`UNJUDGED told: SKIPPED, no compositor at ${COMPOSITOR} (KIT_COMPOSITOR)`);
  process.exit(failed);
}

const [whole, part] = await Promise.all([run("whole", { RUNE_WHOLE_FRAMES: "1" }), run("part", {})]);
const percent = value => `${value.toFixed(1)} %`;
part.seen.forEach((step, i) => {
  const name = `told.${step.what.replace(/[^a-z0-9]+/gi, "-")}`;
  const reference = whole.seen[i];
  const isSame = step.picture.equals(reference.picture);
  const limit = { typing: TYPING, flick: FLICK }[step.bound];
  // A step without a frame would pass any bound.
  const isWithin = limit === undefined || (step.drawn > 0 && step.told <= limit);
  check(name, isSame && step.isChanged && isWithin,
    `the screen ${isSame ? "as" : "NOT as"} told whole, ${step.isChanged ? "changed" : "DID NOT CHANGE"}; told ${percent(step.told)} of the window a frame${limit === undefined ? "" : ` (at most ${limit} %)`}`);
  if (!isSame) {
    mkdirSync(RESULTS, { recursive: true });
    writeFileSync(join(RESULTS, `${name}-part.png`), step.picture);
    writeFileSync(join(RESULTS, `${name}-whole.png`), reference.picture);
  }
});
const bounded = whole.seen.filter(step => step.bound);
check("told.control", bounded.length === 6 && bounded.every(step => step.drawn > 0 && step.told >= WHOLE),
  `told whole, the typed and scrolled steps tell ${bounded.map(step => percent(step.told)).join(", ")} of the window (at least ${WHOLE} %)`);
console.log(`told: ${part.seen.length} of ${part.all} steps; the run told in part took ${part.seconds.toFixed(0)} s, the one told whole ${whole.seconds.toFixed(0)} s`);
process.exitCode = failed;
