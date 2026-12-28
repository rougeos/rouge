// The library's folder in a tile, beside the files (T1128).
import type { FC } from "react";
import { FolderIcon, Row, type FolderKind } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface FolderTileProps {
  readonly kind: FolderKind | undefined;
  readonly tile: number;
  readonly isSelected?: boolean;
}

//
// Style.
//

const Tile = tiwi(Row)`
  shrink-0
  items-center
  justify-center
`;

//
// Component.
//

export const FolderTile: FC<FolderTileProps> = props => {
  const { kind, tile, isSelected } = props;
  return <Tile style={{ w: tile, h: tile }}><FolderIcon kind={kind} size={(tile * 1024) / 832} isSelected={isSelected} /></Tile>;
};
