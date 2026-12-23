// What the now-playing panel holds (T555, step 3; the prototype's NowPlayingPanel, T313, T194),
// tight (the owner, 2026-12-21: "tighten the UI. Too much white space. Also, use filled icons"):
// one row with the artwork, the title over the artist, and previous, play or pause, next;
// under it its caller's lower row (the position, the player's name, or a system change in their
// place). White on the black of the shape that holds it (NowPlayingExpanded), with no background of
// its own; its size is fixed, since the shape that comes out of the bar is drawn at that size.
//
// The buttons are the library's round icon buttons, bare (the owner, 2026-12-23: "let's use
// standard controls for the buttons. IconButtons should have a rounded mode and a disabled
// state."), in the dark appearance's inks, as the panel is black in both. One the player says it
// cannot use now is disabled, not hidden.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Column, IconButton, Row } from "@rouge-kit/components";
import { pause, play, skipBack, skipForward } from "@rouge-kit/icons";
import { NowPlayingArtwork } from "./nowPlayingArtwork.tsx";
import { NowPlayingTitle } from "./nowPlayingTitle.tsx";
import { NOW_PLAYING_PANEL, nowPlayingCover, type NowPlaying } from "./nowPlaying.ts";

//
// Constants.
//

// What is in its corners sits on the corner's circles (22 pt; the owner, 2026-12-21: "The margins
// in the pill need to be reworked a little so that the elements appear to be more in the center of
// the corner radius circles"): the artwork's corner turns around the same middle as the panel's
// (14 pt in, as its own corner is 8 pt), and next is centered on its corner's circle across (10 pt
// from the side).
const ART = 40;
const ART_IN = 14;
const SIDE_IN = 10;
/** The three buttons' width (regular, large, regular), with their gaps. */
const BUTTONS_W = 24 + 28 + 24 + 2 * 6;

//
// Props.
//

interface NowPlayingPanelProps {
  readonly nowPlaying: NowPlaying;
  /** The row under the head. */
  readonly footer: ReactNode;
  readonly testID: string;
  readonly onPrevious: () => void;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
  pt-3.5
  pb-4
`;

const Head = tiwi(Row)`
  items-center
  gap-2.5
  ps-3.5
  pe-2.5
`;

const Words = tiwi(Column)`
  flex-1
  min-w-0
`;

const Buttons = tiwi(Row)`
  items-center
  gap-1.5
`;

//
// Component.
//

export const NowPlayingPanel: FC<NowPlayingPanelProps> = props => {
  const { nowPlaying, footer, testID, onPrevious, onPlayPause, onNext } = props;
  const { title, artist, isPlaying, canPlay, canPause, canGoNext, canGoPrevious } = nowPlaying;

  return (
    <Layout role="group" aria-label={t`Now Playing`} testID={testID} style={{ w: NOW_PLAYING_PANEL.w, h: NOW_PLAYING_PANEL.h }}>
      <Head role="none">
        <NowPlayingArtwork song={nowPlaying.song} cover={nowPlayingCover(nowPlaying)} picture={nowPlaying.picture} size={ART} />
        <Words role="none">
          <NowPlayingTitle
            title={title}
            artist={artist}
            lines="two"
            maxWidth={NOW_PLAYING_PANEL.w - ART_IN - SIDE_IN - ART - BUTTONS_W - 2 * 10}
            isDim={false}
            testID={`${testID}-text`}
          />
        </Words>
        <Buttons role="none" appearance="dark">
          <IconButton
            label={t`Previous`}
            icon={skipBack}
            isIconFilled
            size="regular"
            isRound
            isBare
            isDisabled={!canGoPrevious}
            testID={`${testID}-previous`}
            onPress={onPrevious}
          />
          <IconButton
            label={isPlaying ? t`Pause` : t`Play`}
            icon={isPlaying ? pause : play}
            isIconFilled
            size="large"
            isRound
            isBare
            isDisabled={isPlaying ? !canPause : !canPlay}
            testID={`${testID}-play`}
            onPress={onPlayPause}
          />
          <IconButton
            label={t`Next`}
            icon={skipForward}
            isIconFilled
            size="regular"
            isRound
            isBare
            isDisabled={!canGoNext}
            testID={`${testID}-next`}
            onPress={onNext}
          />
        </Buttons>
      </Head>
      {footer}
    </Layout>
  );
};
