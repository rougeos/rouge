// The speaker for a volume: the set's own three, chosen by the level as the desktop's overlay does
// (settled in T194), so that everything that shows the volume shows the same one.
//
//   <Icon icon={volumeLevel(0.56, false)} isFilled />
import { volume1, volume2, volumeX, type FilledIcon } from "./index.ts";

//
// Constants.
//

/** The volume keys' steps from silent to full, and the last of them with one wave. */
const STEPS = 16;
const ONE_WAVE_STEPS = 6;

//
// Icon.
//

/** The speaker at `level` (0 to 1): crossed out when muted or silent, then one wave, then two. */
export const volumeLevel = (level: number, isMuted: boolean): FilledIcon => {
  const steps = Math.round(level * STEPS);
  return isMuted || steps <= 0 ? volumeX : steps <= ONE_WAVE_STEPS ? volume1 : volume2;
};
