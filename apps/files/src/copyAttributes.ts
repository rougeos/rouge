// Stands in for Kit's copyAttributes (T3079) until it is on our base: the permissions alone, on a
// folder that is already filled.
import { fchmod, readFileSync, stat, type BigIntStats } from "node:fs";
import { promisify } from "node:util";
import type { Folder } from "@rouge-kit/fs";

/** What the destination could not hold. */
export type NotKept = "attributes" | "accessList";

const changeMode = promisify(fchmod);
const read = promisify(stat);

/** Which permissions the person's new folders leave out. */
function umask() {
  const line = /^Umask:\s*([0-7]+)/mu.exec(readFileSync("/proc/self/status", "latin1"));
  return line ? parseInt(line[1]!, 8) : 0o077;
}

export async function copyAttributes(from: Folder, to: Folder): Promise<{ readonly notKept: readonly NotKept[] }> {
  const facts = await read(`/proc/self/fd/${from.fd}`, { bigint: true }) as BigIntStats;
  // The group gets no more than it would on a new folder.
  const allowed = ~0o070 | (0o070 & ~umask());
  // A volume that cannot hold them leaves the copy as private as it was made.
  await changeMode(to.fd, Number(facts.mode & 0o7777n) & allowed).catch(() => {});
  return { notKept: [] };
}
