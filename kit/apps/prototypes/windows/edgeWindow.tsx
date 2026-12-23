// One app window of the window-edge entry (T622): a window whose header is the app's own (the
// unified look, no title bar from the compositor), as our compositor shows it: the window's shadow
// token cast by a box with the window's continuous corners (shadowPiece.tsx), and the app clipped
// to those corners.
//
// Three edges (`edge`), each two lines, one on either side of the window's edge:
// - today: the app's frame draws none of its own (windowFrame.tsx turns its hairline off for an
//   app's own window); the shadow token has a black line outside, 1 pt at 90%, in dark only;
// - border: the edge of a frame our library draws, as the wallpaper tint round (T612) shows it:
//   the frame's hairline inside (0.5 pt, line-2) against the token's line outside. So dark has its
//   double line, and light the inside one only;
// - double: light's double line as T612 tries it, black at 22% for 1 pt outside, white at 90% for
//   0.5 pt inside in the hairline's place. Dark as `border`.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

export type WindowEdge = "today" | "border" | "double";

//
// Props.
//

interface EdgeWindowProps {
  readonly edge: WindowEdge;
  /** The window has focus: the active shadow, else the inactive one. */
  readonly isActive?: boolean;
  /** The app, drawing its window's whole frame (WindowFrame's `isAppWindow`). */
  readonly children: ReactNode;
}

//
// Style.
//

// The tokens' light values with the outside line made visible, for `double`; dark is the tokens'.
const Shadow = tiwi.view`
  w-full
  h-full
  rounded-window
  corner-continuous

  ${{
    focus: {
      active: "shadow-window",
      inactive: "shadow-window-inactive",
      "active-double": `
        shadow-[0_0_0_1px_rgb(0_0_0/0.22),0_18px_41px_rgb(0_0_0/0.42)]
        dark:shadow-window
      `,
      "inactive-double": `
        shadow-[0_0_0_1px_rgb(0_0_0/0.22),0_7px_17px_rgb(0_0_0/0.24)]
        dark:shadow-window-inactive
      `,
    },
  }}
`;

const Clip = tiwi.view`
  w-full
  h-full
  rounded-window
  corner-continuous
  overflow-hidden

  ${{
    edge: {
      today: "",
      border: `
        ring-[0.5px]
        ring-line-2
      `,
      double: `
        ring-[0.5px]
        ring-white/90
        dark:ring-line-2
      `,
    },
  }}
`;

//
// Component.
//

export const EdgeWindow: FC<EdgeWindowProps> = props => {
  const { edge, isActive, children } = props;
  const focus = isActive ? "active" : "inactive";

  return (
    <Shadow $focus={edge === "double" ? `${focus}-double` : focus}>
      <Clip $edge={edge}>{children}</Clip>
    </Shadow>
  );
};
