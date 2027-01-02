// The Trash at the dock's end (T2884): always there, after the folders and the minimized windows, and
// neither removed nor moved. A press opens it in Files; its menu opens it or empties it, and only opens it
// while what is in it is not known. While a file
// is held over it, it has a plate round it.
import type { FC } from "react";
import { TrashIcon } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { DRAWN, type DockMetrics } from "./dockGeometry.ts";
import { DockItem } from "./dockItem.tsx";
import { itemCount, itemCountOrMore, trashMenu } from "./dockMenus.ts";
import type { DockTrash } from "./useDockTrash.ts";

//
// Constants.
//

/** How far the plate goes past the tile. */
const PLATE = 5;

//
// Props.
//

interface DockTrashItemProps {
  readonly trash: DockTrash;
  readonly start: number;
  readonly metrics: DockMetrics;
  readonly testID: string;
  readonly onOpen: () => void;
  readonly onEmpty: () => void;
}

//
// Style.
//

const Plate = tiwi.view`
  absolute
  corner-continuous
  bg-black/12
  dark:bg-white/18
`;

const Picture = tiwi.view`
  absolute
`;

//
// Component.
//

export const DockTrashItem: FC<DockTrashItemProps> = props => {
  const { trash: { isFull, count, isTarget, isUnknown = false }, start, metrics, testID, onOpen, onEmpty } = props;
  const { tile, inset, radius } = metrics;
  const drawn = tile * DRAWN, margin = (tile - drawn) / 2;
  const description = isUnknown ? t`Contents not known` : !isFull ? t`Empty` : count === undefined ? t`Not Empty` : count < 1000 ? itemCount(count) : itemCountOrMore(count);

  return (
    <DockItem
      start={start}
      metrics={metrics}
      label={t`Trash`}
      description={description}
      menu={trashMenu(isFull, isUnknown)}
      testID={testID}
      onPress={onOpen}
      onMenu={value => {
        if (value === "open") {
          onOpen();
        } else if (value === "empty") {
          onEmpty();
        }
      }}
    >
      {isTarget ? <Plate role="none" style={{ abs: [-PLATE, -PLATE], w: tile + 2 * PLATE, h: tile + 2 * PLATE, radius: radius - inset + PLATE }} /> : undefined}
      <Picture role="none" style={{ abs: [margin, margin] }}><TrashIcon size={drawn} isFull={isFull} testID={`${testID}-icon`} /></Picture>
    </DockItem>
  );
};
