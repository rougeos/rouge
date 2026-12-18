// Row (components.md, section 0): children side by side. What an arranging element starts from:
// `flex`, a direction and `min-w-0`, nothing else. A component adds its own alignment and gap
// with `tiwi(Row)` (docs/component-style.md).
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

/** Children side by side. May shrink below its content's width, so a long child never pushes it wider than its space. */
export const Row = tiwi.view`
  flex
  flex-row
  min-w-0
`;
