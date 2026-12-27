// The control server's stage (server.mjs): the tree, targets, and the stage's appearance, size
// and device scale.
import { execFileSync } from "node:child_process";
import { resolveTarget } from "./targets.mjs";

export function stage(cx) {
  const { ins, app, mode } = cx;

  const requireLive = (req, what) => {
    if (mode === "live" && !req.live) throw new Error(`this canvas is the one open on a screen; ${what} changes what is shown there. Add --live (JSON: "live": true) to do it anyway.`);
  };

  async function tree() {
    const [nodes, layout] = await Promise.all([ins.call({ op: "nodes" }), ins.call({ op: "layout" })]);
    return { nodes, layout };
  }

  async function target(t) {
    const { nodes, layout } = await tree();
    if (/\bsrc=/.test(String(t ?? ""))) {
      // `src=` names the file's own lines: take recorded positions back to them first.
      const all = [];
      const w = (ns) => { for (const n of ns ?? []) { if (n.src) all.push(n); w(n.children); } };
      w(nodes);
      for (const n of all) n.src = await cx.placeSrc(n.src);
    }
    const r = resolveTarget(t, { nodes, layout });
    return { ...r, scale: layout.scale, layout, nodes };
  }

  function stageError(nodes) {
    let msg = null;
    const walk = (ns) => { for (const n of ns ?? []) { if (n.id === "canvas-error") msg = n.label ?? "the entry failed"; walk(n.children); } };
    walk(nodes);
    return msg;
  }

  async function setApp(patch) {
    await app().set(patch);
    await cx.settle();
    if (mode === "agent") await fitWindow();
  }

  // The headless canvas's window is fitted to the stage, so frames stay cheap to paint.
  const MARGIN = 24;
  // How long a fit may take before it is an error: a size is taken in a few milliseconds (a
  // request and the compositor's answer, measured 2 to 17 ms on the remote machine, T410); the
  // rest is room for a loaded runner.
  const FIT_MS = 2000;
  // The same for a change of the device scale.
  const SCALE_MS = 3000;
  let swayOutput = null;
  async function fitWindow() {
    const info = app().info();
    const zoom = info.settings.scale ?? 1;
    // An entry sized `content` is drawn at its own size (frame-size.ts, isContentFit): the window
    // takes the frame as laid out. Its content does not depend on the window, so one fit holds;
    // a second pass is taken only if the first moved it.
    for (let pass = 0; pass < (info.isContentFit ? 2 : 1); pass++) {
      let size = info.frameSize ?? [800, 600];
      if (info.isContentFit) {
        const f = (await target("#canvas-frame").catch(() => null))?.rect;
        if (!f || !(f[2] > 0 && f[3] > 0)) break;
        size = [f[2] / zoom, f[3] / zoom];
      }
      const want = [Math.ceil(size[0] * zoom + MARGIN * 2), Math.ceil(size[1] * zoom + MARGIN * 2)];
      if (!(await resizeTo(want))) break;
    }
  }

  /** Resizes the window to `want` points, unless it is that size; returns whether it changed.
   *  A size the window does not take within FIT_MS is an error, in the request's answer and the
   *  canvas's log: a stage of another size than asked would be measured and pictured wrong. */
  async function resizeTo(want) {
    const layout = await ins.call({ op: "layout" });
    const at = (w) => Math.abs(w[0] - want[0]) < 1 && Math.abs(w[1] - want[1]) < 1;
    if (at(layout.window)) return false;
    await fitOutput(want, layout.scale);
    const given = await ins.call({ op: "resize", width: want[0], height: want[1] });
    let l = layout;
    await cx.waitUntil("canvas.size", async () => at((l = await ins.call({ op: "layout" })).window), {
      ms: FIT_MS,
      isFault: true,
      why: () => {
        const why = given && (Math.abs(given.width - want[0]) >= 1 || Math.abs(given.height - want[1]) >= 1)
          ? `the window was given ${given.width}x${given.height} (its minimum size; kit/docs/shell-surfaces.md, minSize)`
          : "the compositor or the window did not apply it";
        return `kit-canvas: the stage's window did not take ${want[0]}x${want[1]} points within ${FIT_MS} ms: it is ${l.window[0]}x${l.window[1]}; ${why}`;
      },
    });
    await cx.settle();
    return true;
  }

  function swaymsg(cmd) {
    if (!process.env.SWAYSOCK) throw new Error("no compositor to change the device scale of");
    return execFileSync("swaymsg", ["-s", process.env.SWAYSOCK, cmd], { encoding: "utf8" });
  }

  /** The headless output must hold the window at the device scale. */
  async function fitOutput([w, h], scale) {
    if (mode !== "agent" || !process.env.SWAYSOCK) return;
    const need = [Math.ceil(Math.max(w, 400) * scale) + 64, Math.ceil(Math.max(h, 300) * scale) + 64];
    if (swayOutput && swayOutput[0] >= need[0] && swayOutput[1] >= need[1] && swayOutput[2] === scale) return;
    swaymsg(`output HEADLESS-1 resolution ${need[0]}x${need[1]} scale ${scale}`);
    swayOutput = [...need, scale];
  }

  async function setScale(s) {
    if (![1, 2, 3].includes(s)) throw new Error("scale is 1, 2 or 3 (device pixels per point)");
    const layout = await ins.call({ op: "layout" });
    if (layout.scale === s) return;
    if (mode !== "agent") throw new Error(`the device scale of a canvas on a screen is the screen's (${layout.scale}); use the headless canvas (kit-canvas start) for other scales`);
    swayOutput = null;
    await fitOutput(layout.window, s);
    // As a size that does not take: a stage at another scale than asked would be measured and
    // pictured wrong.
    let at = layout.scale;
    await cx.waitUntil("canvas.scale", async () => (at = (await ins.call({ op: "layout" })).scale) === s, {
      ms: SCALE_MS,
      isFault: true,
      why: () => `kit-canvas: the stage's window did not take the device scale ${s} within ${SCALE_MS} ms: it is ${at}`,
    });
    await cx.settle();
  }

  async function setAppearance(a) {
    if (a !== "light" && a !== "dark") throw new Error(`appearance is light or dark, not ${a}`);
    const dark = a === "dark";
    if (app().info().settings.dark !== dark) await setApp({ dark });
  }

  return { requireLive, tree, target, stageError, setApp, fitWindow, setScale, setAppearance };
}
