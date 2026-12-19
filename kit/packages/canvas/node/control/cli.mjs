// `kit-canvas <command>`: the control API from a shell (kit/apps/canvas/AGENTS.md). Each command
// prints a short summary, or with --json the answer as JSON with stable field names. Exit
// status: 0, or 1 when the request failed, a saved file does not compile, the entry threw, or
// (`health`) an entry file failed to load.
import { resolve } from "node:path";
import { Canvas, canvas } from "./client.mjs";
import { findSession, startHeadless, stopHeadless, listSessions, runDir, KIT } from "./session.mjs";

export const COMMANDS = ["start", "stop", "status", "sessions", "entries", "open", "stage", "knobs", "state", "try", "override", "overrides", "reset",
  "find", "node", "tree", "shot", "measure", "relate", "sample", "drawn", "contrast", "diff", "baseline", "sheet", "source", "sync", "health", "drags"];

/** The states the core can force (kit/docs/protocol.md, "Review requests"). */
export const STATES = ["hover", "press", "focus", "open", "checked", "selected", "highlighted", "invalid", "disabled"];

const BOOL =new Set(["live", "json", "replace", "no-grid", "grid", "no-ink", "label", "inner", "ink-centers"]);

function parse(argv) {
  const pos = [], o = { folders: [] };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a.startsWith("--")) {
      const k = a.slice(2);
      if (BOOL.has(k)) o[k] = true;
      else if (k === "folder") o.folders.push(resolve(argv[++i]));
      else o[k] = argv[++i];
    } else pos.push(a);
  }
  return { pos, o };
}

const fmt = (b) => b ? `[${b.points.join(", ")}] pt = [${b.device.join(", ")}] px` : "";
const grid = (g) => Object.entries(g).filter(([, v]) => !v).map(([k]) => k);
const num = (v) => (v === undefined ? undefined : Number(v));

function summary(cmd, r, extra) {
  const L = [];
  switch (cmd) {
    case "start": L.push(`${r.already ? "already running" : "started"}: ${r.name} (pid ${r.pid})${r.ms ? ` in ${(r.ms / 1000).toFixed(1)} s` : ""}`); break;
    case "health":
      if (r.loading) { L.push("still loading the entries"); break; }
      L.push(`${r.entries} entries from ${r.files} files${r.failed.length || r.build ? `; FILES FAILED TO LOAD:` : r.unlisted?.length ? "; FILES ON DISK NOT LISTED:" : "; every file loaded"}`);
      for (const e of r.failed) L.push(`! ${e.file}: ${e.message}`);
      for (const f of r.unlisted ?? []) L.push(`! ${f}: an entry file on disk that the canvas does not list`);
      if (r.build) L.push(`! ${r.build}`);
      if (r.assistive) L.push("an assistive client is reading the window's accessibility tree");
      break;
    case "drags": {
      // The last gesture: the delay from each input to the frame that showed it, then the
      // median of each stage (docs/protocol.md, "Drag delay").
      const g = r.last, d = g?.delay, f = r.frames?.interval;
      if (!d) { L.push("no drag recorded yet"); break; }
      L.push(`last drag: ${g.inputs} inputs, ${g.shown} shown, ${g.merged} merged; delay median ${d.median} ms, p95 ${d.p95}, worst ${d.worst} (input time: ${r.clock})`);
      L.push("  stages (median ms): " + Object.entries(g.stages).filter(([, v]) => v).map(([k, v]) => `${k} ${v.median}`).join(", "));
      if (f) L.push(`  frames: interval median ${f.median} ms, p95 ${f.p95}, worst ${f.worst}${r.frames.hz ? `; display ${r.frames.hz} Hz` : ""}`);
      break;
    }
    case "entries":
      for (const e of r.entries) L.push(`${e.current ? "*" : " "} ${e.group} / ${e.title}  (${e.id}, ${Array.isArray(e.size) ? e.size.join("x") : e.size}${e.hidden ? ", hidden" : ""})`);
      for (const e of r.fileErrors) L.push(`! ${e.file}: ${e.message}`);
      break;
    case "open": L.push(`open: ${r.entry.group} / ${r.entry.title}, frame ${r.frameSize?.join("×") ?? "free"}`); if (r.error) L.push(`the entry failed: ${r.error}`); break;
    case "stage": L.push(`stage: ${r.settings.dark ? "dark" : "light"}, lines ${r.settings.lines ?? "ours"}, size ${JSON.stringify(r.settings.size)}, background ${r.settings.background}, zoom ${r.settings.scale}, device scale ${r.scale}, frame ${r.frameSize?.join("×")}`); break;
    case "shot":
      L.push(r.path);
      L.push(`${r.size.join("×")} px, scale ${r.scale}${r.magnify > 1 ? `, magnified ×${r.magnify}` : ""}, ${r.appearance.join(" + ")}`);
      L.push(`${r.target.id ?? "area"}: ${fmt(r.target)}${r.target.matches > 1 ? ` (${r.target.matches} matches; the first)` : ""}`);
      if (grid(r.target.onPixelGrid).length) L.push(`edges off the pixel grid: ${grid(r.target.onPixelGrid).join(", ")}`);
      break;
    case "measure": {
      L.push(`${r.id ?? "area"}  ${r.path ?? ""}`);
      L.push(`bounds ${fmt(r.bounds)}${grid(r.bounds.onPixelGrid).length ? `; off the pixel grid: ${grid(r.bounds.onPixelGrid).join(", ")}` : "; on the pixel grid"}`);
      if (r.src?.at) L.push(`source ${r.src.at[0].replace(KIT + "/", "")}:${r.src.at[1]}`);
      const s = r.style ?? {};
      const bits = ["width", "height", "padding", "gap", "radius", "cornerCurve", "borderWidth", "borderColor", "fill", "color"].filter((k) => s[k] !== undefined).map((k) => `${k} ${JSON.stringify(s[k])}`);
      if (bits.length) L.push(`style ${bits.join(", ")}`);
      if (r.font) L.push(`font ${r.font.size}/${r.font.lineHeight} weight ${r.font.weight}${r.font.mono ? " mono" : ""}`);
      for (const t of r.text ?? []) L.push(`text ${t.id}: baseline ${t.baseline} pt (${t.baselineDevice} px${t.baselineOnPixelGrid ? "" : ", off grid"}), cap top ${t.capTop?.toFixed(2)}, x top ${t.xTop?.toFixed(2)}`);
      if (r.ink?.box) {
        const o = r.ink.offsets;
        L.push(`ink ${fmt(r.ink.box)} on ${r.ink.background}`);
        L.push(`ink offsets (device px): left ${o.left}, right ${o.right}, top ${o.top}, bottom ${o.bottom}; off centre x ${r.ink.offCenter.x}, y ${r.ink.offCenter.y} (by mass x ${r.ink.massOffCenter.x}, y ${r.ink.massOffCenter.y})`);
      } else if (r.ink) L.push(`no ink on ${r.ink.background}`);
      break;
    }
    case "relate": {
      const p = (v) => (v ? `${v.points} pt (${v.device} px)` : "overlap");
      L.push(`gap: horizontal ${p(r.gap.horizontal)}, vertical ${p(r.gap.vertical)}`);
      L.push(`edges b−a: left ${r.edges.left.points}, right ${r.edges.right.points}, top ${r.edges.top.points}, bottom ${r.edges.bottom.points} pt`);
      L.push(`centres b−a: x ${p(r.centers.x)}, y ${p(r.centers.y)}`);
      if (r.baselines) L.push(`baselines b−a: ${p(r.baselines)}`);
      break;
    }
    case "sample": L.push(`${r.color}${r.against ? ` against ${r.against}: contrast ${r.contrast}:1` : ""}`); break;
    case "drawn":
      if (r?.samples) {
        L.push(`${r.id}: ${r.samples.length} samples; at rest ${JSON.stringify(r.end?.bounds)}, scale ${r.end?.scale}, opacity ${r.end?.opacity}`);
        L.push(`on the way: bounds ${r.changed.bounds ? "changed" : "steady"}, scale ${r.changed.scale ? "changed" : "steady"}, opacity ${r.changed.opacity ? "changed" : "steady"}`);
      } else L.push(r ? `bounds ${JSON.stringify(r.bounds)}, target ${JSON.stringify(r.target)}, scale ${r.scale}, opacity ${r.opacity}${r.moving ? ", moving" : ""}${r.exiting ? ", exiting" : ""}` : "not drawn");
      break;
    case "contrast": L.push(r.ink ? `${r.ink} on ${r.background}: ${r.contrast}:1` : `no ink on ${r.background}`); break;
    case "diff": L.push(r.same ? `same (${r.sizes[0].join("×")})` : `${r.pixels} pixels differ, in [${r.box}], at most ${r.maxDifference}; ${r.path}`); break;
    case "baseline": L.push(`baseline ${r.name}: ${r.path}`); break;
    case "sheet": L.push(r.path); L.push(`${r.size.join("×")} px, ${r.rows.length} rows × ${r.columns.length} columns, ${r.appearances.join(" + ")}`); break;
    case "source":
      if (r.element) L.push(`element: ${r.element.file}:${r.element.line}  ${r.element.code ?? ""}`);
      if (r.component) {
        L.push(`in ${r.component.name ?? r.component.tag ?? "a component"} used at ${r.component.usedAt.file}:${r.component.usedAt.line}  ${r.component.usedAt.code ?? ""}`);
        if (r.component.declaredAt) L.push(`declared at ${r.component.declaredAt.file}:${r.component.declaredAt.line}  ${r.component.declaredAt.code}`);
      }
      if (r.note) L.push(r.note);
      break;
    case "find": L.push(`${r.id ?? "area"}: ${fmt(r)}${r.matches > 1 ? ` (${r.matches} matches)` : ""}`); for (const a of (r.all ?? []).slice(1, 12)) L.push(`  also ${a.id}: ${fmt(a)}`); break;
    case "state": L.push(`${r.id}: ${r.states.length ? r.states.join(", ") : "no forced states"}`); break;
    case "try": case "override": L.push(`${r.id}: trying ${JSON.stringify(r.style)}`); break;
    case "overrides": case "reset": { const l = Array.isArray(r) ? r : r.overrides; L.push(l.length ? l.map((o) => `${o.id}: ${[o.states?.join(" "), o.label ?? (o.style ? JSON.stringify(o.style) : "")].filter(Boolean).join("; ")}`).join("\n") : "no overrides"); break; }
    default: L.push(JSON.stringify(r, null, 2));
  }
  if (extra?.sync?.updated?.length) L.push(`(applied ${extra.sync.updated.join(", ")} in ${extra.sync.ms} ms)`);
  return L.join("\n");
}

export async function main(argv) {
  const cmd = argv[0];
  const { pos, o } = parse(argv.slice(1));
  const folders = o.folders.length ? o.folders : [KIT];
  const out = (r, extra) => { process.stdout.write((o.json ? JSON.stringify(extra ? { ...extra, result: r } : r, null, 2) : summary(cmd, r, extra)) + "\n"); };
  try {
    if (cmd === "start") {
      const t0 = Date.now();
      const r = await startHeadless({ folders: pos.length ? pos.map((p) => resolve(p)) : folders, size: o.size });
      out({ ...r, ms: Date.now() - t0 });
      return 0;
    }
    if (cmd === "sessions") { out(listSessions()); if (!o.json) console.log(`(in ${runDir()})`); return 0; }
    if (cmd === "stop") {
      const r = findSession({ folders: pos.length ? pos.map((p) => resolve(p)) : folders, name: o.session });
      if (r.mode !== "agent") throw new Error("only a headless canvas is stopped from here");
      await stopHeadless(r);
      console.log(`stopped ${r.name}`);
      return 0;
    }
    const c = await canvas({ folders, live: !!o.live, session: o.session });
    let r;
    const t = (i = 0) => pos[i];
    const shotOpts = () => ({ pad: num(o.pad), scale: num(o.scale), appearance: o.appearance, magnify: num(o.magnify), grid: o["no-grid"] ? false : undefined, overlays: o.overlay ? o.overlay.split(",") : undefined, out: o.out && resolve(o.out), label: o.label });
    switch (cmd) {
      case "status": r = await c.status(); break;
      case "drags": r = await c.drags(); break;
      case "sync": r = await c.sync(); break;
      case "entries": r = await c.entries(); break;
      case "health": {
        // --wait S: ask again until the entries have loaded, for up to S seconds (default 120).
        const end = Date.now() + 1000 * (o.wait === undefined ? 0 : Number(o.wait) || 120);
        r = await c.health();
        while (r.loading && Date.now() < end) { await new Promise((ok) => setTimeout(ok, 250)); r = await c.health(); }
        break;
      }
      case "open": r = await c.open(pos.join(" "), o.appearance || o.size || o.background || o.zoom || o.scale ? { appearance: o.appearance, size: o.size, background: o.background, zoom: num(o.zoom), scale: num(o.scale) } : undefined); break;
      case "stage": r = await c.stage({ appearance: o.appearance ?? pos.find((p) => p === "light" || p === "dark"), lines: o.lines, size: o.size, background: o.background, zoom: num(o.zoom), scale: num(o.scale) }); break;
      case "knobs": r = await c.knobs(Object.fromEntries(pos.map((p) => { const [k, ...v] = p.split("="); let x = v.join("="); try { x = JSON.parse(x); } catch {} return [k, x]; }))); break;
      case "state": {
        // `none` clears every forced state; `-name` clears one.
        const none = pos.includes("none") ? Object.fromEntries(STATES.map((s) => [s, false])) : {};
        r = await c.state(t(0), { ...none, ...Object.fromEntries(pos.slice(1).filter((s) => s !== "none").map((s) => (s.startsWith("-") ? [s.slice(1), false] : [s, true]))) });
        break;
      }
      case "try": case "override": r = await c.try(t(0), o.style ? { style: JSON.parse(o.style) } : pos.slice(1).join(" "), { replace: !!o.replace }); break;
      case "overrides": r = await c.overrides(); break;
      case "reset": r = await c.reset(t(0)); break;
      case "find": r = await c.find(t(0)); break;
      case "node": r = await c.node(t(0)); o.json = true; break;
      case "tree": r = await c.tree(); o.json = true; break;
      case "shot": r = await c.shot(t(0), shotOpts()); break;
      case "measure": r = await c.measure(t(0), { ink: !o["no-ink"], threshold: num(o.threshold), scale: num(o.scale) }); break;
      case "relate": r = await c.relate(t(0), t(1), { inkCenters: !!o["ink-centers"] }); break;
      case "sample": r = await c.sample(t(0), o.against); break;
      case "contrast": r = await c.contrast(t(0)); break;
      case "drawn": {
        // --during '{"op":"knobs","set":{"wide":true}}', or the short form --during "knobs wide=true".
        let during;
        if (o.during) {
          if (o.during.trim().startsWith("{")) during = JSON.parse(o.during);
          else {
            const [op, ...kv] = o.during.trim().split(/\s+/);
            if (op !== "knobs") throw new Error('--during takes JSON, or the short form "knobs name=value …"');
            during = { op, set: Object.fromEntries(kv.map((p) => { const [k, ...v] = p.split("="); let x = v.join("="); try { x = JSON.parse(x); } catch {} return [k, x]; })) };
          }
        }
        r = await c.drawn(t(0), { for: num(o.for), during });
        break;
      }
      case "diff": r = o.baseline ? await c.compare(t(0), o.baseline, shotOpts()) : await c.diff(t(0), t(1), { threshold: num(o.threshold), out: o.out && resolve(o.out) }); break;
      case "baseline": r = await c.baseline(t(0), t(1), shotOpts()); break;
      case "sheet": r = await c.sheet(t(0), { pad: num(o.pad), magnify: num(o.magnify), appearance: o.appearance, inner: !!o.inner, out: o.out && resolve(o.out) }); break;
      case "source": r = await c.source(t(0)); break;
      default: throw new Error(`unknown command ${cmd}`);
    }
    const extra = c.last;
    c.close();
    out(r, o.json ? extra : extra?.sync?.updated?.length ? extra : null);
    if (cmd === "health" && r.loading) return 2;
    if (cmd === "health" && !r.ok) return 1;
    if (extra?.entryError) {
      process.stderr.write(`the entry threw: ${extra.entryError}\n`);
      return 1;
    }
    return 0;
  } catch (e) {
    if (o.json) process.stdout.write(JSON.stringify({ error: e.message, kind: e.kind ?? null }, null, 2) + "\n");
    process.stderr.write(`kit-canvas ${cmd}: ${e.message}\n`);
    return 1;
  }
}
