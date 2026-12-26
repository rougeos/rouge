// A file in a pinned folder (T780), as Files' large icons show it (T777): its picture whole in a
// square, or the glyph of its kind for a file that has none. One that is still arriving is a paler
// glyph with how far it is under it, in the same square.
import type { FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Icon } from "@rouge-kit/components";
import { FILE_GLYPHS } from "./file-glyphs.ts";
import type { FolderItem } from "./dock-apps.ts";
import { paintedPicture } from "./painted-pictures.ts";

//
// Constants.
//

/** What the bar takes of the square, with its gap. */
const BAR = 8;

//
// Props.
//

interface FileThumbProps {
  readonly kind: FolderItem["kind"];
  readonly scene: FolderItem["scene"];
  /** The square it is fitted in. */
  readonly size: number;
  /** Of a download under way, 0 to 1. */
  readonly share?: number;
}

//
// Style.
//

const Box = tiwi.view`
  flex
  flex-col
  gap-1
  items-center
  justify-center
  shrink-0
  text-secondary
`;

const Picture = tiwi(Image)`
  rounded-[2px]
  border-hairline
  border-line-2
`;

const Pale = tiwi.view`
  opacity-50
`;

const Track = tiwi.view`
  h-1
  rounded-full
  overflow-hidden
  bg-fill-3
`;

const Done = tiwi.view`
  h-1
  rounded-full
  bg-accent
`;

//
// Component.
//

export const FileThumb: FC<FileThumbProps> = props => {
  const { kind, scene, size, share } = props;
  const picture = scene && paintedPicture(scene);
  const scale = picture ? size / Math.max(picture.width, picture.height) : 0;

  return (
    <Box role="none" style={{ w: size, h: size }}>
      {share !== undefined ? (
        <>
          <Pale role="none"><Icon icon={FILE_GLYPHS[kind]} size={size - BAR} stroke={1} /></Pale>
          <Track role="none" style={{ w: size - BAR }}><Done role="none" style={{ w: (size - BAR) * share }} /></Track>
        </>
      ) : picture ? (
        <Picture source={{ pixels: picture }} isDecorative style={{ w: picture.width * scale, h: picture.height * scale }} />
      ) : (
        <Icon icon={FILE_GLYPHS[kind]} size={size} stroke={1} />
      )}
    </Box>
  );
};
