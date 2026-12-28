// The Downloads folder while something is downloaded to it (T1907). The bar is a groove in the folder's
// front that fills with white. Its measures are cells of the folder's grid, on whole points.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { folderColors } from "./folder-colors.ts";
import type { MarkLook } from "./folder-drawing.ts";
import { FolderPicture } from "./folderPicture.tsx";

//
// Types.
//

/** Under the arrow, which moves up for it, or in the arrow's place. */
export type BarPlace = "under" | "middle";

//
// Constants.
//

/** The bar's top, in the tile's sixteenths. Under the arrow it is as far from the folder's foot as from its sides. */
const TOPS: Record<BarPlace, number> = { under: 12, middle: 9 };

//
// Props.
//

interface FolderProgressProps {
  readonly mark: MarkLook;
  readonly accent: string;
  readonly place: BarPlace;
  /** How far the download is, 0 to 1. */
  readonly share: number;
  readonly tile: number;
}

//
// Style.
//

const Groove = tiwi.view`
  absolute
  rounded-full
  overflow-hidden
`;

const Done = tiwi.view`
  absolute
  rounded-full
  bg-white
`;

//
// Component.
//

export const FolderProgress: FC<FolderProgressProps> = props => {
  const { mark, accent, place, share, tile } = props;
  const cell = tile / 16;
  const inset = Math.round(2 * cell), width = tile - 2 * inset, height = Math.round(cell + 0.25);
  const wall = folderColors(accent).wall;
  return (
    <>
      <FolderPicture kind="downloads" mark={mark} accent={accent} bar={place} size={tile} />
      <Groove role="none" style={{ abs: [inset, Math.floor(TOPS[place] * cell)], w: width, h: height, fill: { l: wall, d: wall } }}>
        <Done role="none" style={{ abs: [0, 0], w: Math.max(height, width * share), h: height }} />
      </Groove>
    </>
  );
};
