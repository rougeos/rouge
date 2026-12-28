// External disks (T2035): what is plugged in, from the base's disk service (T2034,
// os/services/disks), which alone speaks to what mounts them. `disks.state` is how things are
// (useSystemValue).
import { DISKS_MAX_FILE, readDisksFile, type DisksState } from "./disksState.ts";
import { followStateFile } from "./stateFile.ts";
import type { OwnSource } from "./sources.ts";

export { canBeTakenOut, DiskText } from "./disksState.ts";
export type {
  AskedBy, Closing, Disk, DiskKind, DisksState, EjectedDisk, EjectEnd, FormerDisk, ReadOnly, VanishedDisk, Volume, VolumeLabel,
  VolumeState, Writing,
} from "./disksState.ts";
export { diskName, volumeName } from "./diskNames.ts";

export interface Disks {
  /** `noService`: there is no disk service here. It and `unknown` are not "no disks": say that disks
   *  are not available. */
  readonly state: OwnSource<DisksState>;
}

export interface DisksPlaces {
  /** The state file. */
  readonly file: string;
}

/** The service at `places`: for a test, a stand-in's. An app takes `disks`. */
export function disksAt({ file }: DisksPlaces): Disks {
  return {
    state: {
      family: `disks ${file}`,
      name: "disks.state",
      observe: (onValue, onNoService, onUnknown) => followStateFile(
        { file, maxBytes: DISKS_MAX_FILE, read: (text) => readDisksFile(text).state }, onValue, onNoService, onUnknown,
      ).end,
    },
  };
}

/** The disks of the person the app runs as. */
export const disks: Disks = disksAt({ file: `/run/rouge/disks/${process.getuid?.()}/state.json` });
