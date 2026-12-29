import type { FC } from "react";
import { Column, Icon } from "@rouge-kit/components";
import { batteryCharging, keyRound, power, volume2 } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import type { Area } from "./useSettingsWindow.ts";

//
// Props.
//

export interface AreaTileProps {
  readonly area: Area;
  readonly hasNoBattery: boolean;
  readonly isLarge?: boolean;
}

//
// Style.
//

const Tile = tiwi(Column)`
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
      large: `
        size-10
        rounded-[10px]
      `,
    },
    area: {
      battery: `
        from-[#81E281]
        to-[#07A75D]
      `,
      sound: `
        from-[#FF92C9]
        to-[#D3407E]
      `,
      password: `
        from-[#67BFFF]
        to-[#2563EB]
      `,
    },
  }}
`;

//
// Component.
//

export const AreaTile: FC<AreaTileProps> = props => {
  const { area, hasNoBattery, isLarge } = props;
  const size = isLarge ? 26 : 14;

  return (
    <Tile role="none" $size={isLarge ? "large" : "small"} $area={area}>
      {area === "password" ? <Icon icon={keyRound} isFilled size={size} />
        : area === "sound" ? <Icon icon={volume2} isFilled size={size} />
        : <Icon icon={hasNoBattery ? power : batteryCharging} size={size} />}
    </Tile>
  );
};
