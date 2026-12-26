// The compile step: `className` strings in TSX become constant style objects (our style
// properties, crates/core/src/style.rs).
//
//   <view className="px-4 py-2 rounded-lg">        ->  <view tw={__tw0}>
//   <view className={cn("p-2", on && "bg-sky-500")}> ->  <view tw={__twm(__tw1, on && __tw2)}>
//   <Button className="mt-2">                        ->  <Button className={__tw3}>  (passed on to a host element)
//   const card = tw`rounded-xl shadow-lg`            ->  const card = __tw4
//
// Constants are hoisted to module scope, so a static class list costs nothing per render. A
// string the compiler cannot see (a variable, a class built from pieces) is reported with its
// file, line and column; at run time it is looked up in a table of the module's classes.
//
// Styled components (`tiwi.view\`...\``) are compiled by tiwi-transform.mjs in the same pass, on
// the same source, so one source map covers both; so are messages (`<Tr>` and `t`, by
// @rouge-kit/intl's transform).
//
// Bundler-neutral: `transformSource(code, id, resolver)` is plain JavaScript. plugins.mjs wraps it
// for Vite, esbuild and Bun.
import { parseSync } from "oxc-parser";
import MagicString from "magic-string";
import { IDLE, isIdle, styledPass, TIWI_MODULE } from "./tiwi-transform.mjs";
import { intlPass, INTL_MODULE, unwrappedTextPass } from "@rouge-kit/intl/transform";

const HELPERS = new Set(["cn", "clsx", "classNames", "cx", "twMerge", "classnames"]);

function lineCol(code, offset) {
  let line = 1, col = 1;
  for (let i = 0; i < offset && i < code.length; i++) {
    if (code.charCodeAt(i) === 10) { line++; col = 1; } else col++;
  }
  return { line, column: col };
}

function walk(node, fn, parent = null) {
  if (!node || typeof node.type !== "string") return;
  if (fn(node, parent) === false) return;
  for (const k in node) {
    if (k === "parent") continue;
    const v = node[k];
    if (Array.isArray(v)) for (const c of v) { if (c && typeof c.type === "string") walk(c, fn, node); }
    else if (v && typeof v.type === "string") walk(v, fn, node);
  }
}

export function transformSource(code, id, resolver, opts = {}) {
  if (!/className|tw`/.test(code) && !code.includes(TIWI_MODULE) && !code.includes(INTL_MODULE)) return null;
  const lang = id.endsWith(".tsx") ? "tsx" : id.endsWith(".ts") ? "ts" : id.endsWith(".jsx") ? "jsx" : "js";
  const { program, errors } = parseSync(id, code, { lang, sourceType: "module" });
  if (errors?.length) return null; // let the real compiler report syntax errors
  const s = new MagicString(code);
  const diagnostics = [];
  const styled = styledPass({ code, id, program, s, resolver, opts, diagnostics, index: opts.index });
  const consts = new Map(); // normalised class list -> name
  const decls = [];
  const single = new Map();
  let usesMerge = false, usesReg = false;
  const where = (node) => ({ file: id, ...lineCol(code, node.start) });

  const constFor = (str, node) => {
    const classes = str.split(/\s+/).filter(Boolean);
    const key = classes.join(" ");
    if (!key) return "undefined";
    if (consts.has(key)) return consts.get(key);
    const { style, issues } = resolver.resolveClasses(classes);
    for (const i of issues) {
      if (i.level === "info" && !opts.verbose) continue;
      diagnostics.push({ ...where(node), level: i.level, cls: i.cls, message: `${i.cls}: ${i.message}` });
    }
    for (const c of new Set(classes)) {
      if (!issues.some((i) => i.cls === c) && isIdle(c, [classes], resolver.resolveClasses)) diagnostics.push({ ...where(node), level: "error", cls: c, message: `${c}: ${IDLE}` });
      if (!single.has(c)) single.set(c, null);
    }
    const name = `__tw${consts.size}`;
    consts.set(key, name);
    decls.push(`const ${name} = ${JSON.stringify(style)};`);
    return name;
  };

  const src = (n) => code.slice(n.start, n.end);
  const isStr = (n) => n && (n.type === "Literal" && typeof n.value === "string");

  /** Compiles an expression that yields classes; returns code, or null if it is dynamic. */
  const compile = (n) => {
    if (!n) return "undefined";
    if (isStr(n)) return constFor(n.value, n);
    switch (n.type) {
      case "TemplateLiteral": {
        if (n.expressions.length === 0) return constFor(n.quasis[0].value.cooked ?? "", n);
        const parts = [];
        const glued = n.quasis.find((q, i) => {
          const text = q.value.cooked ?? "";
          return (i > 0 && !/^\s/.test(text) && text.length > 0) || (i < n.expressions.length && !/\s$/.test(text) && text.length > 0);
        });
        if (glued) {
          diagnostics.push({ ...where(glued), level: "warning", cls: src(n), message: `a class is built from pieces at run time (${src(n).slice(0, 50)}): it cannot be compiled; write each full class name` });
          usesMerge = usesReg = true;
          return `__twm(${src(n)})`;
        }
        n.quasis.forEach((q, i) => {
          const text = q.value.cooked ?? "";
          if (text.trim()) parts.push(constFor(text, q));
          if (i < n.expressions.length) parts.push(compile(n.expressions[i]) ?? dyn(n.expressions[i]));
        });
        usesMerge = true;
        return `__twm(${parts.join(", ")})`;
      }
      case "ConditionalExpression":
        return `(${src(n.test)} ? ${compile(n.consequent) ?? dyn(n.consequent)} : ${compile(n.alternate) ?? dyn(n.alternate)})`;
      case "LogicalExpression":
        if (n.operator === "&&") return `(${src(n.left)} && ${compile(n.right) ?? dyn(n.right)})`;
        return `(${compile(n.left) ?? dyn(n.left)} ${n.operator} ${compile(n.right) ?? dyn(n.right)})`;
      case "ParenthesizedExpression":
        return compile(n.expression);
      case "CallExpression": {
        if (n.callee.type === "Identifier" && HELPERS.has(n.callee.name)) {
          usesMerge = true;
          const args = n.arguments.map((a) => {
            if (a.type === "ObjectExpression") {
              return a.properties.map((p) => {
                const k = p.key?.type === "Literal" ? p.key.value : p.key?.name;
                if (p.computed || typeof k !== "string") return dyn(p);
                return `(${src(p.value)} && ${constFor(k, p.key)})`;
              }).join(", ");
            }
            if (a.type === "ArrayExpression") return a.elements.map((e) => compile(e) ?? dyn(e)).join(", ");
            return compile(a) ?? dyn(a);
          });
          return `__twm(${args.join(", ")})`;
        }
        return null;
      }
      case "Identifier":
        if (n.name === "undefined") return "undefined";
        return null;
      default:
        return null;
    }
  };

  /** A value only known at run time: passed through `__twm`, which accepts compiled values. */
  const dyn = (n) => {
    usesMerge = true;
    usesReg = true;
    const passThrough = n.type === "Identifier" || (n.type === "MemberExpression" && !n.computed);
    diagnostics.push({ ...where(n), level: passThrough ? "info" : "warning", cls: src(n),
      message: passThrough
        ? `className={${src(n)}} is passed through: fine if it holds compiled classes (a className prop compiled at its use site)`
        : `className expression \`${src(n).slice(0, 60)}\` cannot be analysed at build time; its classes are looked up at run time` });
    return `__twm(${src(n)})`;
  };

  walk(program, (n) => {
    if (n.type === "JSXOpeningElement") {
      const tag = n.name.type === "JSXIdentifier" ? n.name.name : null;
      const host = tag && /^[a-z]/.test(tag);
      for (const a of n.attributes) {
        if (a.type !== "JSXAttribute" || a.name.name !== "className") continue;
        let out;
        if (a.value == null) continue;
        if (isStr(a.value)) out = constFor(a.value.value, a.value);
        else if (a.value.type === "JSXExpressionContainer") out = compile(a.value.expression) ?? dyn(a.value.expression);
        else continue;
        s.overwrite(a.start, a.end, `${host ? "tw" : "className"}={${out}}`);
      }
    }
    if (n.type === "TaggedTemplateExpression" && n.tag.type === "Identifier" && n.tag.name === "tw") {
      s.overwrite(n.start, n.end, compile(n.quasi) ?? dyn(n.quasi));
      return false;
    }
  });

  // Messages (@rouge-kit/intl): each <Tr> and t becomes a message value, on this parse, after the
  // class passes, so that an element kept beside a message holds its compiled classes.
  const intl = intlPass({ code, id, program, s, diagnostics });
  // Text written outside a message: an error in the component library, a warning in an app
  // (unwrappedLevel in @rouge-kit/intl/transform).
  unwrappedTextPass({ code, id, program, diagnostics });

  if (consts.size === 0 && !usesMerge && !styled.count && !intl.count) return { code, map: null, diagnostics, deps: styled.deps };
  let header = (styled.header ?? "") + intl.header;
  if (usesMerge || usesReg) header += `import { twm as __twm, twreg as __twreg } from "@rouge-kit/style/runtime";\n`;
  let lastImport = 0;
  for (const st of program.body) if (st.type === "ImportDeclaration") lastImport = st.end;
  let body = (styled.body ?? "") + (decls.length ? decls.join("\n") + "\n" : "");
  if (usesReg) {
    // Single-class table of this module, for strings only known at run time. As Tailwind scans
    // sources for candidates, every string literal of the module counts (so `const TONE =
    // ["bg-rose-400", ...]` works); a token Tailwind does not know is simply not a class.
    walk(program, (n) => {
      const text = isStr(n) ? n.value : n.type === "TemplateElement" ? n.value.cooked ?? "" : null;
      if (text == null || text.length > 2000) return;
      for (const c of text.split(/\s+/)) if (c && /^[!a-z0-9@\-\[(]/i.test(c) && !single.has(c)) single.set(c, null);
    });
    const t = {};
    for (const c of single.keys()) {
      const { style, issues } = resolver.resolveClasses([c]);
      if (!issues.some((i) => i.level === "error") && Object.keys(style).length) t[c] = style;
    }
    body += `__twreg(${JSON.stringify(t)});\n`;
  }
  s.prepend(header);
  s.appendLeft(lastImport, (lastImport ? "\n" : "") + body);
  if (styled.footer) s.append(styled.footer);
  return { code: s.toString(), map: s.generateMap({ hires: true, source: id, includeContent: true }), diagnostics, deps: styled.deps };
}

export function formatDiagnostic(d) {
  return `${d.file}:${d.line}:${d.column}: ${d.level}: ${d.message}`;
}
