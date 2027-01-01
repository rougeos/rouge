// One loose file pasted through the queue; run.sh takes the disk the moment the row says copied.
import { execFileSync } from "node:child_process";
import { mkdir, rm, writeFile } from "node:fs/promises";
import { randomBytes } from "node:crypto";
import { join } from "node:path";
import { say, session } from "./common.mjs";

const at = join(process.env.FILES_TEST_ROOT, "crashfile");
await rm(at, { recursive: true, force: true });
await mkdir(join(at, "From"), { recursive: true });
await mkdir(join(at, "To"), { recursive: true });
await writeFile(join(at, "From/photo"), randomBytes(3_000_000));
execFileSync("sync");
const s = await session(at, join("/tmp", `db-${process.pid}.sqlite`));
await s.cache.paste(["From/photo"], "To");
for (;;) {
  const result = s.queue.snapshot().transfers[0]?.result;
  if (result) { say("crash file: the row says", result.kind); break; }
  await new Promise(done => setImmediate(done));
}
process.exit(0);
