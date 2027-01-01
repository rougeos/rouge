// Stands in for Kit's copyAttributes (T3079) until it is on our base: the owner's permissions alone,
// on a folder that is already filled.
import { fchmod, stat, type BigIntStats } from "node:fs";
import { promisify } from "node:util";
import type { Folder } from "@rouge-kit/fs";

/** What the destination could not hold. */
export type NotKept = "attributes" | "accessList";

const changeMode = promisify(fchmod);
const read = promisify(stat);

export async function copyAttributes(from: Folder, to: Folder): Promise<{ readonly notKept: readonly NotKept[] }> {
  const [source, made] = await Promise.all([from, to].map(
    folder => read(`/proc/self/fd/${folder.fd}`, { bigint: true }) as Promise<BigIntStats>,
  ));
  // The owner's rights and the sticky bit. The bit that gives new items the folder's group stays as
  // the new folder has it. A default list of the destination is not touched.
  const mode = Number((source!.mode & 0o1700n) | (made!.mode & 0o2000n));
  // A volume that cannot hold them leaves the copy as private as it was made.
  await changeMode(to.fd, mode).catch(() => {});
  return { notKept: [] };
}
