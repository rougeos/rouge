// A development environment's icon, the same in Settings and Terminal (T2952): the Terminal's prompt
// in white on a tile of the environment's color. The person chooses the color in Settings; the owner
// approved the look there (T2726, 2026-12-31: "Great. Ship it!").
//
//   <EnvironmentIcon color={environment.color} size="medium" label={undefined} />
//
// The tiles are the app icons' gradients (design/app-icons.md): fixed colors, not tokens, so that a
// tile keeps its color whatever the accent and the appearance, as an app icon does. With no color, or
// a word that is not one of the eight, the tile is the Terminal's graphite.
//
// Color alone must not tell two environments apart: the icon stands beside the environment's name,
// or carries it as `label`.
import type { FC } from "react";
import { terminal } from "@rouge-kit/icons";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { EnvironmentColor } from "@rouge-kit/system/environments";
import { Icon } from "./icon.tsx";

//
// Constants.
//

// ENVIRONMENT_COLORS of @rouge-kit/system/environments, written again: taking it from there would load
// the service's client in every program that draws the icon. test/environment-colors.test.mjs holds
// the two equal.
const COLORS: readonly EnvironmentColor[] = ["red", "orange", "yellow", "green", "teal", "blue", "purple", "pink"];

const GLYPH = { small: 14, medium: 18, large: 26 } as const;

//
// Props.
//

export interface EnvironmentIconProps {
  /** The environment's color; undefined for one with none. */
  readonly color: EnvironmentColor | undefined;
  /** 20, 28 or 40 points a side: a sidebar's row, a list's row, the top of a page. */
  readonly size: "small" | "medium" | "large";
  /** The environment's name, where nothing beside the icon says it; undefined where something does,
   *  and the icon is then hidden from assistive technology. */
  readonly label: Text | undefined;
  readonly testID?: string;
}

//
// Style.
//

const Tile = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  corner-continuous
  bg-linear-to-b
  text-white

  ${{
    size: {
      small: `
        size-5
        rounded-[5px]
      `,
      medium: `
        size-7
        rounded-[7px]
      `,
      large: `
        size-10
        rounded-[10px]
      `,
    },
    hue: {
      red: `
        from-[#F88344]
        to-[#D33A3C]
      `,
      orange: `
        from-[#FEB75E]
        to-[#EF6C05]
      `,
      yellow: `
        from-[#FFD754]
        to-[#E39A01]
      `,
      green: `
        from-[#81E281]
        to-[#07A75D]
      `,
      teal: `
        from-[#6CD9AF]
        to-[#0C9C83]
      `,
      blue: `
        from-[#509CFE]
        to-[#2D54D3]
      `,
      purple: `
        from-[#B68EFE]
        to-[#8F45C0]
      `,
      pink: `
        from-[#FF92C9]
        to-[#D3407E]
      `,
      none: `
        from-[#5C6168]
        to-[#2A2E36]
      `,
    },
  }}
`;

//
// Component.
//

export const EnvironmentIcon: FC<EnvironmentIconProps> = props => {
  const { color, size, label, testID } = props;
  // A service newer than this build may send a word that is not known here.
  const hue = color && COLORS.includes(color) ? color : "none";

  return (
    <Tile role={label ? "image" : "none"} aria-label={label} $size={size} $hue={hue} testID={testID}>
      <Icon icon={terminal} size={GLYPH[size]} />
    </Tile>
  );
};
