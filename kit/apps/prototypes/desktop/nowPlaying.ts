// The now-playing indicator's data (T313): what is playing, made up (no brand's names or artwork:
// the artwork is two plain colors), and the three candidates put to the owner.

//
// Types.
//

export interface NowPlayingTrack {
  readonly id: string;
  readonly title: string;
  readonly artist: string;
  readonly album: string;
  /** The app playing it. */
  readonly app: string;
  /** Its length, in seconds. */
  readonly length: number;
  /** The artwork: two plain colors, a gradient from the first to the second. */
  readonly colors: readonly [string, string];
}

/** What the indicator shows: a track playing, paused, or nothing. */
export type NowPlayingState = "playing" | "paused" | "none";

/**
 * The candidates (T313):
 * - `bar`: an item in the bar itself, as a menu title is: the artwork, the title and a live level.
 *   Pressed, a panel drops from the bar, joined to it.
 * - `tab`: a black tab that grows down from the middle of the bar, joined to it, with a line of
 *   progress along its lower edge; it widens and grows into the panel when pressed, narrows when
 *   paused and goes back into the bar when nothing plays.
 * - `line`: the quietest: the title alone in the bar and the progress as a thin line along the
 *   bar's lower edge; pressed, a black pill drops under the bar, apart from it, as the overlay's.
 */
export type NowPlayingCandidate = "bar" | "tab" | "line";

//
// Constants.
//

export const NOW_PLAYING_TRACKS: readonly NowPlayingTrack[] = [
  { id: "salt", title: "Salt and Cedar", artist: "The Long Field", album: "Low Tide Hours", app: "Music", length: 223, colors: ["#d9774a", "#6b2f4f"] },
  { id: "ferry", title: "Night Ferry", artist: "Mira Okon", album: "Harbor Lights", app: "Music", length: 254, colors: ["#3a6fb0", "#1d2a4a"] },
  { id: "orchard", title: "Orchard in March", artist: "Juno Hale", album: "Small Weathers", app: "Music", length: 198, colors: ["#8fb35a", "#2f5a4b"] },
];

/** A title too long for the bar, to see where it stops. */
export const NOW_PLAYING_LONG: NowPlayingTrack = {
  id: "long",
  title: "An Unreasonably Long Song About Trains, Rivers and the Towns Between Them (Live at the Harbor Hall)",
  artist: "Ensemble Nord and the Quiet Orchestra",
  album: "Live at the Harbor Hall",
  app: "Music",
  length: 612,
  colors: ["#c7a64a", "#4a3a6b"],
};

/** m:ss, and -m:ss for what is left. */
export const nowPlayingTime = (seconds: number, isLeft?: boolean) => {
  const s = Math.max(0, Math.round(seconds));
  return `${isLeft ? "-" : ""}${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
};
