// A folder's icon (folderIcon.tsx) in all it does, in light and dark: the four folders at the sizes
// that the dock and Files draw them, a download from its start to its end, and on a selected row.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import type { FolderKind } from "./folder-drawing.ts";
import { FolderIcon } from "./folderIcon.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";

//
// Constants.
//

const KINDS: readonly (FolderKind | undefined)[] = [undefined, "documents", "downloads", "projects"];

/** The sides of the tiles that folders stand in. */
const TILES: readonly number[] = [96, 64, 48, 40, 16];

/** The box whose folder fills a tile (folderIcon.tsx). */
const boxOf = (tile: number) => (tile * 1024) / 832;

//
// Props.
//

interface AppearanceColumnProps {
  readonly appearance: "light" | "dark";
}

//
// Style.
//

const Appearances = tiwi(Row)`
  items-start
  gap-4
`;

const Sheet = tiwi(Column)`
  gap-3
  p-4
  rounded-xl
  corner-continuous
  bg-surface-1
`;

const Line = tiwi(Row)`
  items-end
  gap-4
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Tile = tiwi(Row)`
  items-center
  justify-center
`;

const Selected = tiwi(Row)`
  items-center
  h-6
  px-2
  gap-4
  rounded-md
  corner-continuous
  bg-accent
`;

//
// Component.
//

const AppearanceColumn: FC<AppearanceColumnProps> = props => {
  const { appearance } = props;

  return (
    <Sheet appearance={appearance}>
      <Label>A folder, Documents, Downloads, Projects</Label>
      {TILES.map(tile => (
        <Line key={tile}>
          {KINDS.map(kind => <Tile key={kind ?? "plain"} style={{ w: tile, h: tile }}><FolderIcon kind={kind} size={boxOf(tile)} /></Tile>)}
        </Line>
      ))}
      <Label>While something is downloaded: at 0, 5, 62 and 100 percent</Label>
      {[96, 48, 40].map(tile => (
        <Line key={tile}>
          {[0, 0.05, 0.62, 1].map(progress => <Tile key={progress} style={{ w: tile, h: tile }}><FolderIcon kind="downloads" size={boxOf(tile)} progress={progress} /></Tile>)}
        </Line>
      ))}
      <Label>On a selected row</Label>
      <Selected>
        {KINDS.map(kind => <Tile key={kind ?? "plain"} style={{ w: 16, h: 16 }}><FolderIcon kind={kind} size={boxOf(16)} isSelected /></Tile>)}
      </Selected>
    </Sheet>
  );
};

//
// Entries.
//

export const States = entry("Sizes and states", () => (
  <Preview>
    <Appearances>
      <AppearanceColumn appearance="light" />
      <AppearanceColumn appearance="dark" />
    </Appearances>
  </Preview>
), { group: "Components/Folder Icon", size: "content" });
