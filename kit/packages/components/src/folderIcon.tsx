// A folder's icon, the same in every place that shows one (T1907): the dock, Files, a dialog.
//
//   <FolderIcon kind="downloads" size={59} progress={0.62} />
//
// It is used as `AppIcon` is, and stands beside it: `size` is the side of the box, and the folder takes
// 832 of 1024 of it, as our app icons' tile does. So a tile of 48 points has a `size` of 48 * 1024 / 832,
// centered on it; its edges are sharp where the tile is on whole points.
//
// The drawing and its colors, which come from the accent: design/folder-icons.md.
import { useMemo, type FC } from "react";
import type { Text } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { folderColors } from "./folder-colors.ts";
import { folderSvg, PICTURE, SMALL_TILE, type FolderDrawing, type FolderKind } from "./folder-drawing.ts";
import { useIconAccent } from "./useIconAccent.ts";

//
// Constants.
//

/** One array a drawing: the renderer knows a picture by its array, and decodes it once. */
const drawn = new Map<string, Uint8Array>();

//
// Props.
//

export interface FolderIconProps {
  /** Which of the folders with a sign of their own it is; undefined for any other. */
  readonly kind?: FolderKind;
  /** Each side, in points. */
  readonly size: number;
  /** How far a download to it is, 0 to 1; undefined while there is none. */
  readonly progress?: number;
  /** It is on a row that is selected, in the accent: the folder is pale. */
  readonly isSelected?: boolean;
  /** The folder's name, where nothing beside the icon says it; otherwise the icon is hidden from
   *  assistive technology. */
  readonly label?: Text;
  readonly className?: string;
  readonly testID?: string;
}

//
// Style.
//

const Place = tiwi.view`
  relative
  shrink-0
`;

const Picture = tiwi(Image)`
  absolute
`;

const Groove = tiwi.view`
  absolute
  rounded-full
  corner-continuous
  overflow-hidden
`;

const Done = tiwi.view`
  absolute
  rounded-full
  corner-continuous
  bg-white
`;

//
// Functions.
//

function folderBytes(drawing: FolderDrawing, accent: string): Uint8Array {
  const { kind, isSmall, isOnAccent, hasBar } = drawing;
  const key = [kind, isSmall, isOnAccent, hasBar, accent].join();
  const bytes = drawn.get(key) ?? new TextEncoder().encode(folderSvg(drawing, accent));
  drawn.set(key, bytes);
  return bytes;
}

//
// Component.
//

export const FolderIcon: FC<FolderIconProps> = props => {
  const { kind, size, progress, isSelected = false, label, className, testID } = props;
  const accent = useIconAccent();
  const groove = useMemo(() => folderColors(accent).wall, [accent]);
  const tile = (size * 832) / 1024, picture = tile * PICTURE;
  const bytes = folderBytes({ kind, isSmall: tile <= SMALL_TILE, isOnAccent: isSelected, hasBar: progress !== undefined }, accent);

  // The bar's groove, on the drawing's grid: as far from the folder's foot as from its sides.
  const cell = tile / 16;
  const start = (size - tile) / 2;
  const inset = Math.round(2 * cell), width = tile - 2 * inset, height = Math.round(cell + 0.25);

  return (
    <Place role={label ? "image" : "none"} aria-label={label} style={{ w: size, h: size }} className={className} testID={testID}>
      <Picture source={{ bytes }} isDecorative style={{ abs: [(size - picture) / 2, (size - picture) / 2], w: picture, h: picture }} />
      {progress === undefined ? undefined : (
        <Groove role="none" style={{ abs: [start + inset, start + Math.floor(12 * cell)], w: width, h: height, fill: { l: groove, d: groove } }}>
          <Done role="none" style={{ abs: [0, 0], w: Math.max(height, width * Math.min(progress, 1)), h: height }} />
        </Groove>
      )}
    </Place>
  );
};
