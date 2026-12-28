// A file in a pinned folder (T780), as Files' large icons show it (T775): its picture whole, or the
// drawing of its kind (T1128) for a file that has none. Whatever its shape it stands on the square's
// lower edge, so that the room between it and its name is always the same.
import type { FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Icon } from "@rouge-kit/components";
import type { FolderItem } from "./dock-apps.ts";
import { FILE_DRAWINGS } from "./file-drawings.ts";
import { paintedPicture } from "./painted-pictures.ts";

//
// Constants.
//

/** The square's side: the height of the page in T1128's drawings, which leave 4 around it. */
const THUMB = 56;
const DRAWING = 64;

//
// Props.
//

interface FileThumbProps {
  readonly kind: FolderItem["kind"];
  readonly scene: FolderItem["scene"];
}

//
// Style.
//

const Box = tiwi.view`
  relative
  flex
  flex-row
  items-end
  justify-center
  shrink-0
  text-secondary
`;

const Picture = tiwi(Image)`
  rounded-[4px]
  corner-continuous
  border-hairline
  border-line-2
`;

//
// Component.
//

export const FileThumb: FC<FileThumbProps> = props => {
  const { kind, scene } = props;
  const picture = scene && paintedPicture(scene);
  const scale = picture ? THUMB / Math.max(picture.width, picture.height) : 0;
  const over = (THUMB - DRAWING) / 2;

  return (
    <Box role="none" style={{ w: THUMB, h: THUMB }}>
      {picture ? (
        <Picture source={{ pixels: picture }} isDecorative style={{ w: picture.width * scale, h: Math.round(picture.height * scale) }} />
      ) : (
        <view role="none" style={{ abs: [over, over] }}><Icon icon={FILE_DRAWINGS[kind]} size={DRAWING} isFilled /></view>
      )}
    </Box>
  );
};
