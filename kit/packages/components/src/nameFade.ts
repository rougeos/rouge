// Trial (T1626): a name too long for its row fades at its end instead of the ellipsis. The
// canvas's comparison sets it; it goes when the owner has chosen.
import { createContext } from "react";

export const NameFadeContext = createContext(false);
