// Files' list for the spacing review (T454): a still copy of the library's table (table.tsx) with
// what Files puts in it, a row's picture in its icon's place, and the selection in the accent, as
// where the keyboard is (T642).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Image } from "@rouge-kit/react";
import { Column, Row } from "@rouge-kit/components";
import { FILES_ROWS, FILES_SELECTED, FILES_WIDTHS } from "./filesRows.ts";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const ROW = 24;
const INSET = 10;
const ENDS = 8;
const ICON = 16;
/** The row whose spaces are drawn: the last one, with room for the numbers under it. */
const MARKED = FILES_ROWS.length - 1;

/** A picture fitted whole in the icon's box, at its own shape. */
const fitted = (picture: { readonly width: number; readonly height: number }) => {
  const scale = ICON / Math.max(picture.width, picture.height);
  return { w: picture.width * scale, h: picture.height * scale };
};

//
// Style.
//

const Card = tiwi(Column)`
  relative
  w-full
  rounded-lg
  corner-continuous
  bg-surface-1
  ring-[0.5px]
  ring-line-1
`;

const Header = tiwi(Row)`
  h-7
  px-2.5
  border-b
  border-line-1
  text-secondary
`;

const Rows = tiwi(Column)`
  relative
  w-full
  py-2
`;

const Outer = tiwi(Row)`
  h-6
  px-2.5
`;

const Line = tiwi(Row)`
  relative
  grow
  h-full
  rounded-md
  corner-continuous
  text-xs
  text-primary

  ${{
    selected: `
      bg-accent
      text-accent-ink
    `,
  }}
`;

const Cell = tiwi(Row)`
  relative
  items-center
  h-full
  min-w-0
  shrink-0

  ${{
    grows: `
      grow
      shrink
      w-0
    `,
    numeric: "justify-end",
  }}
`;

const Title = tiwi.text`
  pt-[0.75px]
  text-[12px]
  leading-[15px]
`;

const Separator = tiwi.view`
  absolute
  end-0
  top-[5.5px]
  w-px
  h-4
  bg-line-1
`;

const Mark = tiwi(Row)`
  items-center
  justify-center
  shrink-0
  w-4
  h-full

  ${{
    ink: {
      folder: "text-accent",
      file: "text-secondary",
      selected: "text-accent-ink",
    },
  }}
`;

const Glyph = tiwi.icon`
  size-4
  shrink-0
`;

const Picture = tiwi(Image)`
  shrink-0
  rounded-[3px]
  border-hairline
  border-line-2
`;

const Value = tiwi.text`
  truncate

  ${{
    numeric: "tabular-nums",
  }}
`;

//
// Component.
//

export const CopyFiles: FC = () => {
  const s = useMeasures();
  const sides = { pl: s.tableCell, pr: s.tableCell };
  const { modified, size, kind } = FILES_WIDTHS;
  const start = <SpaceMark value={s.tableCell} change="tableCell" left={0} top={0} width={s.tableCell} height={ROW} number="below" />;
  const end = <SpaceMark value={s.tableCell} change="tableCell" right={0} top={0} width={s.tableCell} height={ROW} number="below" />;
  return (
    <Card role="none">
      <Header>
        <Cell $grows style={sides}><Title>{t`Name`}</Title><Separator role="none" /></Cell>
        <Cell style={{ ...sides, w: modified }}><Title>{t`Modified`}</Title><Separator role="none" /></Cell>
        <Cell $numeric style={{ ...sides, w: size }}><Title>{t`Size`}</Title><Separator role="none" /></Cell>
        <Cell style={{ ...sides, w: kind }}><Title>{t`Kind`}</Title></Cell>
      </Header>
      <Rows>
        {FILES_ROWS.map((file, i) => {
          const isSelected = file.name === FILES_SELECTED;
          const isMarked = i === MARKED;
          return (
            <Outer key={file.name}>
              <Line $selected={isSelected}>
                <Cell $grows style={{ pl: s.tableIcon, pr: s.tableCell }}>
                  <Mark $ink={isSelected ? "selected" : file.isFolder ? "folder" : "file"} style={{ mr: s.tableIconGap }}>
                    {file.picture ? <Picture source={{ pixels: file.picture }} isDecorative style={fitted(file.picture)} /> : <Glyph glyph={file.icon} filled stroke={1.75} />}
                  </Mark>
                  <Value>{file.name}</Value>
                  {isMarked ? (
                    <>
                      <SpaceMark value={INSET} left={-INSET} top={0} width={INSET} height={ROW} number="above" />
                      <SpaceMark value={s.tableIcon} change="tableIcon" left={0} top={0} width={s.tableIcon} height={ROW} number="below" />
                      <SpaceMark value={s.tableIconGap} change="tableIconGap" left={s.tableIcon + ICON} top={0} width={s.tableIconGap} height={ROW} number="below" />
                      {end}
                    </>
                  ) : undefined}
                </Cell>
                <Cell style={{ ...sides, w: modified }}><Value>{file.modified}</Value>{isMarked ? <>{start}{end}</> : undefined}</Cell>
                <Cell $numeric style={{ ...sides, w: size }}><Value $numeric>{file.size}</Value>{isMarked ? <>{start}{end}</> : undefined}</Cell>
                <Cell style={{ ...sides, w: kind }}><Value>{file.kind}</Value>{isMarked ? <>{start}{end}</> : undefined}</Cell>
                {isMarked ? <SpaceMark value={INSET} right={-INSET} top={0} width={INSET} height={ROW} number="above" /> : undefined}
              </Line>
            </Outer>
          );
        })}
        <SpaceMark value={ENDS} left={0} top={0} right={0} height={ENDS} number="end" />
        <SpaceMark value={ENDS} left={0} bottom={0} right={0} height={ENDS} number="end" />
      </Rows>
    </Card>
  );
};
