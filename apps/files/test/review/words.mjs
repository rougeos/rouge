import { chmod, readdir, readFile, rename, rm, writeFile, rmdir, mkdir, stat } from "node:fs/promises";
import { rmdirSync, unlinkSync, writeFileSync, renameSync, existsSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { folderCopier } from "../../src/folderCopy.ts";
import { copy, home, hooked, kit, say, session, tree, words } from "./common.mjs";

const name = value => Buffer.from(value.name).toString();
const list = async folder => (await readdir(folder, { recursive: true })).sort().join(",");
const short = r => JSON.stringify({ kind: r.kind, copied: r.folder?.copied, total: r.folder?.total, failures: r.folder?.failures,
  missing: r.folder?.missing, unverified: r.isFolderUnverified });

// 1. Stop while the folder is still being counted.
{
  const h = await home();
  await tree(join(h, "From/Photos"), Object.fromEntries(Array.from({ length: 3000 }, (_, i) => [`${i}`, "x"])));
  const stop = new AbortController();
  const r = await copy(join(h, "From"), "Photos", join(h, "To"), { signal: stop.signal, onProgress: () => stop.abort() });
  say("stop-while-preparing", short(r), "folder-at-destination", existsSync(join(h, "To/Photos")), words(r));
}
// 2. An empty subfolder goes after the count.
{
  const h = await home();
  await tree(join(h, "From/A"), { "a/f": "f", "empty": null });
  const r = await copy(join(h, "From"), "A", join(h, "To"), {
    ops: hooked({ copyWithoutReplacing: () => { if (existsSync(join(h, "From/A/empty"))) rmdirSync(join(h, "From/A/empty")); } }),
  });
  say("empty-folder-gone", short(r), words(r));
}
// 3. Another app saves a finished copy by rename while the rest is copied (D536 allows others in).
{
  const h = await home();
  await tree(join(h, "From/A"), { "a/doc": "original", "b/later": "l" });
  const r = await copy(join(h, "From"), "A", join(h, "To"), {
    ops: hooked({ copyWithoutReplacing: async from => {
      if (name(from) !== "later") return;
      await writeFile(join(h, "To/save"), "edited by the person");
      await rename(join(h, "To/save"), join(h, "To/A/a/doc"));
    } }),
  });
  say("saved-in-destination", short(r), words(r), "content", await readFile(join(h, "To/A/a/doc"), "utf8"));
}
// 4. A copied file is deleted in the destination.
{
  const h = await home();
  await tree(join(h, "From/A"), { "a": "1", "b": "2" });
  let done = false;
  const r = await copy(join(h, "From"), "A", join(h, "To"), {
    onProgress: p => { if (p.phase === "finalizing" && !done) { done = true; unlinkSync(join(h, "To/A/a")); } },
  });
  say("removed-in-destination", short(r), words(r));
}
// 5. The destination folder is renamed (as a move to Trash does) during the copy.
{
  const h = await home();
  await tree(join(h, "From/A"), { "a": "1", "b": "2" });
  let done = false;
  const r = await copy(join(h, "From"), "A", join(h, "To"), {
    ops: hooked({ copyWithoutReplacing: () => { if (!done) { done = true; renameSync(join(h, "To/A"), join(h, "trashed")); } } }),
  });
  say("destination-folder-moved-away", short(r), words(r), "to:", await list(join(h, "To")));
}
// 6. Another paste puts a folder into the folder being copied, before the walk reads it.
{
  const h = await home();
  await tree(h, { "From/A/sub/x": "x", "From/Other/o": "o", "To2": null });
  const copier = folderCopier(kit);
  let releaseB, startedB, b;
  const held = new Promise(done => { releaseB = done; });
  const started = new Promise(done => { startedB = done; });
  const ops = hooked({ copyWithoutReplacing: async from => {
    if (name(from) === "o") { startedB(); await held; }
  } });
  const shared = folderCopier(ops);
  b = copy(join(h, "From"), "Other", join(h, "From/A"), { copier: shared });
  await started;
  const a = await copy(join(h, "From"), "A", join(h, "To2"), { copier: shared });
  releaseB();
  say("pasted-into-source-before-start-of-walk", short(a), words(a), "B", (await b).kind);
}
// 7. Names at the length limit, and a paste beside the original.
{
  const h = await home();
  const s = await session(h, join(h, "db.sqlite"));
  const long = "n".repeat(250) + ".jpg";
  await writeFile(join(h, "From", long), "photo");
  await s.cache.paste([`From/${long}`], "From");
  await delay(1500);
  say("long-name-beside", s.queue.snapshot().transfers.map(t => JSON.stringify(t.result)).join(" "));
}
// 8. What a path on the clipboard can reach.
{
  const h = await home();
  const s = await session(h, join(h, "db2.sqlite"));
  await tree(h, { "From/real/f": "f" });
  const { symlink } = await import("node:fs/promises");
  await symlink("/etc", join(h, "From/link"));
  await symlink("real", join(h, "From/inside"));
  for (const path of ["From/link/hostname", "From/link", "From/inside/f", "../x", "From/../From/real", "/proc/self/environ", "From//real", "From/real/", ""]) {
    const answer = await s.cache.paste([path], "To");
    say("clipboard-path", JSON.stringify(path), JSON.stringify(answer.kind === "queued" ? "queued" : answer));
  }
  await delay(500);
  say("clipboard-path arrived", await list(join(h, "To")));
}
// 9. A conflict of a folder, then Keep Both; and the existing folder is untouched.
{
  const h = await home();
  const s = await session(h, join(h, "db3.sqlite"));
  await tree(h, { "From/F/new": "new", "To/F/mine": "mine" });
  await s.cache.paste(["From/F"], "To");
  await delay(1000);
  const [row] = s.queue.snapshot().transfers;
  s.queue.suggest(row.conflict);
  s.queue.keepBoth(s.queue.snapshot().transfers[0].conflict);
  await delay(1500);
  say("folder-conflict", row.result.kind, await list(join(h, "To")));
}
// 10. Xattrs and hard links.
{
  const h = await home();
  await tree(h, { "From/A/f": "f" });
  const { execFileSync } = await import("node:child_process");
  try {
    execFileSync("python3", ["-c", `import os; os.setxattr("${h}/From/A/f","user.tag",b"red"); os.setxattr("${h}/From/A","user.tag",b"blue")`]);
    const r = await copy(join(h, "From"), "A", join(h, "To"));
    const left = execFileSync("python3", ["-c", `import os; print(os.listxattr("${h}/To/A/f"), os.listxattr("${h}/To/A"))`]);
    say("xattrs", r.kind, String(left).trim());
  } catch (error) { say("xattrs not tried", error.message.split("\n")[0]); }
}
process.exit(0);
