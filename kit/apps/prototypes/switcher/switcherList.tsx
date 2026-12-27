// Look B: a list in the middle of the screen, as a menu reads. The rows keep their size; what does
// not fit the screen's height goes into a second column.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { SwitcherListRow } from "./switcherListRow.tsx";
import type { SwitchItem } from "./useSwitcher.ts";

//
// Constants.
//

const LINE = 32;
/** What the panel leaves of the screen's height, above and below together, its own padding with it. */
const AROUND = 112;

//
// Props.
//

interface SwitcherListProps {
  readonly items: readonly SwitchItem[];
  readonly selected: number;
  readonly screenHeight: number;
  readonly testID: string;
  readonly onPick: (id: string) => void;
}

//
// Style.
//

const Plate = tiwi(Row)`
  p-2
  gap-2
  items-start
  rounded-[18px]
  corner-continuous
  bg-material
  backdrop-material
  border-hairline
  border-line-1
  shadow-floating
`;

const Lines = tiwi(Column)`
  shrink-0
`;

//
// Component.
//

export const SwitcherList: FC<SwitcherListProps> = props => {
  const { items, selected, screenHeight, testID, onPick } = props;
  const columns = Math.ceil(items.length / Math.floor((screenHeight - AROUND) / LINE));
  const perColumn = Math.ceil(items.length / columns);

  return (
    <Plate role="listbox" aria-label={t`Switch Apps`} testID={testID}>
      {Array.from({ length: columns }, (_, column) => (
        <Lines key={column} role="none">
          {items.slice(column * perColumn, (column + 1) * perColumn).map((item, i) => (
            <SwitcherListRow
              key={item.id}
              item={item}
              isSelected={column * perColumn + i === selected}
              testID={`${testID}-${item.id}`}
              onPick={() => onPick(item.id)}
            />
          ))}
        </Lines>
      ))}
    </Plate>
  );
};
