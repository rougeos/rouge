// The control server's pictures (server.mjs): captures from the renderer, and `shot`.
import { mkdirSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { readPng, writePng } from "@rouge-kit/inspect/png";
import * as im from "@rouge-kit/inspect/image";
import { metricsFor } from "./fontinfo.mjs";
import { onGrid, r2, r3, slug } from "./helpers.mjs";

export function pictures(cx) {
  const { ins, app, tmp, outRoot } = cx;

  /** A picture of an area in window points, from the renderer: `{img, origin, scale}`. */
  async function capture(area) {
    const [x, y, w, h] = area;
    const ax = Math.floor(x), ay = Math.floor(y), aw = Math.ceil(x + w) - ax, ah = Math.ceil(y + h) - ay;
    const file = join(tmp, `snap-${process.pid}-${Date.now()}-${Math.random().toString(36).slice(2, 7)}.png`);
    await ins.call({ op: "snapshot", path: file, rect: [ax, ay, aw, ah] });
    const full = readPng(file);
    rmSync(file, { force: true });
    const s = full.width / aw;
    const dx = Math.floor((x - ax) * s + 1e-6), dy = Math.floor((y - ay) * s + 1e-6);
    const dw = Math.ceil((x + w - ax) * s - 1e-6) - dx, dh = Math.ceil((y + h - ay) * s - 1e-6) - dy;
    return { img: im.crop(full, dx, dy, dw, dh), origin: [ax + dx / s, ay + dy / s], scale: s };
  }

  function outPath(req, base) {
    if (req.out) { mkdirSync(dirname(resolve(req.out)), { recursive: true }); return resolve(req.out); }
    mkdirSync(outRoot, { recursive: true });
    return join(outRoot, `${base}.png`);
  }

  /** Bounds of a rectangle (window points) relative to the stage, in points and device pixels. */
  function bounds(rect, frame, s) {
    const p = [rect[0] - frame[0], rect[1] - frame[1], rect[2], rect[3]];
    return {
      points: p.map(r3),
      device: p.map((v) => r2(v * s)),
      onPixelGrid: { left: onGrid(p[0], s), top: onGrid(p[1], s), right: onGrid(p[0] + p[2], s), bottom: onGrid(p[1] + p[3], s) },
    };
  }

  async function nodeInfo(id) {
    return id ? ins.call({ op: "node", id }).catch(() => null) : null;
  }

  /** The text elements at or under a target, with their baselines and font metrics. */
  function texts(t) {
    const out = [];
    const want = new Set();
    const collect = (n) => { if (n.kind === "text" || n.kind === "input") want.add(n.id); for (const c of n.children ?? []) collect(c); };
    if (t.node) collect(t.node);
    for (const e of t.layout.elements) {
      if (!want.has(e.id) || e.baseline == null || !e.font) continue;
      const fm = metricsFor({ mono: /mono|code/i.test(e.font.family ?? "") });
      const capH = fm?.capHeight ? (fm.capHeight / fm.unitsPerEm) * e.font.size : null;
      const xH = fm?.xHeight ? (fm.xHeight / fm.unitsPerEm) * e.font.size : null;
      out.push({ id: e.id, rect: e.rect, baseline: e.baseline, capTop: capH == null ? null : e.baseline - capH, xTop: xH == null ? null : e.baseline - xH, font: e.font });
    }
    return out;
  }

  /**
   * A device scale for one request (`scale` on shot, measure, baseline, diff): set for the
   * request and put back after it. `kit-canvas stage --scale` sets it for good.
   */
  async function atScale(req, f) {
    if (!req.scale) return f();
    const was = (await ins.call({ op: "layout" })).scale;
    await cx.setScale(Number(req.scale));
    try { return await f(); } finally { if (was !== Number(req.scale)) await cx.setScale(was); }
  }

  const shoot = (req) => atScale(req, () => shootNow(req));
  async function shootNow(req) {
    const before = app().info().settings.dark ? "dark" : "light";
    const looks = req.appearance === "both" ? ["light", "dark"] : [req.appearance ?? before];
    if (looks.some((a) => a !== before)) cx.requireLive(req, "switching the appearance");
    const k = Math.max(1, Math.floor(Number(req.magnify ?? 1)));
    const pad = Number(req.pad ?? 0);
    const overlays = new Set(req.overlays ?? []);
    const pics = [];
    let info = null;
    try {
      for (const look of looks) {
        await cx.setAppearance(look);
        const t = await cx.target(req.target);
        const s = t.scale;
        const area = [t.rect[0] - pad, t.rect[1] - pad, t.rect[2] + 2 * pad, t.rect[3] + 2 * pad];
        const cap = await capture(area);
        let img = im.magnify(cap.img, k, { grid: req.grid !== false });
        // Overlays, at their exact place on the magnified picture.
        const P = (x, y) => [(x - cap.origin[0]) * s * k, (y - cap.origin[1]) * s * k];
        let rOff = 0;
        if (overlays.size) {
          const [bx, by] = P(t.rect[0], t.rect[1]);
          const bw = t.rect[2] * s * k, bh = t.rect[3] * s * k;
          if (overlays.has("bounds")) im.rect(img, bx, by, bw, bh, im.COLORS.bounds);
          if (overlays.has("padding") && t.id) {
            const n = await nodeInfo(t.id);
            const p = n?.style?.padding ?? [0, 0, 0, 0], b = n?.style?.borderWidth ?? [0, 0, 0, 0];
            im.rect(img, bx + (p[3] + b[3]) * s * k, by + (p[0] + b[0]) * s * k, bw - (p[1] + p[3] + b[1] + b[3]) * s * k, bh - (p[0] + p[2] + b[0] + b[2]) * s * k, im.COLORS.padding);
          }
          if (overlays.has("center")) im.cross(img, bx + bw / 2, by + bh / 2, Math.max(4, 3 * k), im.COLORS.center);
          if (overlays.has("baseline") || overlays.has("baselines")) {
            for (const tx of texts(t)) {
              const [x0, yb] = P(tx.rect[0], tx.baseline), [x1] = P(tx.rect[0] + tx.rect[2], 0);
              im.hline(img, x0, x1, yb, im.COLORS.baseline);
              if (tx.capTop != null) im.hline(img, x0, x1, P(0, tx.capTop)[1], im.COLORS.cap, 0.7);
            }
          }
          if (overlays.has("ink")) {
            const ink = cx.inkOf(cap.img, t, cap.origin, s, null);
            if (ink.box) im.rect(img, ink.box[0] * k, ink.box[1] * k, ink.box[2] * k, ink.box[3] * k, im.COLORS.ink);
          }
          if (overlays.has("rulers")) {
            const r = im.rulers(img, k, { every: 8 });
            img = r.img; rOff = r.offset;
          }
        }
        if (req.label) im.label(img, look, 4 + rOff, 4 + rOff, [255, 255, 255], 2, [0, 0, 0]);
        pics.push(img);
        info = { t, cap, s };
      }
    } finally {
      if (looks.length > 1 || looks[0] !== before) await cx.setAppearance(before);
    }
    const img = pics.length > 1 ? im.sideBySide(pics, { gap: 8 * Math.max(1, Math.min(k, 4)) }) : pics[0];
    if (img.width * img.height > 40e6) throw new Error(`the picture would be ${img.width}×${img.height}; magnify less or shoot a smaller part`);
    const { t, cap, s } = info;
    const path = outPath(req, `${slug(req.target ?? "stage")}${req.appearance ? "." + req.appearance : ""}${k > 1 ? `.x${k}` : ""}`);
    writePng(path, img);
    return {
      path,
      size: [img.width, img.height],
      scale: s,
      magnify: k,
      appearance: looks,
      target: { id: t.id ?? null, matches: t.matches, ...bounds(t.rect, t.frame, s) },
      origin: bounds([cap.origin[0], cap.origin[1], cap.img.width / s, cap.img.height / s], t.frame, s).points,
    };
  }

  return { capture, outPath, bounds, nodeInfo, texts, atScale, shoot };
}
