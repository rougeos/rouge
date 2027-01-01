// A source that changes while it is read, with proof that the change came before the end.
import { execFileSync } from "node:child_process";
import { openSync, writeSync, ftruncateSync, closeSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { copy, home, say } from "./common.mjs";

for (const how of ["append", "shrink", "rewrite-start", "rewrite-end"]) {
  const h = await home();
  mkdirSync(join(h, "From/A"));
  const path = join(h, "From/A/moving");
  const size = 1500 * 2 ** 20;
  execFileSync("dd", ["if=/dev/urandom", `of=${path}`, "bs=1M", "count=1500", "status=none"]);
  execFileSync("sync");
  let at;
  const result = await copy(join(h, "From"), "A", join(h, "To"), {
    onProgress: p => {
      if (at !== undefined || p.phase !== "copying" || !p.completedBytes || p.completedBytes > size / 2) return;
      at = p.completedBytes;
      const fd = openSync(path, "r+");
      if (how === "append") writeSync(fd, "more", size);
      if (how === "shrink") ftruncateSync(fd, size - 2 ** 20);
      if (how === "rewrite-start") writeSync(fd, "changed", 0);
      if (how === "rewrite-end") writeSync(fd, "changed", size - 100);
      closeSync(fd);
    },
  });
  say("source", how, "at", at, "of", size, "->", result.kind, result.folder?.copied, "of", result.folder?.total, JSON.stringify(result.folder?.missing), "shared", result.isShared ?? false);
  execFileSync("rm", ["-rf", h]);
}
process.exit(0);
