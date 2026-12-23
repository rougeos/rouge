// The middle of the bar (T555): the overlay of a system change, as settled with the owner in the
// Desktop prototype (T194; its BarCenter, BarOverlay and NowPlayingGrowth). A black pill with the
// bar's smoother ends grows out of the bar from half its size in the bar's middle (black on black,
// so its start is not seen) to its place 8 pt under the bar, on the now-playing spring the owner
// settled (overlay.ts), its content (OverlayContent) inside it, clipped by it, scaled with it and
// fading in with a blur once it has started to grow. It goes back the other way, its content
// fading first. Another change while it is out changes its content in place, with the library's
// CrossFade; the pill keeps its shape, so there are never two. When and what is its controller's
// (useBarCenter).
//
// What plays is in the bar's middle too (NowPlayingItem, step 3), over the pill: it stays while the
// pill shows, and its panel and the pill are never out together; a change while the panel is out
// shows in the panel's lower row, in place of the position (useBarCenter, the rules).
//
// It draws in the part of the bar's surface under the bar, which windows are not kept out of. The
// pill takes no press (the surface takes the pointer by regions: the bar, the now-playing item,
// and its panel while it is out), never the focus, and nothing in it changes on hover. Reduced
// motion is a known limit (README).
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { native } from "@rouge-kit/react";
import { CrossFade } from "@rouge-kit/components";
import { NowPlayingItem } from "./nowPlayingItem.tsx";
import { NowPlayingPosition } from "./nowPlayingPosition.tsx";
import { NowPlayingSource } from "./nowPlayingSource.tsx";
import { OverlayContent } from "./overlayContent.tsx";
import { BAR_HEIGHT } from "./topBar.tsx";
import { useBarCenter } from "./useBarCenter.ts";
import { useNowPlaying } from "./useNowPlaying.ts";
import { NOW_PLAYING_FOOTER_H, NOW_PLAYING_PANEL } from "./nowPlaying.ts";
import { OVERLAY_BLUR, OVERLAY_GROW, OVERLAY_PILL, OVERLAY_START_MS, overlayContentKey } from "./overlay.ts";

//
// Types.
//

/** Where the pill is: just added at its start, grown (or growing), going back, or gone. */
type Stage = "start" | "out" | "back" | "gone";

//
// Constants.
//

/** Where the pill rests, and where it grows from: half its size in the middle of the bar. In the
 *  points of the pill's column, as wide as the pill and centered on the screen, on a whole point
 *  (a screen of an odd width in points would put it on a half point, and blur its edges). */
const TO = { x: 0, y: BAR_HEIGHT + OVERLAY_PILL.gap, w: OVERLAY_PILL.w, h: OVERLAY_PILL.h };
const FROM = { x: OVERLAY_PILL.w / 4, y: (BAR_HEIGHT - OVERLAY_PILL.h / 2) / 2, w: OVERLAY_PILL.w / 2, h: OVERLAY_PILL.h / 2 };

/** The spring every move of the pill and its content runs on. */
const SPRING: [number, number] = [OVERLAY_GROW.duration / 1000, OVERLAY_GROW.bounce];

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

// The pill's box and its content's: each moves on the spring (its `spring` prop).
const Mover = tiwi.view``;

const Shape = tiwi.view`
  flex
  items-center
  justify-center
  w-full
  h-full
  overflow-hidden
  bg-black
  rounded-full
  corner-continuous
  corner-smoothing-bar-pill
`;

// The content's fade, with its blur: 0.2 s both ways (OVERLAY_GROW).
const Fade = tiwi.view`
  flex
  items-center
  justify-center
  transition
  ease-out
  duration-200
`;

//
// Component.
//

export const BarCenter: FC = () => {
  const { nowPlaying, onPlayPause, onNext, onPrevious } = useNowPlaying();
  const [isPanelWanted, setPanelWanted] = useState(false);
  const { change, isOverlayShown, isPanelBlocked, panelChange } = useBarCenter(nowPlaying !== undefined, isPanelWanted);
  const [stage, setStage] = useState<Stage>(isOverlayShown ? "out" : "gone");
  const [isContentShown, setContentShown] = useState(isOverlayShown);
  const [width, setWidth] = useState<number | undefined>(undefined);
  const layer = useRef<any>(null);
  const stageRef = useRef(stage);
  stageRef.current = stage;
  // What played last, for the panel's lower row while the panel goes back after it.
  const played = useRef(nowPlaying);
  if (nowPlaying !== undefined) {
    played.current = nowPlaying;
  }
  const last = played.current;
  const left = width === undefined ? undefined : Math.round((width - TO.w) / 2);

  // The layer's width (the screen's), for the pill's whole point and the item's place: read once
  // the layer is drawn, again as the pill comes out.
  const measure = () => {
    const r = layer.current ? native.rect(layer.current) : null;
    if (r && r[2] > 0) {
      setWidth(r[2]);
      return true;
    }
    return false;
  };

  useEffect(() => {
    if (!measure()) {
      const again = setInterval(() => measure() && clearInterval(again), 50);
      return () => clearInterval(again);
    }
    return undefined;
  }, [isOverlayShown]);

  useEffect(() => {
    if (isOverlayShown) {
      // The content comes in once the pill has started to grow.
      const content = setTimeout(() => setContentShown(true), OVERLAY_GROW.contentInAt);
      if (stageRef.current !== "gone") {
        setStage("out");
        return () => clearTimeout(content);
      }
      // Drawn once at its start, then grown, so that it grows from there.
      setStage("start");
      const grow = setTimeout(() => setStage("out"), OVERLAY_START_MS);
      return () => {
        clearTimeout(grow);
        clearTimeout(content);
      };
    }
    setContentShown(false);
    if (stageRef.current === "gone") {
      return undefined;
    }
    setStage("back");
    // A spring settles a little after its time; the pill is black on the bar's black by then.
    const gone = setTimeout(() => setStage("gone"), OVERLAY_GROW.duration * 1.5);
    return () => clearTimeout(gone);
  }, [isOverlayShown]);

  const isDrawn = stage !== "gone" && change !== undefined;
  const p = stage === "out" ? 1 : 0;
  const mix = (a: number, b: number) => a + (b - a) * p;
  const shown = isContentShown ? 1 : 0;

  // The panel's lower row: a change while the panel is out, or the position, or the player's name
  // where the position is not known.
  const hasPosition = last?.length !== undefined && last.position !== undefined;
  const footerKey = panelChange ? overlayContentKey(panelChange) : hasPosition ? "position" : "source";
  const footer =
    last === undefined ? null : (
      <CrossFade contentKey={footerKey} resize="instant" testID="bar-now-playing-footer">
        {panelChange ? (
          <OverlayContent change={panelChange} place="panel" width={NOW_PLAYING_PANEL.w} height={NOW_PLAYING_FOOTER_H} testID="bar-now-playing-change" />
        ) : hasPosition ? (
          <NowPlayingPosition nowPlaying={last} />
        ) : (
          <NowPlayingSource source={last.source} />
        )}
      </CrossFade>
    );

  return (
    <Layer role="none" ref={layer} measure>
      {isDrawn ? (
        <Column role="none" style={left === undefined ? { w: TO.w } : { abs: [left, 0], w: TO.w }}>
          <Mover role="none" spring={SPRING} style={{ abs: [mix(FROM.x, TO.x), mix(FROM.y, TO.y)], w: mix(FROM.w, TO.w), h: mix(FROM.h, TO.h) }}>
            <Shape role="none" testID="bar-overlay">
              <Mover role="none" spring={SPRING} style={{ w: TO.w, h: TO.h, scale: mix(FROM.w / TO.w, 1) }}>
                <Fade role="none" style={{ opacity: shown, blur: OVERLAY_BLUR * (1 - shown) }}>
                  <CrossFade contentKey={overlayContentKey(change)} testID="bar-overlay-content">
                    <OverlayContent change={change} place="pill" width={TO.w} height={TO.h} testID="bar-overlay-change" />
                  </CrossFade>
                </Fade>
              </Mover>
            </Shape>
          </Mover>
        </Column>
      ) : null}
      {width === undefined ? null : (
        <NowPlayingItem
          nowPlaying={nowPlaying}
          width={width}
          isPanelBlocked={isPanelBlocked}
          footer={footer}
          testID="bar-now-playing"
          onPanelWanted={setPanelWanted}
          onPrevious={onPrevious}
          onPlayPause={onPlayPause}
          onNext={onNext}
        />
      )}
    </Layer>
  );
};
