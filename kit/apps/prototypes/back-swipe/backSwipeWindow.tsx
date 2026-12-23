// A window that goes back and forward by a sideways swipe, in the three looks of the design
// (docs/proposals/back-swipe.md, "What it looks like"; T973):
// - `arrow` (A): an arrow comes in at the edge, the page stays still and changes at the lift;
// - `follow` (B): the page follows the fingers, the page before it underneath; the bright one of the
//   two is the one that lifting would show;
// - `give` (C): the page moves a little, the arrow in the gap.
import { useEffect, useState, type FC } from "react";
import { instantly } from "@rouge-kit/react";
import { t } from "@rouge-kit/intl";
import { chevronLeft, chevronRight } from "@rouge-kit/icons";
import { IconButton, JoinedButtons, Toolbar, ToolbarSpace, ToolbarTitle, WindowContent, WindowFrame } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { PLACES } from "./places.ts";
import { SwipeArrow } from "./swipeArrow.tsx";
import { SwipePage } from "./swipePage.tsx";
import { useSwipe, type Swipe, type SwipeResult, type SwipeValues, type SwipeWay } from "./useSwipe.ts";

//
// Types.
//

export type SwipeLook = "arrow" | "follow" | "give";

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

/** Look B: how far the page underneath is from its place, as a part of the width. */
const UNDER = 0.3;

/** Look B: how long the pages take to rest (motion-move, at rest at 1.5 times its 0.4 s). */
const RESTS_MS = 650;

/** Look C: how far the page gives. */
const GIVES = 40;
/** The same past the line, ever slower. */
const GIVES_ON = 10;

//
// Props.
//

interface BackSwipeWindowProps {
  readonly look: SwipeLook;
  readonly values: SwipeValues;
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
        motion-move
        shadow-menu
        ring-[0.5px]
        ring-line-1
      `,
      give: "motion-follow",
    },
  }}
`;

// Look B: over the page that lifting would not show. A little gray in light; in dark, where gray over
// black would light it up, the page's own black over its content, at half strength.
const Veil = tiwi.view`
  absolute
  inset-0
  bg-fill-2
  dark:bg-window-content/50
  opacity-0
  motion-follow

  ${{
    shown: "opacity-100",
  }}
`;

//
// Component.
//

export const BackSwipeWindow: FC<BackSwipeWindowProps> = props => {
  const { look, values, width, height, held, testID, onResult } = props;
  // Opened in the middle of the places, so that both ways have somewhere to go.
  const [history, setHistory] = useState<History>({ stack: PLACES.map((_, i) => i), at: 2 });
  // Look B: the page that a swipe just left, drawn until it has gone.
  const [left, setLeft] = useState<number>();
  const { stack, at } = history;

  const go = (way: SwipeWay) => {
    setLeft(at);
    setHistory({ stack, at: at + way });
  };
  const { swipe: followed, result, onSwipe } = useSwipe(values, go);
  const swipe = held ?? followed;

  useEffect(() => {
    if (result) {
      onResult?.(result);
    }
  }, [result, onResult]);

  useEffect(() => {
    if (left === undefined) {
      return undefined;
    }
    const timer = setTimeout(() => instantly(() => setLeft(undefined)), RESTS_MS);
    return () => clearTimeout(timer);
  }, [left]);

  const step = (way: SwipeWay) => {
    setLeft(undefined);
    setHistory({ stack, at: at + way });
  };
  const open = () => {
    setLeft(undefined);
    setHistory({ stack: [...stack.slice(0, at + 1), (stack[at]! + 1) % PLACES.length], at: at + 1 });
  };

  const canGoBack = at > 0;
  const canGoForward = at < stack.length - 1;
  const inner = width - 2 * EDGE;
  const share = Math.min(1, swipe.travel / values.distance);
  const give = GIVES * share + GIVES_ON * (1 - Math.exp(-Math.max(0, swipe.travel - values.distance) / 80));

  // Look B: the place in the history the pages are drawn at, between two while the fingers move.
  const drawnAt = at + swipe.way * Math.min(1, swipe.travel / inner);
  const landsOn = swipe.isArmed ? at + swipe.way : at;
  const isShown = (i: number) => i === at || (look === "follow" && (i === left || (swipe.travel > 0 && i === at + swipe.way)));
  const offsetOf = (i: number) => {
    if (look === "follow") {
      return i > drawnAt ? (i - drawnAt) * inner : (i - drawnAt) * inner * UNDER;
    }
    return look === "give" && swipe.travel > 0 ? -swipe.way * give : 0;
  };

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
          role="none"
          swipe={canGoBack && canGoForward ? "both" : canGoBack ? "back" : canGoForward ? "forward" : undefined}
          onSwipe={held ? undefined : onSwipe}
          testID={`${testID}-area`}
        >
          {look === "give" ? [-1 as const, 1 as const].map(way => (
            <SwipeArrow key={way} way={way} kind="bare" swipe={swipe} distance={values.distance} gap={swipe.travel > 0 && swipe.way === way ? give : GIVES} />
          )) : undefined}
          {stack.map((place, i) => (isShown(i) ? (
            <Layer key={`${i}-${place}`} role="none" $look={look} style={{ off: [offsetOf(i), 0] }}>
              <SwipePage place={PLACES[place]!} testID={`${testID}-page-${i}`} onOpen={open} />
              {look === "follow" ? <Veil role="none" $shown={i !== landsOn} /> : undefined}
            </Layer>
          ) : undefined))}
          {look === "arrow" ? [-1 as const, 1 as const].map(way => (
            <SwipeArrow key={way} way={way} kind="disc" swipe={swipe} distance={values.distance} gap={0} />
          )) : undefined}
        </Area>
      </WindowContent>
    </WindowFrame>
  );
};
