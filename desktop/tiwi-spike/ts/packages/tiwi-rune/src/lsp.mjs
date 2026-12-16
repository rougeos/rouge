#!/usr/bin/env node
// A language server that reports, while the developer types, what the build would report about
// classes: unknown to Tailwind (error), or not drawable by our renderer (warning, with the reason),
// in styled templates, variant strings, className and cn(...). It runs the build step itself
// (transform.mjs and the layer's transform), so the editor and the build cannot disagree. It sits
// next to the Tailwind CSS language server, which does completion and hover.
//
//   node src/lsp.mjs --stdio      initializationOptions: { css: "app/src/app.css" }
//
// TypeScript 7's language service has no plugin interface, so a TypeScript plugin was not an
// option; a lint rule would need a synchronous resolver (Tailwind's engine loads asynchronously).
import { createResolver } from "tailwind-rune/resolve";
import { transformSource } from "tailwind-rune/transform";
import { transformStyled } from "./transform.mjs";
import { fileURLToPath } from "node:url";
import { resolve } from "node:path";

let resolver = null;
let root = process.cwd();
const docs = new Map();
const write = (msg) => {
  const data = Buffer.from(JSON.stringify(msg));
  process.stdout.write(`Content-Length: ${data.length}\r\n\r\n`);
  process.stdout.write(data);
};

function check(uri, text) {
  if (!resolver) return;
  const path = uri.startsWith("file://") ? fileURLToPath(uri) : uri;
  if (!/\.(tsx|jsx|ts)$/.test(path)) return;
  const t0 = performance.now();
  const out = [];
  try {
    const a = transformStyled(text, path, resolver, {});
    if (a) out.push(...a.diagnostics);
    const b = transformSource(text, path, resolver, {});
    if (b) out.push(...b.diagnostics.filter((d) => d.level !== "info"));
  } catch (e) {
    out.push({ line: 1, column: 1, level: "error", cls: "", message: `tiwi-rune: ${e.message}` });
  }
  const lines = text.split("\n");
  const diagnostics = out.map((d) => {
    const line = d.line - 1, ch = d.column - 1;
    const rest = lines[line]?.slice(ch) ?? "";
    const len = d.cls && rest.startsWith(d.cls) ? d.cls.length : Math.max(1, rest.match(/^\S*/)?.[0].length ?? 1);
    return {
      range: { start: { line, character: ch }, end: { line, character: ch + len } },
      severity: d.level === "error" ? 1 : 2,
      source: "tiwi-rune",
      message: d.message,
    };
  });
  write({ jsonrpc: "2.0", method: "textDocument/publishDiagnostics", params: { uri, diagnostics } });
  write({ jsonrpc: "2.0", method: "window/logMessage", params: { type: 4, message: `checked ${path} in ${(performance.now() - t0).toFixed(1)} ms` } });
}

async function handle(msg) {
  const { id, method, params } = msg;
  if (method === "initialize") {
    if (params.rootUri) root = fileURLToPath(params.rootUri);
    const css = resolve(root, params.initializationOptions?.css ?? "app/src/app.css");
    const t0 = performance.now();
    resolver = await createResolver({ cssFile: css });
    write({ jsonrpc: "2.0", id, result: { capabilities: { textDocumentSync: 1 }, serverInfo: { name: "tiwi-rune", version: "0.0.0" } } });
    write({ jsonrpc: "2.0", method: "window/logMessage", params: { type: 4, message: `Tailwind design system loaded in ${(performance.now() - t0).toFixed(0)} ms` } });
    return;
  }
  if (method === "textDocument/didOpen") { docs.set(params.textDocument.uri, params.textDocument.text); check(params.textDocument.uri, params.textDocument.text); return; }
  if (method === "textDocument/didChange") {
    const text = params.contentChanges.at(-1).text;
    docs.set(params.textDocument.uri, text);
    check(params.textDocument.uri, text);
    return;
  }
  if (method === "textDocument/didClose") { docs.delete(params.textDocument.uri); return; }
  if (method === "shutdown") { write({ jsonrpc: "2.0", id, result: null }); return; }
  if (method === "exit") process.exit(0);
  if (id !== undefined) write({ jsonrpc: "2.0", id, result: null });
}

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
