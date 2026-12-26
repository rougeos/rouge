// T1612, a compare entry's options for the line height of a dialog's description and the gaps
// that go with it, set only by "Dialog: line height (compare)"; goes, with every read of it, when
// the owner has chosen.
import { createContext } from "react";

export interface DialogTrial {
  /** The description's line, in points. */
  readonly line: 17 | 19 | 20 | 21;
  /** Title to description. */
  readonly above: number;
  /** Description to the choices under it. */
  readonly between: number;
  /** The last of them to the buttons. */
  readonly below: number;
}

export const DialogTrialContext = createContext<DialogTrial | undefined>(undefined);
