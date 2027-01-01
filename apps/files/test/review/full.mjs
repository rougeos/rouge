// A volume with ever less room: whatever is called copied, or listed as copied, is whole.
import { execFileSync } from "node:child_process";
import { mkdtemp, mkdir, readdir, readFile, rm, statfs, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { randomBytes } from "node:crypto";
import { copy, home, say } from "./common.mjs";

const small = process.env.FILES_SMALL_ROOT;
const h = await home();
await mkdir(join(h, "From/A"));
const contents = new Map();
for (let i = 0; i < 12; i++) contents.set(`f${i}`, randomBytes(i % 4 === 3 ? 900_000 : 150_000 + i * 997));
for (const [n, c] of contents) await writeFile(join(h, "From/A", n), c);
const total = [...contents.values()].reduce((a, c) => a + c.length, 0);
const kinds = {};
let bad = 0;
const filler = join(small, "filler");
for (let room = 0; room <= total + 1_500_000; room += 61_440) {
  await rm(filler, { force: true });
  const to = await mkdtemp(join(small, "to-"));
  execFileSync("sync");
  const { bavail, bsize } = await statfs(small);
  const fill = Math.max(0, bavail * bsize - room);
  try { execFileSync("fallocate", ["-l", String(fill), filler]); } catch {}
  let r;
  try { r = await copy(join(h, "From"), "A", to); } catch (e) { r = { kind: "threw " + e.code }; }
  kinds[r.kind] = (kinds[r.kind] ?? 0) + 1;
  let there = [];
  try { there = await readdir(join(to, "A")); } catch {}
  for (const n of there) {
    if (!contents.get(n)?.equals(await readFile(join(to, "A", n)))) { bad++; say("NOT WHOLE", n, room, r.kind); }
  }
  if (r.kind === "copied" && there.length !== 12) { bad++; say("copied but", there.length, room); }
  if (r.folder && r.folder.copied !== there.length) say("count says", r.folder.copied, "disk has", there.length, r.kind);
  await rm(to, { recursive: true, force: true });
}
say("full volume sweep", JSON.stringify(kinds), "wrong:", bad);
process.exit(0);
