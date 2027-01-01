// What is playing, for the middle of the bar (T555, step 3): the controller of the now-playing item
// and its panel, from the system's value of the player shown (@rouge-kit/system, `player.current`;
// one player, the one the helper shows: no chooser).
//
// - Playing or paused, with a title or at least the name of the player's app (useAppName, from the
//   `appId` the system finds; T825): something to show. Stopped, no player, not known or no
//   service: nothing.
// - The title, or the app's name where there is none; the artist where there is one.
// - The buttons and the media keys (the feed's `play`, `next`, `previous`; keys = system) press
//   the player shown, naming it, so that a press lands on the player it was made on or on none. A
//   press the player says it cannot do is not sent. Play is pause while it plays. What is shown is
//   what the player then reports: a press that waits, is refused, is unavailable (a player that
//   does not answer in 2 s) or is superseded (another player is shown by then) shows nothing.
// - A place in the track is asked of the player shown, naming it and its song, where it says it
//   can go to one (`canSeek`; T837). A song that has gone since is not moved.
// - The song's own picture is the system's too (`player.artwork`; T677), watched only while there
//   is something to show, and taken only where it names the player and the song shown: it comes
//   after the song. An album's songs each send the same one, which is then the same object here, so
//   that the artwork sees no change. One picture is held for that.
// - The track's length and position are the system's (T610); where either is not known (a stream,
//   a player that does not say), the panel's lower row says the app's name.
import { useEffect, useMemo, useRef } from "react";
import { controller } from "@rouge-kit/react";
import {
  player,
  useSystemValue,
  useSystemWrite,
  type MediaArtworkPixels,
  type MediaPlayer,
  type MediaPlayerAction,
} from "@rouge-kit/system";
import { watchSystemKeys } from "@rouge-kit/shell-feed";
import type { NowPlaying } from "./nowPlaying.ts";
import { isSamePicture } from "./nowPlayingPicture.ts";
import { useAppName } from "./useAppName.ts";

//
// Types.
//

export interface NowPlayingController {
  /** What plays, or undefined with nothing to show. */
  readonly nowPlaying: NowPlaying | undefined;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
  readonly onPrevious: () => void;
  /** Go to this place in the track, in seconds. */
  readonly onSeek: (seconds: number) => void;
}

//
// Functions.
//

/** What the bar shows of the player, or undefined with nothing to show. */
const nowPlayingOf = (p: MediaPlayer, app: string | undefined): Omit<NowPlaying, "picture"> | undefined => {
  const title = p.title ?? app;
  if (title === undefined || (p.state !== "playing" && p.state !== "paused")) {
    return undefined;
  }
  return {
    player: p.player,
    title,
    artist: p.title === undefined ? undefined : p.artist,
    source: app,
    appId: p.appId,
    isPlaying: p.state === "playing",
    canPlay: p.canPlay,
    canPause: p.canPause,
    canGoNext: p.canGoNext,
    canGoPrevious: p.canGoPrevious,
    canSeek: p.canSeek,
    track: p.track,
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
  const shown = value.kind === "value" && value.value.isPresent ? value.value : undefined;
  const { name: app } = useAppName(shown?.appId);
  const song = useMemo(() => (shown === undefined ? undefined : nowPlayingOf(shown, app)), [shown, app]);
  // Watched only while something is shown.
  const artwork = useSystemValue(song === undefined ? undefined : player.artwork);
  const art = artwork.kind === "value" ? artwork.value : undefined;
  const pixels = art !== undefined && art.player === song?.player && art.track === song?.track ? art.pixels : undefined;
  const lastPicture = useRef<MediaArtworkPixels | undefined>(undefined);
  const picture = useMemo(() => {
    if (pixels !== undefined && (lastPicture.current === undefined || !isSamePicture(lastPicture.current, pixels))) {
      lastPicture.current = pixels;
    }
    return pixels === undefined ? undefined : lastPicture.current;
  }, [pixels]);
  const nowPlaying = useMemo(() => song && { ...song, picture }, [song, picture]);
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
    onSeek: seconds => {
      const { shown: p, set } = latest.current;
      if (p?.player !== undefined && p.track !== undefined && p.canSeek) {
        set({ action: "seek", player: p.player, track: p.track, seconds });
      }
    },
  };
});
