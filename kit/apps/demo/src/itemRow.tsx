// A row of the 10,000-row lists (bigList.tsx, bigListTemplate.tsx): an item's label and value;
// pressing it bumps the value.
import { memo, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { bumpItem } from "./db";

//
// Types.
//

export type Item = { id: number; label: string; value: number };

//
// Props.
//

interface ItemRowProps {
  readonly item: Item;
}

//
// Style.
//

const RowBox = tiwi.view`
  flex
  items-center
  gap-3
  h-7
  px-3
`;

const ItemLabel = tiwi.text`
  text-sm
  text-ink
  w-28
`;

const ItemValue = tiwi.text`
  text-sm
  text-muted
`;

//
// Component.
//

const ItemRowBody: FC<ItemRowProps> = props => {
  const { item } = props;
  return (
    <RowBox testID={`item-${item.id}`} role="listitem" onPress={() => bumpItem(item.id)}>
      <ItemLabel>{item.label}</ItemLabel>
      <ItemValue>{String(item.value)}</ItemValue>
    </RowBox>
  );
};

export const ItemRow = memo(ItemRowBody) as typeof ItemRowBody;

