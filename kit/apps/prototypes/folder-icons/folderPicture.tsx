// A folder's picture at one size (T1907), placed as an app's icon is: the drawing keeps a margin for its
// shadow, so that it is larger than its square, and the folder is as wide as the square.
import type { FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { folderSvg, type FolderDrawing } from "./folder-drawing.ts";

//
// Constants.
//

const FILE = 1024, DRAWN = 832;
/** Up to this size the marks are the small drawing's. */
const SMALL = 20;

/** One array a drawing: the renderer knows a picture by it, and decodes it once. */
const drawn = new Map<string, Uint8Array>();

//
// Props.
//

interface FolderPictureProps extends Omit<FolderDrawing, "isSmall" | "rows"> {
  readonly rows?: FolderDrawing["rows"];
  readonly size: number;
}

//
// Style.
//

const Square = tiwi.view`
  relative
  shrink-0
`;

const Picture = tiwi(Image)`
  absolute
`;

//
// Functions.
//

function folderBytes(drawing: FolderDrawing): Uint8Array {
  const key = JSON.stringify(drawing);
  const bytes = drawn.get(key) ?? new TextEncoder().encode(folderSvg(drawing));
  drawn.set(key, bytes);
  return bytes;
}

//
// Component.
//

export const FolderPicture: FC<FolderPictureProps> = props => {
  const { kind, mark, accent, rows = 14, isSelected, bar, size } = props;
  const side = (size * FILE) / DRAWN, margin = (size - side) / 2;
  const bytes = folderBytes({ kind, mark, accent, rows, isSmall: size <= SMALL, isSelected, bar });
  return (
    <Square role="none" style={{ w: size, h: size }}>
      <Picture source={{ bytes }} isDecorative style={{ abs: [margin, margin], w: side, h: side }} />
    </Square>
  );
};
