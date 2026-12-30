// The build step for styled components: the class strings of Tiwi templates become compiled
// style objects.
//
//   const Card = tiwi.view`p-2 bg-surface ${{ isUrgent: "shadow-red-200", size: { sm: "p-1" } }}`;
//   ->
//   __tiwiReg({"\0a1b2:0": {pt: 8, ...}, "\0a1b2:1": {shadow: [...]}, "\0a1b2:2": {pt: 4, ...}});
//   const Card = tiwi.view`\0a1b2:0${{ isUrgent: "\0a1b2:1", size: { sm: "\0a1b2:2" } }}`;
//
// The tagged template stays a tagged template, so Tiwi's own component code runs unchanged: only
// each class string becomes a token, and the merge (src/index.ts) looks tokens up. No class is
// parsed at run time. Each class string is overwritten in place, so source maps stay exact.
//
// Context rule. Tailwind combines some classes through CSS variables: `shadow-red-200` only sets
// the colour of a shadow that `shadow-md` defines; `ring-accent` the colour of `ring-2`; `from-*`
// and `to-*` the stops of `bg-linear-*`. A variant string compiled alone would lose them. So every
// string of a component (each base segment, each variant value) is resolved together with the
// component's base classes and those of the component it extends, in this module or another:
// style(base ++ part), restricted to what the part sets itself plus what differs from style(base).
//
// Extension across modules: `tiwi(Base)` where Base is imported is followed to Base's module (a
// relative import or a workspace package), which is parsed for its definitions. The files read
// are returned as `deps`, so the plugins rebuild an extending module when its base changes.
import { createHash } from "node:crypto";
import { relative } from "node:path";
import { LOST, NESTED, PARTED } from "./resolve.mjs";
import { TIWI_MODULE, walk, tokens, tiwiTags, styledTag, baseClassesOf, variantsOf } from "./tiwi-syntax.mjs";
import { createModuleIndex } from "./tiwi-modules.mjs";

// What this module exported before it was split, from where it now lives.
export { TIWI_MODULE, tiwiTags } from "./tiwi-syntax.mjs";
export { createModuleIndex } from "./tiwi-modules.mjs";

function lineCol(code, offset) {
  let line = 1, col = 1;
  for (let i = 0; i < offset && i < code.length; i++) {
    if (code.charCodeAt(i) === 10) { line++; col = 1; } else col++;
  }
  return { line, column: col };
}

const eq = (a, b) => JSON.stringify(a) === JSON.stringify(b);

/** Properties of `both` that the part sets itself or that differ from the context alone. */
export function pickInContext(both, own, ctx) {
  const out = {};
  for (const k of new Set([...Object.keys(own), ...Object.keys(both)])) {
    if (!(k in both)) continue;
    if (NESTED.has(k) && both[k] && typeof both[k] === "object") {
      const sub = pickInContext(both[k], own[k] ?? {}, ctx[k] ?? {});
      if (Object.keys(sub).length) out[k] = sub;
    } else if (k in own || !eq(both[k], ctx[k])) out[k] = both[k];
  }
  return out;
}

/**
 * Whether a class sets nothing alone and changes nothing in any of the lists it is compiled in
 * (`shadow-red-200` with no shadow, `from-50%` with no gradient): Tailwind would draw nothing
 * either, so it is a mistake. `res` resolves a list of classes.
 */
export function isIdle(cls, lists, res) {
  const alone = res([cls]);
  if (Object.keys(alone.style).length || alone.issues.length) return false;
  return lists.every((list) => eq(res(list).style, res(list.filter((c) => c !== cls)).style));
}
export const IDLE = "has no effect: alone and with the classes it is compiled with it sets nothing (a color, a width or a position whose shadow, ring or gradient is missing, or is written in another variant or another string: write them together)";

/** A style with a part laid over it, as they are merged when a component renders. */
function over(style, part) {
  const out = { ...style };
  for (const [k, v] of Object.entries(part)) out[k] = NESTED.has(k) ? over(out[k] ?? {}, v) : v;
  return out;
}

/** The paths of the properties that differ between two styles (`motion`, `dark.abs`). */
function differences(a, b, under = "") {
  const out = [];
  for (const k of new Set([...Object.keys(a), ...Object.keys(b)])) {
    if (NESTED.has(k)) out.push(...differences(a[k] ?? {}, b[k] ?? {}, `${under}${k}.`));
    else if (!eq(a[k], b[k])) out.push(under + k);
  }
  return out;
}

/**
 * Two variants that can both be on, `a` declared before `b`, where the two styles laid over each
 * other are not what their classes make together: each gives a part of one value (a transition's
 * time and its curve, two edges), and a variant's value takes the other's part along. Returns the
 * property and a class of each to name, or null.
 */
export function lostBetween(res, ctx, a, b) {
  const base = res(ctx).style;
  const partOf = (cls) => pickInContext(res([...ctx, ...cls]).style, res(cls).style, base);
  const both = res([...ctx, ...a, ...b]);
  if (both.issues.some((i) => a.includes(i.cls) || b.includes(i.cls))) return null;
  const drawn = over(over(base, partOf(a)), partOf(b));
  const [path] = differences(both.style, drawn).filter((p) => p.split(".").at(-1) in PARTED);
  if (path === undefined) return null;
  // A class the property depends on: without it, the two together make something else.
  const read = (style) => path.split(".").reduce((o, k) => o?.[k], style);
  const named = (cls, other) => cls.find((c) => !eq(read(res([...ctx, ...cls.filter((x) => x !== c), ...other]).style), read(both.style))) ?? cls[0];
  return { prop: path.split(".").at(-1), a: named(a, b), b: named(b, a) };
}

const defaultIndex = createModuleIndex();

/**
 * Compiles the styled templates of a parsed module in place, on the caller's MagicString `s`.
 * Returns { count, header, body, deps } (nothing to add when count is 0), pushing diagnostics.
 */
const CACHES = new WeakMap(); // resolver -> (class list -> result)

export function styledPass({ code, id, program, s, resolver, opts = {}, diagnostics, index = defaultIndex }) {
  const tags = tiwiTags(program);
  if (!tags.size) return { count: 0, deps: [] };
  // The name ends up in the bundle. `opts.root` makes it follow from where the module is under
  // that folder, not from where the sources are on this machine.
  const hash = createHash("sha1").update(opts.root ? relative(opts.root, id) : id).digest("hex").slice(0, 6);
  const table = {};
  let n = 0;
  const deps = new Set();
  // Kept across compilations (a hot update recompiles a module whose class lists mostly did not
  // change); results are never mutated.
  let resolveCache = CACHES.get(resolver);
  if (!resolveCache) CACHES.set(resolver, (resolveCache = new Map()));
  if (resolveCache.size > 50000) resolveCache.clear();
  const res = (classes) => {
    const k = classes.join(" ");
    let r = resolveCache.get(k);
    if (!r) resolveCache.set(k, (r = resolver.resolveClasses(classes)));
    return r;
  };
  const at = (offset) => ({ file: id, ...lineCol(code, offset) });
  const report = (offset, level, cls, message) => diagnostics.push({ ...at(offset), level, cls, message });

  /**
   * Compiles one class string (absolute offset `start`) in the context `ctx`; returns a token.
   * `lists`: for a string of the base, every list its classes are compiled in (the whole base's,
   * and each variant's after it); a variant's are its own only.
   */
  const compile = (text, start, ctx, lists) => {
    const toks = tokens(text);
    if (!toks.length) return null;
    const classes = toks.map((t) => t.cls);
    const own = res(classes);
    // Issues come from the classes in their context (`left-2` in a variant is fine when the base
    // says `absolute`), reported for this string's own classes.
    const mine = new Set(classes.map((c) => c.replace(/^!|!$/g, "")));
    // (Once each: the same class may also be in the context.)
    const seen = new Set();
    const inContext = res([...ctx, ...classes]).issues.filter((i) => mine.has(i.cls) && !seen.has(i.cls + i.message) && seen.add(i.cls + i.message));
    for (const i of inContext) {
      const t = toks.find((t) => t.cls === i.cls || t.cls.replace(/^!|!$/g, "") === i.cls) ?? toks[0];
      report(start + t.at, i.level, i.cls, `${i.cls}: ${i.message}`);
    }
    const both = res([...ctx, ...classes]).style;
    const base = res(ctx).style;
    const style = pickInContext(both, own.style, base);
    for (const t of toks) {
      if (!inContext.some((i) => i.cls === t.cls) && isIdle(t.cls, lists ?? [[...ctx, ...classes]], res)) report(start + t.at, "error", t.cls, `${t.cls}: ${IDLE}`);
    }
    const tok = `\u0000${hash}:${n++}`;
    table[tok] = style;
    return tok;
  };

  const isStr = (v) => v && ((v.type === "Literal" && typeof v.value === "string") || (v.type === "TemplateLiteral" && v.expressions.length === 0));
  const strOf = (v) => (v.type === "Literal" ? { text: v.value, start: v.start + 1 } : { text: v.quasis[0].value.cooked ?? "", start: v.start + 1 });
  const known = new Map(); // component name in this module -> its full base classes and its variants
  const imports = new Map(); // local name -> { spec, name }
  for (const st of program.body) {
    if (st.type !== "ImportDeclaration") continue;
    for (const sp of st.specifiers) {
      const imported = sp.type === "ImportDefaultSpecifier" ? "default" : sp.imported?.name ?? sp.imported?.value;
      if (imported) imports.set(sp.local.name, { spec: st.source.value, name: imported });
    }
  }

  const handle = (node, name) => {
    const info = styledTag(node.tag, tags);
    if (!info) return;
    let inherited = [], theirs = []; // the base component's classes and variants
    if (info.base) {
      if (known.has(info.base)) ({ ctx: inherited, variants: theirs } = known.get(info.base));
      else {
        const imp = imports.get(info.base);
        const ctx = imp ? index.importedContext(id, imp.spec, imp.name, deps) : null;
        if (ctx) ({ ctx: inherited, variants: theirs } = ctx);
        else if (opts.verbose) report(info.baseNode.start, "info", info.base, `${info.base} is not a styled component the compiler can see; its classes are not used as context`);
      }
    }
    const ctx = [...inherited, ...baseClassesOf(node)];
    const mine = variantsOf(node);
    const lists = [ctx, ...mine.map((v) => [...ctx, ...v.classes])];
    if (name) known.set(name, { ctx, variants: [...theirs, ...mine] });
    // A base segment is resolved with what comes before it (the base component's classes and the
    // earlier segments); a variant with all of the base.
    const prior = [...inherited];
    for (const q of node.quasi.quasis) {
      const raw = q.value.raw;
      if (!raw.length) continue;
      // The element's span is its raw text (ESTree); check, as parsers differ on this.
      const start = code.slice(q.start, q.start + raw.length) === raw ? q.start : code.indexOf(raw, q.start);
      const tok = compile(q.value.cooked ?? "", start, [...prior], lists);
      prior.push(...tokens(q.value.cooked ?? "").map((t) => t.cls));
      s.overwrite(start, start + raw.length, tok ? JSON.stringify(tok).slice(1, -1) : "", { contentOnly: true });
    }
    const variants = []; // { group, classes, start } in the order declared, as they are merged
    const compileVariant = (group, v) => {
      const { text, start } = strOf(v);
      const before = diagnostics.length;
      s.overwrite(v.start, v.end, JSON.stringify(compile(text, start, ctx) ?? ""), { contentOnly: true });
      // One with an error of its own is not looked at again beside the others.
      if (diagnostics.length === before) variants.push({ group, classes: tokens(text).map((t) => t.cls), start });
    };
    // Tiwi looks a value up by name: a number passed for `2: …` finds nothing, and nothing says so.
    const isNumber = (key) => {
      if (key.type !== "Literal" || typeof key.value !== "number") return false;
      report(key.start, "error", "", `a variant's key is a name, and ${key.value} is a number: write a word for it`);
      return true;
    };
    for (const e of node.quasi.expressions) {
      if (e.type !== "ObjectExpression") {
        report(e.start, "error", code.slice(e.start, e.end), `variant definition \`${code.slice(e.start, e.end).slice(0, 40)}\` is not an object literal: its classes cannot be compiled (write the object inside the template)`);
        continue;
      }
      for (const p of e.properties) {
        if (p.type !== "Property" || p.computed) {
          report(p.start, "error", "", "a computed or spread variant cannot be compiled");
          continue;
        }
        const key = p.key.type === "Identifier" ? p.key.name : p.key.value;
        if (key === "$defaultVariants" || isNumber(p.key)) continue;
        if (isStr(p.value)) compileVariant(key, p.value);
        else if (p.value.type === "ObjectExpression") {
          for (const g of p.value.properties) {
            if (g.type !== "Property" || g.computed || !isStr(g.value)) {
              report(g.start, "error", "", `a value of variant "${key}" is not a class string: it cannot be compiled`);
              continue;
            }
            if (!isNumber(g.key)) compileVariant(key, g.value);
          }
        } else report(p.value.start, "error", "", `variant "${key}" is neither a class string nor a group of class strings`);
      }
    }
    // Two values of one group are never on together. A base component's are merged before these.
    variants.forEach((b, i) => {
      for (const a of [...theirs, ...variants.slice(0, i)]) {
        if (a.group === b.group) continue;
        const lost = lostBetween(res, ctx, a.classes, b.classes);
        if (lost) report(b.start, "error", lost.b, LOST(lost.a, lost.b, lost.prop));
      }
    });
  };

  walk(program, (node) => {
    if (node.type === "VariableDeclarator" && node.init?.type === "TaggedTemplateExpression" && node.id.type === "Identifier") {
      handle(node.init, node.id.name);
      return false;
    }
    if (node.type === "TaggedTemplateExpression") {
      handle(node, null);
      return false;
    }
  });

  if (n === 0) return { count: 0, deps: [...deps] };
  // Fast Refresh: a component made by a tagged template is not one the refresh transforms
  // register (they know function components and HOC calls), so an edit would give it a new
  // identity and remount everything under it, losing state. Register the module's top-level
  // styled components under their names, with whichever registration function the dev setup
  // provides: `$RefreshReg$` (Vite's React plugin) or `__kit_reg` (our dev runner).
  const names = [];
  for (let st of program.body) {
    if (st.type === "ExportNamedDeclaration" && st.declaration) st = st.declaration;
    if (st.type !== "VariableDeclaration") continue;
    for (const d of st.declarations) {
      if (d.id.type === "Identifier" && /^[A-Z]/.test(d.id.name) && d.init?.type === "TaggedTemplateExpression" && styledTag(d.init.tag, tags)) names.push(d.id.name);
    }
  }
  const footer = names.length
    ? `\nif (typeof __kit_reg === "function") { ${names.map((x) => `__kit_reg(${x}, ${JSON.stringify(x)});`).join(" ")} }` +
      ` else if (typeof $RefreshReg$ === "function") { ${names.map((x) => `$RefreshReg$(${x}, ${JSON.stringify(x)});`).join(" ")} }\n`
    : "";
  return {
    count: n,
    header: `import { __tiwiReg } from "${TIWI_MODULE}";\n`,
    body: `__tiwiReg(${JSON.stringify(table)});\n`,
    footer,
    deps: [...deps],
    table,
  };
}
