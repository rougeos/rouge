// A menu on the material of T1604: a copy of the library's (menuList.tsx) that takes its paint, with
// the grays proposed in T862.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { formatShortcut } from "@rouge-kit/commands";
import { Column, Icon, Row } from "@rouge-kit/components";
import { clipboard, copy, scissors, trash } from "@rouge-kit/icons";
import type { Paint } from "./material-choices.ts";

//
// Constants.
//

const ITEMS = [
  { id: "cut", icon: scissors, label: t`Cut`, shortcut: "Mod+X" },
  { id: "copy", icon: copy, label: t`Copy`, shortcut: "Mod+C" },
  { id: "paste", icon: clipboard, label: t`Paste`, shortcut: "Mod+V", isDisabled: true },
  { id: "trash", icon: trash, label: t`Move to Trash`, shortcut: "Mod+Backspace" },
];

//
// Props.
//

interface RoundMenuProps {
  readonly material: Paint;
}

//
// Style.
//

const Surface = tiwi(Column)`
  w-[212px]
  shrink-0
  py-1
  rounded-xl
  corner-continuous
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
`;

const Group = tiwi.text`
  text-xs
  px-3.5
  pt-[5px]
  pb-[3px]
  text-secondary
  dark:text-white/68
`;

const Item = tiwi(Row)`
  items-center
  h-6
  mx-1
  px-2.5
  text-primary

  ${{
    disabled: `
      text-black/36
      dark:text-white/36
    `,
  }}
`;

const Slot = tiwi(Row)`
  size-3.5
  me-[9px]
  shrink-0
`;

const Label = tiwi.text`
  grow
  text-xs
`;

const Shortcut = tiwi.text`
  text-xs
  shrink-0

  ${{
    faint: `
      text-secondary
      dark:text-white/68
    `,
  }}
`;

//
// Component.
//

export const RoundMenu: FC<RoundMenuProps> = props => {
  const { material } = props;

  return (
    <Surface role="menu" aria-label={t`Edit`} style={material}>
      <Group><Tr>Selected files</Tr></Group>
      {ITEMS.map(item => (
        <Item key={item.id} role="menuitem" $disabled={item.isDisabled}>
          <Slot><Icon icon={item.icon} size={14} /></Slot>
          <Label>{item.label}</Label>
          <Shortcut $faint={!item.isDisabled}>{formatShortcut(item.shortcut)}</Shortcut>
        </Item>
      ))}
    </Surface>
  );
};
