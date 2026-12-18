// A page of the app grid (T204): `columns` by `rows` cells of the grid's items, the page the
// selection is on. Only that page is built: with a hundred and fifty apps the grid holds at most
// one page of tiles (35 in the largest candidate), so no list is needed to keep it light, and a
// page turn builds the next one in the frame that shows it. The grid is a `grid` named "Apps",
// one `row` per line of cells, each cell a button named by its app. Where the keyboard is, the
// launcher decides (gridNavigation.ts); this draws it.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { itemId, type GridItem } from "./apps.ts";
import { AppTile, type AppTileSize } from "./appTile.tsx";
import { strings } from "./strings.ts";

//
// Constants.
//

/** A cell's width and height, in points (appTile.tsx). */
const CELL: Record<AppTileSize, { readonly w: number; readonly h: number }> = {
  small: { w: 96, h: 88 },
  large: { w: 136, h: 124 },
};

//
// Props.
//

interface AppGridProps {
  readonly items: readonly GridItem[];
  readonly columns: number;
  readonly rows: number;
  readonly size: AppTileSize;
  /** Space between cells, across and down, in points. */
  readonly gap: readonly [number, number];
  readonly page: number;
  /** The selected cell's index in `items`, or -1. */
  readonly selected: number;
  readonly showsPointer?: boolean;
  readonly testID: string;
  readonly onOpen: (index: number) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  shrink-0
`;

const Line = tiwi(Row)`
  shrink-0
`;

//
// Component.
//

export const AppGrid: FC<AppGridProps> = props => {
  const { items, columns, rows, size, gap, page, selected, showsPointer, testID, onOpen } = props;
  const perPage = columns * rows;
  const first = page * perPage;
  const lines = Array.from({ length: rows }, (_, r) => items.slice(first + r * columns, first + (r + 1) * columns)).filter(l => l.length > 0);

  return (
    <Layout
      role="grid"
      aria-label={strings.apps}
      testID={testID}
      style={{ w: columns * CELL[size].w + (columns - 1) * gap[0], h: rows * CELL[size].h + (rows - 1) * gap[1], gap: gap[1] }}
    >
      {lines.map((line, r) => (
        <Line key={r} role="row" style={{ gap: gap[0] }}>
          {line.map((item, c) => {
            const index = first + r * columns + c;
            return (
              <AppTile
                key={itemId(item)}
                item={item}
                size={size}
                isSelected={index === selected}
                showsPointer={showsPointer}
                testID={`${testID}-${itemId(item)}`}
                onPress={() => onOpen(index)}
              />
            );
          })}
        </Line>
      ))}
    </Layout>
  );
};
