// Copies a folder and one file, and says how many entries are there once they are called copied.
// onVolumes.sh then takes the disk as it is at that moment, as a loss of power would leave it.
import { mkdir, open, readdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { identifyEntries } from "@rouge-kit/fs";
import { flush, folderCopier } from "../src/folderCopy.ts";

const at = join(process.env.FILES_TEST_ROOT, "cut");
await rm(at, { recursive: true, force: true });
await mkdir(join(at, "From/A/sub/empty"), { recursive: true });
await mkdir(join(at, "To"), { recursive: true });
for (let i = 0; i < 200; i++) {
  await writeFile(join(at, "From/A", i % 2 ? "sub" : "", String(i)), Buffer.alloc(100_000, i), { flush: true });
}
const from = await open(join(at, "From"), "r");
const to = await open(join(at, "To"), "r");
for (const folder of [from, to]) await flush(folder.fd);
const { entries: [item] } = await identifyEntries(from, ["A"]);
const started = performance.now();
const result = await folderCopier()(from, "A", to, "A", { item: item.identity, signal: new AbortController().signal });
const took = Math.round(performance.now() - started);
const there = await readdir(join(at, "To"), { recursive: true });
console.log(`cut: ${result.kind} ${there.length} ${took}ms`);
