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
import type { Drawing } from "./emoji.ts";
import { COLUMNS, type GridRecord } from "./rows.ts";

//
// Types.
//

type Column = 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7;

//
// Constants.
//

/** A cell's side (h-10), which every box of the picker has, and the height of every row of the
 *  list, a section's header included: the list counts a row it has not built yet at one height,
 *  so a header of another put a pressed category off by the difference for each header above. */
export const CELL = 40;

const CELLS = Array.from({ length: COLUMNS }, (_, i) => i as Column);

//
// Props.
//

interface EmojiGridProps {
  readonly label: Text;
  readonly records: readonly GridRecord[];
  readonly drawing: Drawing;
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

// Its content fades toward its top as it scrolls (the owner, 2026-12-23: "Should scrollfade the
// list", then "Let's have the scrollfade only at the top"), and not at rest, where it would cut the
// selection's box in a search's first row; the arrows' selection stops clear of the fade.
const List = tiwi(TemplateList<GridRecord>)`
  grow
  min-h-0
  w-full
  px-2
  pb-1
  scroll-fade
  scroll-fade-min-s-0
  scroll-fade-e-0
  scroll-fade-min-e-0
`;

const RowFrame = tiwi.view`
  w-full
`;

const Header = tiwi(Row)`
  items-end
  h-10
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
  w-10
  h-10
  rounded-md
  corner-continuous

  ${{
    selected: `bg-fill-3`,
  }}
`;

// An emoji takes its text's opacity, 90% in the text colors: a solid color draws it whole. The
// font tried is given in the code font's role (emojiPicker.canvas.tsx). It draws a standard face
// 31 points wide where the Mac's font draws 25.75, and about a point to the left: it is set
// smaller and moved so that the faces match (the owner, 2026-12-23: "Let's have the standard
// faces be the same size as Apple's emojis as reference.").
const Glyph = tiwi.text`
  text-center
  text-[28px]
  leading-[34px]
  text-primary-solid

  ${{
    drawing: {
      system: ``,
      trial: `
        font-mono
        ps-[2px]
        text-[23.5px]
      `,
    },
  }}
`;

// The stand-in a picture draws instead of an emoji.
const Stand = tiwi(Row)`
  items-center
  justify-center
  rounded-full
  w-7
  h-7
  bg-fill-3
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
  const { label, records, drawing, listRef, testID, onPressCell } = props;

  return (
    <Frame role="grid" aria-label={label}>
      <List
        // The template is made at the list's first render: a change of drawing makes another.
        key={drawing}
        items={records}
        keyField="key"
        rowHeight={CELL}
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
                {CELLS.map((column) => when(r[`c${column}`], (
                  <Cell
                    key={column}
                    role="gridcell"
                    aria-label={r[`n${column}`]}
                    aria-selected={r.sel.eq(column)}
                    testID={`${testID}-${r.key}-${column}`}
                    $selected={r.sel.eq(column)}
                    onPress={(e: PressEvent) => onPressCell(r.key, column, e.alt)}
                  >
                    {drawing === "standIn" ? (
                      <Stand role="none">
                        <StandText>{r[`c${column}`]}</StandText>
                      </Stand>
                    ) : (
                      <Glyph $drawing={drawing}>{r[`c${column}`]}</Glyph>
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
