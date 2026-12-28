// In the icon's place for an app with none: the sign of a window on a plate of an icon's shape, so
// that the marks of an app that does not answer or asks sit on it as they do on an icon. To move into
// the library with the control for app icons.
import type { FC } from "react";
import { Icon } from "@rouge-kit/components";
import { appWindow } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface SwitcherStandInProps {
  /** The side of the icon's place, and the margin that a drawn icon keeps inside it. */
  readonly size: number;
  readonly margin: number;
}

//
// Style.
//

const Plate = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  corner-continuous
  bg-surface-1
  border-hairline
  border-line-1
  text-primary
`;

//
// Component.
//

export const SwitcherStandIn: FC<SwitcherStandInProps> = props => {
  const { size, margin } = props;
  const tile = size - 2 * margin;

  return (
    <Plate role="none" style={{ abs: [margin, margin], w: tile, h: tile, radius: tile * 0.235 }}>
      <Icon icon={appWindow} size={Math.round(tile * 0.6)} stroke={1.25} />
    </Plate>
  );
};
