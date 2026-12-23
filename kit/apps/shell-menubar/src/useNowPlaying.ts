// What is playing, for the middle of the bar (T555, step 3): the controller of the now-playing item
// and its panel, from the system's value of the player shown (@rouge-kit/system, `player.current`;
// one player, the one the helper shows: no chooser).
//
// - Playing or paused, with a title or at least the player's name: something to show. Stopped, no
//   player, not known or no service: nothing.
// - The title, or the player's name where there is none; the artist where there is one.
// - The buttons and the media keys (the feed's `play`, `next`, `previous`; keys = system) press
//   the player shown, naming it, so that a press lands on the player it was made on or on none. A
//   press the player says it cannot do is not sent. Play is pause while it plays. What is shown is
//   what the player then reports: a press that waits, is refused, is unavailable (a player that
//   does not answer in 2 s) or is superseded (another player is shown by then) shows nothing.
// - The track's length and position come with T610; until then they are not known, and the panel's
//   lower row says the player's name.
import { useEffect, useMemo, useRef } from "react";
import { controller } from "@rouge-kit/react";
import { player, useSystemValue, useSystemWrite, type MediaPlayer, type MediaPlayerAction } from "@rouge-kit/system";
import { watchSystemKeys } from "./shellFeed.ts";
import type { NowPlaying, NowPlayingPosition } from "./nowPlaying.ts";

//
// Types.
//

export interface NowPlayingController {
  /** What plays, or undefined with nothing to show. */
  readonly nowPlaying: NowPlaying | undefined;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
  readonly onPrevious: () => void;
}

/** The player's value with the track's length and position, as T610 gives them. */
type WithPosition = MediaPlayer & { readonly length?: number; readonly position?: NowPlayingPosition };

//
// Functions.
//

/** What the bar shows of the player, or undefined with nothing to show. */
const nowPlayingOf = (p: WithPosition): NowPlaying | undefined => {
  const title = p.title ?? p.name;
  if (title === undefined || (p.state !== "playing" && p.state !== "paused")) {
    return undefined;
  }
  return {
    title,
    artist: p.title === undefined ? undefined : p.artist,
    source: p.name,
    isPlaying: p.state === "playing",
    canPlay: p.canPlay,
    canPause: p.canPause,
    canGoNext: p.canGoNext,
    canGoPrevious: p.canGoPrevious,
    length: p.length,
    position: p.position,
  };
};

//
// Controller.
//

export const useNowPlaying = controller(function useNowPlaying(): NowPlayingController {
  const value = useSystemValue(player.current);
  const write = useSystemWrite(player.current);
  const shown = value.kind === "value" && value.value.isPresent ? (value.value as WithPosition) : undefined;
  const nowPlaying = useMemo(() => (shown === undefined ? undefined : nowPlayingOf(shown)), [shown]);
  // What a key acts on: the player and the write, as of the last render.
  const latest = useRef({ shown, nowPlaying, set: write.set });
  latest.current = { shown, nowPlaying, set: write.set };

  const press = (action: MediaPlayerAction | "playPause") => {
    const { shown: p, nowPlaying: n, set } = latest.current;
    if (p?.player === undefined || n === undefined) {
      return;
    }
    const a = action === "playPause" ? (n.isPlaying ? "pause" : "play") : action;
    const can = { play: n.canPlay, pause: n.canPause, next: n.canGoNext, previous: n.canGoPrevious }[a];
    if (can) {
      set({ action: a, player: p.player });
    }
  };

  useEffect(
    () =>
      watchSystemKeys(key => {
        if (key === "play") {
          press("playPause");
        } else if (key === "next" || key === "previous") {
          press(key);
        }
      }),
    [],
  );

  return {
    nowPlaying,
    onPlayPause: () => press("playPause"),
    onNext: () => press("next"),
    onPrevious: () => press("previous"),
  };
});
