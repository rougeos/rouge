// A table for the spacing review (T454): a still copy of the library's header and rows (table.tsx)
// at the regular size, the second row selected. Its columns keep their widths, so what a narrower
// cell gives back is seen as room in them. Pictures in rows and the field that edits a name are in
// other rounds (T642, T887) and are not drawn.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Column, Icon, Row } from "@rouge-kit/components";
import { fileSpreadsheet, fileText, folder, image, music } from "@rouge-kit/icons";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const FILES = [
  { key: "projects", icon: folder, name: t`Projects`, kind: t`Folder`, size: t`--` },
  { key: "notes", icon: fileText, name: t`Meeting Notes`, kind: t`Document`, size: t`14 KB` },
  { key: "figures", icon: fileSpreadsheet, name: t`Quarterly Figures`, kind: t`Spreadsheet`, size: t`88 KB` },
  { key: "harbor", icon: image, name: t`Harbor at Dusk`, kind: t`PNG Image`, size: t`2.4 MB` },
  { key: "theme", icon: music, name: t`Opening Theme`, kind: t`MP3 Audio`, size: t`6.1 MB` },
];

const SELECTED = "notes";

const ROW = 24;
const INSET = 10;
const ENDS = 8;
const ICON = 16;

//
// Props.
//

interface CopyTableProps {
  /** How many of its files it shows. */
  readonly rows: number;
  /** Only the first column, for a narrow place. */
  readonly isNameOnly: boolean;
}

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
    selected: "bg-fill-3",
  }}
`;

const Cell = tiwi(Row)`
  relative
  items-center
  h-full
  min-w-0

  ${{
    column: {
      name: `
        grow
        w-0
      `,
      kind: `
        w-[130px]
        shrink-0
      `,
      size: `
        w-[84px]
        shrink-0
        justify-end
      `,
    },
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
  shrink-0
  text-secondary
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

export const CopyTable: FC<CopyTableProps> = props => {
  const { rows, isNameOnly } = props;
  const s = useMeasures();
  const sides = { pl: s.tableCell, pr: s.tableCell };
  const files = FILES.slice(0, rows);
  return (
    <Card role="none">
      <Header>
        <Cell $column="name" style={sides}><Title>{t`Name`}</Title>{isNameOnly ? undefined : <Separator role="none" />}</Cell>
        {isNameOnly ? undefined : (
          <>
            <Cell $column="kind" style={sides}><Title>{t`Kind`}</Title><Separator role="none" /></Cell>
            <Cell $column="size" style={sides}><Title>{t`Size`}</Title></Cell>
          </>
        )}
      </Header>
      <Rows>
        {files.map((file, i) => {
          const isMarked = i === files.length - 1;
          const end = <SpaceMark value={s.tableCell} change="tableCell" right={0} top={0} width={s.tableCell} height={ROW} number="below" />;
          const start = <SpaceMark value={s.tableCell} change="tableCell" left={0} top={0} width={s.tableCell} height={ROW} number="below" />;
          return (
            <Outer key={file.key}>
              <Line $selected={file.key === SELECTED}>
                <Cell $column="name" style={{ pl: s.tableIcon, pr: s.tableCell }}>
                  <Mark style={{ mr: s.tableIconGap }}><Icon icon={file.icon} size={ICON} /></Mark>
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
                {isNameOnly ? undefined : (
                  <>
                    <Cell $column="kind" style={sides}><Value>{file.kind}</Value>{isMarked ? <>{start}{end}</> : undefined}</Cell>
                    <Cell $column="size" style={sides}><Value $numeric>{file.size}</Value>{isMarked ? <>{start}{end}</> : undefined}</Cell>
                  </>
                )}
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
