// The side of a drawn icon's tile in a row of a table or a list, in points. For the round of T1128,
// which tries sizes; a row's box for an icon stays 16, and the drawing lies over it. Undefined, a row is
// as it was: 16, and in a list no further from its name.
import { createContext } from "react";

export const RowDrawingSizeContext = createContext<number | undefined>(undefined);
