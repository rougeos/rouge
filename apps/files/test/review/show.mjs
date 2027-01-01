// What Show in Files finds when the folder of a stopped or cut-off copy is no longer what was made.
import { spawn } from "node:child_process";
import { mkdir, readdir, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as delay } from "node:timers/promises";
import * as fs from "@rouge-kit/fs";
import { open } from "node:fs/promises";
import { matchItem } from "../../src/showItem.ts";
import { home, say, session, transferReadings, tree, words } from "./common.mjs";

const self = fileURLToPath(import.meta.url);
const files = count => Object.fromEntries(Array.from({ length: count }, (_, i) => [`${i}.jpg`, "x".repeat(2000)]));
if (process.argv[2] === "child") {
  const s = await session(process.argv[3], process.argv[4]);
  const how = process.argv[5];
  await s.cache.paste(["From/Photos"], "To");
  for (;;) {
    const row = s.queue.snapshot().transfers[0];
    if (how === "preparing" ? row?.phase === "discovering" && !row.isQueued : how === "cut as soon as made" ? row?.phase === "copying" : row?.items?.copied > 50 && row.phase === "copying") break;
    await delay(1);
  }
  process.kill(process.pid, "SIGKILL");
} else {
  const identity = async path => {
    const parent = await open(join(path, ".."), "r");
    try {
      const { entries: [item] } = await fs.identifyEntries(parent, [path.split("/").at(-1)]);
      return item.kind === "identified" ? Buffer.from(item.identity).toString("hex") : item.kind;
    } finally { await parent.close(); }
  };
  /** What the press of the button does, up to the selection. */
  async function press(s, destination, name, result) {
    if (!result?.folder) return "no button";
    const shown = await s.cache.shownItem(destination, name, result.folder.item);
    if (!shown) return "says: The copied folder couldn\u2019t be located.";
    const found = await matchItem(s.cache, shown, new AbortController().signal, fs.identifyEntries);
    return "kind" in found ? JSON.stringify(found) : `selects ${found.path}/${found.name}, identity ${Buffer.from(shown.was.item.identity).toString("hex")}`;
  }
  const changes = {
    "as it was": async () => {},
    "renamed": h => rename(join(h, "To/Photos"), join(h, "To/Photos half")),
    "completed by hand": async h => { for (const name of await readdir(join(h, "From/Photos"))) await writeFile(join(h, "To/Photos", name), "hand"); },
    "renamed away and back": async h => { await rename(join(h, "To/Photos"), join(h, "away")); await rename(join(h, "away"), join(h, "To/Photos")); },
    "deleted and made again": async h => { await rm(join(h, "To/Photos"), { recursive: true }); await mkdir(join(h, "To/Photos")); },
    "destination folder moved, another in its place": async h => { await rename(join(h, "To"), join(h, "To old")); await tree(h, { "To/Photos/other": "o" }); },
    "deleted": h => rm(join(h, "To/Photos"), { recursive: true }),
    "replaced by another": async h => {
      await rename(join(h, "To/Photos"), join(h, "To/Photos half"));
      await tree(h, { "To/Photos/the only copy of something.jpg": "precious" });
    },
  };
  for (const when of ["cut", "cut as soon as made", "preparing", "stopped"]) {
    for (const [what, change] of Object.entries(changes)) {
      const h = await home();
      await tree(join(h, "From/Photos"), files(when === "preparing" ? 60_000 : 3000));
      const database = join(h, "db.sqlite");
      let s, result, destination = "To", name = "Photos";
      if (when === "stopped") {
        s = await session(h, database);
        await s.cache.paste(["From/Photos"], "To");
        while (!(s.queue.snapshot().transfers[0]?.items?.copied > 50)) await delay(1);
        s.queue.cancel(s.queue.snapshot().transfers[0]);
        while (!s.queue.snapshot().transfers[0].result) await delay(5);
        result = s.queue.snapshot().transfers[0].result;
      } else {
        const child = spawn(process.execPath, [self, "child", h, database, when], { stdio: ["ignore", "inherit", "inherit"] });
        await new Promise(done => child.once("exit", done));
        s = await session(h, database);
        const readings = transferReadings(s.queue);
        readings.subscribe({}, () => {});
        result = readings.get().evidence?.find(record => record.isCutFolder)?.result;
      }
      const made = await identity(join(h, "To/Photos"));
      let applied = true;
      await change(h).catch(() => { applied = false; });
      const now = await identity(join(h, "To/Photos"));
      const answer = await press(s, destination, name, result);
      say("show", when, "|", what, "| row:", result ? words(result) : "none", 
        "| at the name now", now === made ? "the same item" : now === "missing" ? "nothing" : "ANOTHER item", applied ? "" : "(change not possible: no folder)", "| press:", answer.replace(/identity (\w+)/, (_, hex) => `identity ${hex === made ? "of the copy's folder" : "NOT the copy's folder"}`),
        "| saved identity in result:", result?.folder?.item ? (result.folder.item === made ? "the copy's" : "differs") : "none");
      s.cache.close();
    }
  }
  process.exit(0);
}
