// A grid of one component in every variant and state: rows and columns, each labelled.
//
//   variants(
//     { Regular: { size: "regular" }, Large: { size: "large" } },          // rows
//     { Rest: {}, Disabled: { disabled: true } },                         // columns
//     (row, column) => <Button label="Save" {...row} {...column} />,
//   )
import type { ReactNode } from "react";

export interface VariantsProps<R, C> {
  /** Row label -> the props (or any value) of that row. */
  rows: Record<string, R>;
  /** Column label -> the props of that column. Omit for a single column. */
  columns?: Record<string, C>;
  render: (row: R, column: C, names: { row: string; column: string }) => ReactNode;
  /** Width of each column in points. Default 160. */
  columnWidth?: number;
  /** Width of the row labels in points. Default 96. */
  labelWidth?: number;
  /** Space between cells in points. Default 16. */
  gap?: number;
}

export function Variants<R, C>({ rows, columns, render, columnWidth = 160, labelWidth = 96, gap = 16 }: VariantsProps<R, C>) {
  const cols = Object.entries(columns ?? ({ "": {} } as unknown as Record<string, C>));
  const showHeader = cols.length > 1 || cols[0][0] !== "";
  return (
    <view testID="variants" className="flex flex-col" style={{ gap }}>
      {showHeader ? (
        <view className="flex flex-row items-end" style={{ gap }}>
          <view style={{ w: labelWidth }} />
          {cols.map(([name]) => (
            <view key={name} style={{ w: columnWidth }}>
              <text className="text-xs text-tertiary truncate">{name}</text>
            </view>
          ))}
        </view>
      ) : null}
      {Object.entries(rows).map(([rname, r]) => (
        <view key={rname} className="flex flex-row items-center" style={{ gap }}>
          <view style={{ w: labelWidth }}>
            <text className="text-xs text-secondary truncate">{rname}</text>
          </view>
          {cols.map(([cname, c]) => (
            <view key={cname} testID={`variants-cell:${rname}/${cname}`} className="flex flex-row items-center" style={{ w: columnWidth }}>
              {render(r, c, { row: rname, column: cname })}
            </view>
          ))}
        </view>
      ))}
    </view>
  );
}

/** `<Variants>` as a call, for an entry's render function. */
export function variants<R, C = {}>(
  rows: Record<string, R>,
  columns: Record<string, C> | undefined,
  render: (row: R, column: C, names: { row: string; column: string }) => ReactNode,
  opts: Omit<VariantsProps<R, C>, "rows" | "columns" | "render"> = {},
) {
  return <Variants rows={rows} columns={columns} render={render} {...opts} />;
}
