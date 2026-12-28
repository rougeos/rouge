// An item of a folder in the dock (T774, T775): its picture whole, or the icon of its kind. Whatever its
// shape it stands on the square's lower edge, so that the room between it and its name is always the same.
import type { FC } from "react";
import { FileIcon, FolderIcon } from "@rouge-kit/components";
import { Image, type DecodedImage } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { ShownItem } from "./folderContents.ts";

//
// Constants.
//

/** The square's side, in points. */
export const THUMB = 56;

/** An icon's drawing is 832 of its 1024, and fills the square. */
const ICON = (THUMB * 1024) / 832;

//
// Props.
//

interface DockFileThumbProps {
  readonly item: ShownItem<DecodedImage>;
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
`;

const Picture = tiwi(Image)`
  rounded-[4px]
  corner-continuous
  border-hairline
  border-line-2
`;

const Drawing = tiwi.view`
  absolute
`;

//
// Component.
//

export const DockFileThumb: FC<DockFileThumbProps> = props => {
  const { item: { kind, picture } } = props;
  // A small picture is not blown up beyond a point for each of its pixels.
  const scale = picture ? Math.min(1, THUMB / Math.max(picture.width, picture.height)) : 0;
  const over = (THUMB - ICON) / 2;

  return (
    <Box role="none" style={{ w: THUMB, h: THUMB }}>
      {picture ? (
        <Picture source={{ pixels: picture }} isDecorative style={{ w: Math.max(1, Math.round(picture.width * scale)), h: Math.max(1, Math.round(picture.height * scale)) }} />
      ) : (
        <Drawing role="none" style={{ abs: [over, over] }}>{kind === "folder" ? <FolderIcon size={ICON} /> : <FileIcon kind={kind} size={ICON} />}</Drawing>
      )}
    </Box>
  );
};
