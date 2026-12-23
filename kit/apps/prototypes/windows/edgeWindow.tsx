// One app window of the window-edge entry (T622): a window whose header is the app's own (the
// unified look, no title bar from the compositor), put together as our compositor does it: a shadow
// cast by a box with the window's continuous corners (shadowPiece.tsx), and the app clipped to
// those corners.
//
// Two edges, by the lines on either side of the window's edge:
// - no `outline`, today: none, in light or in dark. The app's frame draws none of its own
//   (windowFrame.tsx turns its hairline off for an app's own window), and the compositor asks for
//   the shadow piece in light always (desktop/compositor/src/frames.rs), so a dark window has the
//   light token's shadow, without the black line that dark's token has outside;
// - an `outline`, the double line the owner chose for light and dark (2026-12-23): black outside,
//   1 pt wide, at the opacity given for each appearance; inside, 0.5 pt, white at 90% in light (as
//   T612 tried it) and line-2 in dark. Dark's shadow is dark's own token's.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

/** How opaque the black line outside the window is, 0 to 1, in each appearance. */
export interface EdgeOutline {
  readonly light: number;
  readonly dark: number;
}

//
// Constants.
//

// Dark's line on a window without focus is this much of the one with focus, as the shadow tokens
// have it (85% against 90%).
const DARK_INACTIVE = 0.85 / 0.9;

//
// Props.
//

interface EdgeWindowProps {
  /** The line outside the window, with the one inside it; none: today's edge. */
  readonly outline?: EdgeOutline;
  /** The window has focus: the active shadow, else the inactive one. */
  readonly isActive?: boolean;
  /** The app, drawing its window's whole frame (WindowFrame's `isAppWindow`). */
  readonly children: ReactNode;
}

//
// Style.
//

const Shadow = tiwi.view`
  w-full
  h-full
  rounded-window
  corner-continuous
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
  ring-[0.5px]
  ring-white/90
  dark:ring-[0.5px]
  dark:ring-line-2
`;

//
// Component.
//

export const EdgeWindow: FC<EdgeWindowProps> = props => {
  const { outline, isActive, children } = props;

  return (
    <Shadow style={{ shadow: shadowOf(outline, !!isActive) }}>
      <Clip>
        {children}
        {outline ? <Line /> : undefined}
      </Clip>
    </Shadow>
  );
};

//
// Helpers.
//

// The window shadow tokens' soft layer, written out so that today's is light's in both
// appearances, and the outside line, whose opacity the page sets.
function shadowOf(outline: EdgeOutline | undefined, isActive: boolean) {
  const [y, blur, light, dark] = isActive ? [18, 41, 0.42, 0.73] : [7, 17, 0.24, 0.49];
  if (!outline) return [[0, y, blur, 0, black(light)]];
  return [
    [0, 0, 0, 1, { l: black(outline.light), d: black(isActive ? outline.dark : outline.dark * DARK_INACTIVE) }],
    [0, y, blur, 0, { l: black(light), d: black(dark) }],
  ];
}

function black(alpha: number): string {
  return `#000000${Math.round(alpha * 255).toString(16).padStart(2, "0")}`;
}
