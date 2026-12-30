// The lock screen's one bar (T232, T310): everything it says and offers, at the top, at the end side,
// on the popup material so that the library's buttons read in both appearances over any background.
// What is given beside it stands before it, as tall as the bar.
import { useContext, type FC, type ReactNode } from "react";
import { Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Frost } from "./frost.ts";
import { GlassLook } from "./glassLook.ts";
import { LockBarItems, type LockBarItem, type LockBarKeys } from "./lockBarItems.tsx";
import { LockGlass } from "./lockGlass.tsx";

//
// Props.
//

interface LockBarProps {
  readonly label: Text;
  readonly testID: string;
  /** Distance from the screen's edges (`barInset`). */
  readonly inset: number;
  readonly items: readonly LockBarItem[];
  readonly keys?: LockBarKeys;
  /** Nobody sees it. A menu that is open goes with its bar then, at once: on its own it would be on its way
   *  out in the next picture that is seen. And none opens, by a press that comes late. */
  readonly isResting?: boolean;
  /** Beside the bar: the other people's pictures. */
  readonly children?: ReactNode;
}

//
// Style.
//

const Corner = tiwi(Row)`
  absolute
  items-center
  gap-2
`;

// The first item's own space is the bar's at its start: 12 pt before it (lockBarItems.tsx).
const Bar = tiwi(Row)`
  h-8
  items-center
  gap-1
  pe-1
  rounded-full
  corner-continuous

  ${{
    material: `
      bg-material
      border-hairline
      border-line-1
    `,
    frosted: "backdrop-material",
  }}
`;

//
// Component.
//

export const LockBar: FC<LockBarProps> = props => {
  const { label, testID, inset, items, keys, isResting, children } = props;
  const glass = useContext(GlassLook);
  const isFrosted = useContext(Frost) && !glass;

  // `abs`: start, top, end, bottom.
  return (
    <Corner role="none" style={{ abs: [null, inset, inset, null] }}>
      {children}
      <Bar key={isResting ? "resting" : "seen"} $material={!glass} $frosted={isFrosted} appearance={glass && "dark"} takesPointer role="toolbar" aria-label={label} testID={testID}>
        <LockGlass isField={false} />
        <LockBarItems items={items} keys={keys} isResting={isResting} />
      </Bar>
    </Corner>
  );
};
