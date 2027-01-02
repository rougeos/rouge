// The plain tile, for an icon that does not fill our shape and for an app that has none: its gray, its
// shadow, and in dark the hairline of a raised surface inside its edge, since its gray is nearly that of a
// selection (T3124). A Table's row draws it too, from a template, so it uses no hook.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface AppIconPlainTileProps {
  /** The side of the icon's box. */
  readonly size: number;
  /** What stands in its middle. */
  readonly children?: ReactNode;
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
`;

//
// Component.
//

export const AppIconPlainTile: FC<AppIconPlainTileProps> = props => {
  const { size, children } = props;
  const margin = size * 96 / 1024;
  const tile = size - 2 * margin;

  return <Plate role="none" style={{ abs: [margin, margin], w: tile, h: tile, radius: tile / 4 }}>{children}</Plate>;
};
