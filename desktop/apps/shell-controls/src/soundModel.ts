// What the sound menu, its bar item and its tile draw from the sound server's word: which glyph,
// and the rows of a list of devices.
import { volume, volume1, volume2, volumeX, type FilledIcon } from "@rouge-kit/icons";
import type { SoundDevice } from "@rouge-kit/system";

//
// Types.
//

export interface SoundRow extends SoundDevice {
  /** Unplugged while the menu was open: the row stays where it was and takes no press. */
  readonly isGone: boolean;
}

//
// Constants.
//

/** Up to here the speaker has one wave: as the overlay of the volume's keys has it. */
const LOW = 6 / 16;

//
// Functions.
//

/** The speaker's glyph for what is heard: crossed while muted or with nothing to play on. */
export function soundGlyph(level: number | undefined, isMuted: boolean): FilledIcon {
  if (isMuted || level === undefined) return volumeX;
  return level === 0 ? volume : level <= LOW ? volume1 : volume2;
}

/** The rows of a list, keeping the places of an open menu: no row moves under the pointer, what is
 *  new comes at the end, and what is gone stays. With nothing shown before, the list as it is. */
export function soundRows(shown: readonly SoundRow[], devices: readonly SoundDevice[]): readonly SoundRow[] {
  const there = new Map(devices.map((device) => [device.id, device]));
  const kept = shown.map((row): SoundRow => {
    const device = there.get(row.id);
    return device ? { ...device, isGone: false } : { ...row, isDefault: false, isGone: true };
  });
  const known = new Set(shown.map((row) => row.id));
  return [...kept, ...devices.filter((device) => !known.has(device.id)).map((device) => ({ ...device, isGone: false }))];
}
