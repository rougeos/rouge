// Buttons side by side (components.md, section 3).
import { tiwi } from "@rouge-kit/style";
import { Row } from "./row.tsx";

//
// Style.
//

/** Buttons side by side, 8 px apart. */
export const ButtonGroup = tiwi(Row)`
  items-center
  gap-2
`;
