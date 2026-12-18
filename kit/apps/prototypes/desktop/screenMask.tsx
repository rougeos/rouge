// A screen's corners (T133, screen-corners.ts): a whole screen clipped to them, black outside, as
// a laptop panel's bezel.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { CornerChoice } from "./screen-corners.ts";

//
// Props.
//

interface ScreenMaskProps {
  readonly corner: CornerChoice;
  readonly w: number;
  readonly h: number;
  readonly children: ReactNode;
}

//
// Style.
//

const Bezel = tiwi.view`
  relative
  bg-black
`;

// Whole class names per radius (Tailwind's rule), the renderer's continuous curve.
const Panel = tiwi.view`
  overflow-hidden
  corner-continuous

  ${{
    r: {
      r10: "rounded-[10px]",
      r16: "rounded-[16px]",
      r22: "rounded-[22px]",
    },
  }}
`;

//
// Component.
//

/** `children` (a whole screen, `w` by `h`) clipped to the screen's corners, black outside. */
export const ScreenMask: FC<ScreenMaskProps> = props => {
  const { corner, w, h, children } = props;
  if (corner === "square") return <>{children}</>;
  return (
    <Bezel testID="screen-bezel" style={{ w, h }}>
      <Panel $r={corner} testID="screen-panel" style={{ abs: [0, 0], w, h }}>{children}</Panel>
    </Bezel>
  );
};
