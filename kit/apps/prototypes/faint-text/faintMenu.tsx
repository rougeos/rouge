// A menu for the faint text comparison (T862): a copy of the library's menu (menuList.tsx) whose
// shortcuts, group label and disabled item take the look given.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { formatShortcut } from "@rouge-kit/commands";
import { Column, Icon, Row } from "@rouge-kit/components";
import { clipboard, copy, scissors, trash } from "@rouge-kit/icons";
import type { FaintLook } from "./faint-look.ts";

//
// Constants.
//

const ITEMS = [
  { key: "cut", icon: scissors, label: t`Cut`, shortcut: "Mod+X", isDisabled: false },
  { key: "copy", icon: copy, label: t`Copy`, shortcut: "Mod+C", isDisabled: false },
  { key: "paste", icon: clipboard, label: t`Paste`, shortcut: "Mod+V", isDisabled: true },
  { key: "trash", icon: trash, label: t`Move to Trash`, shortcut: "Mod+Backspace", isDisabled: false },
];

//
// Props.
//

interface FaintMenuProps {
  readonly look: FaintLook;
}

//
// Style.
//

const Surface = tiwi(Column)`
  w-[230px]
  shrink-0
  py-1
  rounded-xl
  corner-continuous
  bg-material
  backdrop-material
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
`;

const Item = tiwi(Row)`
  items-center
  h-6
  mx-1
  px-2.5
  text-primary

  ${{
    off: {
      today: "opacity-disabled",
      proposed: `
        text-black/36
        dark:text-white/36
      `,
    },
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

const Faint = tiwi.text`
  text-xs
  shrink-0

  ${{
    look: {
      today: "text-tertiary",
      proposed: "text-secondary",
      off: "",
    },
    group: `
      px-3.5
      pt-[5px]
      pb-[3px]
    `,
  }}
`;

//
// Component.
//

export const FaintMenu: FC<FaintMenuProps> = props => {
  const { look } = props;
  return (
    <Surface role="menu" aria-label={t`Edit`}>
      <Faint $look={look} $group><Tr>Selected files</Tr></Faint>
      {ITEMS.map(item => (
        <Item key={item.key} role="menuitem" $off={item.isDisabled ? look : undefined}>
          <Slot><Icon icon={item.icon} size={14} /></Slot>
          <Label>{item.label}</Label>
          <Faint $look={item.isDisabled && look === "proposed" ? "off" : look}>{formatShortcut(item.shortcut)}</Faint>
        </Item>
      ))}
    </Surface>
  );
};
