// Trial (T1626): a name too long for its row fades at its end instead of the ellipsis. The
// canvas's comparison sets it; it goes when the owner has chosen.
import { createContext } from "react";

// `all`: the preview line under a name fades too.
export const NameFadeContext = createContext<"none" | "names" | "all">("none");
