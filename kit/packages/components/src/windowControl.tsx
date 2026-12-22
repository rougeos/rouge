// One of a window's three controls (close, minimize, zoom): the light in its 20 px hit square, as
// the window frame draws it (windowFrame.tsx) and as the desktop's painter paints it for the
// compositor's frames (apps/shell-painter). Its looks: the accent, each control a step lower in
// brightness than the one before it so they can be told apart; a hairline edge, so that it stands
// off the title bar whatever the accent and the display (owner, 2026-12-18, T124); the glyph
// while the pointer is over the group; grey when the window is inactive and the pointer is not
// over the group; darker while pressed. Zoom's glyph is the plus, as classic macOS drew zoom.
import { x, minus, plus } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";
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

const Light = tiwi.view`
  flex
  items-center
  justify-center
  size-3
  rounded-full
  bg-accent
  text-black/55
  active:bg-accent-active
  border-hairline
  border-line-2

  ${{
    pressed: "bg-accent-active",
    inactive: `
      bg-fill-4
      active:bg-fill-4
    `,
  }}
`;

// A step lower in brightness: the accent under black.
const Dim = tiwi.view`
  absolute
  inset-0
  rounded-full

  ${{
    step: {
      one: "bg-black/18",
      two: "bg-black/34",
    },
  }}
`;

//
// Component.
//

export const WindowControl: FC<WindowControlProps> = props => {
  const { kind, isOff, hasGlyph, isPressed, label, testID, onPress } = props;

  return (
    <Hit role="button" aria-label={label} focusable={false} onPress={onPress} testID={testID}>
      <Light $inactive={isOff} $pressed={isPressed && !isOff}>
        {!isOff && kind !== "close" ? <Dim $step={kind === "minimize" ? "one" : "two"} /> : undefined}
        {hasGlyph ? <Icon icon={GLYPHS[kind]} size={8} stroke={3.5} /> : undefined}
      </Light>
    </Hit>
  );
};
