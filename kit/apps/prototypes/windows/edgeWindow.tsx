// One app window of the window-edge comparison (T622, "Window edge: an app window over another
// (compare)"): a window whose header is the app's own (the unified look, no title bar from the
// compositor), as our compositor shows it today: the window's shadow token cast by a box with the
// window's continuous corners, and the app clipped to those corners with no edge of its own
// (windowFrame.tsx turns the frame's hairline off for an app's own window). On top, one candidate
// for its edge, all three declared here and nowhere else until the owner chooses:
//
// - A, `extraShadow` an outline (0 0 0 w): the light shadow's outline made visible, as dark's is;
// - B, `hasRing`: the frame's own hairline (ring 0.5 line-2), as a drawn frame has it;
// - C, `extraShadow` a tight blur (0 0 b): a second, tight shadow all round, no line.
//
// The extra layer is a box of its own under the window, so the token's layers stay as they are.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

/** A shadow layer: x, y, blur and spread in points, and a color (`#rrggbbaa`). */
export type ShadowLayer = readonly [number, number, number, number, string];

//
// Props.
//

interface EdgeWindowProps {
  /** A layer cast round the window besides its shadow token, in light only (candidates A and C), or none. */
  readonly extraShadow: ShadowLayer | undefined;
  /** The window has focus: the active shadow token, else the inactive one. */
  readonly isActive?: boolean;
  /** Candidate B: the frame's own hairline on the window's edge. */
  readonly hasRing?: boolean;
  /** The app, drawing its window's whole frame (WindowFrame's `isAppWindow`). */
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi.view`
  relative
  w-full
  h-full
`;

// Today's shadow, as the compositor's shadow piece casts it (shadowPiece.tsx).
const Shadow = tiwi.view`
  absolute
  inset-0
  rounded-window
  corner-continuous

  ${{
    focus: {
      active: "shadow-window",
      inactive: "shadow-window-inactive",
    },
  }}
`;

// Light only, as the token's own outline layer would be: dark already has its outline.
const Extra = tiwi.view`
  absolute
  inset-0
  rounded-window
  corner-continuous
  dark:opacity-0
`;

// The app, clipped to the window's corners (the compositor's corner mask).
const Clip = tiwi.view`
  absolute
  inset-0
  rounded-window
  corner-continuous
  overflow-hidden

  ${{
    edge: `
      ring-[0.5px]
      ring-line-2
    `,
  }}
`;

//
// Component.
//

export const EdgeWindow: FC<EdgeWindowProps> = props => {
  const { extraShadow, isActive, hasRing, children } = props;

  return (
    <Layout>
      <Shadow $focus={isActive ? "active" : "inactive"} />
      {extraShadow ? <Extra style={{ shadow: [extraShadow] }} /> : undefined}
      <Clip $edge={hasRing}>{children}</Clip>
    </Layout>
  );
};
