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
  // The time left starts with a minus sign, not a hyphen: with figures of one width the hyphen
  // stood apart from the digits.
  return `${isLeft ? "\u2212" : ""}${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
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

/** One way's fades, in milliseconds: the one leaving fades out over `out` from the start, the one
 *  coming in fades in over `in` from `inAt`. Each is 100, 120, 140, 180 or 200 long. */
export interface NowPlayingFades {
  readonly out: number;
  readonly in: number;
  readonly inAt: number;
}

/** How the panel grows out of the item and back, and how the item and the panel's content fade
 *  into each other on the way. Proposals, with the choices to try. */
export interface NowPlayingGrow {
  /** Its time, in milliseconds: an eased curve's exact time, or a spring's. */
  readonly duration: number;
  /** An ease in and out of this strength, a spring, or the reference app's curve. */
  readonly curve: (typeof NOW_PLAYING_GROW_CURVES)[number] | "spring" | "reference";
  /** A spring's bounce, 0 for none (unused by the others). */
  readonly bounce: number;
  /** Going out: the item leaves, the panel's content comes in. */
  readonly opening: NowPlayingFades;
  /** Going back: the panel's content leaves, the item comes in. */
  readonly closing: NowPlayingFades;
  /** Whether the fades blur too. */
  readonly hasBlur: boolean;
}

/** The two motions the entries offer (a switch, its first the default). */
export const NOW_PLAYING_MOTIONS = ["current", "reference"] as const;
export type NowPlayingMotion = (typeof NOW_PLAYING_MOTIONS)[number];

/** The reference app's motion for its own pill, as the coordinator read it for the owner (2026-12-21:
 *  "can we try the [reference app's] timings/curves (or spring equivalent)"): the shape both ways
 *  in 300 ms on cubic-bezier(0.22, 0.61, 0.36, 1), which our style resolver draws as its spring
 *  equivalent (0.3 s, no bounce); opening, the item fades out over 100 ms and the panel's content
 *  in over 180 ms from 100 ms; closing, the content out over 120 ms and the item in over 140 ms
 *  from 100 ms; plain fades, a blur only if the owner switches it on. */
export const nowPlayingReferenceGrow = (hasBlur: boolean): NowPlayingGrow => ({
  duration: 300,
  curve: "reference",
  bounce: 0,
  opening: { out: 100, in: 180, inAt: 100 },
  closing: { out: 120, in: 140, inAt: 100 },
  hasBlur,
});

/** In the bar: a spring, as the island's motion is (the owner, 2026-12-21, after the eased curve:
 *  "the curves are still not good. Look up the dynamic island curves online (and timing)"). Apple
 *  publishes no values for the island; its springs are given, as ours are, by a time and a bounce,
 *  and these are our guesses at it. The item and the content cross-fade half over each other (the
 *  owner: "a little more of a crossfade, but with not full cross timing. Maybe like 50% overlap").
 *  Its time is 0.3 s since the owner tried it ("Transition feels good now (0.3s timing)"). */
export const NOW_PLAYING_SPRING_DURATIONS = [300, 400, 500] as const;
export const NOW_PLAYING_SPRING_BOUNCES = [0, 0.15, 0.3] as const;
export const NOW_PLAYING_OVERLAPS = [0, 0.25, 0.5, 0.75] as const;
export const NOW_PLAYING_GROW: NowPlayingGrow = {
  duration: 300,
  curve: "spring",
  bounce: 0.15,
  opening: { out: 200, in: 200, inAt: 100 },
  closing: { out: 200, in: 200, inAt: 100 },
  hasBlur: true,
};

/** Around the notch, kept as the owner saw it (2026-12-21: "Notch version is pretty good for
 *  now"): eased in and out strongly, a fade to black between the two. The shape moves in 0.15 s
 *  (nowPlayingMover.tsx); the fades are timed within the 0.3 s below. */
export const NOW_PLAYING_GROW_CURVES = ["medium", "strong", "strongest"] as const;
export const NOW_PLAYING_NOTCH_GROW: NowPlayingGrow = {
  duration: 300,
  curve: "strong",
  bounce: 0,
  opening: { out: 100, in: 100, inAt: 150 },
  closing: { out: 100, in: 100, inAt: 150 },
  hasBlur: true,
};
