// A list inside a section (networks, devices, accounts, apps, people): the library's rows, each
// with a picture at its start (a tile, a glyph or a person's initials) and, at its end, a value, a
// switch, or the chevron of a row that goes one step in.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { ApprovedApp } from "@rouge-kit/components/canvas-icons";
import type { Icon as IconData } from "@rouge-kit/icons";
import { Icon, SectionRow, SectionRows, Switch } from "@rouge-kit/components";
import type { Hue } from "./catalog.ts";
import { AreaTile } from "./areaTile.tsx";
import { AppPicture } from "./appPicture.tsx";
import { PersonDisc } from "./personDisc.tsx";

//
// Types.
//

export interface Item {
  readonly id: string;
  readonly title: string;
  /** What a screen reader says for the row's picture, where it says more than the title. */
  readonly spoken?: string;
  readonly detail?: string;
  readonly value?: string;
  /** The value is a number that stands under the other rows' numbers. */
  readonly isAlignedNumber?: boolean;
  readonly tile?: { readonly icon: IconData; readonly hue: Hue };
  /** An app's own icon, in the tile's place. */
  readonly appIcon?: ApprovedApp;
  readonly glyph?: IconData;
  readonly initials?: string;
  readonly isOn?: boolean;
  readonly goesIn?: boolean;
}

//
// Props.
//

interface ItemRowsProps {
  readonly items: readonly Item[];
  /** A search led to the list: every row of it is marked. */
  readonly isMarked?: boolean;
  readonly testID: string;
  readonly onOpen?: (id: string) => void;
  readonly onToggle?: (id: string, isOn: boolean) => void;
}

//
// Style.
//

const Glyph = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  size-7
  text-primary
`;

//
// Component.
//

const pictureOf = (item: Item) => {
  if (item.appIcon != null) {
    return <AppPicture app={item.appIcon} size="medium" />;
  }
  if (item.tile != null) {
    return <AreaTile icon={item.tile.icon} hue={item.tile.hue} size="medium" />;
  }
  if (item.initials != null) {
    return <PersonDisc initials={item.initials} size="small" />;
  }
  return item.glyph != null ? <Glyph role={item.spoken != null ? "image" : "none"} aria-label={item.spoken}><Icon icon={item.glyph} size={18} /></Glyph> : undefined;
};

export const ItemRows: FC<ItemRowsProps> = props => {
  const { items, isMarked, testID, onOpen, onToggle } = props;

  return (
    <SectionRows>
      {items.map((item) => (
        <SectionRow key={item.id} label={item.title} detail={item.detail} value={item.value} isAlignedNumber={item.isAlignedNumber} picture={pictureOf(item)} isMarked={isMarked}
          isLabelOfControl={item.isOn != null} testID={`${testID}-${item.id}`} onPress={item.goesIn ? () => onOpen?.(item.id) : undefined}>
          {item.isOn != null ? <Switch label={item.title} isChecked={item.isOn} testID={`${testID}-${item.id}-switch`} onChange={(v) => onToggle?.(item.id, v)} /> : null}
        </SectionRow>
      ))}
    </SectionRows>
  );
};
