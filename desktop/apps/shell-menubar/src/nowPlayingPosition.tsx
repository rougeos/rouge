// The position in the now-playing panel (T555, step 3; the prototype's NowPlayingPosition, T313):
// the time played, a line of how far the track is, and the time left, under the panel's head. It is
// the library's PlaybackBar (T2902) over what plays, on the panel's dark ground: a press on the line
// asks the player for that place (the owner, 2026-12-23: "Why can't I click the progress bar to
// adavance the song?").
//
// The keyboard does not get to it: the bar never takes the keyboard, and the panel is no menu that a
// key opens (README).
import type { FC } from "react";
import { t } from "@rouge-kit/intl";
import { PlaybackBar } from "@rouge-kit/components";
import { NOW_PLAYING_PANEL, type NowPlaying } from "./nowPlaying.ts";

//
// Props.
//

interface NowPlayingPositionProps {
  /** What plays, with its length and position known. */
  readonly nowPlaying: NowPlaying;
  readonly testID: string;
  /** Go to this place in the track, in seconds. */
  readonly onSeek: (seconds: number) => void;
  /** The line is held by the pointer, or let go. */
  readonly onHoldChange: (isHeld: boolean) => void;
}

//
// Component.
//

export const NowPlayingPosition: FC<NowPlayingPositionProps> = props => {
  const { nowPlaying, testID, onSeek, onHoldChange } = props;

  return (
    <PlaybackBar
      label={t`Position`}
      itemKey={nowPlaying.track}
      position={nowPlaying.position ?? 0}
      length={nowPlaying.length}
      canSeek={nowPlaying.canSeek}
      times="left"
      isOnDarkGround
      isFocusable={false}
      className="px-4"
      style={{ w: NOW_PLAYING_PANEL.w }}
      testID={testID}
      onSeek={onSeek}
      onHoldChange={onHoldChange}
    />
  );
};
