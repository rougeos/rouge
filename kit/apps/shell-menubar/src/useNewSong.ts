// When a new song's title shows under a camera housing (T555; the prototype's NowPlayingNotch, T313;
// the owner, 2026-12-21: "when the song changes it expands for just a little bit under the notch so
// that we can see the title"): for 3 s after what plays has changed, not when something starts to play
// after nothing did. While a system change's overlay holds the space under the bar it waits, and shows
// its 3 s once the overlay has gone. With the panel out the title is seen there: nothing shows after.
//
// The component's own state, not the app's: no controller.
import { useEffect, useRef, useState } from "react";
import { NOW_PLAYING_NEW_SONG, type NowPlaying } from "./nowPlaying.ts";

//
// Hook.
//

export const useNewSong = (nowPlaying: NowPlaying | undefined, isBlocked: boolean, isPanelOut: boolean) => {
  const song = nowPlaying && `${nowPlaying.title}\n${nowPlaying.artist ?? ""}`;
  const last = useRef(song);
  const [due, setDue] = useState<string | undefined>(undefined);

  useEffect(() => {
    const isAnother = last.current !== undefined && song !== undefined && last.current !== song;
    last.current = song;
    if (isAnother && !isPanelOut) {
      setDue(song);
    }
  }, [song]);

  useEffect(() => {
    if (due === undefined || isBlocked) {
      return undefined;
    }
    if (isPanelOut) {
      setDue(undefined);
      return undefined;
    }
    const over = setTimeout(() => setDue(undefined), NOW_PLAYING_NEW_SONG.stayMs);
    return () => clearTimeout(over);
  }, [due, isBlocked, isPanelOut]);

  return due !== undefined && due === song && !isBlocked && !isPanelOut;
};
