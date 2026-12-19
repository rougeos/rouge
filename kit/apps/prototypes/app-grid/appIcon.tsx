// An app's icon in the grid (T204): we have no app icons yet, so a glyph of our icon set, white,
// on a tile of the app's color, with the dock's radius ratio (12 on 48). A group's icon is a
// tile of the fill with up to nine of its apps' icons, small, in a 3 by 3 grid, as Launchpad's
// and GNOME's folders show theirs.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Icon } from "@rouge-kit/components";
import type { GridItem } from "./apps.ts";

//
// Types.
//

/** The tile's side: 48 in the panel, 80 in the full-screen grids, 28 in a list row. */
export type AppIconSize = "row" | "small" | "large";

//
// Constants.
//

const GLYPH: Record<AppIconSize, { readonly size: number; readonly stroke: number }> = {
  row: { size: 16, stroke: 2 },
  small: { size: 26, stroke: 1.75 },
  large: { size: 42, stroke: 1.5 },
};

const MINI_GLYPH: Record<AppIconSize, number> = { row: 4, small: 8, large: 13 };

//
// Props.
//

interface AppIconProps {
  readonly item: GridItem;
  readonly size: AppIconSize;
}

//
// Style.
//

const Tile = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  text-white
  corner-continuous

  ${{
    size: {
      row: `
        size-5
        rounded-[5px]
      `,
      small: `
        size-12
        rounded-xl
      `,
      large: `
        size-20
        rounded-[20px]
      `,
    },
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
      folder: "bg-fill-3",
    },
  }}
`;

const Minis = tiwi.view`
  flex
  flex-row
  flex-wrap

  ${{
    size: {
      row: `
        w-4
        gap-px
      `,
      small: `
        w-[40px]
        gap-0.5
      `,
      large: `
        w-[64px]
        gap-1
      `,
    },
  }}
`;

const Mini = tiwi.view`
  flex
  items-center
  justify-center
  text-white
  corner-continuous

  ${{
    size: {
      row: `
        size-1
        rounded-[1px]
      `,
      small: `
        size-3
        rounded-[3px]
      `,
      large: `
        size-[18px]
        rounded-[5px]
      `,
    },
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

//
// Component.
//

export const AppIcon: FC<AppIconProps> = props => {
  const { item, size } = props;

  if (item.kind === "app") {
    return (
      <Tile role="none" $size={size} $tint={item.app.tint}>
        <Icon icon={item.app.icon} size={GLYPH[size].size} stroke={GLYPH[size].stroke} />
      </Tile>
    );
  }
  return (
    <Tile role="none" $size={size} $tint="folder">
      <Minis role="none" $size={size}>
        {item.folder.apps.slice(0, 9).map(a => (
          <Mini key={a.id} role="none" $size={size} $tint={a.tint}>
            {size === "row" ? null : <Icon icon={a.icon} size={MINI_GLYPH[size]} stroke={2} />}
          </Mini>
        ))}
      </Minis>
    </Tile>
  );
};
