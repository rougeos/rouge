// A menu for the spacing review (T454): a still copy of the library's (menuList.tsx), with the
// spaces the owner settled in T337, 10 at a row's sides and 9 after its icon, or the ones in question.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { formatShortcut } from "@rouge-kit/commands";
import { Column, Icon, Row } from "@rouge-kit/components";
import { copy, pencil, scissors, trash } from "@rouge-kit/icons";
import { useMeasures } from "./measures.ts";
import { SpaceMark } from "./spaceMark.tsx";

//
// Constants.
//

const ITEMS = [
  { key: "cut", label: t`Cut`, icon: scissors, shortcut: "Mod+X" },
  { key: "copy", label: t`Copy`, icon: copy, shortcut: "Mod+C" },
  { key: "rename", label: t`Rename`, icon: pencil, shortcut: undefined },
  { key: "trash", label: t`Move to Trash`, icon: trash, shortcut: "Mod+Backspace" },
];

const HIGHLIGHTED = "copy";
const LAST = ITEMS.length - 1;

const ROW = 24;
const INSET = 4;
const ICON = 14;

//
// Style.
//

const Surface = tiwi(Column)`
  relative
  w-[230px]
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
  relative
  items-center
  h-6
  mx-1
  corner-continuous
  text-xs
  text-primary

  ${{
    highlighted: "bg-fill-2",
  }}
`;

const Label = tiwi.text`
  grow
`;

const Shortcut = tiwi.text`
  shrink-0
  text-tertiary
`;

//
// Component.
//

export const CopyMenu: FC = () => {
  const { menuIconGap, menuSide, menuCorner } = useMeasures();
  return (
    <Surface role="none">
      {ITEMS.map((item, i) => (
        <Item key={item.key} $highlighted={item.key === HIGHLIGHTED} style={{ pl: menuSide, pr: menuSide, radius: menuCorner }}>
          <Icon icon={item.icon} size={ICON} />
          <Label style={{ ml: menuIconGap }}>{item.label}</Label>
          {item.shortcut ? <Shortcut>{formatShortcut(item.shortcut)}</Shortcut> : undefined}
          {i === LAST ? (
            <>
              <SpaceMark value={INSET} left={-INSET} top={0} width={INSET} height={ROW} number="above" />
              <SpaceMark value={menuSide} change="menuSide" left={0} top={0} width={menuSide} height={ROW} number="below" />
              <SpaceMark value={menuIconGap} change="menuIconGap" left={menuSide + ICON} top={0} width={menuIconGap} height={ROW} number="below" />
              <SpaceMark value={menuSide} change="menuSide" right={0} top={0} width={menuSide} height={ROW} number="below" />
            </>
          ) : undefined}
        </Item>
      ))}
      <SpaceMark value={INSET} left={0} top={0} right={0} height={INSET} number="end" />
      <SpaceMark value={INSET} left={0} bottom={0} right={0} height={INSET} number="end" />
    </Surface>
  );
};
