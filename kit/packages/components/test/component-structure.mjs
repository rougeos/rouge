// The component structure (kit/docs/component-style.md, D94), judged by machine: what a parse of
// one file can tell. Used by component-structure.test.mjs, and run by hand for the audit:
//
//   node packages/components/test/component-structure.mjs           a table of every component file
//
// The rules judged here, exactly:
//
// - class strings, in the renderer's own components (`packages/react`): a caller's `className`
//   passed on whole to the host element, `className={className}`, is allowed, since that element
//   is where a caller's classes land; elsewhere a look goes through a named style.
// - sections: the separators `//`, `// Name.`, `//` (Name one of Types, Constants, Props, Style,
//   Component) appear at most once each and in that order. A file that declares a `…Props`
//   interface or type has `// Props.` and declares them all in it; a file that declares Tiwi
//   components has `// Style.` and declares them all in it; a file with function components has
//   `// Component.` and declares them all in it.
// - class strings: no `className` on a host element (a lower-case tag: `view`, `text`, `scroll`
//   ...); on a component, `className` is one class written as a plain string.
// - one utility a line: every line of a Tiwi template, and of each class string in its variants,
//   holds at most one class.
// - booleans: a field of a `…Props` interface, or of the type literals a `…Props` type alias is
//   made of, whose type is boolean (`true`, `false`, with or without `undefined`), and a boolean
//   parameter of a function type there, is a predicate: its name begins with one of PREDICATE's
//   verbs followed by a capital. Inherited fields are judged where they are declared, when that
//   declaration is a `…Props` too.
// - variant keys: a key of a Tiwi template's variants object is a style word (`selected`,
//   `framed`), not a predicate: its name does not begin with one of PREDICATE's verbs followed by
//   a capital. The prop that drives it carries the predicate (`$selected={isSelected}`).
// - spreads: no `{...x}` in JSX and no `...rest` in an object pattern of a function's parameter or
//   of a declaration from `props`. Two exceptions, one question open for the owner: the result
//   of the `pressable()` helper may be spread (`{...pressable(…)}`, or a const holding it), and so
//   may a menu's trigger props: the parameter of the function given as `trigger` or `title`,
//   spread once onto one element inside it (`trigger={(t) => <Button {...t}>…}`), while the
//   menu's trigger interface hands them over as one object. The question is with the owner, with
//   a proposal (a `useMenuTrigger()` hook, docs/component-style.md); the exception goes when the
//   interface changes.
// - static parts: no `Name.Part = …` and no `Object.assign(Name, …)`.
// - exports: the exported components of a file are one component named after the file (in lower
//   camel case: `iconButton.tsx` exports `IconButton`; `.canvas` in the name is left out of the
//   comparison) and its parts, whose names begin with the component's name followed by a capital
//   (`DialogTitle` in `dialog.tsx`). A file that exports no component (a canvas entry file, an
//   app's start file) has no rule here. A component is a PascalCase function, a const holding
//   an arrow or function expression, `memo(…)` or `forwardRef(…)`, or a Tiwi component; a
//   canvas `entry(…)` is not one.
// - shape: a function component is `const Name: FC<…> = props => { const { … } = props; … }`
//   (`FC` without props and no parameter when it takes none), or a function declaration with
//   type parameters. A generic component that is memoised is exactly
//   `const Name = memo(NameBody) as typeof NameBody`, with `NameBody` such a declaration in the
//   same file.
//
// Counted for the audit only, not judged by the check: `null` written for an absent value, and
// optional props (booleans and `children` aside) that every call site in kit/ passes.
//
// Controllers (kit/docs/app-structure.md, "Naming and files"), judged by `analyzeControllers` on
// every `.ts` and `.tsx` file that imports `controller` from `@rouge-kit/react`: the file declares
// exactly one, written `export const useName = controller(function useName(…) { … })`, and the
// file is `useName.ts`.
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative, basename } from "node:path";
import { parseSync } from "oxc-parser";

export const kit = join(new URL(".", import.meta.url).pathname, "../../..");

const SECTIONS = ["Types", "Constants", "Props", "Style", "Component"];
const PREDICATE = /^(is|are|was|were|has|have|had|does|do|did|can|could|should|would|will|must|may|might|owns|needs|wants|allows|shows|keeps|uses|accepts|contains|includes)[A-Z0-9]/;
const PASCAL = /^[A-Z](?=.*[a-z])/;

/** Every `.tsx` file of kit/ outside dependencies and build output, as paths relative to kit/
 *  (with `exts`, the files with those endings instead). */
export function componentFiles(dir = kit, out = [], exts = [".tsx"]) {
  for (const n of readdirSync(dir).sort()) {
    if (n === "node_modules" || n === "dist" || n === "target" || n === "build" || n.startsWith(".")) continue;
    const p = join(dir, n);
    if (statSync(p).isDirectory()) componentFiles(p, out, exts);
    else if (exts.some((e) => n.endsWith(e)) && !n.endsWith(".d.ts")) out.push(relative(kit, p));
  }
  return out;
}

function walk(node, fn, parent) {
  if (!node || typeof node.type !== "string") return;
  if (fn(node, parent) === false) return;
  for (const k in node) {
    if (k === "parent") continue;
    const v = node[k];
    if (Array.isArray(v)) for (const c of v) { if (c && typeof c.type === "string") walk(c, fn, node); }
    else if (v && typeof v.type === "string") walk(v, fn, node);
  }
}

const unwrap = (n) => (n && (n.type === "TSAsExpression" || n.type === "TSSatisfiesExpression" || n.type === "ParenthesizedExpression") ? unwrap(n.expression) : n);
const calleeName = (c) => (c.type === "Identifier" ? c.name : c.type === "MemberExpression" && !c.computed ? c.property.name : undefined);

/** `tiwi.view\`…\`` or `tiwi(Base)\`…\``. */
function isTiwiTag(tag) {
  if (tag.type === "MemberExpression") return tag.object.type === "Identifier" && tag.object.name === "tiwi";
  if (tag.type === "CallExpression") return tag.callee.type === "Identifier" && tag.callee.name === "tiwi";
  return false;
}

/** What a top-level binding is: "function" (a function component), "tiwi", or undefined. */
function kindOf(init) {
  const n = unwrap(init);
  if (!n) return undefined;
  if (n.type === "ArrowFunctionExpression" || n.type === "FunctionExpression") return "function";
  if (n.type === "TaggedTemplateExpression" && isTiwiTag(n.tag)) return "tiwi";
  if (n.type === "CallExpression" && ["memo", "forwardRef"].includes(calleeName(n.callee))) return "function";
  return undefined;
}

/** `const Name = memo(NameBody) as typeof NameBody`: a memoised generic component, whose body
 *  is a generic function declaration of the file (checked as a component of its own). */
function isMemoOfBody(d, name) {
  const init = d.init;
  if (init?.type !== "TSAsExpression") return false;
  const call = init.expression, t = init.typeAnnotation, body = `${name}Body`;
  return call.type === "CallExpression" && calleeName(call.callee) === "memo" && call.arguments.length === 1
    && call.arguments[0].type === "Identifier" && call.arguments[0].name === body
    && t.type === "TSTypeQuery" && t.exprName.type === "Identifier" && t.exprName.name === body;
}

const isBooleanType = (t) => {
  if (!t) return false;
  if (t.type === "TSBooleanKeyword") return true;
  if (t.type === "TSLiteralType" && typeof t.literal.value === "boolean") return true;
  if (t.type === "TSUnionType") {
    const rest = t.types.filter((x) => x.type !== "TSUndefinedKeyword" && x.type !== "TSNullKeyword");
    return rest.length > 0 && rest.every(isBooleanType);
  }
  return false;
};

const classCount = (s) => s.split(/\s+/).filter(Boolean).length;

/** Lines of a class string holding more than one class. */
const crowdedLines = (s) => s.split("\n").filter((l) => classCount(l) > 1).length;

/** The members of an interface, or of the type literals a type alias is made of (`A & ({…} | {…})`). */
function propsMembers(st) {
  if (st.type === "TSInterfaceDeclaration") return st.body.body;
  if (st.type !== "TSTypeAliasDeclaration") return undefined;
  const literals = (t) => t.type === "TSTypeLiteral" ? t.members
    : t.type === "TSUnionType" || t.type === "TSIntersectionType" ? t.types.flatMap(literals)
    : t.type === "TSParenthesizedType" ? literals(t.typeAnnotation) : [];
  return literals(st.typeAnnotation);
}

/**
 * The file at `path` (relative to kit/) against the rules. Returns the broken rules as
 * `rule: detail` strings, the counts behind them, and what the audit needs across files.
 */
export function analyze(path, src = readFileSync(join(kit, path), "utf8")) {
  const { program, errors } = parseSync(path, src, { lang: "tsx", sourceType: "module" });
  const problems = [];
  const counts = { sections: "", classStrings: 0, crowded: 0, booleans: 0, spreads: 0, staticParts: 0, exported: 0, fileName: "", shape: 0, nulls: 0, tiwi: 0 };
  if (errors?.length) return { problems: [`parse: ${errors[0].message}`], counts, propsTypes: [], components: [] };

  const lineOf = (at) => src.slice(0, at).split("\n").length;
  const flag = (rule, at, detail) => problems.push(`${rule}: line ${lineOf(at)}: ${detail}`);

  // Sections.
  const markers = [...src.matchAll(/^\/\/\n\/\/ (\w+)\.\n\/\/$/gm)].filter((m) => SECTIONS.includes(m[1])).map((m) => ({ name: m[1], at: m.index }));
  counts.sections = markers.map((m) => m.name[0]).join("") || "-";
  const sectionAt = (at) => markers.filter((m) => m.at < at).pop()?.name;
  markers.forEach((m, i) => {
    if (markers.findIndex((o) => o.name === m.name) !== i) flag("sections", m.at, `// ${m.name}. appears twice`);
    else if (i > 0 && SECTIONS.indexOf(markers[i - 1].name) > SECTIONS.indexOf(m.name)) flag("sections", m.at, `// ${m.name}. after // ${markers[i - 1].name}.`);
  });
  const inSection = (name, at, what) => {
    if (sectionAt(at) !== name) flag("sections", at, `${what} is not in the // ${name}. section`);
  };

  // Top-level declarations.
  const components = []; // { name, kind, exported, at, node }
  const propsTypes = []; // { name, optional: [field names] }
  const exportedNames = new Set();
  const pressableHolders = new Set();
  // The one accepted spread (D212): a pressable control's own element takes what usePressable
  // returned, inside the library's packages only. A props field typed PressableHost carries it
  // from the control to the element it renders (the joined member).
  const inLibrary = path.startsWith("packages/");
  const triggerScopes = []; // { name, start, end }: a menu's trigger props, spread where they are given
  for (const raw of program.body) {
    const exported = raw.type === "ExportNamedDeclaration" || raw.type === "ExportDefaultDeclaration";
    const st = exported ? raw.declaration : raw;
    if (raw.type === "ExportNamedDeclaration" && !raw.source) for (const s of raw.specifiers ?? []) exportedNames.add(s.local.name);
    if (!st) continue;
    const members = propsMembers(st);
    if (members && /Props$/.test(st.id.name)) {
      inSection("Props", raw.start, `${st.id.name}`);
      if (inLibrary) for (const m of members) {
        const t = m.typeAnnotation?.typeAnnotation;
        if (m.type === "TSPropertySignature" && m.key.type === "Identifier" && t?.type === "TSTypeReference" && t.typeName?.name === "PressableHost") pressableHolders.add(m.key.name);
      }
      const optional = [];
      for (const m of members) {
        if (m.type !== "TSPropertySignature" || m.key.type !== "Identifier") continue;
        const t = m.typeAnnotation?.typeAnnotation;
        if (isBooleanType(t) && !PREDICATE.test(m.key.name)) { counts.booleans++; flag("booleans", m.start, `${st.id.name}.${m.key.name} is not a predicate`); }
        if (t && (t.type === "TSFunctionType")) for (const p of t.params) {
          if (p.type === "Identifier" && isBooleanType(p.typeAnnotation?.typeAnnotation) && !PREDICATE.test(p.name)) { counts.booleans++; flag("booleans", p.start, `${st.id.name}.${m.key.name}'s parameter ${p.name} is not a predicate`); }
        }
        if (m.optional && !isBooleanType(t) && m.key.name !== "children") optional.push(m.key.name);
      }
      propsTypes.push({ name: st.id.name, optional });
    }
    if (st.type === "FunctionDeclaration" && st.id && PASCAL.test(st.id.name)) components.push({ name: st.id.name, kind: "function", exported, at: raw.start, node: st });
    if (st.type === "VariableDeclaration") for (const d of st.declarations) {
      if (d.id.type !== "Identifier") continue;
      const kind = PASCAL.test(d.id.name) ? kindOf(d.init) : undefined;
      if (kind) components.push({ name: d.id.name, kind, exported, at: raw.start, node: d });
    }
  }
  for (const c of components) if (exportedNames.has(c.name)) c.exported = true;
  walk(program, (n) => {
    const init = n.type === "VariableDeclarator" && n.id.type === "Identifier" ? unwrap(n.init) : undefined;
    if (init?.type === "CallExpression" && calleeName(init.callee) === "pressable") pressableHolders.add(n.id.name);
    if (inLibrary && init?.type === "CallExpression" && calleeName(init.callee) === "usePressable") pressableHolders.add(n.id.name);
  });

  // Placement, shape and templates.
  for (const c of components) {
    if (c.kind === "tiwi") {
      counts.tiwi++;
      inSection("Style", c.at, `Tiwi component ${c.name}`);
      continue;
    }
    inSection("Component", c.at, `component ${c.name}`);
    const n = c.node;
    let ok;
    if (n.type === "FunctionDeclaration") ok = !!n.typeParameters;
    else if (isMemoOfBody(n, c.name)) ok = true;
    else {
      const ann = n.id.typeAnnotation?.typeAnnotation;
      const fn = unwrap(n.init);
      const isFC = ann?.type === "TSTypeReference" && ann.typeName.type === "Identifier" && ann.typeName.name === "FC";
      const hasProps = !!ann?.typeArguments?.params?.length;
      if (!isFC || fn.type !== "ArrowFunctionExpression") ok = false;
      else if (!hasProps) ok = fn.params.length === 0;
      else {
        const first = fn.body.type === "BlockStatement" ? fn.body.body[0] : undefined;
        ok = fn.params.length === 1 && fn.params[0].type === "Identifier" && fn.params[0].name === "props" && first?.type === "VariableDeclaration" && first.declarations[0].id.type === "ObjectPattern" && first.declarations[0].init?.type === "Identifier" && first.declarations[0].init.name === "props";
      }
    }
    if (!ok) { counts.shape++; flag("shape", c.at, `${c.name} is not \`const ${c.name}: FC<${c.name}Props> = props => { const { … } = props; … }\``); }
  }

  // Exports and the file's name.
  const exportedComponents = components.filter((c) => c.exported).map((c) => c.name);
  counts.exported = exportedComponents.length;
  if (exportedComponents.length) {
    const base = basename(path).replace(/\.tsx$/, "").replace(/\.canvas$/, "");
    const main = exportedComponents.find((n) => n[0].toLowerCase() + n.slice(1) === base);
    if (!main) {
      counts.fileName = exportedComponents.length === 1 ? `want ${exportedComponents[0][0].toLowerCase() + exportedComponents[0].slice(1)}.tsx` : "matches none";
      flag("exports", 0, `the file's name matches none of its exported components (${exportedComponents.join(", ")})`);
    } else counts.fileName = "ok";
    const others = exportedComponents.filter((n) => n !== main && !(main && n.startsWith(main) && /^[A-Z]/.test(n.slice(main.length))));
    if (main ? others.length : exportedComponents.length > 1) flag("exports", 0, `more than one exported component: ${exportedComponents.join(", ")}`);
  }

  // Everything else, by walking the whole tree.
  walk(program, (n, parent) => {
    if (n.type === "TaggedTemplateExpression" && isTiwiTag(n.tag)) {
      const tpl = n.quasi;
      let crowded = tpl.quasis.reduce((s, q) => s + crowdedLines(q.value.cooked ?? q.value.raw), 0);
      for (const e of tpl.expressions) walk(e, (v, p) => {
        // Class strings are the values of a variants object, not its keys or `$defaultVariants`.
        if (p?.type === "Property" && p.key === v) return;
        if (v.type === "Property" && (v.key.name === "$defaultVariants" || v.key.value === "$defaultVariants")) return false;
        if (v.type === "Literal" && typeof v.value === "string") crowded += crowdedLines(v.value);
        if (v.type === "TemplateLiteral") crowded += v.quasis.reduce((s, q) => s + crowdedLines(q.value.cooked ?? q.value.raw), 0);
      });
      if (crowded) { counts.crowded += crowded; flag("one utility a line", n.start, `${crowded} line(s) with more than one class`); }
      for (const e of tpl.expressions) {
        if (e.type !== "ObjectExpression") continue;
        for (const p of e.properties) {
          const key = p.type === "Property" ? (p.key.name ?? p.key.value) : undefined;
          if (typeof key === "string" && PREDICATE.test(key)) flag("variant keys", p.start, `\`${key}\` is a predicate: name the look (\`$selected={isSelected}\`)`);
        }
      }
    }
    if (n.type === "JSXAttribute" && n.name.type === "JSXIdentifier" && n.name.name === "className") {
      const el = parent;
      const tag = el.name.type === "JSXIdentifier" ? el.name.name : undefined;
      const host = tag && /^[a-z]/.test(tag);
      const v = n.value?.type === "JSXExpressionContainer" ? n.value.expression : n.value;
      const plain = v?.type === "Literal" && typeof v.value === "string" ? v.value : v?.type === "TemplateLiteral" && !v.expressions.length ? v.quasis[0].value.cooked : undefined;
      // A component's own `className` prop, passed on whole to the element it styles, is how a
      // caller's single adjustment reaches it (`<Icon className="text-accent" />`).
      const forwarded = v?.type === "Identifier" && v.name === "className";
      // The renderer's own components are where a caller's classes land: they pass it on whole to
      // their host element (in packages/react only; elsewhere a look goes through a named style).
      if (host && forwarded && path.startsWith("packages/react/")) { /* allowed */ }
      else if (host) { counts.classStrings++; flag("class strings", n.start, `className on <${tag}>${forwarded ? " (a forwarded className reaches a host element only in packages/react)" : ""}`); }
      else if (forwarded) { /* allowed */ }
      else if (plain === undefined || classCount(plain) > 1) { counts.classStrings++; flag("class strings", n.start, plain === undefined ? "a computed className" : `${classCount(plain)} classes in className`); }
    }
    // A menu's trigger props: the parameters of a function given as `trigger` or `title` (the walk
    // visits the attribute before what it holds).
    if (n.type === "JSXAttribute" && n.name.type === "JSXIdentifier" && n.name.name === "title") {
      const f = n.value?.type === "JSXExpressionContainer" ? n.value.expression : undefined;
      if (f?.type === "ArrowFunctionExpression") for (const p of f.params) if (p.type === "Identifier") triggerScopes.push({ name: p.name, start: f.start, end: f.end, used: false });
    }
    if (n.type === "JSXSpreadAttribute" || n.type === "JSXSpreadChild") {
      const a = unwrap(n.expression ?? n.argument);
      const fromPressable = (a.type === "CallExpression" && (calleeName(a.callee) === "pressable" || (inLibrary && calleeName(a.callee) === "usePressable"))) || (a.type === "Identifier" && pressableHolders.has(a.name));
      // A menu's trigger props, spread the first time in their function (accepted while the menu's
      // trigger interface hands them over as one object; open for the owner).
      const scope = a.type === "Identifier" ? triggerScopes.find((sc) => sc.name === a.name && n.start >= sc.start && n.end <= sc.end && !sc.used) : undefined;
      if (scope) scope.used = true;
      if (!fromPressable && !scope) { counts.spreads++; flag("spreads", n.start, "a spread in JSX"); }
    }
    if (n.type === "ObjectPattern" && n.properties.some((p) => p.type === "RestElement")) {
      const isParam = parent && /Function/.test(parent.type) && parent.params?.includes(n);
      const fromProps = parent?.type === "VariableDeclarator" && parent.id === n && parent.init?.type === "Identifier" && parent.init.name === "props";
      if (isParam || fromProps) { counts.spreads++; flag("spreads", n.start, "a rest element taken from props"); }
    }
    if (n.type === "AssignmentExpression" && n.left.type === "MemberExpression" && !n.left.computed && n.left.object.type === "Identifier" && PASCAL.test(n.left.object.name) && /^[A-Z]/.test(n.left.property.name ?? "")) {
      counts.staticParts++; flag("static parts", n.start, `${n.left.object.name}.${n.left.property.name} =`);
    }
    if (n.type === "CallExpression" && n.callee.type === "MemberExpression" && n.callee.object.name === "Object" && n.callee.property.name === "assign" && n.arguments[0]?.type === "Identifier" && PASCAL.test(n.arguments[0].name)) {
      counts.staticParts++; flag("static parts", n.start, `Object.assign(${n.arguments[0].name}, …)`);
    }
    if ((n.type === "Literal" && n.value === null && n.raw === "null") || n.type === "TSNullKeyword") counts.nulls++;
  });

  return { problems, counts, propsTypes, components: components.map((c) => c.name) };
}

/**
 * The controllers a file declares (kit/docs/app-structure.md): problems as `controllers: detail`
 * strings. A file that does not import `controller` from `@rouge-kit/react` has none.
 */
export function analyzeControllers(path, src = readFileSync(join(kit, path), "utf8")) {
  const { program, errors } = parseSync(path, src, { lang: path.endsWith("x") ? "tsx" : "ts", sourceType: "module" });
  if (errors?.length) return [`parse: ${errors[0].message}`];
  const local = program.body.filter((s) => s.type === "ImportDeclaration" && s.source.value === "@rouge-kit/react")
    .flatMap((s) => s.specifiers).find((sp) => sp.type === "ImportSpecifier" && (sp.imported.name ?? sp.imported.value) === "controller")?.local.name;
  if (!local) return [];
  const calls = [];
  walk(program, (n, parent) => {
    if (n.type === "CallExpression" && n.callee.type === "Identifier" && n.callee.name === local) calls.push({ n, parent });
  });
  const problems = [];
  if (calls.length > 1) problems.push(`controllers: ${calls.length} in one file, one expected`);
  const declared = program.body.filter((s) => s.type === "ExportNamedDeclaration" && s.declaration?.type === "VariableDeclaration")
    .flatMap((s) => s.declaration.declarations);
  for (const { n, parent } of calls) {
    const d = parent?.type === "VariableDeclarator" && declared.includes(parent) ? parent : undefined;
    const name = d?.id.type === "Identifier" ? d.id.name : undefined;
    const fn = n.arguments[0];
    if (!name || !/^use[A-Z]/.test(name) || n.arguments.length !== 1 || fn.type !== "FunctionExpression" || fn.id?.name !== name) {
      problems.push(`controllers: not \`export const useName = controller(function useName(…) { … })\``);
    } else if (basename(path) !== `${name}.ts`) {
      problems.push(`controllers: ${name} is not in ${name}.ts`);
    }
  }
  return problems;
}

/** Every JSX element in a file, by name: the attributes it passes, or undefined when it spreads. */
export function callSites(path, src = readFileSync(join(kit, path), "utf8")) {
  const out = [];
  const { program } = parseSync(path, src, { lang: "tsx", sourceType: "module" });
  walk(program, (n, parent) => {
    if (n.type !== "JSXOpeningElement" || n.name.type !== "JSXIdentifier") return;
    if (n.attributes.some((a) => a.type === "JSXSpreadAttribute")) { out.push({ name: n.name.name, attrs: undefined }); return; }
    const attrs = n.attributes.map((a) => a.name.name);
    if (parent?.children?.length) attrs.push("children");
    out.push({ name: n.name.name, attrs });
  });
  return out;
}

// The audit: one row per component file, the counts of each rule.
if (process.argv[1] === new URL(import.meta.url).pathname) {
  const files = componentFiles();
  const results = files.map((f) => ({ f, ...analyze(f) }));
  const sites = new Map();
  for (const f of files) for (const s of callSites(f)) {
    if (!sites.has(s.name)) sites.set(s.name, []);
    sites.get(s.name).push(s.attrs);
  }
  const alwaysPassed = (r) => r.propsTypes.flatMap((p) => {
    const uses = (sites.get(p.name.replace(/Props$/, "")) ?? []).filter(Boolean);
    return uses.length ? p.optional.filter((o) => uses.every((u) => u.includes(o))).map((o) => `${p.name.replace(/Props$/, "")}.${o}`) : [];
  });
  console.log("| File | Sections | Tiwi | Class strings in JSX | Lines of several classes | Bare booleans | Spreads | Static parts | Exported components | File name | Shape | `null` | Optional, always passed | Passes |");
  console.log("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
  for (const r of results) {
    const c = r.counts;
    const ap = alwaysPassed(r);
    console.log(`| \`${r.f}\` | ${c.sections} | ${c.tiwi} | ${c.classStrings} | ${c.crowded} | ${c.booleans} | ${c.spreads} | ${c.staticParts} | ${c.exported} | ${c.fileName || "-"} | ${c.shape} | ${c.nulls} | ${ap.length ? ap.join(", ") : 0} | ${r.problems.length ? "no" : "yes"} |`);
  }
  const sum = (k) => results.reduce((s, r) => s + r.counts[k], 0);
  console.log(`\nfiles ${results.length}, passing ${results.filter((r) => !r.problems.length).length}; tiwi ${sum("tiwi")}, class strings ${sum("classStrings")}, crowded lines ${sum("crowded")}, bare booleans ${sum("booleans")}, spreads ${sum("spreads")}, static parts ${sum("staticParts")}, shape ${sum("shape")}, null ${sum("nulls")}`);
  if (process.argv.includes("--list")) for (const r of results) if (r.problems.length) console.log(`  "${r.f}",`);
}
