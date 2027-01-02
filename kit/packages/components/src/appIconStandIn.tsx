// In the icon's place for an app with none, and until one is read: the sign of a window on the plain
// tile that other icons stand on, so that it reads as an icon (T3124) and the marks a place puts on an icon
// sit on it as on any other. A Table's row draws it too, from a template, so it uses no hook.
import type { FC } from "react";
import { appWindow } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { AppIconPlainTile } from "./appIconPlainTile.tsx";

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

const Sign = tiwi.icon`
  shrink-0
  text-secondary
`;

//
// Component.
//

export const AppIconStandIn: FC<AppIconStandInProps> = props => {
  const { size } = props;
  const tile = size * 832 / 1024;
  const sign = Math.round(tile * 0.5);

  return (
    <AppIconPlainTile size={size}>
      <Sign glyph={appWindow} filled={false} stroke={1.25} style={{ w: sign, h: sign }} role="none" />
    </AppIconPlainTile>
  );
};
