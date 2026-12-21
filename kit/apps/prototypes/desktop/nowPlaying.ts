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
  /** Its tempo, in beats a minute: the made-up spectrum follows it (nowPlayingSpectrum). */
  readonly bpm: number;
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
  { id: "salt", title: "Salt and Cedar", artist: "The Long Field", album: "Low Tide Hours", app: "Music", length: 223, bpm: 104, colors: ["#d9774a", "#6b2f4f"] },
  { id: "tidewater", title: "Tidewater", artist: "The Long Field", album: "Low Tide Hours", app: "Music", length: 241, bpm: 96, colors: ["#d9774a", "#6b2f4f"] },
  { id: "ferry", title: "Night Ferry", artist: "Mira Okon", album: "Harbor Lights", app: "Music", length: 254, bpm: 82, colors: ["#3a6fb0", "#1d2a4a"] },
  { id: "orchard", title: "Orchard in March", artist: "Juno Hale", album: "Small Weathers", app: "Music", length: 198, bpm: 120, colors: ["#8fb35a", "#2f5a4b"] },
];

/** A title too long for the bar, to see where it stops. */
export const NOW_PLAYING_LONG: NowPlayingTrack = {
  id: "long",
  title: "An Unreasonably Long Song About Trains, Rivers and the Towns Between Them (Live at the Harbor Hall)",
  artist: "Ensemble Nord and the Quiet Orchestra",
  album: "Live at the Harbor Hall",
  app: "Music",
  length: 612,
  bpm: 90,
  colors: ["#c7a64a", "#4a3a6b"],
};

/** m:ss, and -m:ss for what is left. */
export const nowPlayingTime = (seconds: number, isLeft?: boolean) => {
  const s = Math.max(0, Math.round(seconds));
  return `${isLeft ? "-" : ""}${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
};

/** A number from 0 to 1 that looks random but is the same for the same inputs. */
const hash = (n: number) => {
  const s = Math.sin(n * 12.9898) * 43758.5453;
  return s - Math.floor(s);
};

/** How many bands the spectrum has: thirds of an octave from about 40 Hz to 16 kHz. */
export const NOW_PLAYING_BANDS = 26;

/**
 * The spectrum of what plays at `t` seconds into `track`: the energy in each of
 * NOW_PLAYING_BANDS bands by frequency, bass to treble, each 0 to 1 (a level in decibels, from the
 * floor to full). It is the shape of the data the system will give the shell (the owner,
 * 2026-12-21: "It's not just output level. We need a breakdown by frequency so that we can
 * properly animate that"): computed on the system's side from what it plays, 60 to 120 times a
 * second, only these numbers reaching the shell. Here it is made up from the track's tempo, as a
 * song is: a kick on each beat in the lowest bands that falls off fast, a bass line that moves
 * with the bar, a snare on the off-beat across the middle, voices and pads swelling over four
 * bars in the upper middle, hats on the half-beat at the top, and a little grain everywhere. The
 * same moment always gives the same spectrum, so a picture is steady.
 */
export const nowPlayingSpectrum = (track: NowPlayingTrack, t: number): number[] => {
  const beat = (t * track.bpm) / 60;
  const at = (p: number) => p - Math.floor(p);
  const kick = Math.exp(-8 * at(beat));
  const isBackbeat = Math.floor(beat) % 2 === 1;
  const snare = Math.exp(-10 * at(beat + 0.5)) * (isBackbeat ? 1 : 0.35);
  const hats = Math.exp(-16 * at(beat * 2));
  const phrase = 0.5 + 0.5 * Math.sin((beat / 16) * Math.PI * 2);
  // The bass line: a note per beat, from a short pattern, in bands 3 to 7.
  const note = 3 + Math.floor(hash(Math.floor(beat) % 8 + track.bpm) * 5);
  const bump = (i: number, c: number, w: number) => Math.exp(-((i - c) ** 2) / (2 * w * w));
  return Array.from({ length: NOW_PLAYING_BANDS }, (_, i) => {
    const grain = hash(Math.floor(t * 60) * 1.7 + i * 3.1 + track.length);
    const e =
      0.95 * kick * bump(i, 1.5, 1.6) +
      0.7 * (0.6 + 0.4 * Math.exp(-3 * at(beat))) * bump(i, note, 1.1) +
      0.6 * snare * bump(i, 12, 4) +
      0.45 * (0.4 + 0.6 * phrase) * bump(i, 15, 3) * (0.8 + 0.2 * grain) +
      0.4 * (0.3 + 0.7 * hats) * bump(i, 22, 2.5) * (0.6 + 0.4 * grain) +
      0.05 + 0.04 * grain;
    // Treble carries less energy than bass in music: a gentle tilt down.
    return Math.min(1, Math.max(0, e * (1 - 0.012 * i)));
  });
};

/** How many times a second the shell reads the spectrum, by default, and the choices to try (the
 *  owner: "It doesn't have to be display rate, we can animate in between points. But enough that
 *  it reads accurate on cursory glance"). A proposal: the lowest that still reads in time is the
 *  owner's to find. */
export const NOW_PLAYING_RATE = 20;
export const NOW_PLAYING_RATES = [10, 15, 20, 30] as const;
