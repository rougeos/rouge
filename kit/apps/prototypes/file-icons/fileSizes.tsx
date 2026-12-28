// Every kind of file at every size that one is shown at, beside two app icons and a folder (T1128).
import type { FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { APPS, KINDS } from "./file-choices.ts";
import type { SignLook } from "./file-drawing.ts";
import { FilePicture } from "./filePicture.tsx";
import { FolderTile } from "./folderTile.tsx";

//
// Constants.
//

const TILES = [96, 64, 48, 40, 16] as const;

//
// Props.
//

interface FileSizesProps {
  readonly look: SignLook;
}

//
// Style.
//

const Table = tiwi(Column)`
  gap-3
`;

const Line = tiwi(Row)`
  items-center
  gap-3
`;

const Size = tiwi.text`
  w-6
  text-xs
  text-secondary
  tabular-nums
`;

const App = tiwi.view`
  relative
  shrink-0
`;

const AppPicture = tiwi(Image)`
  absolute
`;

//
// Component.
//

export const FileSizes: FC<FileSizesProps> = props => {
  const { look } = props;
  return (
    <Table>
      {TILES.map(tile => {
        const side = (tile * 1024) / 832, margin = (tile - side) / 2;
        return (
          <Line key={tile}>
            <Size>{tile}</Size>
            {APPS.map(path => <App key={path} role="none" style={{ w: tile, h: tile }}><AppPicture source={{ path }} isDecorative style={{ abs: [margin, margin], w: side, h: side }} /></App>)}
            <FolderTile kind={undefined} tile={tile} />
            {KINDS.map(kind => <FilePicture key={kind} kind={kind} look={look} tile={tile} />)}
          </Line>
        );
      })}
    </Table>
  );
};
