// Targets: how a command names a part of the stage.
//
//   stage                    the whole stage (the frame the entry is drawn in)
//   entry                    the entry itself (what its render function returned)
//   #save  or  id=save       the element with this id (its testID; unnamed elements have n<number>)
//   role=button name=Save    by role and accessible name (or text)
//   text="Rename the file"   a text element whose text contains this
//   cell=Primary/Disabled    one cell of a variants grid, by row and column label (cell=Primary: its first cell)
//   src=Button.tsx:12        the element written at this line (dev mode's source positions)
//   rect=10,10,120,40        a rectangle, in stage points
//   A >> B                   B inside A;  nth=2  the third match (from 0): `text=Save nth=2`, or `text=Save >> nth=2`
//
// Terms separated by spaces must all hold. Values with spaces are quoted.

/** Splits a target into its `>>` parts, each a list of [key, value] terms. */
export function parseTarget(s) {
  if (s == null || s === "") return [[["stage", ""]]];
  return String(s).split(">>").map((part) => {
    const terms = [];
    const re = /\s*(#[^\s]+|[a-z]+(?:=(?:"[^"]*"|'[^']*'|[^\s]*))?)/gy;
    let m, rest = part.trim(), at = 0;
    re.lastIndex = 0;
    while (at < rest.length && (m = re.exec(rest))) {
      at = re.lastIndex;
      const t = m[1];
      if (t.startsWith("#")) { terms.push(["id", t.slice(1)]); continue; }
      const eq = t.indexOf("=");
      const k = eq < 0 ? t : t.slice(0, eq);
      let v = eq < 0 ? "" : t.slice(eq + 1);
      if (/^(["']).*\1$/.test(v)) v = v.slice(1, -1);
      terms.push([k, v]);
    }
    if (rest.slice(at).trim()) throw new Error(`cannot read the target ${JSON.stringify(s)} at ${JSON.stringify(rest.slice(at))}`);
    return terms;
  });
}

const KEYS = new Set(["stage", "entry", "id", "role", "name", "label", "text", "cell", "src", "rect", "nth", "kind"]);

function walk(nodes, fn, parent = null) {
  for (const n of nodes ?? []) { n.parent = parent; fn(n); walk(n.children, fn, n); }
}

function findById(nodes, id) {
  let hit = null;
  walk(nodes, (n) => { if (!hit && n.id === id) hit = n; });
  return hit;
}

function subtree(n) {
  const out = [];
  walk(n.children, (c) => out.push(c), n);
  return out;
}

const textOf = (n) => n.text ?? n.label ?? "";

function matches(n, terms) {
  for (const [k, v] of terms) {
    if (k === "nth") continue;
    if (k === "id" && n.id !== v) return false;
    if (k === "role" && n.role !== v) return false;
    if (k === "kind" && n.kind !== v) return false;
    if ((k === "name" || k === "label") && (n.label ?? n.text ?? "") !== v) return false;
    if (k === "text" && !(n.text ?? "").includes(v)) return false;
    if (k === "cell") {
      const want = v.includes("/") ? `variants-cell:${v}` : null;
      if (want ? n.id !== want : !(n.id ?? "").startsWith(`variants-cell:${v}/`)) return false;
    }
    if (k === "src") {
      const [file, line] = v.split(":");
      const hit = (p) => p && String(p[0]).endsWith(file) && (!line || Number(line) === p[1]);
      if (!hit(n.src?.at) && !hit(n.src?.use)) return false;
    }
  }
  return true;
}

/**
 * Resolves a target against the core's tree (`nodes`) and the drawn layout. Returns
 * `{ kind: "element", id, node, rect }` (window points) or `{ kind: "rect", rect }`, plus
 * `matches` (how many elements matched) and `all` (every match).
 */
export function resolveTarget(target, { nodes, layout, frameId = "canvas-frame" }) {
  const rects = new Map(layout.elements.map((e) => [e.id, e]));
  const frame = findById(nodes, frameId);
  if (!frame) throw new Error("the stage is not shown (no entry open?)");
  const frameRect = rects.get(frameId)?.rect;
  if (!frameRect) throw new Error("the stage is not drawn");
  const parts = parseTarget(target);
  let scope = [frame], prev = [frame];
  let result = null;
  for (let pi = 0; pi < parts.length; pi++) {
    const terms = parts[pi];
    for (const [k] of terms) if (!KEYS.has(k)) throw new Error(`unknown target term ${k}= (known: ${[...KEYS].join(", ")})`);
    const head = terms[0]?.[0];
    if (head === "rect") {
      const r = terms[0][1].split(",").map(Number);
      if (r.length !== 4 || r.some(Number.isNaN)) throw new Error("rect=x,y,width,height in stage points");
      return { kind: "rect", id: null, rect: [frameRect[0] + r[0], frameRect[1] + r[1], r[2], r[3]], matches: 1, all: [], frame: frameRect };
    }
    let found;
    if (head === "nth") found = prev; // `A >> nth=2`: the third match of A
    else if (head === "stage") found = [frame];
    else if (head === "entry") {
      const e = scope.flatMap((s) => (s.id === "canvas-entry" ? [s] : subtree(s).filter((n) => n.id === "canvas-entry")));
      found = e;
    } else {
      found = scope.flatMap((s) => subtree(s)).filter((n) => matches(n, terms));
      // `name=` also finds an element by the text of the text it contains (a button's label).
      if (!found.length && terms.some(([k]) => k === "name")) {
        const want = terms.find(([k]) => k === "name")[1];
        found = scope.flatMap((s) => subtree(s)).filter((n) => matches(n, terms.filter(([k]) => k !== "name")) && subtree(n).some((c) => textOf(c) === want));
      }
    }
    const nth = Number(terms.find(([k]) => k === "nth")?.[1] ?? 0);
    found = found.filter((n) => rects.has(n.id));
    if (!found.length) throw new Error(`nothing on the stage matches ${JSON.stringify(parts.slice(0, pi + 1).map((t) => t.map(([k, v]) => (v ? `${k}=${v}` : k)).join(" ")).join(" >> "))}`);
    if (pi === parts.length - 1) {
      const n = found[Math.min(nth, found.length - 1)];
      result = { kind: "element", id: n.id, node: n, rect: rects.get(n.id).rect, drawn: rects.get(n.id), matches: found.length, all: found.map((f) => ({ id: f.id, rect: rects.get(f.id).rect })) };
    } else { scope = [found[Math.min(nth, found.length - 1)]]; prev = found; }
  }
  // The entry is the union of what it rendered, not the padded box around it.
  if (result.id === "canvas-entry") {
    const kids = (result.node.children ?? []).map((c) => rects.get(c.id)?.rect).filter(Boolean);
    if (kids.length) {
      const x0 = Math.min(...kids.map((r) => r[0])), y0 = Math.min(...kids.map((r) => r[1]));
      const x1 = Math.max(...kids.map((r) => r[0] + r[2])), y1 = Math.max(...kids.map((r) => r[1] + r[3]));
      result.rect = [x0, y0, x1 - x0, y1 - y0];
    }
  }
  result.frame = frameRect;
  return result;
}
