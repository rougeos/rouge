// Preview only (T2979, the design round on the size of the menu bar's icons): the side of the icons
// that do not take it from IconContext. Undefined, as everywhere but in that entry, is the bar as
// shipped. Removed once the size is chosen.

import { createContext } from "react";

export const BarIconTrialContext = createContext<number | undefined>(undefined);
