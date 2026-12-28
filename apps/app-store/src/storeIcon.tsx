import type { FC } from "react";
import { Icon } from "@rouge-kit/components";
import { packageOpen } from "@rouge-kit/icons";
import { Image, type ImageSource } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface StoreIconProps {
  readonly icon?: ImageSource;
  readonly size: number;
}

//
// Style.
//

const Picture = tiwi(Image)`
  shrink-0
  corner-continuous
  border-white/18
`;

//
// Component.
//

export const StoreIcon: FC<StoreIconProps> = props => {
  const { icon, size } = props;
  if (!icon) {
    return <Icon icon={packageOpen} size={size} className="text-secondary" />;
  }
  // The Dock's 12 pt radius on a 48 pt tile. The artwork's rim scales with it.
  return <Picture source={icon} isDecorative style={{ w: size, h: size, radius: size / 4, bw: size * 0.02 }} />;
};
