// Drive the running app with real input in the headless compositor, and take screenshots.
// Controls are found by stable id in the app's accessibility tree; their bounds become a real
// pointer click through a persistent virtual pointer (native/vpointer). Text is typed with wtype
// (virtual keyboard).
//
//   node tools/drive.mjs click counter-inc  |  scroll fruit-list 600  |  type "hello"
//   node tools/drive.mjs key Return  |  shot name  |  wait ms
//   node tools/drive.mjs act <id> <action> [value]   (accessibility action, no pointer)
//   node tools/drive.mjs script steps.txt            (one command per line)
//
// Every wait has a timeout: a stuck step exits with a message (exit code 2) instead of hanging.
import { execFileSync } from "node:child_process";
import { closeSync, constants, openSync, readFileSync, writeSync } from "node:fs";

const WIN_X = 40, WIN_Y = 40; // window position set in dev/sway.conf
const out = process.env.SHOT_DIR ?? "results";
const STEP_TIMEOUT_MS = Number(process.env.STEP_TIMEOUT_MS ?? 30000);
const T = { timeout: 15000, encoding: "utf8" }; // every child process gets a timeout
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function agent(...args) {
  return JSON.parse(execFileSync("node", [new URL("./agent.mjs", import.meta.url).pathname, ...args], T));
}
function find(node, id) {
  if (!node || typeof node !== "object") return null;
  if (node.id === id) return node;
  for (const c of node.children ?? []) {
    const f = find(c, id);
    if (f) return f;
  }
  return null;
}
/** Wait (at most 5 s) until a control exists and has been laid out; commits are asynchronous. */
async function laidOut(id) {
  for (let i = 0; i < 50; i++) {
    const n = find(agent("tree"), id);
    if (n?.bounds && n.bounds[2] > 0 && n.bounds[3] > 0) return n;
    await sleep(100);
  }
  throw new Error(`no laid-out control with id "${id}" after 5 s`);
}
/** One command to the virtual pointer. O_NONBLOCK makes the open fail at once (ENXIO) when the
 *  helper is not running, instead of blocking forever waiting for a reader of the fifo. */
function pointer(line) {
  let fd;
  try {
    fd = openSync("/tmp/vpointer.fifo", constants.O_WRONLY | constants.O_NONBLOCK);
  } catch (e) {
    throw new Error(`virtual pointer not running (${e.code}); see /tmp/vpointer.log`);
  }
  try {
    writeSync(fd, line + "\n");
  } finally {
    closeSync(fd);
  }
}
const centre = ([x, y, w, h]) => [Math.round(WIN_X + x + w / 2), Math.round(WIN_Y + y + h / 2)];

async function run(cmd, args) {
  switch (cmd) {
    case "click": {
      const [sx, sy] = centre((await laidOut(args[0])).bounds);
      pointer(`move ${sx} ${sy}`);
      await sleep(60);
      pointer("click");
      break;
    }
    case "scroll": {
      // scroll <id> <dy>: wheel over the centre of a control (positive dy scrolls down).
      const [sx, sy] = centre((await laidOut(args[0])).bounds);
      pointer(`move ${sx} ${sy}`);
      await sleep(60);
      for (let i = 0; i < 10; i++) {
        pointer(`scroll ${Number(args[1]) / 10}`);
        await sleep(30);
      }
      break;
    }
    case "type":
      // The leading pause lets the client bind the virtual keyboard wtype creates.
      execFileSync("wtype", ["-s", "800", args.join(" ")], T);
      break;
    case "key":
      execFileSync("wtype", ["-s", "800", "-k", args[0]], T);
      break;
    case "act":
      console.log(JSON.stringify(agent("act", ...args)));
      break;
    case "tree":
      console.log(JSON.stringify(agent("tree"), null, 1));
      break;
    case "shot":
      await sleep(Number(process.env.SHOT_DELAY_MS ?? 800));
      execFileSync("grim", ["-g", "40,40 460x620", `${out}/${args[0]}.png`], T);
      console.log(`shot ${out}/${args[0]}.png`);
      break;
    case "wait":
      await sleep(Number(args[0]));
      break;
    default:
      throw new Error(`unknown command ${cmd}`);
  }
  await sleep(Number(process.env.STEP_MS ?? 150));
}

// Watchdog: no single step may take longer than STEP_TIMEOUT_MS.
let watchdog;
function arm(what) {
  clearTimeout(watchdog);
  watchdog = setTimeout(() => {
    console.error(`drive: step "${what}" did not finish within ${STEP_TIMEOUT_MS} ms`);
    process.exit(2);
  }, STEP_TIMEOUT_MS);
}

const [cmd, ...args] = process.argv.slice(2);
if (cmd === "script") {
  for (const line of readFileSync(args[0], "utf8").split("\n")) {
    const t = line.trim();
    if (!t || t.startsWith("#")) continue;
    const m = t.match(/^(\S+)\s*(.*)$/);
    const rest = m[1] === "type" ? [t.slice(5)] : m[2].split(/\s+/).filter(Boolean);
    console.log(`> ${t}`);
    arm(t);
    await run(m[1], rest);
  }
} else {
  arm(`${cmd} ${args.join(" ")}`);
  await run(cmd, args);
}
clearTimeout(watchdog);
