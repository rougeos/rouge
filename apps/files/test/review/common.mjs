// Review probes of Paste (T3072). Not tests: each prints what is on the disk and what is said of it.
import { mkdtemp, mkdir, open, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import * as fs from "@rouge-kit/fs";
import { folderCopier } from "../../src/folderCopy.ts";
import { FolderCache } from "../../src/folderCache.ts";
import { TransferRequests } from "../../src/transferRequests.ts";
import { copyAttributes } from "../../src/copyAttributes.ts";
import { missingText, notKeptText, outcome } from "../../src/transferText.ts";

export const root = process.env.FILES_TEST_ROOT;
const app = fileURLToPath(new URL("../..", import.meta.url));
await mkdir(root, { recursive: true });
export const dir = await mkdtemp(join(root, "review-"));
const bundle = join(dir, "state.mjs");
await build({
  stdin: { contents: `export { LiveDb } from "@rouge-kit/live-query"; export { FilesWindows } from "./src/windowState.ts"; export { transferReadings } from "./src/useTransfers.ts";`, resolveDir: app },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  external: ["react", "react/*", "bun:*", "@rouge-kit/react/platform"],
});
export const { LiveDb, FilesWindows, transferReadings } = await import(pathToFileURL(bundle).href);

export const say = (...parts) => console.log("PROBE", ...parts);

export async function session(home, database) {
  const app = { work: undefined, quits: 0 };
  const db = await LiveDb.open(database);
  new FilesWindows(db);
  const requests = new TransferRequests(db);
  const cache = new FolderCache(home, undefined, undefined, undefined,
    { setUnfinishedWork: work => { app.work = work; return true; }, quit: () => { app.quits++; } }, requests);
  return { db, requests, cache, queue: cache.transfers, app };
}

export async function home() {
  const path = await mkdtemp(join(dir, "home-"));
  await mkdir(join(path, "From"));
  await mkdir(join(path, "To"));
  return path;
}

export async function tree(base, files) {
  for (const [path, content] of Object.entries(files)) {
    await mkdir(join(base, path, ".."), { recursive: true });
    if (content === null) await mkdir(join(base, path), { recursive: true });
    else await writeFile(join(base, path), content);
  }
}

export const kit = {
  copyAttributes, copyWithoutReplacing: fs.copyWithoutReplacing, createFolder: fs.createFolder,
  identifyEntries: fs.identifyEntries, openFolder: fs.openFolder,
};

/** Kit's own operations, with something done right before each. */
export function hooked(hooks) {
  return Object.fromEntries(Object.entries(kit).map(([key, operation]) => [key, async (...args) => {
    await hooks[key]?.(...args);
    return operation(...args);
  }]));
}

export async function copy(from, name, to, { as = name, ops = kit, copier = folderCopier(ops), signal, onProgress } = {}) {
  const source = await open(from, "r");
  const destination = await open(to, "r");
  try {
    const { entries: [item] } = await fs.identifyEntries(source, [name]);
    return await copier(source, name, destination, as, { item: item.identity, signal: signal ?? new AbortController().signal, onProgress });
  } finally {
    await source.close();
    await destination.close();
  }
}

/** What the row would say. */
export function words(result) {
  const line = result.folder ? "The original folder is unchanged." : "The original file is unchanged.";
  const stopped = result.kind === "canceled";
  return JSON.stringify({ outcome: outcome(result, "copy"), below: missingText(result) ?? notKeptText(result) ?? (stopped ? line : undefined) });
}
