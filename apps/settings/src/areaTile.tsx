// The picture at the start of a page's first row: the area's glyph on a tile of its color, lit from
// above, as its row in the sidebar has it.
import type { FC } from "react";
import { Column, Icon } from "@rouge-kit/components";
import { volume2, wifi } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { bluetoothGlyph, powerGlyph } from "./glyphs.ts";

//
// Props.
//

export interface AreaTileProps {
  readonly area: "power" | "sound" | "network" | "devices";
}

//
// Style.
//

const Tile = tiwi(Column)`
  items-center
  justify-center
  shrink-0
  size-10
  rounded-[10px]
  corner-continuous
  bg-linear-to-b
  text-white

  ${{
    area: {
      power: `
        from-[#81E281]
        to-[#07A75D]
      `,
      sound: `
        from-[#FF92C9]
        to-[#D3407E]
      `,
      network: `
        from-[#509CFE]
        to-[#2D54D3]
      `,
      devices: `
        from-[#509CFE]
        to-[#2D54D3]
      `,
    },
  }}
`;

//
// Component.
//

export const AreaTile: FC<AreaTileProps> = props => {
  const { area } = props;

  return (
    <Tile role="none" $area={area}>
      {area === "power" ? <Icon icon={powerGlyph} isFilled size={26} />
        : area === "devices" ? <Icon icon={bluetoothGlyph} isFilled size={26} />
        : area === "sound" ? <Icon icon={volume2} isFilled size={26} />
        : <Icon icon={wifi} size={26} />}
    </Tile>
  );
};
