// Who holds a disk, for the desktop's own dialog alone (T111; D173: no app is told). The answer is the
// base's (the crate rouge-who, T113), which the framework's helper runs as `kit-system holders`, once a
// question, over the folders where the disk's volumes are open.
import { readDisksFile, DISKS_MAX_FILE, type DisksFile } from "./disksState.ts";
import { helperCandidates } from "./family.ts";
import { fieldsOf, listOf, textOf, type Fields } from "./serviceRead.ts";
import { readStateOnce, type StateFile } from "./stateFile.ts";

export interface DiskHolder {
  readonly who:
    | { readonly app: string; readonly environment?: string }
    | { readonly environment: string }
    /** A program that is no app, by the name it gives itself. */
    | { readonly program: string }
    | { readonly isNotKnown: true };
}

export interface DiskHolders {
  /** Empty means that nothing of the person's was seen, never that the disk is free. */
  readonly holders: readonly DiskHolder[];
  /** The look reached a limit: there may be more than these. */
  readonly isNotWhole: boolean;
}

function readHolder(v: unknown): DiskHolder {
  const o: Fields = fieldsOf(v);
  if (o.app !== undefined) {
    return { who: { app: textOf(o.app), environment: o.environment === undefined ? undefined : textOf(o.environment) } };
  }
  if (o.program !== undefined) return { who: { program: textOf(o.program) } };
  if (o.environment !== undefined) return { who: { environment: textOf(o.environment) } };
  return { who: { isNotKnown: true } };
}

/** The line's text. It throws at what is not one. */
export function readDiskHolders(text: string): DiskHolders {
  const o = fieldsOf(JSON.parse(text));
  return { holders: listOf(o.holders, readHolder), isNotWhole: o.not_whole !== undefined };
}

/** A look ends by itself within a second; one that does not is ended. */
const PATIENCE_MS = 3000;

/** Who holds the disk of `attachment`. Rejects where that cannot be told: never an empty answer then.
 *  `file` and `helper`: a check's own. */
export async function diskHoldersOf(
  attachment: string,
  file = `/run/rouge/disks/${process.getuid?.()}/state.json`,
  helper = helperCandidates(process.env).find((path) => process.getBuiltinModule("node:fs").existsSync(path)),
): Promise<DiskHolders> {
  const stateFile: StateFile<DisksFile> = { file, maxBytes: DISKS_MAX_FILE, read: readDisksFile };
  const read = await readStateOnce(stateFile);
  if (read.kind !== "value") throw new Error("the disks cannot be read");
  const { state, folders } = read.value;
  const volumes = state.disks.find((disk) => disk.attachment === attachment)?.volumes ?? [];
  const open = volumes.flatMap(({ volume }) => folders.get(volume) ?? []);
  if (open.length === 0) return { holders: [], isNotWhole: false };
  if (helper === undefined) throw new Error("no helper");
  const { execFile } = process.getBuiltinModule("node:child_process");
  return new Promise((resolve, reject) => {
    execFile(helper, ["holders", ...open], { timeout: PATIENCE_MS, maxBuffer: 1024 * 1024 }, (error, out) => {
      if (error) return reject(new Error("the look did not end well"));
      try {
        resolve(readDiskHolders(out));
      } catch {
        reject(new Error("the look's answer is not one"));
      }
    });
  });
}
