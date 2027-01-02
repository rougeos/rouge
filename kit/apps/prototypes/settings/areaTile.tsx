// An area's icon: a white glyph on a tile of the area's color, lit from above, after the app
// icons' tiles (T224's direction C, kit/design/app-icons.md on its branch: the same palette, the
// same top-to-bottom gradient, our continuous corners). Small in a sidebar row (20 pt), large at
// the top of a page (40 pt), and a middle size in lists (28 pt). The glyph is the filled form
// where it has one (glyphs.ts, or the icon set's filled twins), so that it reads as a shape on
// the tile and not as a line drawing. The tile colors are the app icons' fixed hexes, not tokens:
// a tile keeps its color whatever the accent and the appearance, as an app icon does.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { FilledIcon, Icon as IconData } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";
import type { Hue } from "./catalog.ts";

//
// Props.
//

interface AreaTileProps {
  readonly icon: IconData;
  readonly hue: Hue;
  readonly size: "small" | "medium" | "large";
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
      amber: `
        from-[#FFD754]
        to-[#E39A01]
      `,
      green: `
        from-[#81E281]
        to-[#07A75D]
      `,
      sea: `
        from-[#6CD9AF]
        to-[#0C9C83]
      `,
      cyan: `
        from-[#60DDE2]
        to-[#029EB0]
      `,
      sky: `
        from-[#7BD9FE]
        to-[#0A9AD7]
      `,
      blue: `
        from-[#509CFE]
        to-[#2D54D3]
      `,
      indigo: `
        from-[#828FFE]
        to-[#6047C8]
      `,
      violet: `
        from-[#B68EFE]
        to-[#8F45C0]
      `,
      pink: `
        from-[#FF92C9]
        to-[#D3407E]
      `,
      silver: `
        from-[#B9C0C8]
        to-[#7E858E]
      `,
      graphite: `
        from-[#5C6168]
        to-[#2A2E36]
      `,
    },
  }}
`;

//
// Component.
//

const GLYPH = { small: 14, medium: 18, large: 26 } as const;

export const AreaTile: FC<AreaTileProps> = props => {
  const { icon, hue, size } = props;

  return (
    <Tile role="none" $size={size} $hue={hue}>
      {icon.f != null ? <Icon icon={icon as FilledIcon} isFilled size={GLYPH[size]} /> : <Icon icon={icon} size={GLYPH[size]} />}
    </Tile>
  );
};
