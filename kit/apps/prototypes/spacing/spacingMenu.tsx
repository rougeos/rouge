// A menu for the spacing comparison (T454): a copy of the library's menu surface and rows
// (menuList.tsx, as the owner settled them in T337) whose spacing comes from the set in use
// (spacing-sets.ts): the surface's ends, the rows' inset and sides, the icon's column to the
// label, the shortcut's lead, and the separator and group label aligned with the labels.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { formatShortcut } from "@rouge-kit/commands";
import { Column, Icon, Row } from "@rouge-kit/components";
import { copy, filePlus, folderPlus, pencil, scissors, share, trash, type Icon as IconData } from "@rouge-kit/icons";
import { useSpacing } from "./spacing-sets.ts";

//
// Types.
//

type MenuLine =
  | { readonly key: string; readonly label: Text; readonly icon: IconData; readonly shortcut?: string; readonly isHighlighted?: boolean }
  | { readonly key: string; readonly separator: true }
  | { readonly key: string; readonly group: Text };

//
// Constants.
//

const LINES: readonly MenuLine[] = [
  { key: "new", label: t`New File`, icon: filePlus, shortcut: "Mod+N" },
  { key: "folder", label: t`New Folder`, icon: folderPlus, shortcut: "Mod+Shift+N" },
  { key: "s1", separator: true },
  { key: "g1", group: t`Edit` },
  { key: "cut", label: t`Cut`, icon: scissors, shortcut: "Mod+X" },
  { key: "copy", label: t`Copy`, icon: copy, shortcut: "Mod+C", isHighlighted: true },
  { key: "rename", label: t`Rename`, icon: pencil },
  { key: "s2", separator: true },
  { key: "share", label: t`Share`, icon: share },
  { key: "trash", label: t`Move to Trash`, icon: trash, shortcut: "Mod+Backspace" },
];

/** A row is as tall as a regular control (menu-entry.ts, MENU_SIZE), its line 16. */
const ROW_HEIGHT = 24;
const LINE = 16;

//
// Style.
//

const Surface = tiwi(Column)`
  w-[248px]
  rounded-xl
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
`;

const MenuRow = tiwi(Row)`
  items-center
  h-[24px]
  rounded-lg
  corner-continuous
  text-primary

  ${{
    highlighted: "bg-fill-2",
  }}
`;

const Slot = tiwi(Row)`
  items-center
  justify-center
  size-3.5
  shrink-0
`;

const Label = tiwi.text`
  text-xs
  truncate
`;

const Spacer = tiwi.view`
  grow
`;

const Shortcut = tiwi.text`
  text-xs
  shrink-0
  text-tertiary
`;

const Separator = tiwi.view`
  h-[0.5px]
  bg-line-1
`;

const GroupLabel = tiwi.text`
  text-xs
  text-tertiary
`;

//
// Component.
//

export const SpacingMenu: FC = () => {
  const s = useSpacing();
  // The separator and the group label start where the labels' column does (menuList.tsx).
  const textInset = s.menuRowInset + s.menuRowPad;
  const groupPad = (ROW_HEIGHT - LINE) / 2;
  return (
    <Surface role="menu" aria-label={t`File`} style={{ pt: s.menuEnds, pb: s.menuEnds }}>
      {LINES.map(line => {
        if ("separator" in line) {
          return <Separator key={line.key} role="none" style={{ ml: textInset, mr: textInset, mt: s.menuEnds, mb: s.menuEnds }} />;
        }
        if ("group" in line) {
          return <GroupLabel key={line.key} role="none" style={{ pl: textInset, pr: textInset, pt: groupPad + 1, pb: groupPad - 1 }}>{line.group}</GroupLabel>;
        }
        return (
          <MenuRow key={line.key} role="menuitem" $highlighted={line.isHighlighted} style={{ ml: s.menuRowInset, mr: s.menuRowInset, pl: s.menuRowPad, pr: s.menuRowPad }}>
            <Slot style={{ mr: s.menuIconGap }}><Icon icon={line.icon} size={14} /></Slot>
            <Label>{line.label}</Label>
            <Spacer />
            {line.shortcut ? <Shortcut style={{ ml: s.menuShortcutLead }}>{formatShortcut(line.shortcut)}</Shortcut> : undefined}
          </MenuRow>
        );
      })}
    </Surface>
  );
};
