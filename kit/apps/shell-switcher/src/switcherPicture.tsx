// An app's icon in the row, with the mark it has elsewhere (T662): darkened with a spinner when it
// does not answer, as its window is (D202), and the dot in its corner when it asks for the person.
// An app with no icon has the sign of a window on a plate of an icon's shape, so that both marks sit
// on it as they do on an icon.
import type { FC } from "react";
import { AppIcon, Icon } from "@rouge-kit/components";
import { appWindow, loaderCircle } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { ICON_SIDE } from "./iconSide.ts";
import type { AppIconFile } from "@rouge-kit/system";

//
// Constants.
//

// The drawn icons keep a margin in their file: the tile is 832 of 1024.
const MARGIN = 96 / 1024;

//
// Props.
//

interface SwitcherPictureProps {
  readonly icon: AppIconFile | undefined;
  readonly size: number;
  readonly isStuck: boolean;
  readonly isAsking: boolean;
}

//
// Style.
//

const Place = tiwi.view`
  relative
  shrink-0
`;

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

const Turning = tiwi.view`
  animate-spin
`;

const Veil = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  corner-continuous
  bg-black/65
  text-white
`;

const Dot = tiwi.view`
  absolute
  rounded-full
  bg-accent
  border-hairline
  border-line-1
`;

//
// Component.
//

export const SwitcherPicture: FC<SwitcherPictureProps> = props => {
  const { icon, size, isStuck, isAsking } = props;
  const margin = Math.round(size * MARGIN);
  const tile = size - 2 * margin;
  const dot = Math.max(8, Math.round(size / 6));

  return (
    <Place role="none" style={{ w: size, h: size }}>
      <AppIcon
        icon={icon}
        size={size}
        decodedSize={ICON_SIDE}
        standIn={(
          <Plate role="none" style={{ abs: [margin, margin], w: tile, h: tile, radius: tile * 0.235 }}>
            <Icon icon={appWindow} size={Math.round(tile * 0.6)} stroke={1.25} />
          </Plate>
        )}
      />
      {isStuck ? (
        <Veil role="none" style={{ abs: [margin, margin], w: tile, h: tile, radius: tile * 0.235 }}>
          <Turning role="none"><Icon icon={loaderCircle} size={Math.round(tile * 0.5)} stroke={2.25} /></Turning>
        </Veil>
      ) : null}
      {isAsking ? <Dot role="none" style={{ abs: [size - margin - dot * 0.7, margin - dot * 0.3], w: dot, h: dot }} /> : null}
    </Place>
  );
};
