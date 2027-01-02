// The cover navigation (T973's look B, tried in Settings beside the arrow; T372, owner, 2027-01-02:
// "Side by side, let's also try the cover navigation. If it doesn't look good, we'll keep the side
// pill navigation."): the page follows the fingers over the page behind it, which is darker the more of
// it is covered. The page on top stays as it is, with the corners of the window's card and a window's
// thin line at its edge, both only while it moves.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

export interface CoverLayer {
  /** Stays with a page through a swipe, so that it is drawn as it was left. */
  readonly id: number;
  /** Its place in the history: the higher one is on top. */
  readonly index: number;
  readonly page: ReactNode;
}

//
// Constants.
//

/** How far the page behind is from its place when it is covered, as a part of the width. */
const UNDER = 0.3;

//
// Props.
//

interface CoverPagesProps {
  readonly layers: readonly CoverLayer[];
  /** The place in the history the pages are drawn at: between two while the fingers move. */
  readonly drawnAt: number;
  /** The card's width, in points. */
  readonly width: number;
  readonly isMoving: boolean;
  readonly testID: string;
}

//
// Style.
//

const Area = tiwi.view`
  relative
  flex
  flex-col
  grow
  min-h-0
  w-full
  overflow-hidden
  rounded-window-card
  corner-continuous
`;

const Layer = tiwi.view`
  absolute
  inset-0
  flex
  flex-col
  bg-window-content
  motion-move

  ${{
    moving: `
      rounded-window-card
      corner-continuous
      overflow-hidden
      shadow-menu
      ring-[0.5px]
      ring-window-rim
    `,
  }}
`;

// Black in both appearances, so that it only ever darkens; more of it in dark, where the page itself
// is black already.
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

export const CoverPages: FC<CoverPagesProps> = props => {
  const { layers, drawnAt, width, isMoving, testID } = props;

  return (
    <Area role="none" testID={testID}>
      {[...layers].sort((a, b) => a.index - b.index).map(({ id, index, page }) => (
        <Layer key={id} role="none" $moving={isMoving} style={{ off: [(index - drawnAt) * width * (index > drawnAt ? 1 : UNDER), 0] }}>
          {page}
          <Shade role="none" style={{ opacity: Math.min(1, Math.max(0, drawnAt - index)) }} />
        </Layer>
      ))}
    </Area>
  );
};
