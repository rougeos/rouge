// The "Current desktop" entry (T3125), used as a person uses it: every app is opened from the dock and
// closed, windows are brought forward, minimized and dragged, the launcher, the Control Center and a menu
// open and close, and a note is typed in. On the renderer's off-screen host, with a picture of each step.
// Needs the native module.
//
//   node kit/apps/prototypes/test/currentDesktop.check.mjs [FOLDER-FOR-PICTURES]
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { bundleCanvas, call, findNode, waitFor } from "../../../packages/canvas/node/snapshot.mjs";

const kit = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const work = mkdtempSync(join(tmpdir(), "current-desktop-"));
const out = resolve(process.argv[2] ?? join(work, "pictures"));
mkdirSync(out, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const bundle = join(work, "canvas.mjs");
await bundleCanvas([join(kit, "apps/prototypes/current-desktop")], bundle);
const sock = join(work, "i.sock");
const env = {
  ...process.env, KIT_INSPECT: sock, KIT_TITLE: "Current desktop", KIT_CANVAS_MODE: "snapshot", KIT_CANVAS_ONLY: "",
  KIT_CANVAS_ONE_PER_FILE: "", KIT_CANVAS_NOW: "", KIT_CANVAS_HELD: "1",
};
delete env.RUNE_CPU_FIRST;
delete env.WAYLAND_DISPLAY;
delete env.DISPLAY;
const app = spawn(process.execPath, [join(kit, "packages/cli/node/cli.mjs"), "start", "--bundle", bundle, "--size", "1940x1100", "--", "--realtime", "--scale", "1"], { env, stdio: ["ignore", "ignore", "pipe"] });
let log = "";
app.stderr.on("data", (d) => { log += d; });

const tree = () => call(sock, { op: "tree" });
const node = async (id) => findNode(await tree(), id);
const settle = async () => {
  await sleep(250);
  await call(sock, { op: "idle", timeout: 3 }, 8000).catch(() => {});
  await sleep(400);
};
const click = async (id) => { await call(sock, { op: "input", type: "click", id }); await settle(); };
let pictures = 0;
const picture = (name) => call(sock, { op: "snapshot", path: join(out, `${String(++pictures).padStart(2, "0")}-${name}.png`), id: "canvas-frame" });

/** Every node under `n`, itself first. */
const all = (n) => (n ? [n, ...(n.children ?? []).flatMap(all)] : []);
const within = async (id, pred) => all(await node(id)).find(pred);
const endingIn = (id, end) => within(id, (n) => n.id?.endsWith(end));
const saying = (n, text) => all(n).some((c) => [c.label, c.text, c.value].includes(text));

let failed = 0;
const check = async (what, run) => {
  try {
    if (!(await run())) throw new Error("not so");
    console.log(`PASS ${what}`);
  } catch (e) {
    failed++;
    console.log(`FAIL ${what}: ${e.message}`);
  }
};
const isShown = async (id) => {
  const n = await node(id);
  return !!n && n.bounds?.[2] > 0 && n.bounds?.[3] > 0;
};
const isFront = async (id) => (await isShown(`window-${id}`)) && !(await node(`window-${id}-cover`));

try {
  for (let i = 0; i < 600 && !existsSync(sock) && app.exitCode === null; i++) await sleep(50);
  await waitFor(sock, (x) => x.loaded, 60000, "the entries");
  await call(sock, { op: "appearance", dark: true });
  await call(sock, { op: "act", id: "snap-start" });
  await waitFor(sock, (x) => x.ready || x.error, 30000, "the entry");
  await settle();
  await sleep(1500);
  await picture("rest");
  writeFileSync(join(out, "tree-rest.json"), JSON.stringify(await node("canvas-frame"), null, 1));

  await check("rest.notes-in-front", async () => (await isFront("notes")) && (await isShown("window-files")));
  await check("focus.files", async () => { await click("window-files-cover"); return isFront("files"); });
  await check("focus.notes", async () => { await click("dock-notes"); return isFront("notes"); });

  for (const id of ["files", "notes"]) {
    await check(`close.${id}`, async () => {
      await click(`dock-${id}`);
      await click((await endingIn(`window-${id}`, "-close")).id);
      return !(await node(`window-${id}`));
    });
  }
  await picture("empty");
  // Terminal is on the desktop only with a module that has the terminal's engine.
  const hasTerminal = !!(await node("dock-terminal"));
  console.log(`terminal's engine: ${hasTerminal ? "yes" : "no, Terminal is left out"}`);
  for (const id of ["files", "software", "notes", ...(hasTerminal ? ["terminal"] : []), "preview", "taskManager"]) {
    await check(`open.${id}`, async () => {
      await click(`dock-${id}`);
      await sleep(800);
      await picture(`app-${id}`);
      return isFront(id);
    });
    writeFileSync(join(out, `tree-${id}.json`), JSON.stringify(await node(`window-${id}`), null, 1));
    await check(`close.${id}.again`, async () => {
      await click((await endingIn(`window-${id}`, "-close")).id);
      return !(await node(`window-${id}`));
    });
  }

  await check("open.again", async () => { await click("dock-files"); await click("dock-notes"); return isFront("notes"); });
  await check("minimize", async () => {
    await click((await endingIn("window-notes", "-minimize")).id);
    await picture("minimized");
    return !(await isShown("window-notes")) && (await isFront("files"));
  });
  await check("restore", async () => { await click("dock-window-3"); return isFront("notes"); });

  await check("type.notes", async () => {
    await click("dock-notes");
    const field = await within("window-notes", (n) => saying(n, n.value) && n.value?.startsWith("Saturday by the sea"));
    await click(field.id);
    for (const key of "typed") await call(sock, { op: "input", type: "key", name: key });
    await settle();
    await picture("typed");
    return (await within("window-notes", (n) => n.value?.includes("typed"))) !== undefined;
  });

  await check("drag", async () => {
    const bar = await endingIn("window-notes", "-bar");
    const before = (await node("window-notes")).bounds;
    await call(sock, { op: "input", type: "down", id: bar.id });
    await sleep(100);
    await call(sock, { op: "input", type: "hover", id: "dock-files" });
    await sleep(100);
    await call(sock, { op: "input", type: "up", id: "dock-files" });
    await settle();
    const after = (await node("window-notes")).bounds;
    console.log(`drag ${JSON.stringify(before)} -> ${JSON.stringify(after)}`);
    await picture("dragged");
    return Math.abs(after[0] - before[0]) + Math.abs(after[1] - before[1]) > 50;
  });

  await check("launcher.open", async () => { await click("dock-launcher"); await picture("launcher"); writeFileSync(join(out, "tree-launcher.json"), JSON.stringify(await node("launcher"), null, 1)); return isShown("launcher"); });
  await check("launcher.press-beside", async () => { await click("dock-launcher"); return !(await node("launcher")); });
  await check("launcher.escape", async () => {
    await click("dock-launcher");
    await call(sock, { op: "input", type: "key", name: "Escape" });
    await settle();
    return !(await node("launcher"));
  });
  await check("launcher.starts", async () => {
    await click("dock-launcher");
    const last = hasTerminal ? "terminal" : "preview";
    await click(`launcher-${last}`);
    return !(await node("launcher")) && (await isFront(last));
  });

  await check("column.open", async () => {
    await click("menu-bar-clock");
    await sleep(800);
    await picture("control-center");
    return isShown("control-center-wifi");
  });
  await check("column.escape", async () => {
    await call(sock, { op: "input", type: "key", name: "Escape" });
    await settle();
    const isClosed = !(await node("control-center-wifi"));
    if (isClosed) {
      await click("menu-bar-clock");
    }
    return isClosed;
  });
  await check("column.close", async () => { await click("column-away"); return !(await node("control-center-wifi")); });

  await check("menu.open-close", async () => {
    const title = await within("menu-bar", (n) => n.id && n.label === "File");
    await click(title.id);
    await picture("menu");
    const isOpen = saying(await tree(), "Close Window");
    await call(sock, { op: "input", type: "key", name: "Escape" });
    await settle();
    return isOpen && !saying(await tree(), "Close Window");
  });

  // What somebody is likely to press while it is shown: nothing of it may break the entry.
  const isWhole = async () => app.exitCode === null && (await isShown("menu-bar")) && (await isShown("dock"));
  const escape = async () => { await call(sock, { op: "input", type: "key", name: "Escape" }); await settle(); };
  const labelled = async (root, label) => within(root, (n) => n.id && n.label === label);
  const press = async (what, root, pred) => check(`press.${what}`, async () => {
    const n = await within(root, (x) => x.id && pred(x));
    if (!n) throw new Error("not there");
    await click(n.id);
    await picture(`press-${what}`);
    await escape();
    if (await node("column-away")) {
      await click("column-away");
    }
    return isWhole();
  });
  const bar = all(await node("menu-bar")).filter((n) => n.id && ["button", "menuitem"].includes(n.role));
  console.log(`bar: ${JSON.stringify(bar.map((n) => [n.id, n.role, n.label]))}`);
  for (const [i, item] of bar.entries()) await press(`bar-${i}`, "menu-bar", (n) => n.id === item.id);
  for (const name of ["Minimize", "Zoom"]) {
    await click("dock-software");
    await press(`window-${name.toLowerCase()}`, "window-software", (n) => n.label === name);
  }
  await click("dock-launcher");
  for (const key of "no") await call(sock, { op: "input", type: "key", name: key });
  await settle();
  await check("press.launcher-search", async () => { await picture("launcher-search"); return isShown("launcher"); });
  await escape();
  await escape();
  await click("dock-files");
  await press("files-file", "window-files", (n) => n.label?.startsWith("City guide") || n.text === "City guide");
  await check("press.files-double", async () => {
    const row = await within("window-files", (x) => x.id && (x.label?.startsWith("City guide") || x.text === "City guide"));
    await click(row.id);
    await click(row.id);
    await call(sock, { op: "input", type: "key", name: "Enter" });
    await settle();
    await picture("files-open");
    return isWhole();
  });
  for (const label of ["New Folder", "Large Icons", "Columns", "List", "Documents", "Projects"]) await press(`files-${label.replace(" ", "-")}`, "window-files", (n) => n.label === label);
  writeFileSync(join(out, "tree-files-after.json"), JSON.stringify(await node("window-files"), null, 1));

  // How a drag goes: one press and many moves, each followed by the frame that shows it. The time of one is
  // from the move sent to its frame drawn, with the tool's own two requests in it.
  await check("drag.frames", async () => {
    await click("dock-notes");
    const handle = await endingIn("window-notes", "-bar");
    await call(sock, { op: "clock", advance: 0 });
    await call(sock, { op: "input", type: "down", id: handle.id });
    const times = [];
    for (let i = 0; i < 120; i++) {
      const t0 = performance.now();
      await call(sock, { op: "input", type: "hover", id: i % 2 ? "dock-files" : "dock-taskManager" });
      await call(sock, { op: "clock", advance: 1000 / 60 });
      times.push(performance.now() - t0);
    }
    await call(sock, { op: "input", type: "up", id: "dock-files" });
    await call(sock, { op: "clock" });
    await settle();
    const sorted = times.toSorted((a, b) => a - b);
    const at = (share) => sorted[Math.floor(share * (sorted.length - 1))].toFixed(1);
    console.log(`drag of a window, ms from a move to its frame, 120 moves at 1440x900: median ${at(0.5)}, 95% ${at(0.95)}, worst ${at(1)}`);
    return isWhole();
  });

  await call(sock, { op: "appearance", dark: false });
  await settle();
  await click("dock-launcher");
  await picture("light-launcher");
  await click("dock-launcher");
  await click("menu-bar-clock");
  await sleep(800);
  await picture("light-control-center");
  writeFileSync(join(out, "tree-end.json"), JSON.stringify(await node("canvas-frame"), null, 1));
} catch (e) {
  failed++;
  console.log(`FAIL run: ${e.stack}`);
} finally {
  console.log(log.split("\n").slice(-40).join("\n"));
  app.kill("SIGKILL");
  rmSync(work, { recursive: true, force: true });
}
console.log(failed ? `FAILED ${failed}` : "ALL PASS");
process.exit(failed ? 1 : 0);
