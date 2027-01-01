// The middle of the bar (T555): the overlay of a system change, as settled with the owner in the
// Desktop prototype (T194; its BarCenter). A black pill with the bar's smoother ends (OverlayPill) grows
// out of the bar from half its size in the bar's middle (black on black, so its start is not seen) to
// its place 8 pt under the bar. When and what is its controller's (useBarCenter).
//
// What plays is in the bar's middle too (NowPlayingItem, step 3), over the pill: it stays while the
// pill shows, and its panel and the pill are never out together; a change while the panel is out
// takes the panel's place, in the panel's own shape (NowPlayingExpanded; useCenterRules, the rules).
//
// It draws in the part of the bar's surface under the bar, which windows are not kept out of. The
// pill takes no press (the surface takes the pointer by regions: the bar, the now-playing item,
// and its panel's place while it is out), never the focus, and nothing in it changes on hover. Reduced
// motion is a known limit (README).
import { useEffect, useMemo, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { native } from "@rouge-kit/react";
import { CrossFade } from "@rouge-kit/components";
import type { BarShape } from "./barShape.ts";
import { NowPlayingItem } from "./nowPlayingItem.tsx";
import { NowPlayingPosition } from "./nowPlayingPosition.tsx";
import { NowPlayingSource } from "./nowPlayingSource.tsx";
import { OverlayContent } from "./overlayContent.tsx";
import { OverlayPill } from "./overlayPill.tsx";
import { useBarCenter } from "./useBarCenter.ts";
import { useNowPlaying } from "./useNowPlaying.ts";
import { OVERLAY_PILL, overlayBoxes, overlayContentKey } from "./overlay.ts";
import { NowPlayingOpeningsContext } from "./nowPlaying.ts";

//
// Props.
//

interface BarCenterProps {
  readonly shape: BarShape;
}

//
// Style.
//

// Across the top of the surface, the pill's column in its middle: centered by the layout until the
// layer's width is read, then placed on the whole point nearest to that.
const Layer = tiwi.view`
  flex
  flex-col
  absolute
  top-0
  inset-x-0
  items-center
`;

const Column = tiwi.view`
  relative
`;

//
// Component.
//

export const BarCenter: FC<BarCenterProps> = props => {
  const { shape } = props;
  const { nowPlaying, onPlayPause, onNext, onPrevious, onSeek } = useNowPlaying();
  const [isPanelWanted, setPanelWanted] = useState(false);
  const [isPanelHeld, setPanelHeld] = useState(false);
  const { change, isOverlayShown, isPanelBlocked, replacement } = useBarCenter(nowPlaying !== undefined, isPanelWanted);
  const [left, setLeft] = useState<number | undefined>(undefined);
  const layer = useRef<any>(null);
  // How often the panel has opened the player's app.
  const [openedCount, setOpenedCount] = useState(0);
  const openings = useMemo(() => ({ count: openedCount, onOpened: () => setOpenedCount(n => n + 1) }), [openedCount]);
  // What played last, for the panel's lower row while the panel goes back after it.
  const played = useRef(nowPlaying);
  if (nowPlaying !== undefined) {
    played.current = nowPlaying;
  }
  const last = played.current;

  // The pill's whole point, from the layer's width (the screen's): read as the pill comes out,
  // and again once the layer is drawn if it was not yet (a pill shown from the start).
  const place = () => {
    const r = layer.current ? native.rect(layer.current) : null;
    if (r && r[2] > 0) {
      setLeft(Math.round((r[2] - OVERLAY_PILL.w) / 2));
      return true;
    }
    return false;
  };

  useEffect(() => {
    if (isOverlayShown && !place()) {
      const again = setTimeout(place, 50);
      return () => clearTimeout(again);
    }
    return undefined;
  }, [isOverlayShown]);

  // Where the pill rests, and where it grows from: half its size in the middle of the bar. In the
  // points of the pill's column, as wide as the pill and centered on the screen, on a whole point (a
  // screen of an odd width in points would put it on a half point, and blur its edges).
  const { rest: to, start: from } = overlayBoxes(OVERLAY_PILL.w, shape.height);

  // The panel's lower row: the position, or the player's name where the position is not known.
  const hasPosition = last?.length !== undefined && last.position !== undefined;
  const footer =
    last === undefined ? null : (
      <CrossFade contentKey={hasPosition ? "position" : "source"} resize="instant" testID="bar-now-playing-footer">
        {hasPosition ? (
          <NowPlayingPosition nowPlaying={last} testID="bar-now-playing-position" onSeek={onSeek} onHoldChange={setPanelHeld} />
        ) : (
          <NowPlayingSource source={last.source} />
        )}
      </CrossFade>
    );

  return (
    <Layer role="none" ref={layer} measure>
      <Column role="none" style={left === undefined ? { w: to.w } : { abs: [left, 0], w: to.w }}>
        <OverlayPill change={change} isShown={isOverlayShown} from={from} to={to} testID="bar-overlay" />
      </Column>
      <NowPlayingOpeningsContext.Provider value={openings}>
        <NowPlayingItem
          shape={shape}
          nowPlaying={nowPlaying}
          isPanelBlocked={isPanelBlocked}
          isPanelHeld={isPanelHeld}
          overlay={
            replacement && (
              <CrossFade contentKey={overlayContentKey(replacement)} testID="bar-now-playing-overlay-content">
                <OverlayContent change={replacement} testID="bar-now-playing-overlay-change" />
              </CrossFade>
            )
          }
          footer={footer}
          testID="bar-now-playing"
          onPanelWanted={setPanelWanted}
          onPrevious={onPrevious}
          onPlayPause={onPlayPause}
          onNext={onNext}
        />
      </NowPlayingOpeningsContext.Provider>
    </Layer>
  );
};
