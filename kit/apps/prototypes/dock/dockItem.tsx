// One place in the dock (T780): what every item shares. A press; the name, shown above it at once
// while the pointer is over it; and a menu above it on a secondary press.
//
// The name is the one thing in the dock that a pointer passing over changes, and the reason is that
// an icon carries no text: nothing else says what it is. Nothing grows, moves or lights.
import { useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Text } from "@rouge-kit/intl";
import { MENU_SIZE, Pressable, type MenuEntry } from "@rouge-kit/components";
import { MenuList } from "../../../packages/components/src/menuList.tsx";
import { useInPreview } from "../../../packages/components/src/preview.tsx";
import { TooltipPanel } from "../../../packages/components/src/tooltipPanel.tsx";

//
// Props.
//

interface DockItemProps {
  readonly label: Text;
  /** Its start edge in the dock, and the room above it to the dock's edge. */
  readonly start: number;
  readonly inset: number;
  readonly tile: number;
  /** On a secondary press. */
  readonly menu: MenuEntry[];
  /** What its press has opened, as a menu: a folder shown as a list. */
  readonly contents?: MenuEntry[];
  /** What it opens is open: its name gives way. */
  readonly isOpen?: boolean;
  /** Previews only: its name showing, or its menu. */
  readonly isNameShown?: boolean;
  readonly isMenuInitiallyOpen?: boolean;
  /** Its picture fills the tile's shape, so a press darkens it whole; a folder's does not. */
  readonly isTileFilled?: boolean;
  readonly testID: string;
  /** Drawn around the tile and not pressed with it: the mark under it, a badge. */
  readonly around?: ReactNode;
  readonly children: ReactNode;
  readonly onPress: () => void;
  readonly onMenu: (value: string) => void;
  readonly onMenuOpen: (isOpen: boolean) => void;
  readonly onContentsClose?: () => void;
}

//
// Style.
//

const Place = tiwi.view`
  absolute
  motion-resize
`;

const Anchor = tiwi.view`
  absolute
`;

const Face = tiwi.view`
  absolute
`;

// Over the picture, so that a press darkens it.
const Tile = tiwi(Pressable)`
  absolute
  corner-continuous

  ${{
    darkens: "active:bg-black/30",
  }}
`;

//
// Component.
//

export const DockItem: FC<DockItemProps> = props => {
  const { label, start, inset, tile, menu, isOpen, isNameShown, isMenuInitiallyOpen, isTileFilled, testID, contents, around, children, onPress, onMenu, onMenuOpen, onContentsClose = () => {} } = props;
  const [isPointerOver, setIsPointerOver] = useState(false);
  const [isMenuOpen, setIsMenuOpen] = useState(isMenuInitiallyOpen ?? false);
  const anchor = `${testID}-anchor`;
  const isPreview = useInPreview();
  const openMenu = (isShown: boolean) => { setIsMenuOpen(isShown); onMenuOpen(isShown); };

  return (
    <Place style={{ abs: [start, inset], w: tile, h: tile }} onHoverChange={setIsPointerOver} onContextMenu={() => openMenu(true)}>
      {/* What opens above an item is placed against the dock's edge, not the tile's. */}
      <Anchor role="none" testID={anchor} style={{ abs: [0, -inset], w: tile, h: tile + inset }} />
      <Face role="none" style={{ abs: [0, 0], w: tile, h: tile }}>{children}</Face>
      <Tile label={label} isOpen={isOpen || isMenuOpen} testID={testID} $darkens={isTileFilled} style={{ abs: [0, 0], w: tile, h: tile, radius: tile * 0.235 }} onPress={onPress} />
      {around}
      {(isPointerOver || isNameShown) && !isMenuOpen && !isOpen ? (
        <TooltipPanel label={label} shortcut={undefined} place={{ anchor, side: "top", align: "center" }} testID={`${testID}-name`} />
      ) : null}
      {isMenuOpen ? (
        <MenuList
          label={label}
          entries={menu}
          role="menu"
          overlay={{ anchor, side: "top", align: "center", gap: 4, modal: !isMenuInitiallyOpen, restore: false }}
          size={MENU_SIZE}
          testID={`${testID}-menu`}
          onPick={(value) => { openMenu(false); onMenu(value); }}
          onClose={() => openMenu(false)}
        />
      ) : null}
      {contents ? (
        <MenuList
          label={label}
          entries={contents}
          role="menu"
          overlay={{ anchor, side: "top", align: "center", gap: 4, modal: !isPreview, restore: false }}
          size={MENU_SIZE}
          testID={`${testID}-contents`}
          onPick={onContentsClose}
          onClose={onContentsClose}
        />
      ) : null}
    </Place>
  );
};
