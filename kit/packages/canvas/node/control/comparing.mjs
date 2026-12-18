// The control server's comparing (server.mjs): differences, baselines and sheets.
import { existsSync, mkdirSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { readPng, writePng, Img } from "@rouge-kit/inspect/png";
import * as im from "@rouge-kit/inspect/image";
import { slug } from "./helpers.mjs";

export function comparing(cx) {
  const { app, tmp, baselines } = cx;

  async function diffOp(req) {
    let a, b, aPath, bPath;
    if (req.baseline) {
      bPath = join(baselines, `${slug(req.baseline)}.png`);
      if (!existsSync(bPath)) throw new Error(`no baseline ${req.baseline} (save one with: kit-canvas baseline ${req.baseline} <target>)`);
      const shot = await cx.shoot({ ...req, out: join(tmp, "diff-now.png") });
      aPath = shot.path;
      [a, b] = [readPng(bPath), readPng(aPath)];
    } else {
      [aPath, bPath] = [resolve(req.a), resolve(req.b)];
      [a, b] = [readPng(aPath), readPng(bPath)];
    }
    const d = im.diff(a, b, { threshold: Number(req.threshold ?? 0) });
    const path = cx.outPath(req, `diff-${slug(req.baseline ?? basename(aPath, ".png"))}`);
    writePng(path, d.img);
    return { path, pixels: d.pixels, box: d.box, maxDifference: d.maxDifference, sizes: d.sizes, same: d.pixels === 0, a: req.baseline ? bPath : aPath, b: aPath === bPath ? null : req.baseline ? aPath : bPath };
  }

  async function baseline(req) {
    mkdirSync(baselines, { recursive: true });
    const r = await cx.shoot({ ...req, out: join(baselines, `${slug(req.name)}.png`) });
    return { ...r, name: req.name };
  }

  /** One element across the variants (or every match of a target), in light and dark. */
  async function sheet(req) {
    const before = app().info().settings.dark ? "dark" : "light";
    const looks = req.appearance && req.appearance !== "both" ? [req.appearance] : ["light", "dark"];
    if (looks.some((a) => a !== before)) cx.requireLive(req, "switching the appearance");
    const pad = Number(req.pad ?? 8);
    const k = Math.max(1, Math.floor(Number(req.magnify ?? 1)));
    const blocks = [];
    let cells = null;
    try {
      for (const look of looks) {
        await cx.setAppearance(look);
        const t = await cx.target(req.target ?? "stage");
        let list = req.target ? t.all : t.layout.elements.filter((e) => e.id.startsWith("variants-cell:")).map((e) => ({ id: e.id, rect: e.rect }));
        if (!list.length) throw new Error("nothing to put on a sheet: the entry has no variants grid; name a target that matches several elements");
        if (req.inner && !req.target) {
          // The element inside each cell, not the cell's box.
          const byId = new Map(t.layout.elements.map((e) => [e.id, e]));
          const kids = (id) => { let f = null; const w = (ns) => { for (const n of ns ?? []) { if (n.id === id) f = n; w(n.children); } }; w(t.nodes); return f?.children ?? []; };
          list = list.map((c) => { const ch = kids(c.id)[0]; return ch && byId.get(ch.id) ? { id: c.id, rect: byId.get(ch.id).rect } : c; });
        }
        // Each element is labelled by the variants cell it sits in, when it sits in one.
        const cellOf = new Map();
        const walk = (ns, cell) => { for (const n of ns ?? []) { const c = n.id.startsWith("variants-cell:") ? n.id : cell; if (c) cellOf.set(n.id, c); walk(n.children, c); } };
        walk(t.nodes, null);
        cells = list.map((c) => {
          const m = /^variants-cell:(.*)\/(.*)$/.exec(cellOf.get(c.id) ?? c.id);
          return { id: c.id, row: m ? m[1] : c.id, col: m ? m[2] : "", rect: c.rect };
        });
        const pics = [];
        for (const c of cells) {
          const cap = await cx.capture([c.rect[0] - pad, c.rect[1] - pad, c.rect[2] + 2 * pad, c.rect[3] + 2 * pad]);
          pics.push(im.magnify(cap.img, k, { grid: false }));
        }
        blocks.push({ look, pics });
      }
    } finally {
      if (looks.some((a) => a !== before)) await cx.setAppearance(before);
    }
    // Rows and columns from the cells' labels.
    const rows = [...new Set(cells.map((c) => c.row))], cols = [...new Set(cells.map((c) => c.col))];
    const cw = Math.max(...blocks[0].pics.map((p) => p.width)), ch = Math.max(...blocks[0].pics.map((p) => p.height));
    const labelW = Math.max(40, ...rows.map((r) => r.length * 8 + 8)), head = 16, gap = 6;
    const blockW = labelW + cols.length * (cw + gap);
    const W = blocks.length * blockW + (blocks.length - 1) * 16, H = head + 14 + rows.length * (ch + gap);
    const out = im.fill(new Img(W, H), [200, 200, 200, 255]);
    blocks.forEach((b, bi) => {
      const x0 = bi * (blockW + 16);
      im.label(out, b.look, x0 + 4, 3, [30, 30, 30], 2);
      cols.forEach((c, ci) => im.label(out, c.slice(0, Math.floor(cw / 4)), x0 + labelW + ci * (cw + gap), head, [60, 60, 60], 1));
      rows.forEach((r, ri) => im.label(out, r.slice(0, Math.floor(labelW / 4) - 1), x0 + 2, head + 14 + ri * (ch + gap) + 4, [60, 60, 60], 1));
      cells.forEach((c, i) => im.paste(out, b.pics[i], x0 + labelW + cols.indexOf(c.col) * (cw + gap), head + 14 + rows.indexOf(c.row) * (ch + gap)));
    });
    const path = cx.outPath(req, `sheet-${slug(app().info().current ?? "entry")}`);
    writePng(path, out);
    return { path, size: [W, H], rows, columns: cols, appearances: looks, cells: cells.map((c) => c.id) };
  }

  return { diffOp, baseline, sheet };
}
