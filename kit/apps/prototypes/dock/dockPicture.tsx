// An icon's picture in a tile of the dock (T780). The drawn icons keep a margin in their file (the
// tile is 832 of 1024), so the picture is larger than its tile and the drawn tile fills it.
import type { FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const FILE = 1024, DRAWN = 832;

//
// Props.
//

interface DockPictureProps {
  readonly path: string;
  readonly tile: number;
}

//
// Style.
//

const Picture = tiwi(Image)`
  absolute
`;

//
// Component.
//

export const DockPicture: FC<DockPictureProps> = props => {
  const { path, tile } = props;
  const side = (tile * FILE) / DRAWN;
  const margin = (tile - side) / 2;
  return <Picture source={{ path }} isDecorative style={{ abs: [margin, margin], w: side, h: side }} />;
};
