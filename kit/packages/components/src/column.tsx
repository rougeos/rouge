// Column (components.md, section 0): children stacked. What an arranging element starts from:
// `flex`, a direction and `min-w-0`, nothing else. A component adds its own alignment and gap
// with `tiwi(Column)` (docs/component-style.md).
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

/** Children stacked. May shrink below its content's width. */
export const Column = tiwi.view`
  flex
  flex-col
  min-w-0
`;
