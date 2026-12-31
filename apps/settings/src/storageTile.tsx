import type { FC } from "react";
import { Icon, Row } from "@rouge-kit/components";
import type { Icon as Glyph } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface StorageTileProps {
  readonly icon: Glyph;
  readonly hue?: "indigo" | "blue" | "green" | "gold" | "orange" | "silver" | "pink";
}

//
// Style.
//

const Tile = tiwi(Row)`
  items-center
  justify-center
  shrink-0
  size-7
  rounded-[7px]
  corner-continuous
  text-white
  bg-linear-to-b

  ${{
    hue: {
      indigo: "from-[#828FFE] to-[#6047C8]",
      blue: "from-[#509CFE] to-[#2D54D3]",
      green: "from-[#6CD9AF] to-[#0C9C83]",
      gold: "from-[#F7BC54] to-[#DB851A]",
      orange: "from-[#F88768] to-[#D94C2B]",
      silver: "from-[#B9C0C8] to-[#7E858E]",
      pink: "from-[#FF92C9] to-[#D3407E]",
    },
  }}
`;

//
// Component.
//

export const StorageTile: FC<StorageTileProps> = props => {
  const { icon, hue = "silver" } = props;
  return <Tile role="none" $hue={hue}><Icon icon={icon} size={17} /></Tile>;
};
