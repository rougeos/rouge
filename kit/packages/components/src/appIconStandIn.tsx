// In the icon's place for an app with none, and until one is read: the sign of a window on the plain
// tile that other icons stand on, with the same shape, margin and shadow, so that it reads as an icon
// (T3124) and the marks a place puts on an icon sit on it as on any other. In dark it has the hairline of a
// raised surface inside its edge: its gray is nearly that of a selection. A Table's row draws it too, from a
// template, so it uses no hook.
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
  bg-[#ebecef]
  dark:bg-[#3a3b40]
  dark:border-hairline
  dark:border-line-2
  shadow-[0_1px_2px_rgb(0_0_0/0.3)]
  text-secondary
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
  const sign = Math.round(tile * 0.5);

  return (
    <Plate role="none" style={{ abs: [margin, margin], w: tile, h: tile, radius: tile / 4 }}>
      <Sign glyph={appWindow} filled={false} stroke={1.25} style={{ w: sign, h: sign }} role="none" />
    </Plate>
  );
};
