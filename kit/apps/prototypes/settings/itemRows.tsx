// A list inside a group (LOCAL, for T279: "a list in a form"): networks, devices, accounts,
// apps, people. Each row has a picture at its start (a tile, a glyph or a person's initials), a
// title with an optional line under it, and at its end a value, a switch, a button or a chevron
// when the row goes one step in. A row that goes in presses as a whole; nothing changes under
// the pointer.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { chevronRight, type Icon as IconData } from "@rouge-kit/icons";
import { Button, Column, Icon, Pressable, Row, Switch } from "@rouge-kit/components";
import type { Hue } from "./catalog.ts";
import { AreaTile } from "./areaTile.tsx";

//
// Types.
//

export interface Item {
  readonly id: string;
  readonly title: string;
  /** What a screen reader says for the row, where its picture says more than its title. */
  readonly spoken?: string;
  readonly detail?: string;
  readonly value?: string;
  readonly tile?: { readonly icon: IconData; readonly hue: Hue };
  readonly glyph?: IconData;
  readonly initials?: string;
  readonly isOn?: boolean;
  readonly action?: string;
  readonly goesIn?: boolean;
}

//
// Props.
//

interface ItemRowsProps {
  readonly items: readonly Item[];
  readonly testID: string;
  readonly onOpen?: (id: string) => void;
  readonly onToggle?: (id: string, isOn: boolean) => void;
  readonly onAction?: (id: string) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-full
`;

const ItemRow = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  gap-2.5
  w-full
  min-h-10
  py-1.5

  ${{
    rule: `
      border-t
      border-line-0
    `,
    pressed: "active:bg-fill-2",
  }}
`;

const Initials = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  size-7
  rounded-full
  bg-fill-3
`;

const InitialsText = tiwi.text`
  text-[12px]
  font-semibold
  text-primary
`;

const Glyph = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  size-7
  text-primary
`;

const Texts = tiwi(Column)`
  grow
  shrink
`;

const Title = tiwi.text`
  text-xs
  text-primary
  truncate
`;

const Detail = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  truncate
`;

const Value = tiwi.text`
  text-xs
  text-secondary
  shrink-0
`;

const Chevron = tiwi.view`
  shrink-0
  text-tertiary
`;

//
// Component.
//

export const ItemRows: FC<ItemRowsProps> = props => {
  const { items, testID, onOpen, onToggle, onAction } = props;

  return (
    <Layout role="list" testID={testID}>
      {items.map((item, i) => (
        <ItemRow
          key={item.id}
          label={item.spoken ?? item.title}
          testID={`${testID}-${item.id}`}
          $rule={i > 0}
          $pressed={item.goesIn}
          onPress={() => { if (item.goesIn) { onOpen?.(item.id); } }}
        >
          {item.tile != null ? <AreaTile icon={item.tile.icon} hue={item.tile.hue} size="medium" /> : null}
          {item.glyph != null ? <Glyph role="none"><Icon icon={item.glyph} size={18} /></Glyph> : null}
          {item.initials != null ? <Initials role="none"><InitialsText>{item.initials}</InitialsText></Initials> : null}
          <Texts role="none">
            <Title>{item.title}</Title>
            {item.detail != null ? <Detail>{item.detail}</Detail> : null}
          </Texts>
          {item.value != null ? <Value>{item.value}</Value> : null}
          {item.isOn != null ? <Switch label={item.title} isChecked={item.isOn} size="small" onChange={(v) => onToggle?.(item.id, v)} testID={`${testID}-${item.id}-switch`} /> : null}
          {item.action != null ? <Button size="small" onPress={() => onAction?.(item.id)} testID={`${testID}-${item.id}-action`}>{item.action}</Button> : null}
          {item.goesIn ? <Chevron role="none"><Icon icon={chevronRight} size={14} /></Chevron> : null}
        </ItemRow>
      ))}
    </Layout>
  );
};
