// One entry in the canvas's sidebar (canvasSidebar.tsx).
import { memo, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Item } from "./entries.ts";

//
// Props.
//

interface EntryRowProps {
  readonly item: Item;
  readonly isSelected: boolean;
  readonly onSelect: (id: string) => void;
}

//
// Style.
//

const Row = tiwi.view`
  flex
  flex-row
  items-center
  h-7
  ps-5
  pe-2
  rounded-lg
  corner-continuous
  selected:bg-fill-3
`;

const Title = tiwi.text`
  truncate
  text-primary
`;

//
// Component.
//

const EntryRowBody: FC<EntryRowProps> = props => {
  const { item, isSelected, onSelect } = props;
  return (
    <Row testID={`entry:${item.id}`} role="option" aria-label={`${item.group}/${item.title}`} aria-selected={isSelected} onPress={() => onSelect(item.id)}>
      <Title>{item.title}</Title>
    </Row>
  );
};

export const EntryRow = memo(EntryRowBody) as typeof EntryRowBody;
