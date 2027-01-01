// The repair: what is said and left where permissions cannot be given, and what can be moved to Trash.
import { chmod, mkdir, readdir, writeFile } from "node:fs/promises";
import { renameSync, statSync } from "node:fs";
import { createServer } from "node:net";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import * as fs from "@rouge-kit/fs";
import { FolderCache } from "../../src/folderCache.ts";
import { copy, dir, home, hooked, say, tree, words } from "./common.mjs";

const mode = path => (statSync(path).mode & 0o7777).toString(8);
const short = r => JSON.stringify({ kind: r.kind, code: r.code, copied: r.folder?.copied, total: r.folder?.total, failures: r.folder?.failures,
  missing: r.folder?.missing.length, isNotKept: r.folder?.isNotKept, unverified: r.isFolderUnverified, notKept: r.notKept });
const socket = async path => {
  const server = createServer();
  await new Promise(done => server.listen(path, done));
  server.unref();
};
// The path of a socket is short by the system's rule: made under a short name and moved.
const socketAt = async (h, path) => {
  const made = join(h, "s");
  await socket(made);
  renameSync(made, path);
};
async function one(label, files, readOnly, { sockets = [], ops } = {}) {
  const h = await home();
  await tree(join(h, "From/A"), files);
  for (const path of sockets) await socketAt(h, join(h, "From/A", path));
  for (const path of readOnly) await chmod(join(h, "From/A", path), 0o500);
  const r = await copy(join(h, "From"), "A", join(h, "To"), ops ? { ops: ops(h) } : {});
  const left = [];
  for (const path of readOnly) {
    try { left.push(`${path || "top"}=${mode(join(h, "To/A", path))}`); } catch { left.push(`${path || "top"}=not there`); }
  }
  say(label, short(r), words(r), "| modes", left.join(" "));
  return h;
}
const name = value => String(Buffer.from(value.name));
// 1. A folder of the copy renamed while the rest is copied.
for (const sockets of [[], ["s"]]) {
  await one(`copy-folder-renamed ${sockets.length ? "incomplete" : "complete"}`, { "ro/inside": "i", "zz": "z" }, ["ro"], {
    sockets,
    ops: h => hooked({ copyWithoutReplacing: from => { if (name(from) === "zz") renameSync(join(h, "To/A/ro"), join(h, "To/A/ro by hand")); } }),
  });
}
// 2. The root lacks something itself.
await one("root-lacks", { "f": "f" }, [""], { sockets: ["s"] });
// 3. More folders lack something than are listed.
{
  const many = Array.from({ length: 30 }, (_, i) => `d${String(i).padStart(2, "0")}`);
  const h = await home();
  await tree(join(h, "From/A"), Object.fromEntries(many.map(d => [`${d}/f`, "f"])));
  await tree(join(h, "From/A"), { "whole/f": "f" });
  for (const d of many) await socketAt(h, join(h, "From/A", d, "s"));
  for (const d of [...many, "whole"]) await chmod(join(h, "From/A", d), 0o500);
  const r = await copy(join(h, "From"), "A", join(h, "To"));
  say("thirty-lack", short(r), "| left 700:", many.filter(d => mode(join(h, "To/A", d)) === "700").length, "of 30; whole", mode(join(h, "To/A/whole")));
}
// 4. The operation itself throws in the pass.
{
  let calls = 0;
  await one("pass-throws", { "a/f": "f", "b/f": "f" }, ["a", "b"], {
    ops: () => ({ ...hooked({}), copyAttributes: async () => { calls++; throw Object.assign(new Error("x"), { code: "EIO" }); } }),
  });
}
// 5. What Move to Trash in Files answers for a copy.
{
  for (const [label, sockets, readOnly, at, item] of [
    ["complete, read-only top", [], ["", "ro"], "To", "A"],
    ["incomplete, read-only top and folders", ["lacking/s"], ["", "ro", "lacking"], "To", "A"],
    ["complete, writable top with a read-only folder", [], ["ro"], "To", "A"],
    ["complete, the read-only folder inside", [], ["ro"], "To/A", "ro"],
    ["incomplete, the read-only folder inside", ["lacking/s"], ["", "ro"], "To/A", "ro"],
    ["incomplete, a file inside the read-only folder", ["lacking/s"], ["", "ro"], "To/A/ro", "inside"],
  ]) {
    const account = await home();
    const root = join(account, "files");
    for (const path of ["files/From", "files/To", "trash/files", "trash/info"]) await mkdir(join(account, path), { recursive: true });
    await tree(join(root, "From/A"), { "ro/inside": "i", "lacking/f": "f" });
    for (const path of sockets) await socketAt(account, join(root, "From/A", path));
    for (const path of readOnly) await chmod(join(root, "From/A", path), 0o500);
    const r = await copy(join(root, "From"), "A", join(root, "To"));
    const cache = new FolderCache(root);
    const trash = await cache.openHomeTrash(account);
    cache.subscribe(at, () => {});
    await cache.prepareForOpen(at);
    let answer;
    try { answer = (await cache.moveToTrash(trash, at, cache.get(at), item)); } catch (error) { answer = { threw: error.code ?? error.message }; }
    say("trash", label, "| copy", r.kind, "| answer", JSON.stringify({ kind: answer.kind, code: answer.code, threw: answer.threw }));
    await trash?.directory.close();
    cache.close();
  }
}
process.exit(0);
