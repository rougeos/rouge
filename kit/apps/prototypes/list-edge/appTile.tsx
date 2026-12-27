// An app's icon in the chooser's rows: a glyph on a tile of the app's color, as the app grid's
// prototype draws it, since the made-up apps have no icon files. The real rows show the installed
// app's own icon (AppIcon's store). Drawn inside a template list: `icon` and `tint` are fields.
import type { FC } from "react";
import type { Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import type { Tint } from "../app-grid/apps.ts";

//
// Props.
//

interface AppTileProps {
  readonly icon: IconData;
  readonly tint: Tint;
}

//
// Style.
//

const Tile = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  size-6
  me-2
  rounded-md
  corner-continuous
  text-white

  ${{
    tint: {
      blue: "bg-[#3b82c4]",
      green: "bg-[#3faa5a]",
      red: "bg-[#d4483f]",
      orange: "bg-[#e0832f]",
      yellow: "bg-[#d9a91f]",
      purple: "bg-[#8a5cc7]",
      pink: "bg-[#d0508f]",
      teal: "bg-[#2e9e9a]",
      indigo: "bg-[#5162c9]",
      gray: "bg-[#6e7681]",
    },
  }}
`;

const Glyph = tiwi.icon`
  size-4
  shrink-0
`;

//
// Component.
//

export const AppTile: FC<AppTileProps> = props => {
  const { icon, tint } = props;

  return <Tile role="none" $tint={tint}><Glyph glyph={icon} stroke={2} /></Tile>;
};
