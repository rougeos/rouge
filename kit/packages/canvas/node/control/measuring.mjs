// The control server's measuring (server.mjs): bounds, baselines, ink, colors and contrast.
import { resolveTarget } from "./targets.mjs";
import * as im from "@rouge-kit/inspect/image";
import { onGrid, r1, r2, r3 } from "./helpers.mjs";

export function measuring(cx) {
  /**
   * Ink inside an element: pixels that differ from its background, inside its own box minus its
   * border and rounded corners (so the box's own edge is not counted). Coordinates are device
   * pixels of `img`, whose top-left is `origin` (window points).
   */
  function inkOf(img, t, origin, s, style, opts = {}) {
    const bx = (t.rect[0] - origin[0]) * s, by = (t.rect[1] - origin[1]) * s, bw = t.rect[2] * s, bh = t.rect[3] * s;
    const rad = style?.radius ?? 0;
    const r = (Array.isArray(rad) ? Math.max(...rad) : rad) * s;
    const bwid = Math.max(...(style?.borderWidth ?? [0])) * s;
    const inset = opts.inset ?? (bwid > 0 || r > 0 ? bwid + 1 : 0);
    const x0 = bx + inset, y0 = by + inset, x1 = bx + bw - inset, y1 = by + bh - inset, rr = Math.max(0, r - inset);
    const mask = (x, y) => {
      const px = x + 0.5, py = y + 0.5;
      if (px < x0 || py < y0 || px > x1 || py > y1) return false;
      const cx = Math.max(x0 + rr - px, 0, px - (x1 - rr)), cy = Math.max(y0 + rr - py, 0, py - (y1 - rr));
      return cx * cx + cy * cy <= rr * rr + 1e-6;
    };
    const ink = im.ink(img, { mask, threshold: opts.threshold ?? 24 });
    return { ...ink, boxDevice: [bx, by, bw, bh] };
  }

  const measure = (req) => cx.atScale(req, () => measureNow(req));
  async function measureNow(req) {
    const t = await cx.target(req.target);
    const s = t.scale;
    const node = t.id ? await cx.nodeInfo(t.id) : null;
    const out = {
      id: t.id ?? null,
      matches: t.matches,
      scale: s,
      bounds: cx.bounds(t.rect, t.frame, s),
      src: await cx.placeSrc(node?.src),
      path: node?.path?.map((p) => `${p.kind}${p.id && !/^n\d+$/.test(p.id) ? "#" + p.id : ""}${p.role ? `[${p.role}]` : ""}`).join(" > ") ?? null,
      style: node?.style ?? null,
      font: node?.font ?? null,
      states: node?.states ?? [],
    };
    const tx = cx.texts(t);
    if (tx.length) {
      out.text = tx.map((x) => ({
        id: x.id,
        baseline: r3(x.baseline - t.frame[1]),
        baselineDevice: r2((x.baseline - t.frame[1]) * s),
        baselineOnPixelGrid: onGrid(x.baseline - t.frame[1], s),
        // Where the renderer draws it: the text's box top rounded to the device pixel (half up),
        // the baseline's offset in the line already rounded in the layout's number (T212).
        drawnBaseline: x.rect ? r3(x.baseline - x.rect[1] + Math.floor(x.rect[1] * s + 0.5) / s - t.frame[1]) : null,
        capTop: x.capTop == null ? null : r3(x.capTop - t.frame[1]),
        xTop: x.xTop == null ? null : r3(x.xTop - t.frame[1]),
        font: x.font,
      }));
    }
    if (req.ink !== false) {
      const cap = await cx.capture(t.rect);
      const ink = inkOf(cap.img, t, cap.origin, s, node?.style, { threshold: req.threshold });
      if (ink.box) {
        const [bx, by, bw, bh] = ink.boxDevice;
        const [ix, iy, iw, ih] = ink.box;
        const off = { left: ix - bx, right: bx + bw - (ix + iw), top: iy - by, bottom: by + bh - (iy + ih) };
        out.ink = {
          background: im.toHex(ink.background),
          pixels: ink.pixels,
          box: cx.bounds([cap.origin[0] + ix / s, cap.origin[1] + iy / s, iw / s, ih / s], t.frame, s),
          offsets: Object.fromEntries(Object.entries(off).map(([k, v]) => [k, r1(v)])),
          offCenter: { x: r1((off.left - off.right) / 2), y: r1((off.top - off.bottom) / 2) },
          massOffCenter: { x: r1(ink.center[0] - (bx + bw / 2)), y: r1(ink.center[1] - (by + bh / 2)) },
          unit: "device pixels",
        };
      } else out.ink = { background: im.toHex(ink.background), pixels: 0 };
    }
    return out;
  }

  async function relate(req) {
    const { nodes, layout } = await cx.tree();
    const a = resolveTarget(req.a, { nodes, layout }), b = resolveTarget(req.b, { nodes, layout });
    const s = layout.scale;
    const [ax, ay, aw, ah] = a.rect, [bx, by, bw, bh] = b.rect;
    const pt = (v) => ({ points: r3(v), device: r2(v * s) });
    const out = {
      a: { id: a.id ?? null, ...cx.bounds(a.rect, a.frame, s) },
      b: { id: b.id ?? null, ...cx.bounds(b.rect, b.frame, s) },
      gap: {
        horizontal: bx >= ax + aw ? pt(bx - (ax + aw)) : ax >= bx + bw ? pt(ax - (bx + bw)) : null,
        vertical: by >= ay + ah ? pt(by - (ay + ah)) : ay >= by + bh ? pt(ay - (by + bh)) : null,
      },
      edges: { left: pt(bx - ax), right: pt(bx + bw - (ax + aw)), top: pt(by - ay), bottom: pt(by + bh - (ay + ah)) },
      centers: { x: pt(bx + bw / 2 - (ax + aw / 2)), y: pt(by + bh / 2 - (ay + ah / 2)) },
      scale: s,
    };
    const ta = cx.texts({ ...a, layout }), tb = cx.texts({ ...b, layout });
    if (ta.length && tb.length) out.baselines = pt(tb[0].baseline - ta[0].baseline);
    if (req.inkCenters) {
      const ma = await measure({ target: req.a }), mb = await measure({ target: req.b });
      out.inkCenters = { a: ma.ink?.offCenter ?? null, b: mb.ink?.offCenter ?? null };
    }
    return out;
  }

  async function colorAt(spec, t0) {
    if (typeof spec === "string" && spec.startsWith("#")) return im.parseHex(spec);
    let x, y;
    if (Array.isArray(spec)) [x, y] = [t0.frame[0] + spec[0], t0.frame[1] + spec[1]];
    else {
      const t = await cx.target(spec);
      [x, y] = [t.rect[0] + t.rect[2] / 2, t.rect[1] + t.rect[3] / 2];
    }
    const c = await cx.capture([x, y, 1 / t0.scale, 1 / t0.scale]);
    return c.img.at(0, 0);
  }

  async function sample(req) {
    const t0 = await cx.target("stage");
    const at = typeof req.at === "string" ? req.at.split(",").map(Number) : req.at;
    const c = await colorAt(at ?? req.target, t0);
    const out = { color: im.toHex(c) };
    if (req.against) {
      const b = await colorAt(typeof req.against === "string" && /^[\d.]+,[\d.]+$/.test(req.against) ? req.against.split(",").map(Number) : req.against, t0);
      out.against = im.toHex(b);
      out.contrast = r2(im.contrast(c, b));
    }
    return out;
  }

  /** Contrast of an element's ink against its background. */
  async function contrastOf(req) {
    const t = await cx.target(req.target);
    const node = t.id ? await cx.nodeInfo(t.id) : null;
    const cap = await cx.capture(t.rect);
    const ink = inkOf(cap.img, t, cap.origin, t.scale, node?.style);
    if (!ink.box) return { background: im.toHex(ink.background), ink: null, contrast: null };
    // The ink colour: the pixel that differs most from the background.
    let best = null, bd = -1;
    for (let y = ink.box[1]; y < ink.box[1] + ink.box[3]; y++) for (let x = ink.box[0]; x < ink.box[0] + ink.box[2]; x++) {
      const p = cap.img.at(x, y), d = Math.abs(p[0] - ink.background[0]) + Math.abs(p[1] - ink.background[1]) + Math.abs(p[2] - ink.background[2]);
      if (d > bd) { bd = d; best = p; }
    }
    return { background: im.toHex(ink.background), ink: im.toHex(best), contrast: r2(im.contrast(best, ink.background)) };
  }

  return { inkOf, measure, relate, sample, contrastOf };
}
