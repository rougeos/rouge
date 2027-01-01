// Permissions and attributes of folders: the pass at the end, and what is said where they did not come.
import { spawn, execFileSync } from "node:child_process";
import { chmod, mkdir, readdir, rename, rm, stat, writeFile } from "node:fs/promises";
import { statSync, renameSync } from "node:fs";
import { createServer } from "node:net";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as delay } from "node:timers/promises";
import { copy, home, hooked, say, session, transferReadings, tree, words } from "./common.mjs";

const self = fileURLToPath(import.meta.url);
const mode = path => (statSync(path).mode & 0o7777).toString(8);
const setTag = path => execFileSync("python3", ["-c", "import os,sys; os.setxattr(sys.argv[1],'user.tag',b'red')", path]);
const tags = path => String(execFileSync("python3", ["-c", "import os,sys; print(os.listxattr(sys.argv[1]))", path])).trim();
const short = r => JSON.stringify({ isNotKept: r.folder?.isNotKept, kind: r.kind, copied: r.folder?.copied, total: r.folder?.total, failures: r.folder?.failures,
  missing: r.folder?.missing, unverified: r.isFolderUnverified, notKept: r.notKept });
const many = async (base, count) => {
  for (let i = 0; i < count; i++) {
    const folder = join(base, `r${String(i).padStart(5, "0")}`);
    await mkdir(folder, { recursive: true });
    await writeFile(join(folder, "f"), "f");
    await chmod(folder, 0o500);
  }
};

if (process.argv[2] === "child") {
  const [, , , h, database] = process.argv;
  const s = await session(h, database);
  await s.cache.paste(["From/A"], "To");
  for (;;) {
    try { if ((statSync(join(h, "To/A/r00000")).mode & 0o777) === 0o500) break; } catch {}
    await delay(1);
  }
  process.kill(process.pid, "SIGKILL");
} else {
  // 1. A read-only folder of the original is renamed after it was copied, while the rest goes on.
  for (const renamed of [false, true]) {
    const h = await home();
    await tree(join(h, "From/A"), { "ro/inside": "i", "zz": "z" });
    setTag(join(h, "From/A/ro"));
    await chmod(join(h, "From/A/ro"), 0o500);
    let done = false;
    const r = await copy(join(h, "From"), "A", join(h, "To"), {
      ops: hooked({ copyWithoutReplacing: from => {
        if (renamed && !done && String(Buffer.from(from.name)) === "zz") { done = true; renameSync(join(h, "From/A/ro"), join(h, "From/A/ro renamed")); }
      } }),
    });
    say("original-renamed", renamed, short(r), words(r), "| copy's ro mode", mode(join(h, "To/A/ro")), "tags", tags(join(h, "To/A/ro")));
  }
  // 2. Something that is not copied (a socket) beside a read-only, tagged folder.
  {
    const h = await home();
    await tree(join(h, "From/A"), { "ro/inside": "i" });
    setTag(join(h, "From/A/ro"));
    setTag(join(h, "From/A"));
    await chmod(join(h, "From/A/ro"), 0o500);
    const server = createServer();
    await new Promise(done => server.listen(join(h, "From/A/s"), done));
    const r = await copy(join(h, "From"), "A", join(h, "To"));
    say("with-socket", short(r), words(r), "| ro mode", mode(join(h, "To/A/ro")), "tags", tags(join(h, "To/A/ro")), "top tags", tags(join(h, "To/A")));
    server.close();
  }
  // 3. Killed in the middle of the pass that sets permissions.
  {
    const h = await home();
    await many(join(h, "From/A"), 3000);
    await chmod(join(h, "From/A"), 0o500);
    const database = join(h, "db.sqlite");
    const child = spawn(process.execPath, [self, "child", h, database], { stdio: ["ignore", "inherit", "inherit"] });
    await new Promise(done => child.once("exit", done));
    const s = await session(h, database);
    const readings = transferReadings(s.queue);
    readings.subscribe({}, () => {});
    const record = readings.get().evidence?.find(r => r.isCutFolder);
    const names = await readdir(join(h, "To/A"));
    const closed = names.filter(n => (statSync(join(h, "To/A", n)).mode & 0o200) === 0).length;
    say("killed-in-pass", record ? words(record.result) : "no notice", "| top mode", mode(join(h, "To/A")), "| folders", names.length, "read-only", closed);
    const moved = await rename(join(h, "To/A"), join(h, "trashed")).then(() => "moved", e => e.code);
    const removed = await rm(join(h, "trashed"), { recursive: true }).then(() => "removed", e => e.code);
    say("killed-in-pass", "move aside (as Trash does):", moved, "| delete with all in it:", removed);
    s.cache.close();
  }
  // 4. Stop pressed when the pass has begun: how long until it ends, and what is said.
  for (const count of [3000, 12000]) {
    const h = await home();
    await many(join(h, "From/A"), count);
    const stop = new AbortController();
    let pressed;
    const began = performance.now();
    const r = await copy(join(h, "From"), "A", join(h, "To"), { signal: stop.signal, onProgress: p => {
      if (p.phase === "finalizing" && pressed === undefined) { pressed = performance.now(); setTimeout(() => stop.abort(), 20); }
    } });
    say("stop-in-pass", count, "read-only folders: whole copy", Math.round(performance.now() - began), "ms; after Stop it went on", Math.round(performance.now() - pressed), "ms;", r.kind, "notKept", JSON.stringify(r.notKept), "| left 0700:", (await readdir(join(h, "To/A"))).filter(n => (statSync(join(h, "To/A", n)).mode & 0o7777) === 0o700).length);
  }
  // 5. The original made private while it is copied.
  {
    const h = await home();
    await tree(join(h, "From/A"), { "p/a": "a", "zz": "z" });
    const r = await copy(join(h, "From"), "A", join(h, "To"), {
      ops: hooked({ copyWithoutReplacing: async from => {
        if (String(Buffer.from(from.name)) === "a") await chmod(join(h, "From/A/p"), 0o700);
      } }),
    });
    say("made-private-while-copied", r.kind, "original", mode(join(h, "From/A/p")), "copy", mode(join(h, "To/A/p")));
  }
  process.exit(0);
}
