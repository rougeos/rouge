// Copies and says it is done; run.sh then takes the disk as it is at that moment.
import { execFileSync } from "node:child_process";
import { mkdir, rm, symlink } from "node:fs/promises";
import { join } from "node:path";
import { copy, say } from "./common.mjs";

const at = join(process.env.FILES_TEST_ROOT, "crash");
await rm(at, { recursive: true, force: true });
await mkdir(join(at, "From/A/sub/empty"), { recursive: true });
await mkdir(join(at, "To"), { recursive: true });
for (let i = 0; i < 200; i++) execFileSync("dd", ["if=/dev/urandom", `of=${join(at, "From/A", i % 2 ? "sub" : "", `${i}`)}`, "bs=100K", "count=1", "status=none"]);
for (let i = 0; i < 30; i++) {
  await mkdir(join(at, "From/A/links", `d${i}`, "inner"), { recursive: true });
  await symlink("../sub", join(at, "From/A/links", `d${i}`, "inner", "l"));
}
execFileSync("sync");
const r = await copy(join(at, "From"), "A", join(at, "To"));
say("crash: copy says", r.kind, r.folder?.copied, "of", r.folder?.total);
process.exit(0);
