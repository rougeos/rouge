// In the icon's place for an app with none, and until one is read: the sign of a window on a plate of
// our tile's shape and margin, so that the marks a place puts on an icon sit on it as on any other. A
// Table's row draws it too, from a template, so it uses no hook.
import type { FC } from "react";
import { appWindow } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface AppIconStandInProps {
  /** The side of the icon's box. */
  readonly size: number;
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

const Sign = tiwi.icon`
  shrink-0
`;

//
// Component.
//

export const AppIconStandIn: FC<AppIconStandInProps> = props => {
  const { size } = props;
  const margin = size * 96 / 1024;
  const tile = size - 2 * margin;
  const sign = Math.round(tile * 0.6);

  return (
    <Plate role="none" style={{ abs: [margin, margin], w: tile, h: tile, radius: tile / 4 }}>
      <Sign glyph={appWindow} filled={false} stroke={1.25} style={{ w: sign, h: sign }} role="none" />
    </Plate>
  );
};
