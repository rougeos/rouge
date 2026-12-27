// One page of the launcher's grid: 5 by 4 cells of 96 by 88, 8 pt apart. Only the page that is shown
// is built, so many apps cost no more than few.
import type { FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { AppTile } from "./appTile.tsx";
import { COLUMNS, ROWS } from "./gridKeys.ts";
import type { LauncherApp } from "./useLauncherApps.ts";

//
// Props.
//

interface AppGridProps {
  /** Those of the page. */
  readonly apps: readonly LauncherApp[];
  /** The selected one's place on the page; any other number for none. */
  readonly selected: number;
  readonly testID: string;
  readonly onOpen: (app: LauncherApp) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  shrink-0
  w-[512px]
  h-[376px]
  gap-2
`;

const Line = tiwi(Row)`
  shrink-0
  gap-2
`;

// A screen reader counts a grid's columns by its cells.
const Slot = tiwi(Column)`
  shrink-0
`;

//
// Component.
//

export const AppGrid: FC<AppGridProps> = props => {
  const { apps, selected, testID, onOpen } = props;

  return (
    <Layout role="grid" aria-label={t`Apps`} testID={`${testID}-grid`}>
      {Array.from({ length: ROWS }, (_, row) => apps.slice(row * COLUMNS, (row + 1) * COLUMNS)).filter(line => line.length > 0).map((line, row) => (
        <Line key={row} role="row">
          {line.map((app, column) => (
            <Slot key={app.id} role="gridcell">
              <AppTile app={app} isSelected={row * COLUMNS + column === selected} testID={`${testID}-${app.id}`} onOpen={onOpen} />
            </Slot>
          ))}
        </Line>
      ))}
    </Layout>
  );
};
