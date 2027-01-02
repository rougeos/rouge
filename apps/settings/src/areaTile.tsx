import type { FC } from "react";
import { Column, EnvironmentIcon, Icon } from "@rouge-kit/components";
import { batteryCharging, bluetooth, circleUserRound, keyboard, keyRound, panelBottom, power, settings, shieldCheck, volume2, wifi } from "@rouge-kit/icons";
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
      general: `
        from-[#A7ADB7]
        to-[#6B7280]
      `,
      battery: `
        from-[#81E281]
        to-[#07A75D]
      `,
      sound: `
        from-[#FF92C9]
        to-[#D3407E]
      `,
      dock: `
        from-[#828FFE]
        to-[#6047C8]
      `,
      wireless: `
        from-[#509CFE]
        to-[#2D54D3]
      `,
      keyboard: `
        from-[#5C6168]
        to-[#2A2E36]
      `,
      identity: `
        from-[#67BFFF]
        to-[#2563EB]
      `,
      permissions: `
        from-[#9772ED]
        to-[#6243CA]
      `,
    },
  }}
`;

//
// Component.
//

export const AreaTile: FC<AreaTileProps> = props => {
  const { area, hasNoBattery, isLarge } = props;
  if (area === "environments") {
    return <EnvironmentIcon color={undefined} label={undefined} size={isLarge ? "large" : "small"} />;
  }
  const size = isLarge ? 26 : 14;
  const icons = {
    general: settings, dock: panelBottom, battery: hasNoBattery ? power : batteryCharging, wifi, bluetooth, keyboard,
    account: circleUserRound, permissions: shieldCheck,
  };
  const color = area === "wifi" || area === "bluetooth" ? "wireless"
    : area === "account" || area === "password" ? "identity" : area;

  return (
    <Tile role="none" $size={isLarge ? "large" : "small"} $area={color}>
      {area === "password" ? <Icon icon={keyRound} isFilled size={size} />
        : area === "sound" ? <Icon icon={volume2} isFilled size={size} />
        : <Icon icon={icons[area]} size={size} />}
    </Tile>
  );
};
