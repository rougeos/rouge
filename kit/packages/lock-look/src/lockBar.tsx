// The lock screen's one bar (T232, T310): everything it says and offers, at the top, at the end side,
// on the popup material so that the library's buttons read in both appearances over any background.
// What is given beside it stands before it, as tall as the bar.
import { useContext, type FC, type ReactNode } from "react";
import { Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { BarLook, type BarLookKind } from "./barLook.ts";
import { Frost } from "./frost.ts";
import { LockBarItems, type LockBarItem, type LockBarKeys } from "./lockBarItems.tsx";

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
  items-center
  gap-1
  pe-1
  rounded-full
  corner-continuous

  ${{
    look: {
      today: `
        h-8
        bg-material
        border-hairline
        border-line-1
      `,
      approved: `
        h-8
        bg-white/80
        dark:bg-[#262626]/80
        border-hairline
        border-line-1
        backdrop-blur-[30px]
      `,
      clear: `
        h-8
        bg-white/15
      `,
      smoke: `
        h-8
        bg-black/60
      `,
      plain: `
        h-8
        bg-material
      `,
      todayOpaque: `
        h-8
        bg-surface-2
        border-hairline
        border-line-1
      `,
      approvedOpaque: `
        h-8
        bg-surface-2
        border-hairline
        border-line-1
      `,
      clearOpaque: `
        h-8
        bg-[#404040]
      `,
      smokeOpaque: `
        h-8
        bg-[#1c1c1e]
      `,
      plainOpaque: `
        h-8
        bg-surface-2
      `,
    },
    frosted: "backdrop-material",
  }}
`;

// White signs on a pane that is dark in both appearances; the others follow the screen's.
const APPEARANCE: Record<BarLookKind, "dark" | undefined> = { today: undefined, approved: undefined, clear: "dark", smoke: "dark", plain: undefined };

//
// Component.
//

export const LockBar: FC<LockBarProps> = props => {
  const { label, testID, inset, items, keys, isResting, children } = props;
  const { kind, isOpaque, people } = useContext(BarLook);
  const isFrosted = useContext(Frost) && !isOpaque && kind !== "clear" && kind !== "approved";

  // `abs`: start, top, end, bottom.
  return (
    <Corner role="none" style={{ abs: [null, inset, inset, null] }}>
      {children}
      {people}
      <Bar key={isResting ? "resting" : "seen"} $look={isOpaque ? `${kind}Opaque` : kind} $frosted={isFrosted} appearance={APPEARANCE[kind]} takesPointer role="toolbar" aria-label={label} testID={testID}>
        <LockBarItems items={items} keys={keys} isResting={isResting} />
      </Bar>
    </Corner>
  );
};
