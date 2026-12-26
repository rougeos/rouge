// T1611, a compare entry's options for the window title's size and its gap to the subtitle, set
// only by "Window: title and subtitle (compare)"; goes, with every read of it, when the owner has
// chosen.
import { createContext } from "react";

export interface TitleTrial {
  readonly size: 13 | 14 | 15;
  readonly gap: 6 | 8 | 10;
  readonly subtitle: 11 | 12;
}

export const TitleTrialContext = createContext<TitleTrial | undefined>(undefined);

// What puts the gap at 6 before any is added, in points, for each size: measured, since a
// title's baseline lies differently in each line.
const AT_SIX: Record<`${TitleTrial["size"]}/${TitleTrial["subtitle"]}`, number> = {
  "13/11": 0, "14/11": 0, "15/11": 0,
  "13/12": 0, "14/12": 0, "15/12": -0.5,
};

/** The space over the subtitle that gives the trial's gap. */
export function trialSpace(trial: TitleTrial): number {
  return trial.gap - 6 + AT_SIX[`${trial.size}/${trial.subtitle}`];
}
