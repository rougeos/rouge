// One app window of the window-edge entry (T622): a window whose header is the app's own (the
// unified look, no title bar from the compositor), put together as our compositor does it: a shadow
// cast by a box with the window's continuous corners (shadowPiece.tsx), and the app clipped to
// those corners.
//
// Three edges (`edge`), by the lines on either side of the window's edge:
// - today: none, in light or in dark. The app's frame draws none of its own (windowFrame.tsx turns
//   its hairline off for an app's own window), and the compositor asks for the shadow piece in light
//   always (desktop/compositor/src/frames.rs), so a dark window has the light token's shadow,
//   without the black line that dark's token has outside;
// - border: the edge of a frame our library draws, as the wallpaper tint round (T612) shows it:
//   the frame's hairline inside (0.5 pt, line-2), and the appearance's own shadow token, whose dark
//   value has a black line outside (1 pt at 90%). So dark has its double line, and light the inside
//   one only;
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

// Written out: today, the tokens' light values in both appearances; double, the same with the
// outside line made visible, in light only.
const Shadow = tiwi.view`
  w-full
  h-full
  rounded-window
  corner-continuous

  ${{
    cast: {
      "today-active": "shadow-[0_18px_41px_rgb(0_0_0/0.42)]",
      "today-inactive": "shadow-[0_7px_17px_rgb(0_0_0/0.24)]",
      "border-active": "shadow-window",
      "border-inactive": "shadow-window-inactive",
      "double-active": `
        shadow-[0_0_0_1px_rgb(0_0_0/0.22),0_18px_41px_rgb(0_0_0/0.42)]
        dark:shadow-window
      `,
      "double-inactive": `
        shadow-[0_0_0_1px_rgb(0_0_0/0.22),0_7px_17px_rgb(0_0_0/0.24)]
        dark:shadow-window-inactive
      `,
    },
  }}
`;

const Clip = tiwi.view`
  relative
  w-full
  h-full
  rounded-window
  corner-continuous
  overflow-hidden
`;

// The inside line, over the app: the library's frame draws its hairline on its own fill, so the
// line's color is mixed with the window's body, not with what is behind the window. Dark's line
// has its width again: a ring's color alone under `dark:` is dropped.
const Line = tiwi.view`
  absolute
  inset-0
  rounded-window
  corner-continuous

  ${{
    edge: {
      border: `
        ring-[0.5px]
        ring-line-2
      `,
      double: `
        ring-[0.5px]
        ring-white/90
        dark:ring-[0.5px]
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

  return (
    <Shadow $cast={`${edge}-${isActive ? "active" : "inactive"}`}>
      <Clip>
        {children}
        {edge === "today" ? undefined : <Line $edge={edge} />}
      </Clip>
    </Shadow>
  );
};
