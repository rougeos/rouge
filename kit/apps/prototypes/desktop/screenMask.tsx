// A screen's corners (T133, screen-corners.ts): a whole screen clipped to them, black outside, as
// a laptop panel's bezel. It is a declared viewport (T313): a group named Screen whose test id
// starts with `viewport-`, which the picture checks' overflow rule (packages/components/test/
// checks.mjs, VIEWPORT_PREFIX) treats as a clip, as it does a scroll view. So an entry may show a
// strip of a taller screen (`shownHeight`): the whole screen is laid out, its top is shown, and
// what lies under the strip is not taken for content cut off by the stage.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { CornerChoice } from "./screen-corners.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface ScreenMaskProps {
  readonly corner: CornerChoice;
  readonly w: number;
  readonly h: number;
  /** How much of the screen's height is shown, from its top: a strip of it. Default: all of it. */
  readonly shownHeight?: number;
  readonly children: ReactNode;
}

//
// Style.
//

const Viewport = tiwi.view`
  relative
  overflow-hidden
`;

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

/** `children` (a whole screen, `w` by `h`) clipped to the screen's corners, black outside, and
 *  shown down to `shownHeight`. */
export const ScreenMask: FC<ScreenMaskProps> = props => {
  const { corner, w, h, shownHeight, children } = props;

  return (
    <Viewport role="group" aria-label={strings.screen} testID="viewport-screen" style={{ w, h: shownHeight ?? h }}>
      {corner === "square" ? (
        children
      ) : (
        <Bezel testID="screen-bezel" style={{ w, h }}>
          <Panel $r={corner} testID="screen-panel" style={{ abs: [0, 0], w, h }}>{children}</Panel>
        </Bezel>
      )}
    </Viewport>
  );
};
