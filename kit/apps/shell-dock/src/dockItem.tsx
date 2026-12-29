// One place in the dock (T780): what every item shares. A press; the name, shown over it at once while
// the pointer is there; and a menu over it on a secondary press.
//
// The name is the one thing in the dock that a pointer passing over changes, and the reason is that
// an icon carries no text: nothing else says what it is. Nothing grows, moves or lights.
//
// Its area goes on under the tile, down to the screen's edge (T2469): a pointer pushed down to the edge
// is on the item above it, for its name, a press and the menu alike. Between two items the strip under
// the dock is not the dock's.
import { useState, type FC, type ReactNode } from "react";
import { ContextMenu, Menu, Pressable, Tooltip, type MenuEntry } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { EDGE, type DockMetrics } from "./dockGeometry.ts";

//
// Props.
//

interface DockItemProps {
  /** Its start edge, from the dock's. */
  readonly start: number;
  readonly metrics: DockMetrics;
  readonly label: Text;
  /** Said after the name by assistive technology. */
  readonly description?: Text;
  /** On a secondary press; none where there is nothing to offer. */
  readonly menu?: MenuEntry[];
  /** What a press opens over it as a menu, in place of `onPress`. */
  readonly contents?: MenuEntry[];
  /** What its press opened over it is there. */
  readonly isOpen?: boolean;
  readonly testID: string;
  /** Under the tile and not pressed with it: the running mark. */
  readonly mark?: ReactNode;
  /** At the tile's top end corner, over it: what is to be seen first. */
  readonly badge?: ReactNode;
  /** The picture, as large as the tile. */
  readonly children: ReactNode;
  readonly onPress: () => void;
  /** The pointer is pressed on it, until it is released. */
  readonly onHold?: (isHeld: boolean) => void;
  readonly onMenu?: (value: string) => void;
  readonly onMenuOpen?: () => void;
  readonly onContents?: (value: string) => void;
  readonly onContentsOpen?: (isOpen: boolean) => void;
}

//
// Style.
//

// From the dock's top edge down to the screen's: what opens over an item is placed against the
// dock's edge, not the tile's.
const Place = tiwi.view`
  absolute
  motion-resize
`;

const Body = tiwi.view`
  relative
`;

const Face = tiwi.view`
  absolute
`;

// Over the picture, so that a press darkens it.
const PressPlace = tiwi.view`
  absolute
`;

const Press = tiwi(Pressable)`
  group
`;

// The tile alone, of all that is pressed. A focus ring, if the dock ever takes the keyboard, is the tile's too.
const Shade = tiwi.view`
  corner-continuous
  group-active:bg-black/30
`;

const Under = tiwi.view`
  absolute
`;

const Corner = tiwi.view`
  absolute
`;

//
// Component.
//

export const DockItem: FC<DockItemProps> = props => {
  const { start, metrics, label, description, menu = [], contents, isOpen = false, testID, mark, badge, children, onPress, onHold, onMenu = () => {}, onMenuOpen, onContents = () => {}, onContentsOpen } = props;
  const { tile, inset, radius } = metrics;
  // From the tile's top edge to the screen's.
  const pressed = tile + inset + EDGE;
  const [isMenuOpen, setIsMenuOpen] = useState(false);

  const openMenu = (isShown: boolean) => {
    setIsMenuOpen(isShown);
    if (isShown) {
      onMenuOpen?.();
    }
  };

  const press = (
    <Press
      label={label}
      description={description}
      isOpen={isMenuOpen || isOpen}
      testID={testID}
      style={{ w: tile, h: pressed }}
      onPress={contents ? undefined : onPress}
      onTrack={onHold && (({ phase }) => phase !== "move" && onHold(phase === "down"))}
    >
      <Shade role="none" style={{ w: tile, h: tile, radius: radius - inset }} />
    </Press>
  );

  return (
    <Place role="none" style={{ abs: [start, 0], w: tile, h: inset + pressed }}>
      <ContextMenu label={label} entries={() => menu} side="top" testID={`${testID}-place`} onAction={onMenu} onOpenChange={openMenu}>
        <Tooltip label={label} isImmediate testID={`${testID}-name`}>
          <Body role="none" takesPointer style={{ w: tile, h: inset + pressed }}>
            <Face role="none" style={{ abs: [0, inset], w: tile, h: tile }}>{children}</Face>
            <PressPlace role="none" style={{ abs: [0, inset] }}>
              {contents ? <Menu label={label} entries={contents} over={`${testID}-place`} testID={testID} trigger={press} onAction={onContents} onOpenChange={onContentsOpen} /> : press}
            </PressPlace>
          </Body>
        </Tooltip>
      </ContextMenu>
      <Under role="none" style={{ abs: [0, inset + tile], w: tile, h: inset }}>{mark}</Under>
      {badge ? <Corner role="none" style={{ abs: [tile - 11, inset - 4] }}>{badge}</Corner> : null}
    </Place>
  );
};
