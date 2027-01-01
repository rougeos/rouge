// Two large folder copies at once: memory, open files, how long the thread is held.
import { mkdir, writeFile } from "node:fs/promises";
import { readdirSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { folderCopier } from "../../src/folderCopy.ts";
import { copy, home, kit, say } from "./common.mjs";

const h = await home();
for (const name of ["A", "B"]) {
  await mkdir(join(h, "From", name, "flat"), { recursive: true });
  for (let i = 0; i < 100_000; i += 500) await Promise.all(Array.from({ length: 500 }, (_, j) => writeFile(join(h, "From", name, "flat", `file ${i + j}`), "x")));
}
let last = performance.now(), stall = 0, rss = 0, fds = 0;
const beat = setInterval(() => {
  const now = performance.now(); stall = Math.max(stall, now - last); last = now;
  rss = Math.max(rss, process.memoryUsage().rss); fds = Math.max(fds, readdirSync("/proc/self/fd").length);
}, 10);
const before = process.memoryUsage().rss;
const start = performance.now();
const copier = folderCopier(kit);
const results = await Promise.all(["A", "B"].map(n => copy(join(h, "From"), n, join(h, "To"), { copier, onProgress: () => {} })));
clearInterval(beat);
say("two folders of 100,000:", results.map(r => r.kind).join(), "in", Math.round((performance.now() - start) / 1000), "s; held at most", Math.round(stall), "ms; rss MB", Math.round(before / 1e6), "->", Math.round(rss / 1e6), "; descriptors", fds);
process.exit(0);
