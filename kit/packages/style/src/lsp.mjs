#!/usr/bin/env node
// Our class checker as a language server: while the developer types, it reports what the build
// would report about classes, at the class itself: unknown to Tailwind, or not drawable exactly
// here (with the reason). It covers styled templates and their variant strings, `className` and
// `cn(...)`. It runs the build step itself (transform.mjs), so the editor and the build cannot
// disagree. It sits next to the Tailwind CSS language server, which completes classes and shows
// their CSS (settings in editor-settings.jsonc).
//
//   kit-style-lsp --stdio         initializationOptions: { css: "src/app.css" } (relative to the
//                                 workspace root; without it: Tailwind, our utilities and tokens)
//
// TypeScript 7's language service has no plugin interface, so a TypeScript plugin is not an
// option; a lint rule would need a synchronous resolver (Tailwind's engine loads asynchronously).
import { fileURLToPath } from "node:url";
import { resolve } from "node:path";
import { createResolver } from "./resolve.mjs";
import { transformSource } from "./transform.mjs";
import { createModuleIndex } from "./tiwi-transform.mjs";

const SOURCE = "kit-style";
let resolver = null;
let root = process.cwd();
const index = createModuleIndex();
const write = (msg) => {
  const data = Buffer.from(JSON.stringify(msg));
  process.stdout.write(`Content-Length: ${data.length}\r\n\r\n`);
  process.stdout.write(data);
};
const log = (message) => write({ jsonrpc: "2.0", method: "window/logMessage", params: { type: 4, message } });

/** Diagnostics for one document's text, as LSP diagnostics. */
export function diagnose(text, path, res) {
  let out = [];
  try {
    out = (transformSource(text, path, res, { index })?.diagnostics ?? []).filter((d) => d.level !== "info");
  } catch (e) {
    out = [{ line: 1, column: 1, level: "error", cls: "", message: `style compiler: ${e.message}` }];
  }
  const lines = text.split("\n");
  return out.map((d) => {
    const line = d.line - 1, ch = d.column - 1;
    const rest = lines[line]?.slice(ch) ?? "";
    const len = d.cls && rest.startsWith(d.cls) ? d.cls.length : Math.max(1, rest.match(/^\S*/)?.[0].length ?? 1);
    return {
      range: { start: { line, character: ch }, end: { line, character: ch + len } },
      severity: d.level === "error" ? 1 : 2,
      source: SOURCE,
      message: d.message,
    };
  });
}

function check(uri, text) {
  if (!resolver) return;
  const path = uri.startsWith("file://") ? fileURLToPath(uri) : uri;
  if (!/\.(tsx|jsx|ts)$/.test(path)) return;
  const t0 = performance.now();
  write({ jsonrpc: "2.0", method: "textDocument/publishDiagnostics", params: { uri, diagnostics: diagnose(text, path, resolver) } });
  log(`checked ${path} in ${(performance.now() - t0).toFixed(1)} ms`);
}

async function handle(msg) {
  const { id, method, params } = msg;
  if (method === "initialize") {
    if (params.rootUri) root = fileURLToPath(params.rootUri);
    const css = params.initializationOptions?.css;
    const t0 = performance.now();
    resolver = await createResolver(css ? { cssFile: resolve(root, css) } : {});
    write({ jsonrpc: "2.0", id, result: { capabilities: { textDocumentSync: 1 }, serverInfo: { name: SOURCE, version: "0.0.0" } } });
    log(`Tailwind design system loaded in ${(performance.now() - t0).toFixed(0)} ms`);
    return;
  }
  if (method === "textDocument/didOpen") return check(params.textDocument.uri, params.textDocument.text);
  if (method === "textDocument/didChange") return check(params.textDocument.uri, params.contentChanges.at(-1).text);
  if (method === "shutdown") return write({ jsonrpc: "2.0", id, result: null });
  if (method === "exit") process.exit(0);
  if (id !== undefined) write({ jsonrpc: "2.0", id, result: null });
}

if (process.argv.includes("--stdio")) {
  let buf = Buffer.alloc(0);
  let queue = Promise.resolve();
  process.stdin.on("data", (chunk) => {
    buf = Buffer.concat([buf, chunk]);
    for (;;) {
      const sep = buf.indexOf("\r\n\r\n");
      if (sep < 0) return;
      const len = Number(/Content-Length: (\d+)/i.exec(buf.subarray(0, sep).toString())?.[1]);
      if (buf.length < sep + 4 + len) return;
      const msg = JSON.parse(buf.subarray(sep + 4, sep + 4 + len).toString());
      buf = buf.subarray(sep + 4 + len);
      queue = queue.then(() => handle(msg));
    }
  });
}
