// The icons of the kinds of file (drawn-icons.ts), beside a folder, in light and dark: at the sizes that
// Files draws them, and on a selected row.
import { useMemo, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { drawnIcons } from "./drawn-icons.ts";
import { PICTURE, SMALL_TILE } from "./folder-drawing.ts";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { useIconAccent } from "./useIconAccent.ts";

//
// Types.
//

type IconName = keyof typeof drawnIcons;

//
// Constants.
//

const ICONS: readonly IconName[] = ["folder", "file", "text", "pdf", "image", "video", "audio", "sheet", "slides", "code", "archive"];

/** The sides of the tiles that they stand in. */
const TILES: readonly number[] = [96, 64, 48, 40, 16];

//
// Props.
//

interface DrawnTileProps {
  readonly name: IconName;
  readonly tile: number;
  readonly isSelected?: boolean;
}

interface AppearanceSheetProps {
  readonly appearance: "light" | "dark";
}

//
// Style.
//

const Appearances = tiwi(Column)`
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
  gap-3
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Tile = tiwi.view`
  relative
  shrink-0
`;

const Picture = tiwi(Image)`
  absolute
`;

const Selected = tiwi(Row)`
  items-center
  h-6
  px-2
  gap-3
  rounded-md
  corner-continuous
  bg-accent
`;

//
// Component.
//

const DrawnTile: FC<DrawnTileProps> = props => {
  const { name, tile, isSelected = false } = props;
  const accent = useIconAccent();
  const bytes = useMemo(() => new TextEncoder().encode(drawnIcons[name].svg({ isSmall: tile <= SMALL_TILE, isOnAccent: isSelected, accent })), [name, tile, isSelected, accent]);
  const side = tile * PICTURE;

  return (
    <Tile role="none" style={{ w: tile, h: tile }}>
      <Picture source={{ bytes }} isDecorative style={{ abs: [(tile - side) / 2, (tile - side) / 2], w: side, h: side }} />
    </Tile>
  );
};

const AppearanceSheet: FC<AppearanceSheetProps> = props => {
  const { appearance } = props;

  return (
    <Sheet appearance={appearance}>
      <Label>A folder, any file, text, PDF, image, video, audio, sheet, slides, code, archive</Label>
      {TILES.map(tile => <Line key={tile}>{ICONS.map(name => <DrawnTile key={name} name={name} tile={tile} />)}</Line>)}
      <Label>On a selected row</Label>
      <Selected>{ICONS.map(name => <DrawnTile key={name} name={name} tile={16} isSelected />)}</Selected>
    </Sheet>
  );
};

//
// Entries.
//

export const Files = entry("Kinds of file", () => (
  <Preview>
    <Appearances>
      <AppearanceSheet appearance="light" />
      <AppearanceSheet appearance="dark" />
    </Appearances>
  </Preview>
), { group: "Components/Drawn Icons", size: "content" });
