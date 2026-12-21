// What is playing, in the middle of the black bar (T313): three candidates (nowPlaying.ts), each
// with the panel a press opens. Drawn over the desktop, its place worked out from the screen's
// width; the bar's own items stay where they are, the menus at the start and the status and the
// clock at the end. Nothing changes on hover. What moves: the indicator comes and goes with a
// blur fade, a new track's artwork and title come in with a blur fade over the old ones, and the
// tab's size moves on a spring with no bounce (0.5 s).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Icon, Pressable } from "@rouge-kit/components";
import { pause } from "@rouge-kit/icons";
import { BarFillet, BAR_FILLET } from "./barFillet.tsx";
import { NowPlayingArtwork } from "./nowPlayingArtwork.tsx";
import { NowPlayingLevel } from "./nowPlayingLevel.tsx";
import { NOW_PLAYING_PANEL_W, NowPlayingPanel } from "./nowPlayingPanel.tsx";
import { NowPlayingTitle } from "./nowPlayingTitle.tsx";
import type { NowPlayingCandidate, NowPlayingState, NowPlayingTrack } from "./nowPlaying.ts";
import { strings } from "./strings.ts";

//
// Constants.
//

const S = strings.nowPlaying;

/** The bar's height (the desktop's, T133). */
const BAR = 28;

/** The widest the indicator is in the bar: the bar item and the line's title. */
const ITEM_MAX = 380;

/** The tab's sizes: playing, paused, and open (holding the panel), in points. */
const TAB_PLAYING = { w: 320, h: 40 };
const TAB_PAUSED = { w: 112, h: 36 };
const PANEL_H = 182;

/** The line along the bar's lower edge: its width, and its thickness. */
const LINE_W = 240;
const LINE_H = 2;

/** The apart panel's distance under the bar, as the overlay's pill. */
const APART = 8;

//
// Props.
//

interface NowPlayingIndicatorProps {
  readonly candidate: NowPlayingCandidate;
  readonly state: NowPlayingState;
  readonly track: NowPlayingTrack;
  /** How far into the track, in seconds. */
  readonly elapsed: number;
  readonly isOpen: boolean;
  readonly screenWidth: number;
  /** The level moves; off for a picture. */
  readonly isAnimated: boolean;
  /** How many times a second the level reads the spectrum. */
  readonly rate: number;
  /** A picture of a track change at a share of it (NowPlayingTitle). */
  readonly change?: { readonly from: NowPlayingTrack; readonly at: number };
  readonly testID: string;
  readonly onToggle: () => void;
  readonly onPrevious: () => void;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
}

//
// Style.
//

const Layer = tiwi.view`
  absolute
  top-0
  start-0
`;

// The middle of the bar, where the item is centered.
const Middle = tiwi.view`
  absolute
  flex
  flex-row
  items-center
  justify-center
`;

const Item = tiwi(Pressable)`
  flex
  flex-row
  items-center
  gap-2
  h-[22px]
  px-2
  rounded-md
  corner-continuous
  active:bg-white/12
  open:bg-white/12
  enter-fade
  exit-fade
  blur-fade
  duration-300
  ease-out
`;

const Tab = tiwi.view`
  absolute
  overflow-hidden
  bg-black
  rounded-b-[16px]
  corner-continuous
  transition
  spring-smooth
`;

// The tab's pressable part: all of it while closed, the part in the bar while open (a press there
// closes the panel).
const TabPress = tiwi(Pressable)`
  absolute
  active:bg-white/8
`;

const TabRow = tiwi.view`
  absolute
  flex
  flex-row
  items-center
  gap-2.5
  enter-fade
  exit-fade
  blur-fade
  duration-200
  ease-out
`;

const PauseGlyph = tiwi.view`
  text-white/55
`;

const TabPanel = tiwi.view`
  absolute
`;

const LineTrack = tiwi.view`
  absolute
  rounded-full
  bg-white/15
  enter-fade
  exit-fade
  duration-300
  ease-out
`;

const LinePlayed = tiwi.view`
  absolute
  rounded-full
  transition
  duration-500
  ease-out
`;

const PanelPlace = tiwi.view`
  absolute
`;

//
// Component.
//

export const NowPlayingIndicator: FC<NowPlayingIndicatorProps> = props => {
  const { candidate, state, track, elapsed, isOpen, screenWidth, isAnimated, rate, change, testID, onToggle, onPrevious, onPlayPause, onNext } = props;
  const isPlaying = state === "playing";
  const isShown = state !== "none";
  const mid = screenWidth / 2;
  const share = Math.min(1, elapsed / track.length);
  const label = isPlaying ? S.playing(track.title, track.artist) : S.paused(track.title, track.artist);
  const panel = (shape: "joined" | "apart") => (
    <NowPlayingPanel track={track} isPlaying={isPlaying} elapsed={elapsed} shape={shape} testID={`${testID}-panel`} onPrevious={onPrevious} onPlayPause={onPlayPause} onNext={onNext} />
  );
  const fillets = (w: number) => (
    <>
      <BarFillet side="start" x={mid - w / 2 - BAR_FILLET} y={BAR} />
      <BarFillet side="end" x={mid + w / 2} y={BAR} />
    </>
  );

  if (candidate === "tab") {
    const size = !isShown ? { w: TAB_PAUSED.w, h: BAR } : isOpen ? { w: NOW_PLAYING_PANEL_W, h: BAR + PANEL_H } : isPlaying ? TAB_PLAYING : TAB_PAUSED;
    const rowH = 26;
    return (
      <Layer role="none" testID={testID}>
        {isShown ? fillets(size.w) : null}
        <Tab role="none" testID={`${testID}-tab`} style={{ abs: [mid - size.w / 2, 0], w: size.w, h: size.h }}>
          {isShown ? (
            <TabPress label={label} popup="dialog" isOpen={isOpen} testID={`${testID}-press`} style={{ abs: [0, 0], w: size.w, h: isOpen ? BAR : size.h }} onPress={onToggle}>
              {!isOpen ? (
                <TabRow key={isPlaying ? "playing" : "paused"} role="none" style={{ abs: [10, (size.h - rowH) / 2], h: rowH }}>
                  <NowPlayingArtwork track={track} size={24} flip={change} />
                  {isPlaying ? (
                    <>
                      <NowPlayingTitle track={track} lines="one" maxWidth={size.w - 10 - 24 - 10 - 10 - 10 - 12} change={change} />
                      <NowPlayingLevel track={track} isPlaying isAnimated={isAnimated} bands={3} height={12} rate={rate} />
                    </>
                  ) : (
                    <PauseGlyph role="none"><Icon icon={pause} size={14} stroke={2} /></PauseGlyph>
                  )}
                </TabRow>
              ) : null}
              {!isOpen && isPlaying ? (
                <LineTrack role="none" style={{ abs: [16, size.h - 4], w: size.w - 32, h: LINE_H }}>
                  <LinePlayed role="none" style={{ abs: [0, 0], w: (size.w - 32) * share, h: LINE_H, fill: "#ffffffb3" }} />
                </LineTrack>
              ) : null}
            </TabPress>
          ) : null}
          {isOpen && isShown ? <TabPanel role="none" style={{ abs: [0, BAR] }}>{panel("joined")}</TabPanel> : null}
        </Tab>
      </Layer>
    );
  }

  if (candidate === "line") {
    return (
      <Layer role="none" testID={testID}>
        <Middle role="none" style={{ abs: [mid - ITEM_MAX / 2, 0], w: ITEM_MAX, h: BAR }}>
          {isShown ? (
            <Item label={label} popup="dialog" isOpen={isOpen} testID={`${testID}-item`} onPress={onToggle}>
              <NowPlayingTitle track={track} lines="one" maxWidth={ITEM_MAX - 16} isDim={!isPlaying} change={change} />
            </Item>
          ) : null}
        </Middle>
        {isShown ? (
          <LineTrack role="none" style={{ abs: [mid - LINE_W / 2, BAR - LINE_H], w: LINE_W, h: LINE_H }}>
            <LinePlayed role="none" style={{ abs: [0, 0], w: LINE_W * share, h: LINE_H, fill: isPlaying ? track.colors[0] : "#ffffff59" }} />
          </LineTrack>
        ) : null}
        {isOpen && isShown ? <PanelPlace role="none" style={{ abs: [mid - NOW_PLAYING_PANEL_W / 2, BAR + APART] }}>{panel("apart")}</PanelPlace> : null}
      </Layer>
    );
  }

  return (
    <Layer role="none" testID={testID}>
      <Middle role="none" style={{ abs: [mid - ITEM_MAX / 2, 0], w: ITEM_MAX, h: BAR }}>
        {isShown ? (
          <Item label={label} popup="dialog" isOpen={isOpen} testID={`${testID}-item`} onPress={onToggle}>
            <NowPlayingArtwork track={track} size={16} flip={change} />
            <NowPlayingTitle track={track} lines="one" maxWidth={ITEM_MAX - 16 - 16 - 8 - 8 - 10} isDim={!isPlaying} change={change} />
            <NowPlayingLevel track={track} isPlaying={isPlaying} isAnimated={isAnimated} bands={3} height={12} rate={rate} />
          </Item>
        ) : null}
      </Middle>
      {isOpen && isShown ? (
        <>
          {fillets(NOW_PLAYING_PANEL_W)}
          <PanelPlace role="none" style={{ abs: [mid - NOW_PLAYING_PANEL_W / 2, BAR] }}>{panel("joined")}</PanelPlace>
        </>
      ) : null}
    </Layer>
  );
};
