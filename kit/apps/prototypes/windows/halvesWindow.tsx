// One window of the docking round (T2905), moved by its title bar. At rest the box is placed by its
// offset, on Resize. While held, the library's Draggable places the point of the top edge that the
// pointer holds, on the drawing thread, so the window follows with no lag; the box hangs from that
// point by a share of its width, so it stays under the pointer at the same share while its size
// changes. A move renders this wrapper only: the picture inside is drawn again when its size changes
// (halvesPicture.tsx).
import { useEffect, useMemo, useRef, useState, type FC } from "react";
import { instantly, type DragEvent, type HostNode, type TrackEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { Draggable, WINDOW_LIGHT_STEP } from "@rouge-kit/components";
import { halfRect, heldAt, sideAt, UNDOCK_AFTER, WAIT_MS, type Gap, type Rect, type Screen, type Side } from "./halves-geometry.ts";
import type { Kind } from "./halvesContent.tsx";
import { HalvesPicture } from "./halvesPicture.tsx";

//
// Types.
//

export interface WindowStart {
  readonly id: string;
  readonly kind: Kind;
  readonly title: Text;
  /** Its place and size when it is not docked. */
  readonly at: readonly [number, number];
  readonly size: readonly [number, number];
  readonly side?: Side;
  /** Held for a picture: on its way to a half, the app not drawn at the new size yet. */
  readonly midway?: Rect;
}

/** Where a window is: `x` and `y` are its top start corner when it is not docked. */
interface Place {
  readonly x: number;
  readonly y: number;
  readonly side: Side | undefined;
}

/** A drag: where the pointer holds the window, and what the press found. */
interface Held {
  readonly share: number;
  readonly pointerX: number;
  readonly placed: readonly [number, number];
  readonly anchor: readonly [number, number];
  readonly start: Place;
}

//
// Constants.
//

/** The title bar's part that drags starts after the window's controls. */
const HANDLE_START = 3 * WINDOW_LIGHT_STEP + 16;
const BAR_H = 38;
const NEVER_MS = 1e9;

//
// Props.
//

interface HalvesWindowProps {
  readonly window: WindowStart;
  readonly gap: Gap;
  readonly screen: Screen;
  readonly delay: number;
  readonly hasWait: boolean;
  readonly isActive: boolean;
  readonly spring: [number, number] | undefined;
  readonly fade: [number, number] | undefined;
  readonly onFocus: (id: string) => void;
  /** The half that the drag would give the window, or none. */
  readonly onTarget: (side: Side | undefined) => void;
}

//
// Style.
//

const Anchor = tiwi(Draggable)`
  size-0
`;

const Box = tiwi.view`
  absolute
  start-0
  top-0
  rounded-window
  corner-continuous
  bg-surface-1
  motion-resize

  ${{
    focus: {
      active: "shadow-window",
      inactive: "shadow-window-inactive",
    },
  }}
`;

const Clip = tiwi.view`
  absolute
  inset-0
  overflow-hidden
  rounded-window
  corner-continuous
`;

// The title bar goes on beside an old picture that is narrower than the window, with its line: the
// compositor would repeat the picture's last column there.
const BarBeside = tiwi.view`
  absolute
  inset-x-0
  top-0
  h-[38px]
  border-b
  border-line-0
  bg-surface-2
`;

// The window's edge, over the picture that is cut.
const Edge = tiwi.view`
  absolute
  inset-0
  rounded-window
  corner-continuous
  ring-[0.5px]
  ring-window-rim
`;

const Handle = tiwi.view`
  absolute
  top-0
`;

const Cover = tiwi.view`
  absolute
  inset-0
`;

//
// Component.
//

export const HalvesWindow: FC<HalvesWindowProps> = props => {
  const { window, gap, screen, delay, hasWait, isActive, spring, fade, onFocus, onTarget } = props;
  const [place, setPlace] = useState<Place>({ x: window.at[0], y: window.at[1], side: window.side });
  const [held, setHeld] = useState<Held | undefined>(undefined);
  const [anchor, setAnchor] = useState<readonly [number, number] | undefined>(undefined);
  // Where the drag left the box, for one commit before it goes to its place on the spring.
  const [from, setFrom] = useState<Rect | undefined>(undefined);
  const next = useRef<Place | undefined>(undefined);
  const handle = useRef<HostNode | null>(null);
  const press = useRef<Held | undefined>(undefined);
  const placedAtDown = useRef<readonly [number, number]>([0, 0]);
  const aimed = useRef<Side | undefined>(undefined);
  const near = useRef<Side | undefined>(undefined);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);

  useEffect(() => {
    if (!from) {
      return;
    }
    const timer = setTimeout(() => {
      setFrom(undefined);
      if (next.current) {
        setPlace(next.current);
        next.current = undefined;
      }
    }, 0);
    return () => clearTimeout(timer);
  }, [from]);

  const rect: Rect = from ?? window.midway ?? (place.side ? halfRect(place.side, gap, screen) : [place.x, place.y, window.size[0], window.size[1]]);
  const [x, y, w, h] = rect;
  const share = held?.share ?? 0;
  const { title } = window;
  const testID = `halves-${window.id}`;
  // Drawn again only when something of it changes: a drag renders this wrapper at every move.
  const shownDelay = window.midway ? NEVER_MS : delay;
  const picture = useMemo(
    () => (
      <HalvesPicture kind={window.kind} title={title} width={w} height={h} delay={shownDelay} start={window.midway ? window.size : [w, h]}
        isActive={isActive} fade={fade} testID={testID} />
    ),
    [window, title, w, h, shownDelay, isActive, fade, testID],
  );

  const aim = (side: Side | undefined) => {
    aimed.current = side;
    onTarget(side);
  };
  const point = (side: Side | undefined) => {
    if (side === near.current) {
      return;
    }
    near.current = side;
    clearTimeout(timer.current);
    aim(undefined);
    if (side && hasWait) {
      timer.current = setTimeout(() => aim(side), WAIT_MS);
    } else if (side) {
      aim(side);
    }
  };

  // The press, told by the title bar's part: where the pointer is along the window.
  const onTrack = (e: TrackEvent) => {
    if (e.phase !== "down") {
      return;
    }
    onFocus(window.id);
    const along = HANDLE_START + e.x;
    const grab: Held = { share: along / w, pointerX: x + along, placed: placedAtDown.current, anchor: [x + along, y], start: place };
    press.current = grab;
    // The same picture, hung from the pointer: nothing moves.
    instantly(() => {
      setHeld(grab);
      setAnchor(grab.anchor);
    });
  };

  const onDrag = (e: DragEvent) => {
    if (e.phase === "down") {
      placedAtDown.current = e.placed;
      return;
    }
    const grab = press.current;
    if (!grab) {
      return;
    }
    const travel: [number, number] = [e.placed[0] - grab.placed[0], e.placed[1] - grab.placed[1]];
    if (e.phase === "move") {
      const isStillDocked = place.side !== undefined && Math.hypot(...travel) < UNDOCK_AFTER;
      if (isStillDocked) {
        return;
      }
      const width = window.size[0];
      const left = grab.anchor[0] + travel[0] - grab.share * width;
      const top = Math.max(0, grab.anchor[1] + travel[1]);
      // Past the screen is at its edge too.
      point(sideAt(grab.pointerX + travel[0], screen));
      setPlace({ x: left, y: top, side: undefined });
      setAnchor([heldAt(left, width, screen) + grab.share * width, top]);
      return;
    }
    // The release, or Escape.
    const side = aimed.current;
    point(undefined);
    press.current = undefined;
    const docked = place.side ? halfRect(place.side, gap, screen) : undefined;
    const drawn: Rect = docked ?? [(anchor?.[0] ?? x) - grab.share * w, anchor?.[1] ?? y, w, h];
    next.current = e.isCanceled
      ? grab.start
      : side
      ? { x: grab.start.x, y: grab.start.y, side }
      : place.side
      ? place
      : { x: drawn[0], y: drawn[1], side: undefined };
    instantly(() => {
      setHeld(undefined);
      setAnchor(undefined);
      setFrom(drawn);
    });
  };

  return (
    <Anchor place={held && anchor ? anchor : [0, 0]} handle={handle} onDrag={onDrag}>
      <Box role="none" testID={`${testID}-box`} $focus={isActive ? "active" : "inactive"} spring={spring} style={{ w, h, off: held ? [-share * w, 0] : [x, y] }}>
        <Clip role="none">
          <BarBeside role="none" />
          {picture}
        </Clip>
        <Edge role="none" inert />
        {isActive ? null : <Cover role="button" aria-label={t`Bring ${title} Forward`} focusable={false} testID={`${testID}-cover`} onPress={() => onFocus(window.id)} />}
        <Handle ref={handle} role="none" testID={`${testID}-handle`} onTrack={onTrack} style={{ start: HANDLE_START, w: Math.max(0, w - HANDLE_START), h: BAR_H }} />
      </Box>
    </Anchor>
  );
};
