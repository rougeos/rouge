// The build step for styled components: Tiwi templates become compiled style objects.
//
//   const Card = tiwi.view`p-2 bg-surface ${{ isUrgent: "shadow-red-200", size: { sm: "p-1" } }}`;
//   ->
//   __tiwiReg({"\0a1b2:0": {pt: 8, ...}, "\0a1b2:1": {shadow: [...]}, "\0a1b2:2": {pt: 4, ...}});
//   const Card = tiwi.view`\0a1b2:0${{ isUrgent: "\0a1b2:1", size: { sm: "\0a1b2:2" } }}`;
//
// The tagged template stays a tagged template, so Tiwi's own component code runs unchanged: only
// each class string becomes a token, and the merge (src/index.ts) looks tokens up. No class is
// parsed at run time.
//
// Context rule. Tailwind combines some classes through CSS variables: `shadow-red-200` only sets
// the colour of a shadow that `shadow-md` defines; `ring-accent` the colour of `ring-2`; `from-*`
// and `to-*` the stops of `bg-linear-*`. A variant string compiled alone would lose them. So every
// string of a component (each base segment, each variant value) is resolved in the context of
// the component's base classes (and those of the component it extends, when that is declared in
// the same module): style(base ++ part), restricted to the properties the part sets on its own
// plus those whose value differs from style(base). A class that contributes nothing even in
// context is reported.
//
// Bundler-neutral: `transformStyled(code, id, resolver, opts)`; plugins.mjs wraps it.
import { parseSync } from "oxc-parser";
import MagicString from "magic-string";
import { createHash } from "node:crypto";

const NESTED = new Set(["hover", "press", "focus", "disabled", "dark", "sm", "md", "lg", "xl", "xxl"]);

function lineCol(code, offset) {
  let line = 1, col = 1;
  for (let i = 0; i < offset && i < code.length; i++) {
    if (code.charCodeAt(i) === 10) { line++; col = 1; } else col++;
  }
  return { line, column: col };
}

function walk(node, fn) {
  if (!node || typeof node.type !== "string") return;
  if (fn(node) === false) return;
  for (const k in node) {
    if (k === "parent") continue;
    const v = node[k];
    if (Array.isArray(v)) for (const c of v) { if (c && typeof c.type === "string") walk(c, fn); }
    else if (v && typeof v.type === "string") walk(v, fn);
  }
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

/** Class tokens of a string with their offsets in it. */
function tokens(text) {
  const out = [];
  const re = /\S+/g;
  let m;
  while ((m = re.exec(text))) out.push({ cls: m[0], at: m.index });
  return out;
}

export function transformStyled(code, id, resolver, opts = {}) {
  if (!code.includes("tiwi-rune")) return null;
  const lang = id.endsWith(".tsx") ? "tsx" : id.endsWith(".ts") ? "ts" : id.endsWith(".jsx") ? "jsx" : "js";
  const { program, errors } = parseSync(id, code, { lang, sourceType: "module" });
  if (errors?.length) return null;

  const tags = new Set();
  for (const st of program.body) {
    if (st.type !== "ImportDeclaration" || st.source.value !== "tiwi-rune") continue;
    for (const sp of st.specifiers) {
      const imported = sp.imported?.name ?? sp.imported?.value;
      if (sp.type === "ImportDefaultSpecifier" || ["tiwi", "tw", "default"].includes(imported)) tags.add(sp.local.name);
    }
  }
  if (!tags.size) return null;

  const s = new MagicString(code);
  const hash = createHash("sha1").update(id).digest("hex").slice(0, 6);
  const table = {};
  let n = 0;
  const diagnostics = [];
  const known = new Map(); // component name -> its base classes (for extension in this module)
  const resolveCache = new Map();
  const res = (classes) => {
    const k = classes.join(" ");
    let r = resolveCache.get(k);
    if (!r) resolveCache.set(k, (r = resolver.resolveClasses(classes)));
    return r;
  };
  const at = (offset) => ({ file: id, ...lineCol(code, offset) });

  /** Compiles one class string (absolute offset `start`) in the context `ctx`; returns a token. */
  const compile = (text, start, ctx) => {
    const toks = tokens(text);
    if (!toks.length) return null;
    const classes = toks.map((t) => t.cls);
    const own = res(classes);
    for (const i of own.issues) {
      if (i.level === "info" && !opts.verbose) continue;
      const t = toks.find((t) => t.cls === i.cls || t.cls.replace(/^!|!$/g, "") === i.cls) ?? toks[0];
      diagnostics.push({ ...at(start + t.at), level: i.level, cls: i.cls, message: `${i.cls}: ${i.message}` });
    }
    const both = res([...ctx, ...classes]).style;
    const base = res(ctx).style;
    const style = pickInContext(both, own.style, base);
    // A class with no effect alone and none in context (e.g. `shadow-red-200` with no shadow).
    for (const t of toks) {
      if (own.issues.some((i) => i.cls === t.cls)) continue;
      const alone = res([t.cls]);
      if (Object.keys(alone.style).length || alone.issues.length) continue;
      const rest = [...ctx, ...classes].filter((c) => c !== t.cls);
      const withCtx = pickInContext(res([...rest, t.cls]).style, {}, res(rest).style);
      if (!Object.keys(withCtx).length)
        diagnostics.push({ ...at(start + t.at), level: "warning", cls: t.cls,
          message: `${t.cls}: has no effect here: alone and with this component's base classes it sets nothing (a colour without its shadow, ring or gradient, or the reverse)` });
    }
    const tok = `\u0000${hash}:${n++}`;
    table[tok] = style;
    return tok;
  };

  const isStr = (v) => v && ((v.type === "Literal" && typeof v.value === "string") || (v.type === "TemplateLiteral" && v.expressions.length === 0));
  const strOf = (v) => (v.type === "Literal" ? { text: v.value, start: v.start + 1 } : { text: v.quasis[0].value.cooked ?? "", start: v.start + 1 });

  const styledTag = (tag) => {
    if (tag.type === "MemberExpression" && !tag.computed && tag.object.type === "Identifier" && tags.has(tag.object.name)) return { base: null };
    if (tag.type === "CallExpression" && tag.callee.type === "Identifier" && tags.has(tag.callee.name)) {
      const a = tag.arguments[0];
      return { base: a?.type === "Identifier" ? a.name : null };
    }
    return null;
  };

  const handle = (n, name) => {
    const info = styledTag(n.tag);
    if (!info) return;
    const quasis = n.quasi.quasis;
    const baseClasses = quasis.flatMap((q) => tokens(q.value.cooked ?? "").map((t) => t.cls));
    const ctx = [...(info.base && known.has(info.base) ? known.get(info.base) : []), ...baseClasses];
    if (name) known.set(name, ctx);
    quasis.forEach((q) => {
      const raw = q.value.raw;
      if (!raw.length) return;
      // The element's span is its raw text (ESTree); check, as parsers differ on this.
      const start = code.slice(q.start, q.start + raw.length) === raw ? q.start : code.indexOf(raw, q.start);
      const tok = compile(q.value.cooked ?? "", start, ctx);
      s.overwrite(start, start + raw.length, tok ? JSON.stringify(tok).slice(1, -1) : "", { contentOnly: true });
    });
    for (const e of n.quasi.expressions) {
      if (e.type !== "ObjectExpression") {
        diagnostics.push({ ...at(e.start), level: "warning", cls: code.slice(e.start, e.end),
          message: `variant definition \`${code.slice(e.start, e.end).slice(0, 40)}\` is not an object literal: its classes cannot be compiled (write the object inside the template)` });
        continue;
      }
      for (const p of e.properties) {
        if (p.type !== "Property" || p.computed) continue;
        const key = p.key.type === "Identifier" ? p.key.name : p.key.value;
        if (key === "$defaultVariants") continue;
        if (isStr(p.value)) {
          const { text, start } = strOf(p.value);
          const tok = compile(text, start, ctx);
          s.overwrite(p.value.start, p.value.end, JSON.stringify(tok ?? ""));
        } else if (p.value.type === "ObjectExpression") {
          for (const g of p.value.properties) {
            if (g.type !== "Property" || g.computed) continue;
            if (!isStr(g.value)) {
              diagnostics.push({ ...at(g.value.start), level: "warning", cls: "", message: "variant value is not a string literal: it cannot be compiled" });
              continue;
            }
            const { text, start } = strOf(g.value);
            const tok = compile(text, start, ctx);
            s.overwrite(g.value.start, g.value.end, JSON.stringify(tok ?? ""));
          }
        } else {
          diagnostics.push({ ...at(p.value.start), level: "warning", cls: "", message: `variant "${key}" is neither a class string nor a group of class strings` });
        }
      }
    }
  };

  walk(program, (node) => {
    if (node.type === "VariableDeclarator" && node.init?.type === "TaggedTemplateExpression" && node.id.type === "Identifier") {
      handle(node.init, node.id.name);
      walk(node.init.tag, () => {});
      return false;
    }
    if (node.type === "TaggedTemplateExpression") {
      handle(node, null);
      return false;
    }
  });

  if (n === 0) return { code, map: null, diagnostics };
  let lastImport = 0;
  for (const st of program.body) if (st.type === "ImportDeclaration") lastImport = st.end;
  s.prepend(`import { __tiwiReg } from "tiwi-rune";\n`);
  s.appendLeft(lastImport, `${lastImport ? "\n" : ""}__tiwiReg(${JSON.stringify(table)});\n`);
  return { code: s.toString(), map: s.generateMap({ hires: true, source: id, includeContent: true }), diagnostics, table };
}
