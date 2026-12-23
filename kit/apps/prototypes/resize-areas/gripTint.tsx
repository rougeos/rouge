// Where a window resizes, tinted as the compositor's `set_grips` "show" tints it (tint.ts): an
// edge's band blue at 40%, a corner's diagonal orange at 50%. Drawn over the window and under the
// windows in front of it. Placed in the window's hit area, whose top-left is `out` outside the
// window's.
import { useMemo, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Grips } from "./grips.ts";
import { tintBoxes } from "./tint.ts";
import { TINT_SCALE } from "./windows.ts";

//
// Props.
//

interface GripTintProps {
  readonly grips: Grips;
  /** The window's size and corner radius, in points. */
  readonly w: number;
  readonly h: number;
  readonly radius: number;
  /** Its corners' areas have their square tips (cornerTips.ts). */
  readonly hasTips: boolean;
}

//
// Style.
//

// grips_show.rs's EDGE and DIAGONAL, unpremultiplied.
const TintBox = tiwi.view`
  ${{
    kind: {
      edge: "bg-[#2878ff]/40",
      corner: "bg-[#ff8b00]/50",
    },
  }}
`;

//
// Component.
//

export const GripTint: FC<GripTintProps> = props => {
  const { grips, w, h, radius, hasTips } = props;
  // Kept while the window only moves: its boxes depend on its size and the values alone.
  const boxes = useMemo(() => tintBoxes(grips, w, h, radius, hasTips, TINT_SCALE), [grips, w, h, radius, hasTips]);

  return (
    <>
      {boxes.map((b) => (
        <TintBox key={`${b.x},${b.y},${b.kind}`} $kind={b.kind} style={{ abs: [b.x + grips.out, b.y + grips.out], w: b.w, h: b.h }} />
      ))}
    </>
  );
};
