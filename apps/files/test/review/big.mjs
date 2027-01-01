// A sparse file above 4 GiB, and a file that grows while it is copied.
import { execFileSync, spawn } from "node:child_process";
import { open, stat, writeFile, mkdir, truncate } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { copy, home, say } from "./common.mjs";

const h = await home();
await mkdir(join(h, "From/A"));
const big = join(h, "From/A/big");
await writeFile(big, "");
await truncate(big, 4.5 * 2 ** 30);
const f = await open(big, "r+");
for (const at of [0, 2 ** 32 - 5, 4.5 * 2 ** 30 - 10]) await f.write("MARKERMARK", at);
await f.close();
const r = await copy(join(h, "From"), "A", join(h, "To"));
let same = false;
try { execFileSync("cmp", [big, join(h, "To/A/big")]); same = true; } catch {}
say("4.5 GiB sparse", r.kind, "identical:", same, "blocks", (await stat(big)).blocks, "->", (await stat(join(h, "To/A/big"))).blocks);
execFileSync("rm", ["-rf", join(h, "To/A"), big]);

for (const how of ["append", "shrink", "rewrite"]) {
  const path = join(h, "From/A/moving");
  execFileSync("dd", ["if=/dev/urandom", `of=${path}`, "bs=1M", "count=400", "status=none"]);
  let writer;
  const result = await copy(join(h, "From"), "A", join(h, "To"), {
    onProgress: p => {
      if (p.phase !== "copying" || writer) return;
      writer = (async () => {
        const handle = await open(path, "r+");
        if (how === "append") await handle.write("more", 400 * 2 ** 20);
        if (how === "shrink") await handle.truncate(399 * 2 ** 20);
        if (how === "rewrite") await handle.write("changed", 0);
        await handle.close();
      })();
    },
  });
  await writer;
  say("source", how, "during the copy:", result.kind, result.folder?.copied, result.folder?.total, JSON.stringify(result.folder?.missing), "shared", result.isShared ?? false);
  execFileSync("rm", ["-rf", join(h, "To/A")]);
}
process.exit(0);
