// What the now-playing panel holds (T555, step 3; the prototype's NowPlayingPanel, T313, T194),
// tight (the owner, 2026-12-21: "tighten the UI. Too much white space. Also, use filled icons"):
// one row with the artwork's place, the title over the artist, and previous, play or pause, next;
// under it its caller's lower row (the position, the player's name, or a system change in their
// place). White on the black of the shape that holds it (NowPlayingExpanded), with no background of
// its own; its size is fixed, since the shape that comes out of the bar is drawn at that size.
//
// A button the player says it cannot use now takes no press and is drawn in the quieter ink, and
// is named as unavailable (disabled) to assistive technology, not hidden. A look the owner has not
// seen: judged in the design round.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Column, Icon, Pressable, Row } from "@rouge-kit/components";
import { pause, play, skipBack, skipForward } from "@rouge-kit/icons";
import { NowPlayingArtwork } from "./nowPlayingArtwork.tsx";
import { NowPlayingTitle } from "./nowPlayingTitle.tsx";
import { NOW_PLAYING_PANEL, type NowPlaying } from "./nowPlaying.ts";

//
// Constants.
//

// What is in its corners sits on the corner's circles (22 pt; the owner, 2026-12-21: "The margins
// in the pill need to be reworked a little so that the elements appear to be more in the center of
// the corner radius circles"): the artwork's corner turns around the same middle as the panel's
// (14 pt in, as its own corner is 8 pt), and next is centered on its corner's circle across (8 pt
// from the side).
const ART = 40;
const ART_IN = 14;
const SIDE_IN = 8;
/** The three buttons' width, with their gaps. */
const BUTTONS_W = 28 + 32 + 28 + 2 * 2;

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
  pe-2
`;

const Words = tiwi(Column)`
  flex-1
  min-w-0
`;

const Buttons = tiwi(Row)`
  items-center
  gap-0.5
`;

const Control = tiwi(Pressable)`
  flex
  items-center
  justify-center
  rounded-full
  text-white
  active:bg-white/15
  disabled:text-white/35

  ${{
    size: {
      small: `
        w-7
        h-7
      `,
      large: `
        w-8
        h-8
      `,
    },
  }}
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
        <NowPlayingArtwork size={ART} />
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
        <Buttons role="none">
          <Control $size="small" label={t`Previous`} isDisabled={!canGoPrevious} testID={`${testID}-previous`} onPress={onPrevious}>
            <Icon icon={skipBack} isFilled size={14} />
          </Control>
          <Control
            $size="large"
            label={isPlaying ? t`Pause` : t`Play`}
            isDisabled={isPlaying ? !canPause : !canPlay}
            testID={`${testID}-play`}
            onPress={onPlayPause}
          >
            <Icon icon={isPlaying ? pause : play} isFilled size={18} />
          </Control>
          <Control $size="small" label={t`Next`} isDisabled={!canGoNext} testID={`${testID}-next`} onPress={onNext}>
            <Icon icon={skipForward} isFilled size={14} />
          </Control>
        </Buttons>
      </Head>
      {footer}
    </Layout>
  );
};
