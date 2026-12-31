// One window of the docking round (T2905), moved by its title bar. At rest the box is placed by its
// offset, on Resize. While held, the library's Draggable places the point of the top edge that the
// pointer holds, on the drawing thread, so the window follows with no lag; the box hangs from that
// point by a share of its width, so it stays under the pointer at the same share while its size
// changes. The window stops at the screen's sides and under the menu bar by the Draggable's own
// limits: a limit applied by the app would be drawn a frame late, which is a jitter. A move renders
// this wrapper only: the picture inside is drawn again when its size changes (halvesPicture.tsx).
import { useEffect, useMemo, useRef, useState, type FC } from "react";
import { instantly, within, type DragEvent, type HostNode, type TrackEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { Draggable, WINDOW_LIGHT_STEP } from "@rouge-kit/components";
import { halfRect, sideAt, WAIT_MS, type Gap, type Rect, type Screen, type Side } from "./halves-geometry.ts";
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
  // Where the last move put the box, for the release, which may come before the move is drawn.
  const moved = useRef<readonly [number, number] | undefined>(undefined);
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

  // The title bar's part tells the press, and the pointer's own travel, which no limit holds back.
  const onTrack = (e: TrackEvent) => {
    if (e.phase === "down") {
      onFocus(window.id);
      const along = HANDLE_START + e.x;
      const grab: Held = { share: along / w, pointerX: x + along, placed: placedAtDown.current, anchor: [x + along, y], start: place };
      press.current = grab;
      moved.current = undefined;
      // The same picture, hung from the pointer: nothing moves.
      instantly(() => {
        setHeld(grab);
        setAnchor(grab.anchor);
      });
      return;
    }
    const grab = press.current;
    if (!grab) {
      return;
    }
    // At the screen's edge, or past it.
    const atEdge = sideAt(grab.pointerX + e.dx, screen);
    if (e.phase === "move") {
      point(atEdge);
      return;
    }
    // The release, or Escape.
    const side = aimed.current;
    point(undefined);
    press.current = undefined;
    const to = moved.current;
    const drawn: Rect = to ? [to[0], to[1], window.size[0], window.size[1]] : rect;
    next.current = e.canceled
      ? grab.start
      : side
      ? { x: grab.start.x, y: grab.start.y, side }
      : to
      ? { x: to[0], y: to[1], side: undefined }
      : grab.start;
    instantly(() => {
      setHeld(undefined);
      setAnchor(undefined);
      setFrom(drawn);
    });
  };

  const onDrag = (e: DragEvent) => {
    if (e.phase === "down") {
      placedAtDown.current = e.placed;
      return;
    }
    const grab = press.current;
    if (!grab || e.phase !== "move") {
      return;
    }
    const travel: [number, number] = [e.placed[0] - grab.placed[0], e.placed[1] - grab.placed[1]];
    if (!travel[0] && !travel[1] && !moved.current) {
      return;
    }
    const left = grab.anchor[0] + travel[0] - grab.share * window.size[0];
    const top = grab.anchor[1] + travel[1];
    moved.current = [left, top];
    setPlace({ x: left, y: top, side: undefined });
    setAnchor([left + grab.share * window.size[0], top]);
  };

  // Where the held point may go, as travel from the press: the window stays between the screen's
  // sides and under the menu bar, at the width it has once it moves.
  const lowest = held ? held.share * window.size[0] - held.anchor[0] : 0;
  const limits = held ? [within({ x: [lowest, lowest + screen.w - window.size[0]], y: [-held.anchor[1], undefined] })] : undefined;

  return (
    <Anchor place={held && anchor ? anchor : [0, 0]} handle={handle} constraints={limits} onDrag={onDrag}>
      <Box role="none" testID={`${testID}-box`} $focus={isActive ? "active" : "inactive"} spring={spring} style={{ w, h, off: held ? [-share * w, 0] : [x, y] }}>
        <Clip role="none">
          <BarBeside role="none" />
          {picture}
        </Clip>
        <Edge role="none" inert />
        {isActive ? null : <Cover role="button" aria-label={t`Bring ${title} Forward`} focusable={false} testID={`${testID}-cover`} onPress={() => onFocus(window.id)} />}
        <Handle ref={handle} role="none" testID={`${testID}-handle`} onTrack={onTrack} style={{ abs: [HANDLE_START, 0], w: Math.max(0, w - HANDLE_START), h: BAR_H }} />
      </Box>
    </Anchor>
  );
};
