// One of a window's three controls (close, minimize, zoom): the light in its 20 px hit square, as
// the window frame draws it (windowFrame.tsx) and as the desktop's painter paints it for the
// compositor's frames (desktop/apps/shell-painter). Its looks (T2306): the accent, lit from above,
// minimize and zoom each deeper by turning toward a neighboring color so they can be told apart; a
// fine rim inside the top edge and a soft shadow in place of a border; the glyph while the pointer
// is over the group; see-through grey when the window is inactive and the pointer is not over the
// group; darker and flat while pressed. One that is disabled (a window that
// stays, T858) is the grey one, on an active window too, with no glyph and no press, as the
// compositor draws minimize until there is a dock (D202). Zoom's glyph is the plus, as classic
// macOS drew zoom. The colors and edges are the theme's, made from the accent (design/accent.md).
import { x, minus, plus } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { useState, type FC } from "react";
import { Icon } from "./icon.tsx";
import type { Text } from "@rouge-kit/intl";

//
// Constants.
//

const GLYPHS = { close: x, minimize: minus, zoom: plus } as const;

//
// Props.
//

export interface WindowControlProps {
  readonly kind: "close" | "minimize" | "zoom";
  /** The window refuses it: grey, without its glyph, and it takes no press. */
  readonly isDisabled?: boolean;
  /** Grey, as when the window is inactive and the pointer is not over the controls. */
  readonly isOff?: boolean;
  readonly hasGlyph?: boolean;
  /** Drawn pressed, for a picture of it (a pressed control otherwise darkens on its own). */
  readonly isPressed?: boolean;
  readonly label?: Text;
  readonly testID?: string;
  readonly onPress?: () => void;
}

//
// Style.
//

// The hit area: a 20 px square, transparent, around the light.
const Hit = tiwi.view`
  flex
  items-center
  justify-center
  size-5
`;

// The disc, with its shadow. A pressed one lies flat and shows its face alone.
const Light = tiwi.view`
  flex
  items-center
  justify-center
  size-3
  rounded-full
  shadow-[0_0.5px_1.5px_rgb(0_0_0/0.32)]
  dark:shadow-[0_0.5px_1.5px_rgb(0_0_0/0.55)]

  ${{
    look: {
      close: `
        bg-accent
        text-black/55
      `,
      minimize: `
        bg-window-minimize
        text-black/55
      `,
      zoom: `
        bg-window-zoom
        text-black/55
      `,
      off: `
        bg-fill-3
        text-window-sign
      `,
    },
    pressed: `
      shadow-none
      dark:shadow-none
    `,
  }}
`;

// The light from above and the edges, over the disc.
const Lit = tiwi.view`
  absolute
  inset-0
  rounded-full
  bg-linear-to-b

  ${{
    look: {
      close: `
        from-window-close-top
        to-window-close-bottom
        shadow-window-close
      `,
      minimize: `
        from-window-minimize-top
        to-window-minimize-bottom
        shadow-window-minimize
      `,
      zoom: `
        from-window-zoom-top
        to-window-zoom-bottom
        shadow-window-zoom
      `,
      off: `
        from-[rgb(255_255_255/0.3)]
        to-[rgb(0_0_0/0.04)]
        dark:from-[rgb(255_255_255/0.1)]
        dark:to-[rgb(0_0_0/0.08)]
        shadow-window-off
      `,
    },
    pressed: "opacity-0",
  }}
`;

// What a press puts in the light's place.
const Sunk = tiwi.view`
  absolute
  inset-0
  rounded-full

  ${{
    look: {
      colored: `
        bg-black/16
        shadow-[inset_0_1px_1.5px_rgb(0_0_0/0.3)]
      `,
      off: "bg-fill-3",
    },
  }}
`;

//
// Component.
//

export const WindowControl: FC<WindowControlProps> = props => {
  const { kind, isDisabled, isOff, hasGlyph, isPressed, label, testID, onPress } = props;
  const look = isOff || isDisabled ? "off" : kind;
  const [isTracked, setIsTracked] = useState(false);
  const isHeld = (isPressed || isTracked) && !isDisabled;

  return (
    <Hit role="button" aria-label={label} disabled={isDisabled} focusable={false} onPress={isDisabled ? undefined : onPress} testID={testID}
      onTrack={isDisabled ? undefined : e => setIsTracked(e.phase !== "up" && e.x >= 0 && e.y >= 0 && e.x <= e.w && e.y <= e.h)}>
      <Light $look={look} $pressed={isHeld}>
        <Lit $look={look} $pressed={isHeld} />
        {isHeld ? <Sunk $look={look === "off" ? "off" : "colored"} /> : undefined}
        {hasGlyph && !isDisabled ? <Icon icon={GLYPHS[kind]} size={8} stroke={3.5} /> : undefined}
      </Light>
    </Hit>
  );
};
