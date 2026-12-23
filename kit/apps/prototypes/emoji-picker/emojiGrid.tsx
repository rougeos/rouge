// The emoji picker's grid (T616): the sections' headers and rows of emoji, in a template list
// (kit/docs/lists.md), so that the core builds the rows while drawing and the grid scrolls at
// once whatever the picker's JavaScript is doing, at the full catalog as at the sample. A row is
// a flat record (rows.ts): the cells' texts and names as fields, and its selected column. No
// cell changes under the pointer; a press inserts, an Option-press shows the tones.
import type { FC, Ref } from "react";
import { tiwi } from "@rouge-kit/style";
import { TemplateList, when, type HostNode, type PressEvent } from "@rouge-kit/react";
import { Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import type { GridRecord } from "./rows.ts";

//
// Types.
//

/** How many emoji a row holds: 8, 9 or 10, at 40, 36 or 32 pt a cell. */
export type Density = "roomy" | "regular" | "dense";

type Column = 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9;

//
// Constants.
//

export const COLUMNS: Record<Density, number> = { roomy: 8, regular: 9, dense: 10 };

export const CELL: Record<Density, number> = { roomy: 40, regular: 36, dense: 32 };

/** A section header's height (h-7). */
export const HEADER = 28;

//
// Props.
//

interface EmojiGridProps {
  readonly label: Text;
  readonly records: readonly GridRecord[];
  readonly density: Density;
  /** Draws each emoji with the font; otherwise a stand-in (the first letter of its name and its
   *  tone's number, in a circle: emoji.ts, `standIn`), for pictures that must hold no maker's
   *  emoji artwork. */
  readonly shouldDrawGlyphs: boolean;
  readonly listRef: Ref<HostNode>;
  readonly testID: string;
  readonly onPressCell: (record: string, column: number, isAlternate: boolean) => void;
}

//
// Style.
//

const Frame = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
  w-full
`;

// Its content fades toward each end (the owner, 2026-12-23: "Should scrollfade the list"); the
// arrows' selection stops clear of the fade.
const List = tiwi(TemplateList<GridRecord>)`
  grow
  min-h-0
  w-full
  px-2
  pb-1
  scroll-fade
`;

const RowFrame = tiwi.view`
  w-full
`;

const Header = tiwi(Row)`
  items-end
  h-7
  px-1
  pb-1
`;

const HeaderText = tiwi.text`
  text-xs
  font-medium
  text-secondary
  truncate
`;

const Cells = tiwi(Row)`
  items-center
`;

const Cell = tiwi(Row)`
  items-center
  justify-center
  shrink-0
  rounded-md
  corner-continuous

  ${{
    density: {
      roomy: `
        w-10
        h-10
      `,
      regular: `
        w-9
        h-9
      `,
      dense: `
        w-8
        h-8
      `,
    },
    selected: `bg-fill-3`,
  }}
`;

const Glyph = tiwi.text`
  text-center

  ${{
    density: {
      roomy: `
        text-[28px]
        leading-[34px]
      `,
      regular: `
        text-[25px]
        leading-[30px]
      `,
      dense: `
        text-[22px]
        leading-[27px]
      `,
    },
  }}
`;

// The stand-in a picture draws instead of an emoji.
const Stand = tiwi(Row)`
  items-center
  justify-center
  rounded-full
  bg-fill-3

  ${{
    density: {
      roomy: `
        w-7
        h-7
      `,
      regular: `
        w-6
        h-6
      `,
      dense: `
        w-5
        h-5
      `,
    },
  }}
`;

const StandText = tiwi.text`
  text-xs
  font-medium
  text-secondary
`;

//
// Component.
//

export const EmojiGrid: FC<EmojiGridProps> = props => {
  const { label, records, density, shouldDrawGlyphs, listRef, testID, onPressCell } = props;
  const columns = Array.from({ length: COLUMNS[density] }, (_, i) => i as Column);

  return (
    <Frame role="grid" aria-label={label}>
      <List
        // The template is made at the list's first render: a change of width or of drawing
        // makes another.
        key={`${density}-${shouldDrawGlyphs}`}
        items={records}
        keyField="key"
        rowHeight={CELL[density]}
        listRef={listRef}
        initialScroll="start"
        testID={testID}
        row={(r) => (
          <RowFrame role="none">
            {when(r.isHeader, (
              <Header role="heading">
                <HeaderText>{r.title}</HeaderText>
              </Header>
            ))}
            {when(r.isHeader.not(), (
              <Cells role="row">
                {columns.map((column) => when(r[`c${column}`], (
                  <Cell
                    key={column}
                    role="gridcell"
                    aria-label={r[`n${column}`]}
                    aria-selected={r.sel.eq(column)}
                    testID={`${testID}-${r.key}-${column}`}
                    $density={density}
                    $selected={r.sel.eq(column)}
                    onPress={(e: PressEvent) => onPressCell(r.key, column, e.alt)}
                  >
                    {shouldDrawGlyphs ? (
                      <Glyph $density={density}>{r[`c${column}`]}</Glyph>
                    ) : (
                      <Stand role="none" $density={density}>
                        <StandText>{r[`c${column}`]}</StandText>
                      </Stand>
                    )}
                  </Cell>
                )))}
              </Cells>
            ))}
          </RowFrame>
        )}
      />
    </Frame>
  );
};
