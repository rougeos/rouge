// A window that goes back and forward by a sideways swipe, in the two looks an app can have
// (docs/proposals/back-swipe.md, "What it looks like"; T973):
// - `arrow` (A): an arrow comes in at the edge, the page stays still and changes at the lift. It is in
//   one of two shapes: a round button, or a tab that grows out of the edge;
// - `follow` (B): the page follows the fingers over the page behind it, which is darker the more of
//   it is covered. The page on top stays as it is, with the corners of the window's card, so that they
//   show only while it moves.
import { useEffect, useRef, useState, type FC } from "react";
import { instantly, tapOnSwipeArm, type HostNode } from "@rouge-kit/react";
import { t } from "@rouge-kit/intl";
import { chevronLeft, chevronRight } from "@rouge-kit/icons";
import { IconButton, JoinedButtons, Toolbar, ToolbarSpace, ToolbarTitle, WindowContent, WindowFrame } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { PLACES } from "./places.ts";
import { SwipeArrow } from "./swipeArrow.tsx";
import { SwipePage } from "./swipePage.tsx";
import { SwipeTab } from "./swipeTab.tsx";
import { useSwipe, type Swipe, type SwipeResult, type SwipeValues, type SwipeWay } from "./useSwipe.ts";

//
// Types.
//

export type SwipeLook = "arrow" | "follow";

/** The shape that holds look A's arrow. */
export type ArrowShape = "round" | "tab";

/** The places gone through, as indexes in PLACES, and which one is shown. */
interface History {
  readonly stack: readonly number[];
  readonly at: number;
}

//
// Constants.
//

/** The window's card: the window's width less the frame's 8 at each side. */
const EDGE = 8;

/** Look B: how far the page behind is from its place when it is covered, as a part of the width. */
const UNDER = 0.3;

/** Look B: how long the pages take to rest (motion-move, at rest at 1.5 times its 0.4 s). */
const RESTS_MS = 650;

//
// Props.
//

interface BackSwipeWindowProps {
  readonly look: SwipeLook;
  readonly values: SwipeValues;
  readonly arrowShape: ArrowShape;
  /** Look A: the arrow's own size, in points. */
  readonly arrowSize: number;
  /** Look A: how far the tab comes out, in points. */
  readonly tabWidth: number;
  readonly width: number;
  readonly height: number;
  /** A still picture of a swipe under way: the window takes no other. */
  readonly held?: Swipe;
  readonly testID: string;
  readonly onResult?: (result: SwipeResult) => void;
}

//
// Style.
//

const Area = tiwi.view`
  relative
  w-full
  h-full
  overflow-hidden
  bg-fill-2
`;

const Layer = tiwi.view`
  absolute
  inset-0

  ${{
    look: {
      arrow: "",
      follow: `
        rounded-window-card
        corner-continuous
        overflow-hidden
        motion-move
        shadow-menu
        ring-[0.5px]
        ring-line-1
      `,
    },
  }}
`;

// Look B: the shade over the page behind, at its strongest when that page is all covered. Black in both
// appearances, so that it only ever darkens; more of it in dark, where the page itself is black already.
const Shade = tiwi.view`
  absolute
  inset-0
  bg-black/20
  dark:bg-black/60
  motion-move
`;

//
// Component.
//

export const BackSwipeWindow: FC<BackSwipeWindowProps> = props => {
  const { look, values, arrowShape, arrowSize, tabWidth, width, height, held, testID, onResult } = props;
  // Opened in the middle of the places, so that both ways have somewhere to go.
  const [history, setHistory] = useState<History>({ stack: PLACES.map((_, i) => i), at: 2 });
  // Look B: the other page of the swipe that just ended, drawn until both are at rest.
  const [other, setOther] = useState<{ readonly at: number }>();
  const { stack, at } = history;

  const end = (way: SwipeWay, hasCounted: boolean) => {
    setOther({ at: hasCounted ? at : at + way });
    if (hasCounted) {
      setHistory({ stack, at: at + way });
    }
  };
  // Where the swipes are heard: the tap is for its window.
  const area = useRef<HostNode>(null);
  const tap = () => area.current && tapOnSwipeArm(area.current);
  const { swipe: followed, result, onSwipe } = useSwipe(values, end, look === "arrow" ? tap : undefined);
  const swipe = held ?? followed;

  useEffect(() => {
    if (result) {
      onResult?.(result);
    }
  }, [result, onResult]);

  useEffect(() => {
    if (!other) {
      return undefined;
    }
    const timer = setTimeout(() => instantly(() => setOther(undefined)), RESTS_MS);
    return () => clearTimeout(timer);
  }, [other]);

  const step = (way: SwipeWay) => {
    setOther(undefined);
    setHistory({ stack, at: at + way });
  };
  const open = () => {
    setOther(undefined);
    setHistory({ stack: [...stack.slice(0, at + 1), (stack[at]! + 1) % PLACES.length], at: at + 1 });
  };

  const canGoBack = at > 0;
  const canGoForward = at < stack.length - 1;
  const inner = width - 2 * EDGE;

  // Look B: the place in the history the pages are drawn at, between two while the fingers move.
  const drawnAt = at + swipe.way * Math.min(1, swipe.travel / inner);
  const isShown = (i: number) => i === at || (look === "follow" && (i === other?.at || (swipe.travel > 0 && i === at + swipe.way)));
  const offsetOf = (i: number) => (look === "follow" ? (i - drawnAt) * inner * (i > drawnAt ? 1 : UNDER) : 0);
  // How much of a page is covered by the one over it: 0 for the page on top.
  const coveredOf = (i: number) => Math.min(1, Math.max(0, drawnAt - i));

  return (
    <WindowFrame
      title={PLACES[stack[at]!]!.name}
      layout="unified"
      width={width}
      height={height}
      testID={testID}
      toolbar={(
        <Toolbar>
          <JoinedButtons label={t`Navigation`}>
            <IconButton icon={chevronLeft} label={t`Back`} isDisabled={!canGoBack} onPress={() => step(-1)} testID={`${testID}-back`} />
            <IconButton icon={chevronRight} label={t`Forward`} isDisabled={!canGoForward} onPress={() => step(1)} testID={`${testID}-forward`} />
          </JoinedButtons>
          <ToolbarTitle title={PLACES[stack[at]!]!.name} testID={`${testID}-title`} />
          <ToolbarSpace />
        </Toolbar>
      )}
    >
      <WindowContent isAlone>
        <Area
          ref={area}
          role="none"
          swipe={canGoBack && canGoForward ? "both" : canGoBack ? "back" : canGoForward ? "forward" : undefined}
          onSwipe={held ? undefined : onSwipe}
          testID={`${testID}-area`}
        >
          {stack.map((place, i) => (isShown(i) ? (
            <Layer key={`${i}-${place}`} role="none" $look={look} style={{ off: [offsetOf(i), 0] }}>
              <SwipePage place={PLACES[place]!} testID={`${testID}-page-${i}`} onOpen={open} />
              {look === "follow" ? <Shade role="none" style={{ opacity: coveredOf(i) }} testID={`${testID}-shade-${i}`} /> : undefined}
            </Layer>
          ) : undefined))}
          {look === "arrow" ? [-1 as const, 1 as const].map(way => (arrowShape === "tab"
            ? <SwipeTab key={`tab-${way}`} way={way} swipe={swipe} distance={values.distance} width={tabWidth} size={arrowSize} testID={`${testID}-tab-${way < 0 ? "back" : "forward"}`} />
            : <SwipeArrow key={`round-${way}`} way={way} swipe={swipe} distance={values.distance} size={arrowSize} />
          )) : undefined}
        </Area>
      </WindowContent>
    </WindowFrame>
  );
};
