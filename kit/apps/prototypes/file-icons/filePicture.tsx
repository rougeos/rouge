// A file's picture in a tile of one size (T1128): larger than the tile, for its shadow.
import { useMemo, type FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { ACCENT } from "./file-choices.ts";
import { fileSvg, type FileKind, type SignLook } from "./file-drawing.ts";

//
// Props.
//

interface FilePictureProps {
  readonly kind: FileKind;
  readonly look: SignLook;
  readonly tile: number;
}

//
// Style.
//

const Tile = tiwi.view`
  relative
  shrink-0
`;

const Picture = tiwi(Image)`
  absolute
`;

//
// Component.
//

export const FilePicture: FC<FilePictureProps> = props => {
  const { kind, look, tile } = props;
  const isSmall = tile <= 20;
  const bytes = useMemo(() => new TextEncoder().encode(fileSvg({ kind, look, accent: ACCENT, isSmall })), [kind, look, isSmall]);
  const side = tile * 1.25;
  return (
    <Tile role="none" style={{ w: tile, h: tile }}>
      <Picture source={{ bytes }} isDecorative style={{ abs: [(tile - side) / 2, (tile - side) / 2], w: side, h: side }} />
    </Tile>
  );
};
