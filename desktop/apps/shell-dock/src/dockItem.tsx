// One place in the dock (T780): what every item shares. A press; the name, shown over it at once while
// the pointer is there; and a menu over it on a secondary press.
//
// The name is the one thing in the dock that a pointer passing over changes, and the reason is that
// an icon carries no text: nothing else says what it is. Nothing grows, moves or lights.
//
// Its name, button and menu share one area from the dock's top edge to the screen's bottom edge
// (T2469, T2790). Between items the strip below the dock belongs to the window behind it.
//
// While it is pressed its picture fades (T2747), and so while what its press opened is there.
//
// With the keyboard brought to the dock (T2613; dockBar.tsx has the walk), the item that it is on has the
// ring round its tile and its name over it, as under the pointer. Return and Space press it, Up and the menu
// key open its menu, and after the menu the keyboard is on it again.
import { createContext, useContext, useEffect, useLayoutEffect, useRef, useState, type FC, type ReactNode } from "react";
import { ContextMenu, Menu, Pressable, Tooltip, useForced, type MenuEntry } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { native, type HostNode, type KeyDownEvent, type TrackEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { EDGE, heightOf, type DockMetrics } from "./dockGeometry.ts";

//
// The walk.
//

/** An item, as the walk with the keyboard knows it: one object for as long as the item is there. */
export interface DockStop {
  start: number;
  name: string;
  node: HostNode | null;
}

/** What the dock gives its items while the keyboard is brought to it, and before. */
export interface DockWalk {
  /** The item that the keyboard is on; none while the dock has it not. */
  readonly at: DockStop | undefined;
  /** The items' starts, in the order drawn: an item's place among them. */
  readonly starts: readonly number[];
  /** An item is there; returns what says that it has gone. */
  readonly add: (stop: DockStop) => () => void;
  /** A key on an item that leads along the dock: an arrow, Home, End, Tab or a letter. */
  readonly onKey: (e: KeyDownEvent) => void;
}

export const DockWalkContext = createContext<DockWalk>({ at: undefined, starts: [], add: () => () => {}, onKey: () => {} });

//
// Constants.
//

/** How far the keyboard's ring goes past the tile, on every side. */
const RING = 5;

/** A click shorter than this is still drawn pressed for it, from the press on, as every control's is. */
const HELD_AT_LEAST_MS = 80;

/** What an item takes while the keyboard is on the dock; `*`: any letter. (Escape is the compositor's.) */
const KEYS = ["ArrowLeft", "ArrowRight", "ArrowUp", "Home", "End", "Tab", "Enter", "ContextMenu", "*"];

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
  /** The pointer is pressed on it, until it is released or goes off it. */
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

// Faded while it is pressed, and while what its press opened is there. The renderer paints no opacity of its
// own on a press, so the item is told of the pointer and drawn again.
const Face = tiwi.view`
  absolute

  ${{
    faded: "opacity-50",
  }}
`;

// The keyboard's ring, round the tile and behind the picture: drawn by what the dock is told, so that it
// stays while a menu or a folder of the item's has the keyboard.
const Ring = tiwi.view`
  absolute
  corner-continuous
  ring-2
  ring-focus-ring
  ring-inset
`;

// It takes the keyboard with the dock's key, and the ring alone shows that.
const Press = tiwi(Pressable)`
  outline-none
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
  const height = heightOf(metrics) + EDGE;
  const [isMenuOpen, setIsMenuOpen] = useState(false);
  const [isListOpen, setIsListOpen] = useState(false);
  const [isHeld, setIsHeld] = useState(false);
  const pressedAt = useRef(0);
  const release = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(release.current), []);
  const isPressed = isHeld || !!useForced(undefined, testID).forceState?.includes("press");

  const walk = useContext(DockWalkContext);
  const [stop] = useState<DockStop>(() => ({ start, name: "", node: null }));
  stop.start = start;
  stop.name = String(label);
  const node = useRef((to: HostNode | null) => {
    stop.node = to;
  }).current;
  useLayoutEffect(() => walk.add(stop), []);
  const isKeyed = walk.at === stop;
  // How the item is, and while the keyboard is on the dock its place in it.
  const at = walk.starts.indexOf(start) + 1, of = walk.starts.length;
  const state = description === undefined ? undefined : String(description);
  const said = walk.at === undefined ? description : state === undefined ? t`${at} of ${of}` : t`${state}, ${at} of ${of}`;
  const [menuRequest, setMenuRequest] = useState(0);
  const [contentsRequest, setContentsRequest] = useState(0);

  // A folder shown as a list has a menu for its press, and what is pressed is then another element: the keyboard
  // goes to that one, also when the view is kept only after the menu that chose it has closed.
  const hasContents = contents !== undefined;
  useLayoutEffect(() => {
    if (isKeyed && !isMenuOpen && stop.node) {
      native.focus(stop.node);
    }
  }, [hasContents]);

  const openMenu = (isShown: boolean) => {
    setIsMenuOpen(isShown);
    if (isShown) {
      onMenuOpen?.();
    } else if (isKeyed && stop.node) {
      native.focus(stop.node);
    }
  };

  const hold = (isNow: boolean) => {
    setIsHeld(isNow);
    onHold?.(isNow);
  };

  // Off the item it is not pressed, and a release there does nothing.
  const onTrack = ({ phase, x, y, w, h }: TrackEvent) => {
    const isOn = x >= 0 && x < w && y >= 0 && y < h;
    const isNow = phase !== "up" && isOn;
    clearTimeout(release.current);
    if (phase === "down") {
      pressedAt.current = Date.now();
    }
    const left = phase === "up" && isOn ? pressedAt.current + HELD_AT_LEAST_MS - Date.now() : 0;
    if (left > 0) {
      release.current = setTimeout(() => hold(false), left);
    } else {
      hold(isNow);
    }
  };

  const openList = (isShown: boolean) => {
    setIsListOpen(isShown);
    onContentsOpen?.(isShown);
  };

  const onKeyDown = (e: KeyDownEvent) => {
    if (e.key === "ArrowUp" || e.key === "ContextMenu") {
      setMenuRequest(n => n + 1);
    } else if (e.key === "Enter" || e.key === " ") {
      if (contents) {
        setContentsRequest(n => n + 1);
      } else {
        onPress();
      }
    } else {
      walk.onKey(e);
    }
  };

  const press = (
    <Press
      ref={node}
      keys={walk.at === undefined ? undefined : KEYS}
      onKeyDown={onKeyDown}
      label={label}
      description={said}
      isOpen={isMenuOpen || isOpen}
      testID={testID}
      style={{ w: tile, h: height }}
      onPress={contents ? undefined : onPress}
      onTrack={onTrack}
    />
  );

  return (
    <Place role="none" style={{ abs: [start, 0], w: tile, h: height }}>
      <ContextMenu label={label} entries={() => menu} side="top" openRequest={menuRequest} testID={`${testID}-place`} onAction={onMenu} onOpenChange={openMenu}>
        <Tooltip label={label} isImmediate isShown={isKeyed && !isMenuOpen && !isOpen} testID={`${testID}-name`}>
          <Body role="none" takesPointer style={{ w: tile, h: height }}>
            {isKeyed ? <Ring role="none" style={{ abs: [-RING, inset - RING], w: tile + 2 * RING, h: tile + 2 * RING, radius: radius - inset + RING }} /> : null}
            <Face role="none" $faded={isPressed || isOpen || isListOpen} style={{ abs: [0, inset], w: tile, h: tile }}>{children}</Face>
            {contents ? <Menu label={label} entries={contents} openRequest={contentsRequest} over={`${testID}-place`} testID={testID} trigger={press} onAction={onContents} onOpenChange={openList} /> : press}
          </Body>
        </Tooltip>
      </ContextMenu>
      <Under role="none" style={{ abs: [0, inset + tile], w: tile, h: inset }}>{mark}</Under>
      {badge ? <Corner role="none" style={{ abs: [tile - 11, inset - 4] }}>{badge}</Corner> : null}
    </Place>
  );
};
