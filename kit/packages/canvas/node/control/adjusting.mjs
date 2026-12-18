// The control server's adjusting (server.mjs): classes compiled for trying a style, and where an
// element comes from in the source.
import { existsSync, readFileSync, statSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { fileLine } from "./srcmap.mjs";
import { KIT } from "./session.mjs";
import { mtime } from "./helpers.mjs";

export function adjusting(cx) {
  const { css } = cx;

  async function getResolver() {
    if (!cx.resolver) {
      const { createResolver } = await import("@rouge-kit/style/resolve");
      cx.resolver = await createResolver({ cssFile: css });
    }
    return cx.resolver;
  }
  async function compile(classes) {
    await getResolver();
    const { style, issues } = cx.resolver.resolveClasses(classes.split(/\s+/).filter(Boolean));
    const errors = issues.filter((i) => i.level === "error");
    if (errors.length) throw new Error(`the classes do not compile:\n${errors.map((e) => `${e.cls}: ${e.message}`).join("\n")}`);
    return style;
  }

  async function sourceOf(req) {
    const t = await cx.target(req.target);
    if (!t.id) throw new Error("a rectangle has no source");
    const n = await cx.nodeInfo(t.id);
    const src = await placeSrc(n?.src);
    const at = src?.at, use = src?.use;
    if (!at && !use) return { id: t.id, src: null, note: "no source positions: is the canvas in dev mode (kit-canvas dev or start)?" };
    const line = (file, l) => { try { return readFileSync(file, "utf8").split("\n")[l - 1]?.trim() ?? null; } catch { return null; } };
    const out = { id: t.id, kind: n.kind };
    if (at) out.element = { file: relative(KIT, at[0]), line: at[1], column: at[2], code: line(at[0], at[1]) };
    if (use) {
      out.component = { name: use[3] ?? null, usedAt: { file: relative(KIT, use[0]), line: use[1], column: use[2], code: line(use[0], use[1]) } };
      // A styled component: find its declaration (`const Name = tiwi...`) in that file or what it imports.
      const tag = /<([A-Z][\w.]*)/.exec(line(use[0], use[1]) ?? "")?.[1];
      if (tag) {
        out.component.tag = tag;
        const decl = findDeclaration(use[0], tag);
        if (decl) out.component.declaredAt = decl;
      }
    }
    out.path = n.path?.map((p) => p.id).join(" > ");
    return out;
  }

  /** Source positions as recorded (after the style compiler) taken back to the file's own lines. */
  async function placeSrc(src) {
    if (!src) return null;
    const r = await getResolver();
    const fix = (p) => {
      if (!p) return p;
      const file = isAbsolute(p[0]) ? p[0] : join(KIT, p[0]);
      const f = fileLine(file, p[1], p[2], r, mtime(file));
      return [file, f.line, f.column, ...p.slice(3)];
    };
    return { at: fix(src.at), use: fix(src.use) };
  }

  function findDeclaration(file, name, depth = 0) {
    let text;
    try { text = readFileSync(file, "utf8"); } catch { return null; }
    const lines = text.split("\n");
    const re = new RegExp(`^\\s*(export\\s+)?(const|function|let)\\s+${name}\\b`);
    const i = lines.findIndex((l) => re.test(l));
    if (i >= 0) return { file: relative(KIT, file), line: i + 1, code: lines[i].trim(), tiwi: /tiwi[.(]/.test(lines[i]) };
    if (depth > 2) return null;
    const imp = new RegExp(`import\\s*\\{[^}]*\\b${name}\\b[^}]*\\}\\s*from\\s*["'](\\.[^"']+)["']`).exec(text);
    if (!imp) return null;
    for (const ext of ["", ".tsx", ".ts", "/index.tsx", "/index.ts"]) {
      const f = resolve(dirname(file), imp[1] + ext);
      if (existsSync(f) && statSync(f).isFile()) return findDeclaration(f, name, depth + 1);
    }
    return null;
  }

  return { compile, sourceOf, placeSrc };
}
