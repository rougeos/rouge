// An app's icon in the row, with the mark it has elsewhere (T662): the dot in its corner when it asks
// for the person. One that does not answer is darkened by the icon itself, as its window is (D202).
import type { FC } from "react";
import { AppIcon } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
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
  const dot = Math.max(8, Math.round(size / 6));

  return (
    <Place role="none" style={{ w: size, h: size }}>
      <AppIcon icon={icon} size={size} isNotResponding={isStuck} />
      {isAsking ? <Dot role="none" style={{ abs: [size - margin - dot * 0.7, margin - dot * 0.3], w: dot, h: dot }} /> : null}
    </Place>
  );
};
