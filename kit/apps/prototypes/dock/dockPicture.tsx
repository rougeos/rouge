// A picture in a tile of the dock (T780). An app's icon is drawn as the desktop's dock draws it: the
// library's `AppIcon`, from pixels, so that it is in the frame that first shows it (an `Image` of a
// file is decoded beside the frames, and T2462 saw the dock without half its icons). A folder's is a
// stand-in drawing of the prototype's own, a file. Both keep a margin around their tile (the tile is
// 832 of 1024), so the picture is larger than its tile and the drawn tile fills it.
import type { FC } from "react";
import { AppIcon } from "@rouge-kit/components";
import { approvedIcon, type ApprovedApp } from "@rouge-kit/components/canvas-icons";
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
  /** One of our apps, or a file. */
  readonly of: ApprovedApp | { readonly path: string };
  readonly tile: number;
}

//
// Style.
//

const Place = tiwi.view`
  absolute
`;

const Picture = tiwi(Image)`
  absolute
`;

//
// Component.
//

export const DockPicture: FC<DockPictureProps> = props => {
  const { of, tile } = props;
  const side = (tile * FILE) / DRAWN;
  const margin = (tile - side) / 2;
  const style = { abs: [margin, margin] as [number, number], w: side, h: side };
  return typeof of === "string"
    ? <Place role="none" style={style}><AppIcon icon={approvedIcon(of)} size={side} /></Place>
    : <Picture source={of} isDecorative style={style} />;
};
