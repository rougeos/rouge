// A grid of one component in every variant and state: rows and columns, each labelled.
//
//   variants(
//     { Regular: { size: "regular" }, Large: { size: "large" } },          // rows
//     { Rest: {}, Disabled: { isDisabled: true } },                       // columns
//     (row, column) => <Button size={row.size} isDisabled={column.isDisabled}>Save</Button>,
//   )
import type { ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

export interface VariantsProps<R, C> {
  /** Row label -> the props (or any value) of that row. */
  readonly rows: Record<string, R>;
  /** Column label -> the props of that column. Omit for a single column. */
  readonly columns?: Record<string, C>;
  /** Width of each column in points. Default 160. */
  readonly columnWidth?: number;
  /** Width of the row labels in points. Default 96. */
  readonly labelWidth?: number;
  /** Space between cells in points. Default 16. */
  readonly gap?: number;
  readonly render: (row: R, column: C, names: { row: string; column: string }) => ReactNode;
}

//
// Style.
//

const Grid = tiwi.view`
  flex
  flex-col
`;

const HeaderRow = tiwi.view`
  flex
  flex-row
  items-end
`;

const ColumnName = tiwi.text`
  text-xs
  text-secondary
  truncate
`;

const GridRow = tiwi.view`
  flex
  flex-row
  items-center
`;

const RowName = tiwi.text`
  text-xs
  text-secondary
  truncate
`;

const Cell = tiwi.view`
  flex
  flex-row
  items-center
`;

//
// Component.
//

export function Variants<R, C>(props: VariantsProps<R, C>) {
  const { rows, columns, columnWidth = 160, labelWidth = 96, gap = 16, render } = props;
  const cols = Object.entries(columns ?? ({ "": {} } as unknown as Record<string, C>));
  const showHeader = cols.length > 1 || cols[0][0] !== "";
  return (
    <Grid testID="variants" style={{ gap }}>
      {showHeader ? (
        <HeaderRow style={{ gap }}>
          <view style={{ w: labelWidth }} />
          {cols.map(([name]) => (
            <view key={name} style={{ w: columnWidth }}>
              <ColumnName>{name}</ColumnName>
            </view>
          ))}
        </HeaderRow>
      ) : null}
      {Object.entries(rows).map(([rname, r]) => (
        <GridRow key={rname} style={{ gap }}>
          <view style={{ w: labelWidth }}>
            <RowName>{rname}</RowName>
          </view>
          {cols.map(([cname, c]) => (
            <Cell key={cname} testID={`variants-cell:${rname}/${cname}`} style={{ w: columnWidth }}>
              {render(r, c, { row: rname, column: cname })}
            </Cell>
          ))}
        </GridRow>
      ))}
    </Grid>
  );
}

/** `<Variants>` as a call, for an entry's render function. */
export function variants<R, C = {}>(
  rows: Record<string, R>,
  columns: Record<string, C> | undefined,
  render: (row: R, column: C, names: { row: string; column: string }) => ReactNode,
  opts: Omit<VariantsProps<R, C>, "rows" | "columns" | "render"> = {},
) {
  return <Variants rows={rows} columns={columns} columnWidth={opts.columnWidth} labelWidth={opts.labelWidth} gap={opts.gap} render={render} />;
}
