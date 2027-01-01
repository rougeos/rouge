// A session that ends, and a process that is killed, in the middle of a folder; then Files again.
import { spawn } from "node:child_process";
import { readdir } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as delay } from "node:timers/promises";
import { home, say, session, transferReadings, tree, words } from "./common.mjs";

const self = fileURLToPath(import.meta.url);
async function midway(s) {
  for (let i = 0; i < 60_000; i++) {
    const row = s.queue.snapshot().transfers[0];
    if (row?.items?.copied > 50) return;
    await delay(1);
  }
  throw new Error("never midway");
}
if (process.argv[2] === "child") {
  const s = await session(process.argv[3], process.argv[4]);
  await s.cache.paste(["From/Photos"], "To");
  await midway(s);
  if (process.argv[5] === "end") {
    // What `finish` of startFiles does on a sign-out.
    s.queue.end(); s.cache.close(); s.db.raw.close();
    process.exit(0);
  }
  process.stdout.write("midway\n");
  await delay(60_000);
} else {
  for (const how of ["kill", "end"]) {
    const h = await home();
    await tree(join(h, "From/Photos"), Object.fromEntries(Array.from({ length: 6000 }, (_, i) => [`${i}.jpg`, "x".repeat(2000)])));
    const database = join(h, "db.sqlite");
    const child = spawn(process.execPath, [self, "child", h, database, how], { stdio: ["ignore", "pipe", "inherit"] });
    if (how === "kill") child.stdout.once("data", () => child.kill("SIGKILL"));
    await new Promise(done => child.once("exit", done));
    const s = await session(h, database);
    await delay(300);
    const readings = transferReadings(s.queue);
    readings.subscribe({}, () => {});
    const drawn = (readings.get().evidence ?? []).filter(record => record.isCutFolder);
    for (const record of drawn) say("after", how, "notice says", words(record.result));
    const arrived = (await readdir(join(h, "To/Photos"))).length;
    say("after", how, "folder To/Photos holds", arrived, "of 6000;",
      "rows the views draw:", s.queue.snapshot().transfers.length, "; notices drawn:", drawn.length, ";",
      "saved:", JSON.stringify(s.requests.read().map(r => [r.state, r.result?.kind, r.progress?.items])),
      "reason for a window:", s.queue.windowReason(new Set()) ?? "none");
  }
  process.exit(0);
}
