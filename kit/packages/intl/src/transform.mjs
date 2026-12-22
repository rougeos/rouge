// The build step for messages: each `<Tr>` and `t` in a module that imports @rouge-kit/intl
// becomes a message value with its id, its English in MF2 and its named values (D217; the
// proposal's sections 3 and 6.1).
//
//   <Status><Tr>Last synced by {user.name}</Tr></Status>
//   ->  <Status>{__intlMsg("Hk3s9QpA", "Last synced by {$name}", { "name": user.name })}</Status>
//   t`${doc.name} — Edited`   ->  __intlMsg("…", "{$name} — Edited", { "name": doc.name })
//   t.string`Copied`          ->  __intlMsg("…", "Copied").toString()
//
// It runs in the style compiler's pass, on its parse (packages/style/src/transform.mjs), after the
// class passes, and reports its errors at file, line and column as they are. `transformIntl` is
// the same on its own, for checks and tools.
//
// The rules:
// - A value is named by its expression: an identifier its own name, a property its last part.
//   Anything else (`a + b`, `items.length`, a call) is an error that asks for a name (D217).
// - An element inside a sentence is markup named after its component in lower case (`<Link>` is
//   `{#link}…{/link}`; one with other props `link2`), and is kept, without its words, beside the
//   message. A host element other than a text run or an icon cannot sit in a sentence.
// - `Plural`, `Ordinal` and `Select` (and `plural`, `ordinal`, `select` inside `t`) are lifted to
//   the top of the message as a `.match`, the sentence written whole for each form; several are
//   multiplied out.
// - The names are resolved, not matched as letters: `t` here is the import, wherever a local of
//   that name hides it, `t` used as a tag is an error (the text would not be translated).
// - Text follows React's rules for JSX text, so a message is what React would have drawn.
import { createHash } from "node:crypto";
import { parseSync } from "oxc-parser";
import MagicString from "magic-string";
import { writeMessage } from "./messageFormat.ts";

export const INTL_MODULE = "@rouge-kit/intl";

const CATEGORIES = ["zero", "one", "two", "few", "many"];
const EXACT = /^_(-?(0|[1-9][0-9]*))$/;
const NAME = /^[A-Za-z_][A-Za-z0-9_]*$/;
/** Host elements that a sentence can hold: a run of text, an icon. */
const INLINE_HOSTS = new Set(["text", "icon"]);

/** The generated id: base64url(sha256(message + U+001F + context)), its first 8 characters (D217). */
export function messageId(message, context = "") {
  return createHash("sha256").update(message + "\u001F" + context).digest("base64url").slice(0, 8);
}

function lineCol(code, offset) {
  let line = 1;
  let col = 1;
  for (let i = 0; i < offset && i < code.length; i++) {
    if (code.charCodeAt(i) === 10) {
      line++;
      col = 1;
    } else {
      col++;
    }
  }
  return { line, column: col };
}

function childNodes(node) {
  const out = [];
  for (const k in node) {
    if (k === "parent") {
      continue;
    }
    const v = node[k];
    if (Array.isArray(v)) {
      v.forEach((c) => c && typeof c.type === "string" && out.push(c));
    } else if (v && typeof v.type === "string") {
      out.push(v);
    }
  }
  return out;
}

/** React's rule for JSX text (Babel's cleanJSXElementLiteralChild): lines trimmed where they
 *  meet other lines, blank lines dropped, the rest joined with one space. */
function cleanJsxText(value) {
  const lines = value.split(/\r\n|\n|\r/);
  const lastNonEmpty = lines.reduce((last, l, i) => (/[^ \t]/.test(l) ? i : last), 0);
  return lines
    .map((line, i) => {
      let text = line.replace(/\t/g, " ");
      if (i !== 0) {
        text = text.replace(/^[ ]+/, "");
      }
      if (i !== lines.length - 1) {
        text = text.replace(/[ ]+$/, "");
      }
      return text && i !== lastNonEmpty ? text + " " : text;
    })
    .join("");
}

const unwrap = (e) => (e && ["ParenthesizedExpression", "TSAsExpression", "TSNonNullExpression", "TSSatisfiesExpression", "ChainExpression"].includes(e.type) ? unwrap(e.expression) : e);

/** The names a pattern declares (`a`, `{ a, b: c }`, `[a, ...b]`, `a = 1`). */
function patternNames(p, out = []) {
  if (!p) {
    return out;
  }
  if (p.type === "Identifier") {
    out.push(p);
  } else if (p.type === "ObjectPattern") {
    p.properties.forEach((q) => patternNames(q.type === "RestElement" ? q.argument : q.value, out));
  } else if (p.type === "ArrayPattern") {
    p.elements.forEach((q) => patternNames(q, out));
  } else if (p.type === "RestElement") {
    patternNames(p.argument, out);
  } else if (p.type === "AssignmentPattern") {
    patternNames(p.left, out);
  } else if (p.type === "TSParameterProperty") {
    patternNames(p.parameter, out);
  }
  return out;
}

/**
 * The pass, on a module already parsed: `{ code, id, program, s, diagnostics }` as the style
 * compiler holds them. Returns `{ count, header, messages }`; `s` is edited in place.
 */
export function intlPass({ code, id, program, s, diagnostics }) {
  const messages = [];
  if (!code.includes(INTL_MODULE)) {
    return { count: 0, header: "", messages };
  }
  const where = (node) => ({ file: id, ...lineCol(code, node.start) });
  const at = (node) => {
    const p = where(node);
    return `${p.line}:${p.column}`;
  };
  const report = (node, level, message) => diagnostics.push({ ...where(node), level, message });

  // The package's names, by their local binding: { local -> imported }.
  const imported = new Map();
  program.body.forEach((st) => {
    if (st.type === "ImportDeclaration" && st.source.value === INTL_MODULE && st.importKind !== "type") {
      st.specifiers.forEach((sp) => {
        if (sp.type === "ImportSpecifier" && sp.importKind !== "type") {
          imported.set(sp.local.name, { name: sp.imported.name ?? sp.imported.value, node: sp.local });
        }
      });
    }
  });
  const localsOf = (name) => new Set([...imported].filter(([, v]) => v.name === name).map(([k]) => k));
  const T = localsOf("t");
  const TR = localsOf("Tr");
  const CHOICE = new Map([...imported].filter(([, v]) => ["Plural", "Ordinal", "Select"].includes(v.name)).map(([k, v]) => [k, v.name]));
  const CHOICE_FN = new Map([...imported].filter(([, v]) => ["plural", "ordinal", "select"].includes(v.name)).map(([k, v]) => [k, v.name]));
  if (!imported.size) {
    return { count: 0, header: "", messages };
  }

  // Scopes: each holds the names declared in it, with what declared them.
  const scopeOf = (parent) => ({ parent, names: new Map() });
  const declare = (scope, idNode, kind) => {
    scope.names.set(idNode.name, { kind, node: idNode });
    if (kind !== "an import" && T.has(idNode.name)) {
      report(idNode, "warning", `a local named \`${idNode.name}\` in a file that imports \`${idNode.name}\` from ${INTL_MODULE}: where it is in scope it hides the translation function; rename it`);
    }
  };
  const declareStatements = (statements, scope) => {
    statements.forEach((st) => {
      const d = st.type === "ExportNamedDeclaration" || st.type === "ExportDefaultDeclaration" ? st.declaration : st;
      if (!d) {
        return;
      }
      if (d.type === "VariableDeclaration") {
        d.declarations.forEach((v) => patternNames(v.id).forEach((n) => declare(scope, n, "a variable")));
      } else if ((d.type === "FunctionDeclaration" || d.type === "ClassDeclaration") && d.id) {
        declare(scope, d.id, d.type === "FunctionDeclaration" ? "a function" : "a class");
      } else if (d.type === "ImportDeclaration") {
        d.specifiers.forEach((sp) => scope.names.set(sp.local.name, { kind: "an import", node: sp.local, source: d.source.value }));
      }
    });
  };
  const resolve = (name, scope) => {
    for (let sc = scope; sc; sc = sc.parent) {
      if (sc.names.has(name)) {
        return sc.names.get(name);
      }
    }
    return undefined;
  };
  const isOurs = (name, scope) => {
    const d = resolve(name, scope);
    return d?.kind === "an import" && d.source === INTL_MODULE;
  };

  // ---------------------------------------------------------------- building a message
  // A message is built as segments: text, a value, markup, or a choice whose forms are segments.

  const newBuild = () => ({ values: new Map(), elements: new Map(), failed: false });

  const valueName = (b, expr) => {
    const e = unwrap(expr);
    let name;
    if (e.type === "Identifier") {
      name = e.name;
    } else if (e.type === "MemberExpression" && !e.computed && e.property.type === "Identifier" && e.property.name !== "length") {
      name = e.property.name;
    }
    const text = s.slice(expr.start, expr.end);
    if (!name) {
      const suggestion = e.type === "MemberExpression" && e.property?.name === "length" ? "count" : "value";
      report(expr, "error", `\`${text}\` in a message: give it a name first (\`const ${suggestion} = ${text};\`) and write \`{${suggestion}}\`, so that the translator sees a name (D217)`);
      b.failed = true;
      return undefined;
    }
    if (!NAME.test(name)) {
      report(expr, "error", `the value \`${text}\` is named \`${name}\` in the message: a value's name is ASCII letters, digits and _; give it such a name first`);
      b.failed = true;
      return undefined;
    }
    const before = b.values.get(name);
    if (before !== undefined && before !== text) {
      report(expr, "error", `two values named ${name} in one message (\`${before}\` and \`${text}\`): give one of them another name first`);
      b.failed = true;
      return undefined;
    }
    b.values.set(name, text);
    return name;
  };

  const textSegs = (text, hash) =>
    hash ? text.split("#").flatMap((piece, i) => [...(i > 0 ? [{ k: "value", name: hash }] : []), ...(piece ? [{ k: "text", v: piece }] : [])]) : text ? [{ k: "text", v: text }] : [];

  const literalText = (e) => {
    const u = unwrap(e);
    if (u?.type === "Literal" && (typeof u.value === "string" || typeof u.value === "number")) {
      return String(u.value);
    }
    if (u?.type === "TemplateLiteral" && u.expressions.length === 0) {
      return u.quasis[0].value.cooked ?? "";
    }
    return undefined;
  };

  /** A choice's forms, from `{ key: string-or-segments }` pairs. */
  const choiceOf = (b, kind, node, valueExpr, forms) => {
    if (!valueExpr) {
      report(node, "error", `<${kind}> needs its value: value={…}`);
      b.failed = true;
      return [];
    }
    const selector = valueName(b, valueExpr);
    if (!selector) {
      return [];
    }
    const out = [];
    let hasOther = false;
    forms.forEach(([key, segs, keyNode]) => {
      if (key === "other") {
        hasOther = true;
        out.push({ key: "*", segs });
      } else if (EXACT.test(key) && kind !== "Select") {
        out.push({ key: EXACT.exec(key)[1], segs });
      } else if (kind === "Select" ? NAME.test(key) : CATEGORIES.includes(key)) {
        out.push({ key, segs });
      } else {
        report(keyNode, "error", kind === "Select" ? `the case ${key} is not a name` : `${key} is not a plural category: _N for an exact number, zero, one, two, few, many or other`);
        b.failed = true;
      }
    });
    if (!hasOther) {
      report(node, "error", `<${kind}> needs other: another language may need it where English does not`);
      b.failed = true;
    }
    return [{ k: "choice", kind, selector, forms: out }];
  };

  /** `#` in a choice's forms is its own number: "\0" until the selector's name is known. */
  const numbered = (choice) =>
    choice.map((c) => ({ ...c, forms: c.forms.map((f) => ({ ...f, segs: f.segs.map((sg) => (sg.k === "value" && sg.name === "\0" ? { k: "value", name: c.selector } : sg)) })) }));

  /** Segments of JSX children (a `<Tr>`'s, or a fragment's in a form). `hash`: the number `#` stands for. */
  const jsxSegs = (b, children, hash) =>
    children.flatMap((c) => {
      if (c.type === "JSXText") {
        return textSegs(cleanJsxText(c.value), hash);
      }
      if (c.type === "JSXExpressionContainer") {
        if (c.expression.type === "JSXEmptyExpression") {
          return [];
        }
        const lit = literalText(c.expression);
        if (lit !== undefined) {
          return [{ k: "text", v: lit }];
        }
        const name = valueName(b, c.expression);
        return name ? [{ k: "value", name }] : [];
      }
      if (c.type === "JSXFragment") {
        return jsxSegs(b, c.children, hash);
      }
      if (c.type === "JSXElement") {
        return elementSegs(b, c, hash);
      }
      return [];
    });

  const jsxName = (n) => (n.type === "JSXIdentifier" ? n.name : n.type === "JSXMemberExpression" ? jsxName(n.property) : n.type === "JSXNamespacedName" ? n.name.name : "");

  const elementSegs = (b, el, hash) => {
    const opening = el.openingElement;
    const name = jsxName(opening.name);
    if (opening.name.type === "JSXIdentifier" && TR.has(name)) {
      report(el, "error", "a <Tr> inside a <Tr>: a sentence is one message");
      b.failed = true;
      return [];
    }
    if (opening.name.type === "JSXIdentifier" && CHOICE.has(name)) {
      const kind = CHOICE.get(name);
      const attrs = opening.attributes.filter((a) => a.type === "JSXAttribute");
      const value = attrs.find((a) => a.name.name === "value");
      const forms = attrs
        .filter((a) => a.name.name !== "value" && a.name.name !== "key")
        .map((a) => {
          const v = a.value;
          const formHash = kind === "Select" ? undefined : "\0";
          let segs = [];
          if (v?.type === "Literal") {
            segs = textSegs(String(v.value), formHash);
          } else if (v?.type === "JSXExpressionContainer") {
            const lit = literalText(v.expression);
            const e = unwrap(v.expression);
            if (lit !== undefined) {
              segs = textSegs(lit, formHash);
            } else if (e.type === "JSXFragment") {
              segs = jsxSegs(b, e.children, formHash);
            } else if (e.type === "JSXElement") {
              segs = elementSegs(b, e, formHash);
            } else {
              report(v, "error", `a form of <${kind}> is text or a fragment: ${a.name.name}="…" or ${a.name.name}={<>…</>}`);
              b.failed = true;
            }
          } else if (v?.type === "JSXFragment" || v?.type === "JSXElement") {
            segs = v.type === "JSXFragment" ? jsxSegs(b, v.children, formHash) : elementSegs(b, v, formHash);
          }
          return [a.name.name, segs, a];
        });
      const valueExpr = value?.value?.type === "JSXExpressionContainer" ? value.value.expression : undefined;
      return numbered(choiceOf(b, kind, el, valueExpr, forms));
    }
    if (/^[a-z]/.test(name) && opening.name.type === "JSXIdentifier" && !INLINE_HOSTS.has(name)) {
      report(el, "error", `<${name}> cannot sit inside a sentence: a message holds text runs, links and icons`);
      b.failed = true;
      return [];
    }
    const source = s.slice(opening.start, opening.end);
    const element = opening.selfClosing ? source : source.replace(/\s*>$/, " />");
    const base = name.toLowerCase().replace(/[^a-z0-9_]/g, "") || "tag";
    let tag = [...b.elements].find(([, src]) => src === element)?.[0];
    if (!tag) {
      tag = base;
      for (let n = 2; b.elements.has(tag); n++) {
        tag = base + n;
      }
      b.elements.set(tag, element);
    }
    const inner = jsxSegs(b, el.children, hash);
    return el.children.length === 0 || opening.selfClosing ? [{ k: "standalone", name: tag }] : [{ k: "open", name: tag }, ...inner, { k: "close", name: tag }];
  };

  /** Segments of a `t` template; `plural`, `ordinal` and `select` calls inside are choices. */
  const templateSegs = (b, quasi, scope) =>
    quasi.quasis.flatMap((q, i) => {
      const segs = textSegs(q.value.cooked ?? "", undefined);
      if (i >= quasi.expressions.length) {
        return segs;
      }
      const e = quasi.expressions[i];
      const lit = literalText(e);
      if (lit !== undefined) {
        return [...segs, { k: "text", v: lit }];
      }
      const u = unwrap(e);
      if (u.type === "CallExpression" && u.callee.type === "Identifier" && CHOICE_FN.has(u.callee.name) && isOurs(u.callee.name, scope)) {
        const kind = { plural: "Plural", ordinal: "Ordinal", select: "Select" }[CHOICE_FN.get(u.callee.name)];
        const [valueExpr, obj] = u.arguments;
        if (obj?.type !== "ObjectExpression") {
          report(u, "error", `${u.callee.name}(value, { … }) takes its forms as an object of strings`);
          b.failed = true;
          return segs;
        }
        const forms = obj.properties.map((p) => {
          const key = p.key?.type === "Identifier" ? p.key.name : p.key?.type === "Literal" ? String(p.key.value) : undefined;
          const text = literalText(p.value);
          if (p.computed || key === undefined || text === undefined) {
            report(p, "error", `a form of ${u.callee.name}(…) is a plain key with a string`);
            b.failed = true;
            return ["other", [], p];
          }
          return [key, textSegs(text, kind === "Select" ? undefined : "\0"), p];
        });
        return [...segs, ...numbered(choiceOf(b, kind, u, valueExpr, forms))];
      }
      const name = valueName(b, e);
      return name ? [...segs, { k: "value", name }] : segs;
    });

  /** The segments as one MF2 message: choices lifted into a `.match`, the sentence whole in each variant. */
  const writeSegs = (b, segs, node) => {
    const selectors = new Map(); // name -> { kind, keys }
    const collect = (list) =>
      list.forEach((sg) => {
        if (sg.k !== "choice") {
          return;
        }
        const known = selectors.get(sg.selector);
        if (known && known.kind !== sg.kind) {
          report(node, "error", `$${sg.selector} is chosen on as a ${known.kind} and as a ${sg.kind} in one message`);
          b.failed = true;
        }
        const entry = known ?? { kind: sg.kind, keys: [] };
        selectors.set(sg.selector, entry);
        sg.forms.forEach((f) => {
          if (!entry.keys.includes(f.key)) {
            entry.keys.push(f.key);
          }
          collect(f.segs);
        });
      });
    collect(segs);
    const ordered = [...selectors].map(([name, { kind, keys }]) => {
      const exact = keys.filter((k) => /^-?[0-9]/.test(k));
      const named = kind === "Select" ? keys.filter((k) => k !== "*" && !/^-?[0-9]/.test(k)) : CATEGORIES.filter((c) => keys.includes(c));
      return { name, kind, keys: [...exact, ...named, "*"] };
    });
    const flat = (list, combo) =>
      list.flatMap((sg) => {
        if (sg.k !== "choice") {
          return [sg];
        }
        const key = combo.get(sg.selector);
        const form = sg.forms.find((f) => f.key === key) ?? sg.forms.find((f) => f.key === "*");
        return form ? flat(form.segs, combo) : [];
      });
    const pattern = (list) =>
      list.map((sg) =>
        sg.k === "text"
          ? { kind: "text", value: sg.v }
          : sg.k === "value"
            ? { kind: "expression", expression: { arg: { kind: "variable", name: sg.name }, fn: undefined, options: {} } }
            : { kind: "markup", markup: sg.k, name: sg.name },
      );
    if (!ordered.length) {
      return writeMessage({ kind: "pattern", inputs: [], pattern: pattern(segs) });
    }
    const combos = ordered.reduce((acc, sel) => acc.flatMap((c) => sel.keys.map((k) => [...c, k])), [[]]);
    return writeMessage({
      kind: "select",
      inputs: ordered.map((sel) => ({ name: sel.name, fn: sel.kind === "Select" ? "string" : "integer", options: sel.kind === "Ordinal" ? { select: "ordinal" } : {} })),
      selectors: ordered.map((sel) => sel.name),
      variants: combos.map((keys) => ({
        keys: keys.map((k) => (k === "*" ? { kind: "*" } : { kind: "literal", value: k })),
        pattern: pattern(flat(segs, new Map(ordered.map((sel, i) => [sel.name, keys[i]])))),
      })),
    });
  };

  /** `id`, `context` and `note`, each written as a string. */
  const optionsOf = (b, entries) => {
    const out = {};
    entries.forEach(([key, valueNode, node]) => {
      if (!["id", "context", "note"].includes(key)) {
        return;
      }
      const text = valueNode?.type === "Literal" && typeof valueNode.value === "string" ? valueNode.value : valueNode?.type === "JSXExpressionContainer" ? literalText(valueNode.expression) : literalText(valueNode);
      if (text === undefined) {
        report(node, "error", `${key} is written as a string, so that the build can read it`);
        b.failed = true;
        return;
      }
      out[key] = text;
    });
    return out;
  };

  const finish = (b, node, segs, options, replace) => {
    const message = writeSegs(b, segs, node);
    if (b.failed) {
      return;
    }
    const msgId = options.id ?? messageId(message, options.context ?? "");
    const values = Object.fromEntries(b.values);
    const elements = Object.fromEntries(b.elements);
    const obj = (m) => `{ ${Object.entries(m).map(([k, v]) => `${JSON.stringify(k)}: ${v}`).join(", ")} }`;
    const args = [JSON.stringify(msgId), JSON.stringify(message)];
    if (b.values.size || b.elements.size) {
      args.push(b.values.size ? obj(values) : "{}");
    }
    if (b.elements.size) {
      args.push(obj(elements));
    }
    replace(`__intlMsg(${args.join(", ")})`);
    messages.push({ id: msgId, message, context: options.context, note: options.note, values, elements, ...where(node) });
  };

  // ---------------------------------------------------------------- the walk

  const tagOf = (tag) => {
    const t = unwrap(tag);
    if (t.type === "Identifier") {
      return { root: t, isString: false, options: undefined };
    }
    if (t.type === "MemberExpression" && !t.computed && t.property.name === "string" && t.object.type === "Identifier") {
      return { root: t.object, isString: true, options: undefined };
    }
    if (t.type === "CallExpression" && t.arguments.length === 1) {
      const inner = tagOf(t.callee);
      if (inner && !inner.options) {
        return { ...inner, options: t.arguments[0] };
      }
    }
    return undefined;
  };

  const visit = (node, parent, scope, inTr) => {
    switch (node.type) {
      case "Program": {
        const sc = scopeOf(scope);
        declareStatements(node.body, sc);
        node.body.forEach((c) => visit(c, node, sc, inTr));
        return;
      }
      case "FunctionDeclaration":
      case "FunctionExpression":
      case "ArrowFunctionExpression": {
        const sc = scopeOf(scope);
        if (node.type === "FunctionExpression" && node.id) {
          declare(sc, node.id, "a function");
        }
        node.params.forEach((p) => patternNames(p).forEach((n) => declare(sc, n, "a parameter")));
        node.params.forEach((p) => visit(p, node, sc, inTr));
        if (node.body?.type === "BlockStatement") {
          declareStatements(node.body.body, sc);
          node.body.body.forEach((c) => visit(c, node.body, sc, inTr));
        } else if (node.body) {
          visit(node.body, node, sc, inTr);
        }
        return;
      }
      case "BlockStatement":
      case "StaticBlock": {
        const sc = scopeOf(scope);
        declareStatements(node.body, sc);
        node.body.forEach((c) => visit(c, node, sc, inTr));
        return;
      }
      case "ForStatement":
      case "ForInStatement":
      case "ForOfStatement": {
        const sc = scopeOf(scope);
        const d = node.type === "ForStatement" ? node.init : node.left;
        if (d?.type === "VariableDeclaration") {
          declareStatements([d], sc);
        }
        childNodes(node).forEach((c) => visit(c, node, sc, inTr));
        return;
      }
      case "CatchClause": {
        const sc = scopeOf(scope);
        patternNames(node.param).forEach((n) => declare(sc, n, "a parameter"));
        childNodes(node).forEach((c) => visit(c, node, sc, inTr));
        return;
      }
      case "TaggedTemplateExpression": {
        const tag = tagOf(node.tag);
        if (tag && T.has(tag.root.name)) {
          const d = resolve(tag.root.name, scope);
          if (!(d?.kind === "an import" && d.source === INTL_MODULE)) {
            const text = (node.quasi.quasis.map((q) => q.value.cooked ?? "").join("…")).slice(0, 60);
            report(node, "error", `\`${tag.root.name}\` here is the local declared at ${at(d.node)} (${d.kind}), not the translation function imported at ${at(imported.get(tag.root.name).node)}. The text "${text}" would not be translated. Rename the local, or import the function under another name.`);
            return;
          }
          if (tag.options && tag.options.type !== "ObjectExpression") {
            report(tag.options, "error", "t's options are written as an object: t({ context: \"verb\" })`…`");
            return;
          }
          const b = newBuild();
          const options = optionsOf(
            b,
            (tag.options?.properties ?? []).map((p) => [p.key?.type === "Identifier" ? p.key.name : String(p.key?.value), p.value, p]),
          );
          const segs = templateSegs(b, node.quasi, scope);
          finish(b, node, segs, options, (call) => s.overwrite(node.start, node.end, tag.isString ? `${call}.toString()` : call));
          return;
        }
        break;
      }
      case "JSXElement": {
        const opening = node.openingElement;
        const name = opening.name.type === "JSXIdentifier" ? opening.name.name : undefined;
        if (name && TR.has(name) && isOurs(name, scope)) {
          // What sits inside first (a `t` in an element's props), then the sentence.
          childNodes(node).forEach((c) => visit(c, node, scope, true));
          const b = newBuild();
          const options = optionsOf(
            b,
            opening.attributes.filter((a) => a.type === "JSXAttribute").map((a) => [a.name.name, a.value, a]),
          );
          const segs = jsxSegs(b, node.children, undefined);
          const isChild = parent && ["JSXElement", "JSXFragment", "JSXAttribute"].includes(parent.type);
          finish(b, node, segs, options, (call) => s.overwrite(node.start, node.end, isChild ? `{${call}}` : call));
          return;
        }
        if (name && CHOICE.has(name) && !inTr && isOurs(name, scope)) {
          report(node, "warning", `<${name}> outside <Tr> draws English only and is not translated: put it inside a <Tr>`);
        }
        break;
      }
      default:
        break;
    }
    childNodes(node).forEach((c) => visit(c, node, scope, inTr));
  };

  visit(program, null, null, false);
  return { count: messages.length, header: messages.length ? `import { msg as __intlMsg } from "${INTL_MODULE}";\n` : "", messages };
}

/** How loud a text written outside a message is, by where the file is (the proposal's question
 *  14, as recommended): an error in the component library, whose words every app shows; a
 *  warning in an app; nothing in a canvas entry or a test, which keep their own text as data.
 *  The one place this is decided. */
export function unwrappedLevel(id) {
  const path = id.replace(/\\/g, "/");
  if (/\.(canvas|test)\.[jt]sx?$/.test(path) || /\/(test|tests|entries|examples)\//.test(path)) {
    return undefined;
  }
  return /\/packages\/components\/src\//.test(path) ? "error" : "warning";
}

/** The props whose value is shown or announced as text. */
const TEXT_PROPS = /^(label|title|subtitle|placeholder|description|alt|emptyText|aria-label|aria-description|[a-z][A-Za-z]*Label)$/;
const HAS_LETTER = /\p{L}/u;

/**
 * Text written outside a message (the proposal's question 14): a JSX text with a letter in it, or
 * a string written as a text prop's value (`label="Search"`) or as a child (`{"Search"}`), in a
 * file whose level is not nothing (`unwrappedLevel`). Inside `<Tr>`, `<Plural>`, `<Select>` and
 * `<Ordinal>` text is a message's.
 */
export function unwrappedTextPass({ code, id, program, diagnostics }) {
  const level = unwrappedLevel(id);
  if (!level || !/\.[jt]sx$/.test(id)) {
    return 0;
  }
  const ours = new Set();
  program.body.forEach((st) => {
    if (st.type === "ImportDeclaration" && st.source.value === INTL_MODULE) {
      st.specifiers.forEach((sp) => {
        const name = sp.imported?.name ?? sp.imported?.value;
        if (["Tr", "Plural", "Select", "Ordinal"].includes(name)) {
          ours.add(sp.local.name);
        }
      });
    }
  });
  let count = 0;
  const report = (node, what) => {
    count++;
    diagnostics.push({ file: id, ...lineCol(code, node.start), level, message: `${what} is not a message: write it as <Tr>…</Tr>, or t\`…\` in a prop, so that it is translated (D95; kit/docs/component-style.md, "Text")` });
  };
  const isString = (e) => e && ((e.type === "Literal" && typeof e.value === "string") || e.type === "StringLiteral"
    || (e.type === "TemplateLiteral" && !e.expressions.length));
  const stringOf = (e) => (e.type === "TemplateLiteral" ? e.quasis.map((q) => q.value.cooked).join("") : e.value);
  const visit = (node) => {
    if (node.type === "JSXElement") {
      const n = node.openingElement.name;
      if (n.type === "JSXIdentifier" && ours.has(n.name)) {
        return;
      }
      node.openingElement.attributes.forEach((a) => {
        if (a.type !== "JSXAttribute" || a.name.type !== "JSXIdentifier" || !TEXT_PROPS.test(a.name.name) || !a.value) {
          return;
        }
        const v = a.value.type === "JSXExpressionContainer" ? a.value.expression : a.value;
        if (isString(v) && HAS_LETTER.test(stringOf(v))) {
          report(a, `${a.name.name}="${stringOf(v)}"`);
        }
      });
      node.children.forEach((c) => {
        if (c.type === "JSXText" && HAS_LETTER.test(c.value)) {
          report(c, `The text "${cleanJsxText(c.value).trim()}"`);
        } else if (c.type === "JSXExpressionContainer" && isString(c.expression) && HAS_LETTER.test(stringOf(c.expression))) {
          report(c, `The text "${stringOf(c.expression)}"`);
        }
      });
    } else if (node.type === "JSXFragment") {
      node.children.forEach((c) => {
        if (c.type === "JSXText" && HAS_LETTER.test(c.value)) {
          report(c, `The text "${cleanJsxText(c.value).trim()}"`);
        }
      });
    }
    childNodes(node).forEach((c) => visit(c));
  };
  visit(program);
  return count;
}

/** The unwrapped-text check on a module's source alone, for checks and tools: its diagnostics. */
export function checkUnwrapped(code, id) {
  const lang = id.endsWith(".tsx") ? "tsx" : "jsx";
  const { program, errors } = parseSync(id, code, { lang, sourceType: "module" });
  if (errors?.length) {
    return errors.map((e) => ({ file: id, line: 0, column: 0, level: "error", message: e.message }));
  }
  const diagnostics = [];
  unwrappedTextPass({ code, id, program, diagnostics });
  return diagnostics.sort((a, b) => a.line - b.line || a.column - b.column);
}

/** The pass on its own: `{ code, messages, diagnostics }`, the code unchanged when nothing was found. */
export function transformIntl(code, id) {
  if (!code.includes(INTL_MODULE)) {
    return { code, messages: [], diagnostics: [] };
  }
  const lang = id.endsWith(".tsx") ? "tsx" : id.endsWith(".ts") ? "ts" : id.endsWith(".jsx") ? "jsx" : "js";
  const { program, errors } = parseSync(id, code, { lang, sourceType: "module" });
  if (errors?.length) {
    return { code, messages: [], diagnostics: errors.map((e) => ({ file: id, line: 0, column: 0, level: "error", message: e.message })) };
  }
  const s = new MagicString(code);
  const diagnostics = [];
  const out = intlPass({ code, id, program, s, diagnostics });
  if (!out.count) {
    return { code, messages: out.messages, diagnostics };
  }
  s.prepend(out.header);
  return { code: s.toString(), messages: out.messages, diagnostics };
}
