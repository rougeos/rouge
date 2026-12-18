// The parts of a module's syntax tree the styled-component build step reads: where `tiwi` is
// imported, which tagged templates are styled components, and the classes of their base
// (tiwi-transform.mjs, tiwi-modules.mjs).

/** The module our styled components are imported from. */
export const TIWI_MODULE = "@rouge-kit/style";

export function walk(node, fn) {
  if (!node || typeof node.type !== "string") return;
  if (fn(node) === false) return;
  for (const k in node) {
    if (k === "parent") continue;
    const v = node[k];
    if (Array.isArray(v)) for (const c of v) { if (c && typeof c.type === "string") walk(c, fn); }
    else if (v && typeof v.type === "string") walk(v, fn);
  }
}

/** Class tokens of a string with their offsets in it. */
export function tokens(text) {
  const out = [];
  const re = /\S+/g;
  let m;
  while ((m = re.exec(text))) out.push({ cls: m[0], at: m.index });
  return out;
}

/** Local names bound to our `tiwi` in a module. */
export function tiwiTags(program) {
  const tags = new Set();
  for (const st of program.body) {
    if (st.type !== "ImportDeclaration" || st.source.value !== TIWI_MODULE) continue;
    for (const sp of st.specifiers) {
      const imported = sp.imported?.name ?? sp.imported?.value;
      if (sp.type === "ImportDefaultSpecifier" || imported === "tiwi" || imported === "default") tags.add(sp.local.name);
    }
  }
  return tags;
}

/** `tiwi.view` -> { base: null }, `tiwi(Base)` -> { base: "Base" }, anything else -> null. */
export function styledTag(tag, tags) {
  if (tag.type === "MemberExpression" && !tag.computed && tag.object.type === "Identifier" && tags.has(tag.object.name)) return { base: null };
  if (tag.type === "CallExpression" && tag.callee.type === "Identifier" && tags.has(tag.callee.name)) {
    const a = tag.arguments[0];
    return { base: a?.type === "Identifier" ? a.name : null, baseNode: a };
  }
  return null;
}

/** Base classes of a styled template (its text outside the variant objects). */
export function baseClassesOf(n) {
  return n.quasi.quasis.flatMap((q) => tokens(q.value.cooked ?? "").map((t) => t.cls));
}
