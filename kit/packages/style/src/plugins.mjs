// The build step as a Vite plugin, an esbuild plugin and a Bun plugin. One pass compiles both
// forms: styled components (`tiwi.view\`...\``) and inline `className` strings.
//
// Every class we cannot draw exactly is an error that names the class, file, line and column,
// and fails the build (in dev mode, the module).
import { readFile } from "node:fs/promises";
import { dirname, resolve as resolvePath } from "node:path";
import { fileURLToPath } from "node:url";
import { createResolver } from "./resolve.mjs";
import { transformSource, formatDiagnostic } from "./transform.mjs";
import { createModuleIndex } from "./tiwi-transform.mjs";

export { formatDiagnostic };

const FILTER = /\.(tsx|jsx|ts)$/;
// This package's own sources (the Tiwi entry and its vendored copy) are not app code.
const PKG = resolvePath(dirname(fileURLToPath(import.meta.url)), "..");
const OWN = [PKG + "/src/", PKG + "/vendor/"];
const skip = (id) => id.includes("node_modules") || OWN.some((d) => id.startsWith(d));

/** An inline source map, for bundlers that take a module's map from its text (esbuild, Bun). */
function withInlineMap(out) {
  if (!out.map) return out.code;
  return out.code + "\n//# sourceMappingURL=data:application/json;base64," + Buffer.from(out.map.toString()).toString("base64") + "\n";
}

/**
 * Options: css (path to the app's Tailwind entry CSS; default: Tailwind, our utilities and the
 * design tokens), strict (warnings fail the build too), verbose, include (RegExp on the module id),
 * root (a folder: the output is then the same wherever the sources are on the machine).
 */
export function styleCompiler(opts = {}) {
  let resolver = null; // a promise of the resolver: made once, again after a stylesheet is saved
  let watcher = null;
  const include = opts.include ?? FILTER;
  const index = createModuleIndex();
  const dependents = new Map(); // base module file -> modules that extend a component of it
  const compiled = new Set(); // the modules compiled with a resolver
  const sheets = new Set(); // the stylesheets a resolver read
  const getResolver = () => {
    if (!resolver) {
      resolver = createResolver({ cssFile: opts.css });
      // The stylesheets it read (the design tokens, our utilities, the app's CSS) are watched:
      // a saved one compiles again every module that holds values from it (hotUpdate below).
      resolver.then((r) => {
        for (const f of r.files ?? []) sheets.add(f);
        watcher?.add([...sheets]);
        // For a host that waits for saved files to be applied (the canvas's control API).
        if (watcher) globalThis.__kitStyleSheets = sheets;
      }, () => {});
    }
    return resolver;
  };
  return {
    name: "style-compiler",
    enforce: "pre",
    configureServer(server) {
      watcher = server.watcher;
    },
    async transform(code, id) {
      if (!include.test(id) || skip(id)) return null;
      const r = await getResolver();
      const out = transformSource(code, id, r, { ...opts, index });
      if (!out) return null;
      compiled.add(id); // a module with no classes holds nothing from the stylesheets
      for (const dep of out.deps ?? []) {
        if (!dependents.has(dep)) dependents.set(dep, new Set());
        dependents.get(dep).add(id);
        this.addWatchFile?.(dep);
      }
      for (const d of out.diagnostics) {
        const loc = { file: d.file, line: d.line, column: d.column - 1 };
        if (d.level === "error" || (opts.strict && d.level === "warning")) this.error({ message: d.message, loc });
        else if (d.level === "warning") this.warn({ message: d.message, loc });
        else if (opts.verbose) this.info?.(formatDiagnostic(d));
      }
      return out.map ? { code: out.code, map: out.map } : null;
    },
    // A base component's classes are compiled into the modules that extend it (the context
    // rule): when its file changes, those modules are compiled again and hot-updated with it.
    hotUpdate({ file, modules }) {
      // A stylesheet a resolver read: every module compiled holds values from it. The next
      // compile makes a new resolver, which reads the stylesheets again. The compiled modules an
      // update can reach without reloading the program (a module that accepts itself, or whose
      // importers all accept it or are reached so) are compiled again and hot-updated. One more
      // would turn the whole update into a program reload, which a module runner skips for a
      // file that is not a module (this stylesheet), so nothing would change; a module with no
      // such way up (the renderer's own lists, the canvas's frame) keeps its old values until it
      // is loaded again. Called once per environment (the client's and the server's).
      if (sheets.has(file)) {
        resolver = null;
        const graph = this.environment.moduleGraph;
        const reach = new Map();
        const reachable = (m, seen = new Set()) => {
          if (reach.has(m)) return reach.get(m);
          if (seen.has(m)) return false;
          seen.add(m);
          const ok = m.isSelfAccepting || (m.importers.size > 0 && [...m.importers].every((i) => i.acceptedHmrDeps?.has(m) || reachable(i, seen)));
          reach.set(m, ok);
          return ok;
        };
        const hot = [];
        for (const id of compiled) {
          for (const m of graph.getModulesByFile(id) ?? []) {
            if (!reachable(m)) continue;
            graph.invalidateModule(m);
            hot.push(m);
          }
        }
        // For a host that waits for this update to be drawn (the canvas's control API).
        if (this.environment.name === "ssr") globalThis.__kitStyleUpdated?.({ sheet: file, files: hot.map((m) => m.file) });
        return [...modules, ...hot];
      }
      const ids = dependents.get(file);
      if (!ids?.size) return;
      const graph = this.environment.moduleGraph;
      const extra = [];
      for (const id of ids) {
        for (const m of graph.getModulesByFile(id) ?? []) {
          graph.invalidateModule(m);
          extra.push(m);
        }
      }
      return [...modules, ...extra];
    },
  };
}

function esbuildMessages(out, opts, code) {
  const lines = code.split("\n");
  const toMsg = (d) => ({ text: d.message, location: { file: d.file, line: d.line, column: d.column - 1, lineText: lines[d.line - 1] ?? "" } });
  return {
    errors: out.diagnostics.filter((d) => d.level === "error" || (opts.strict && d.level === "warning")).map(toMsg),
    warnings: out.diagnostics.filter((d) => d.level === "warning" && !opts.strict).map(toMsg),
  };
}

export function styleCompilerEsbuild(opts = {}) {
  return {
    name: "style-compiler",
    setup(build) {
      let resolver;
      const index = createModuleIndex();
      build.onLoad({ filter: FILTER }, async (args) => {
        if (skip(args.path)) return null;
        resolver ??= await createResolver({ cssFile: opts.css });
        const code = await readFile(args.path, "utf8");
        const out = transformSource(code, args.path, resolver, { ...opts, index });
        if (!out) return null;
        return {
          contents: withInlineMap(out),
          loader: args.path.endsWith("x") ? "tsx" : "ts",
          watchFiles: out.deps ?? [],
          ...esbuildMessages(out, opts, code),
        };
      });
    },
  };
}

/** Bun: `Bun.plugin(styleCompilerBun({ css }))` in a preload, or in `Bun.build({ plugins })`. */
export function styleCompilerBun(opts = {}) {
  return {
    name: "style-compiler",
    setup(build) {
      let resolver;
      const index = createModuleIndex();
      build.onLoad({ filter: FILTER }, async (args) => {
        const code = await readFile(args.path, "utf8");
        const loader = args.path.endsWith("x") ? "tsx" : "ts";
        if (skip(args.path)) return { contents: code, loader };
        resolver ??= await createResolver({ cssFile: opts.css });
        const out = transformSource(code, args.path, resolver, { ...opts, index });
        for (const d of out?.diagnostics ?? []) if (d.level !== "info") console.error(formatDiagnostic(d));
        if (out?.diagnostics.some((d) => d.level === "error")) throw new Error("style compiler: classes that cannot be drawn (see above)");
        return { contents: out ? withInlineMap(out) : code, loader };
      });
    },
  };
}
