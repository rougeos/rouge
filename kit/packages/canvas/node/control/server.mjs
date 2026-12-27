// The canvas's control API, served from inside a running canvas (kit/apps/canvas/AGENTS.md).
//
// It runs in the canvas's app thread, next to Vite (started by vite-plugin.mjs when the canvas
// is launched with KIT_CANVAS_CONTROL), so it sees every save, hot update and build error. It
// drives the canvas app through the bridge the app registers (apps/canvas/src/control.ts), and
// looks and measures through the framework's inspect interface only (KIT_INSPECT): pictures
// come from our renderer, never from a screen.
//
// Protocol: one JSON request per line on a Unix socket, `{"op": ..., ...}`, answered with
// `{"ok": result}` or `{"error": message}`. Requests run one at a time. Before answering, every
// request waits for the files saved so far to be hot-updated and the frame to settle, and fails
// with the build error if a saved file does not compile. In a live canvas (one the owner has
// open), requests that change what is shown are refused unless they carry `"live": true`.
import { createServer } from "node:net";
import { mkdirSync, rmSync, writeSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { matchesOnly } from "../discover.mjs";
import { removeSocketFolder } from "../socket-folder.mjs";
import { inspectClient } from "@rouge-kit/inspect";
import { KIT, writeRecord, removeRecord } from "./session.mjs";
import { updates } from "./updates.mjs";
import { stage } from "./stage.mjs";
import { pictures } from "./pictures.mjs";
import { measuring } from "./measuring.mjs";
import { comparing } from "./comparing.mjs";
import { adjusting } from "./adjusting.mjs";
import { motion } from "./motion.mjs";
import { entryHealth } from "./health.mjs";
import { waits } from "./waits.mjs";

// How long a request waits for the window to be at rest, unless it says otherwise (`rest`).
const REST_S = 3;

export function startControl({ vite, folders, css }) {
  const sockPath = process.env.KIT_CANVAS_CONTROL;
  if (!sockPath || globalThis.__kitControlServer) return;
  // Dev mode's source positions are sent relative to the workspace (jsx-dev-runtime.ts).
  globalThis.__kitSourceRoot = KIT + "/";
  const mode = process.env.KIT_CANVAS_MODE === "agent" ? "agent" : "live";
  const name = process.env.KIT_CANVAS_SESSION_NAME ?? basename(sockPath, ".sock");
  const ins = inspectClient(process.env.KIT_INSPECT);
  const env = vite.environments?.ssr;
  const outRoot = process.env.KIT_CANVAS_OUT ?? join(KIT, "tests/results/canvas-control");
  const baselines = process.env.KIT_CANVAS_BASELINES ?? join(KIT, "tests/results/canvas-control/baselines");
  const tmp = join(process.env.KIT_CANVAS_SESSION_DIR ?? tmpdir(), "snaps");
  mkdirSync(tmp, { recursive: true });

  // The context every section is made with: what the server knows, the one piece of state two
  // sections share (the style resolver, read again when a stylesheet it read is saved), and each
  // section's functions, added below. A section calls another's through the context when it runs,
  // so the order they are made in does not matter.
  const app = () => globalThis.__kitCanvasApp;
  const cx = { vite, env, folders, css, ins, app, mode, name, tmp, outRoot, baselines, resolver: null, ops: null, rest: REST_S };
  Object.assign(cx, waits({ say: (line) => console.error(line.startsWith("kit-canvas: ") ? line : `kit-canvas: ${line}`) }));
  Object.assign(cx, updates(cx), stage(cx), pictures(cx), measuring(cx), comparing(cx), adjusting(cx), motion(cx), entryHealth(cx));
  const { waitApp, settle, sync, requireLive, tree, target, stageError, setApp, fitWindow, setScale } = cx;
  const { bounds, nodeInfo, shoot, measure, relate, sample, contrastOf, diffOp, baseline, sheet, compile, sourceOf, drawnOp, health } = cx;

  // ---------------------------------------------------------------- requests

  function entryList() {
    const info = app().info();
    return {
      current: info.current,
      entries: info.items.map((i) => ({ ...i, current: i.id === info.current })),
      fileErrors: info.errors,
    };
  }

  function findEntry(pattern) {
    const { items } = app().info();
    const p = String(pattern);
    const lc = p.toLowerCase();
    return items.find((i) => i.id === p) ?? items.find((i) => i.title.toLowerCase() === lc || `${i.group}/${i.title}`.toLowerCase() === lc)
      ?? items.find((i) => matchesOnly(p.includes("*") ? p : `*${p}*`, i));
  }

  function status() {
    const info = app()?.info();
    return {
      name, mode, pid: process.pid, folders,
      current: info?.current ?? null,
      settings: info?.settings ?? null,
      frameSize: info?.frameSize ?? null,
    };
  }

  const OPS = {
    hello: async () => status(),
    status: async () => {
      const layout = await ins.call({ op: "layout" });
      return { ...status(), scale: layout.scale, window: layout.window, overrides: await ins.call({ op: "overrides" }), stats: app().info().stats ?? null };
    },
    sync: async () => ({}),
    // Read only, and answered at once: what the window recorded of the recent drags.
    drags: async () => ins.call({ op: "drags" }),
    health: async () => health(),
    entries: async () => entryList(),
    open: async (req) => {
      requireLive(req, "opening an entry");
      const e = findEntry(req.entry);
      if (!e) throw new Error(`no entry matches ${JSON.stringify(req.entry)}; \`kit-canvas entries\` lists them`);
      if (app().info().current !== e.id) {
        await ins.call({ op: "clear" }).catch(() => {});
        await setApp({ selected: e.id });
      }
      if (req.stage) await OPS.stage({ ...req.stage, live: req.live });
      const info = app().info();
      const err = stageError((await tree()).nodes);
      return { entry: e, frameSize: info.frameSize, error: err };
    },
    stage: async (req) => {
      const patch = {};
      if (req.appearance) { if (!["light", "dark"].includes(req.appearance)) throw new Error("appearance is light or dark"); patch.dark = req.appearance === "dark"; }
      if (req.size) {
        const m = /^(\d+)x(\d+)$/.exec(String(req.size));
        patch.size = m && !["800x600", "1280x800", "1920x1080"].includes(req.size) ? [Number(m[1]), Number(m[2])] : req.size === "entry" ? "preferred" : req.size;
      }
      if (req.background) patch.background = req.background === "entry" ? "preferred" : req.background;
      // Zoom: the canvas's magnification of the stage, 0.25 to 8, about the stage's centre
      // (control.ts, `zoom`).
      if (req.zoom) patch.zoom = Number(req.zoom);
      if (Object.keys(patch).length || req.scale) requireLive(req, "changing the stage");
      if (Object.keys(patch).length) await setApp(patch);
      if (req.scale) await setScale(Number(req.scale));
      const layout = await ins.call({ op: "layout" });
      return { settings: app().info().settings, frameSize: app().info().frameSize, scale: layout.scale };
    },
    knobs: async (req) => {
      if (req.set && Object.keys(req.set).length) {
        requireLive(req, "changing the entry's knobs");
        await app().setKnobs(req.set);
        await settle();
      }
      return app().info().knobs;
    },
    state: async (req) => {
      requireLive(req, "forcing a state");
      const t = await target(req.target);
      if (!t.id) throw new Error("states are forced on an element, not a rectangle");
      const states = req.states;
      const r = await ins.call({ op: "force", id: t.id, states });
      await settle();
      return { id: t.id, states: r.states };
    },
    override: async (req) => {
      requireLive(req, "trying a style");
      const t = await target(req.target);
      if (!t.id) throw new Error("styles are tried on an element, not a rectangle");
      let style = req.style ?? null;
      if (req.classes != null) style = await compile(req.classes);
      const list = await ins.call({ op: "override", id: t.id, style, replace: !!req.replace, label: req.classes ?? null });
      await settle();
      return { id: t.id, style, overrides: list };
    },
    overrides: async () => ins.call({ op: "overrides" }),
    reset: async (req) => {
      requireLive(req, "clearing overrides");
      let id = null;
      if (req.target) id = (await target(req.target)).id;
      const list = await ins.call(id ? { op: "clear", id } : { op: "clear" });
      await settle();
      return { overrides: list };
    },
    find: async (req) => {
      const t = await target(req.target);
      return { id: t.id ?? null, matches: t.matches, ...bounds(t.rect, t.frame, t.scale), all: (t.all ?? []).map((a) => ({ id: a.id, ...bounds(a.rect, t.frame, t.scale) })) };
    },
    node: async (req) => {
      const t = await target(req.target);
      return nodeInfo(t.id);
    },
    tree: async () => {
      const { nodes } = await tree();
      const strip = (ns) => (ns ?? []).map(({ parent, children, ...n }) => (children?.length ? { ...n, children: strip(children) } : n));
      let frame = null;
      const w = (ns) => { for (const n of ns ?? []) { if (n.id === "canvas-frame") frame = n; w(n.children); } };
      w(nodes);
      return strip(frame ? [frame] : nodes);
    },
    shot: shoot,
    measure,
    relate,
    sample,
    drawn: drawnOp,
    contrast: contrastOf,
    diff: diffOp,
    baseline,
    sheet,
    source: sourceOf,
  };
  cx.ops = OPS;

  // ---------------------------------------------------------------- the socket

  let chain = Promise.resolve();
  async function run(req) {
    const op = OPS[req.op];
    if (!op) throw new Error(`unknown request ${JSON.stringify(req.op)}; known: ${Object.keys(OPS).join(", ")}`);
    const t0 = Date.now();
    cx.rest = req.rest ?? REST_S; // requests run one at a time
    // `health` answers at once while the entries are still loading (it says so).
    const quick = req.op === "hello" || req.op === "drags" || (req.op === "health" && !app()?.info()?.loaded);
    // `health` reports a file that does not compile with the others that failed to load, rather
    // than failing itself.
    const s = quick ? null : req.op === "health" ? await sync().catch((e) => (e.kind === "build" ? { build: e.message } : Promise.reject(e))) : await sync();
    const result = await op(req);
    if (req.op === "health" && s?.build) Object.assign(result, { ok: false, build: s.build });
    // The entry's own error (it threw while rendering) is reported with every answer.
    const err = quick ? null : stageError((await ins.call({ op: "nodes" }).catch(() => [])));
    return { result, sync: s, entryError: err, ms: Date.now() - t0 };
  }

  rmSync(sockPath, { force: true });
  mkdirSync(dirname(sockPath), { recursive: true, mode: 0o700 });
  const srv = createServer((conn) => {
    conn.setEncoding("utf8");
    let buf = "";
    conn.on("data", (d) => {
      buf += d;
      let i;
      while ((i = buf.indexOf("\n")) >= 0) {
        const line = buf.slice(0, i);
        buf = buf.slice(i + 1);
        if (!line.trim()) continue;
        let req;
        try { req = JSON.parse(line); } catch (e) { conn.write(JSON.stringify({ error: `not JSON: ${e.message}` }) + "\n"); continue; }
        chain = chain.then(async () => {
          let answer;
          try {
            const r = await run(req);
            answer = { ok: r.result, sync: r.sync, entryError: r.entryError, ms: r.ms };
          } catch (e) {
            answer = { error: e.message, kind: e.kind ?? null };
          }
          const ran = cx.takeWaits();
          conn.write(JSON.stringify(ran.length ? { ...answer, waits: ran } : answer) + "\n");
        });
      }
    });
    conn.on("error", () => {});
  });
  srv.listen(sockPath, () => {
    writeRecord({
      name, mode, pid: process.pid, folders, control: sockPath, inspect: process.env.KIT_INSPECT,
      swayPid: process.env.KIT_CANVAS_SWAY_PID ? Number(process.env.KIT_CANVAS_SWAY_PID) : null,
      dir: process.env.KIT_CANVAS_SESSION_DIR ?? null, startedAt: new Date().toISOString(),
    });
  });
  // The record and the socket go with the canvas's app thread, which is where this server runs:
  // said in the log, since the window may stay open after it (docs/threads.md, "Busy state"). The
  // record last: a closing cut off between the two (seen once, T712) leaves the record, which the
  // next command removes with its socket (session.mjs, listSessions); a socket alone would stay.
  const bye = (why) => {
    try { rmSync(sockPath, { force: true }); removeSocketFolder(dirname(sockPath)); removeRecord(name); } catch {}
    try { writeSync(2, JSON.stringify({ event: "control-closed", session: name, why }) + "\n"); } catch {}
  };
  process.on("exit", (code) => bye(`the canvas's app thread is ending (exit code ${code})`));
  // And as the process ends, which since the renderer's fast exit runs no exit handler of this
  // thread: the framework's last event (onClosing in @rouge-kit/react, whose list this is; this
  // server runs beside the app's bundle and shares its thread, not its copy of the module).
  (globalThis.__kitClosing ??= new Set()).add((reason) => bye(`the canvas is closing (${reason})`));
  globalThis.__kitControlServer = srv;
  // In agent mode, the window starts fitted to the first entry.
  if (mode === "agent") waitApp(60000).then(() => settle()).then(() => fitWindow()).catch(() => {});
}
