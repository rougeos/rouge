// The sources an app may read, one typed value each (D228, kit/system/README.md). A source names
// the helper's family that serves it and turns the helper's JSON into its type, or, where the
// value is in files alone, reads it in the app's own process; the list grows by need, and is never
// a general binding to the bus.
import { observeStandardFolders, type StandardFolders } from "./standardFolders.ts";

/** What a source holds: not known yet (or the helper is away), no service to ask, or a value. */
export type SystemValue<T> =
  | { readonly kind: "unknown" }
  | { readonly kind: "noService" }
  | { readonly kind: "value"; readonly value: T };

export type Source<T> = HelperSource<T> | OwnSource<T>;

/** A source read in the app's own process, from files alone: no helper. */
export interface OwnSource<T> {
  /** A family of its own: it holds this source and no other. */
  readonly family: string;
  readonly name: string;
  /** Calls `onValue` with the value once it is read, never at once, and with each new one, until
   *  the returned function is called. */
  readonly observe: (onValue: (value: T) => void) => () => void;
}

export interface HelperSource<T> {
  /** The helper's family (`kit-system FAMILY`). */
  readonly family: string;
  /** The source's name on the helper's lines. */
  readonly name: string;
  /** The value from the helper's JSON. `at` is when its line came, on this process's
   *  `performance.now()`: stamped once, as the line is read, and kept with the value. */
  readonly read: (json: unknown, at: number) => T;
}

/** A source that takes writes of `W`: a request, whose answer is the value read back. */
export interface WritableSource<T, W> extends HelperSource<T> {
  /** The write as the helper's JSON. */
  readonly write: (value: W) => unknown;
}

export type BatteryState = "charging" | "discharging" | "empty" | "full" | "notCharging";

/** The machine's battery, as the power service sums it up. Each field is undefined where the
 *  service does not know it: a time, the health or a count is never 0 for "not known". */
export interface Battery {
  /** False on a machine with no battery (the service runs, and says so). */
  readonly isPresent: boolean;
  /** 0 to 100. */
  readonly percentage: number | undefined;
  readonly state: BatteryState | undefined;
  /** Seconds. */
  readonly timeToEmpty: number | undefined;
  readonly timeToFull: number | undefined;
  /** The battery's capacity now against its design, 0 to 100, where the hardware says it. */
  readonly health: number | undefined;
  readonly chargeCycles: number | undefined;
}

const STATES: readonly BatteryState[] = ["charging", "discharging", "empty", "full", "notCharging"];

function numberOf(v: unknown): number | undefined {
  return typeof v === "number" && Number.isFinite(v) ? v : undefined;
}

function readBattery(json: unknown): Battery {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const state = STATES.find((s) => s === o.state);
  return {
    isPresent: o.isPresent === true,
    percentage: numberOf(o.percentage),
    state,
    timeToEmpty: numberOf(o.timeToEmpty),
    timeToFull: numberOf(o.timeToFull),
    health: numberOf(o.health),
    chargeCycles: numberOf(o.chargeCycles),
  };
}

const battery: HelperSource<Battery> = { family: "power", name: "power.battery", read: readBattery };

/** The power family: the battery. */
export const power = { battery } as const;

/** The default sound output. Each field is undefined where the sound server does not say. */
export interface SoundOutput {
  /** False when the server has no default output (the server runs, and says so). */
  readonly isPresent: boolean;
  /** Its name, as the server gives it ("Speakers"). */
  readonly name: string | undefined;
  /** 0 to 1, on the scale volume controls show. */
  readonly volume: number | undefined;
  readonly isMuted: boolean | undefined;
}

/** What a write to the output sets: its volume (0 to 1), or its mute. */
export type SoundOutputWrite = { readonly volume: number } | { readonly isMuted: boolean };

function readSoundOutput(json: unknown): SoundOutput {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  return {
    isPresent: o.isPresent === true,
    name: typeof o.name === "string" ? o.name : undefined,
    volume: numberOf(o.volume),
    isMuted: typeof o.isMuted === "boolean" ? o.isMuted : undefined,
  };
}

const output: WritableSource<SoundOutput, SoundOutputWrite> = {
  family: "sound",
  name: "sound.output",
  read: readSoundOutput,
  write: (value) => ("volume" in value ? { volume: value.volume } : { isMuted: value.isMuted }),
};

/** The sound family: the default output. */
export const sound = { output } as const;

export type MediaPlayerState = "playing" | "paused" | "stopped";

/** The media player shown: the last to start playing among those on the session bus. Its text is
 *  another app's, bounded and with no control characters; each field is undefined where the
 *  player does not say. */
export interface MediaPlayer {
  /** False with no player (the bus answers, and none is there). */
  readonly isPresent: boolean;
  /** A number the helper gives the player shown; a write names it, so that a press lands on the
   *  player it was made on, or on none. */
  readonly player: number | undefined;
  /** The player's own name ("Music"). */
  readonly name: string | undefined;
  readonly title: string | undefined;
  /** The artists, joined with ", ". */
  readonly artist: string | undefined;
  readonly state: MediaPlayerState | undefined;
  readonly canPlay: boolean;
  readonly canPause: boolean;
  readonly canGoNext: boolean;
  readonly canGoPrevious: boolean;
  /** The track's length in seconds; undefined for a stream, or where the player does not say
   *  (or says what cannot be: a length of 0 or less, or past a week). */
  readonly length: number | undefined;
  /** Where the track is, as a point in time to advance from (`mediaPositionAt`); undefined where
   *  the player does not say, or did not answer in 2 s. */
  readonly position: MediaPosition | undefined;
}

/** A track's position when its line came: `seconds` into the track at `at` (this process's
 *  `performance.now()`), moving at `rate` seconds a second; 0 when it does not move (paused,
 *  stopped). A new one comes with each change of track, state or rate and each seek, never as the
 *  track merely plays on. */
export interface MediaPosition {
  readonly seconds: number;
  readonly rate: number;
  readonly at: number;
}

/** Where a track is at `now` (this process's `performance.now()`): its position advanced at its
 *  rate, within 0 and the length. What it cannot know: a player that plays but does not move
 *  (buffering) is ahead here until its next change or seek. */
export function mediaPositionAt(position: MediaPosition, length: number | undefined, now: number): number {
  const seconds = position.seconds + (Math.max(0, now - position.at) / 1000) * position.rate;
  return Math.max(0, length === undefined ? seconds : Math.min(length, seconds));
}

export type MediaPlayerAction = "play" | "pause" | "next" | "previous";

/** A press on the player shown: what, and on which (its `player`). */
export interface MediaPlayerWrite {
  readonly action: MediaPlayerAction;
  readonly player: number;
}

const PLAYER_STATES: readonly MediaPlayerState[] = ["playing", "paused", "stopped"];

function readMediaPosition(json: unknown, at: number): MediaPosition | undefined {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const seconds = numberOf(o.seconds);
  const rate = numberOf(o.rate);
  return seconds === undefined || seconds < 0 || rate === undefined || rate < 0 ? undefined : { seconds, rate, at };
}

function readMediaPlayer(json: unknown, at: number): MediaPlayer {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const text = (v: unknown) => (typeof v === "string" ? v : undefined);
  const isPresent = o.isPresent === true;
  const length = numberOf(o.length);
  return {
    isPresent,
    player: isPresent ? numberOf(o.player) : undefined,
    name: text(o.name),
    title: text(o.title),
    artist: text(o.artist),
    state: PLAYER_STATES.find((s) => s === o.state),
    canPlay: o.canPlay === true,
    canPause: o.canPause === true,
    canGoNext: o.canGoNext === true,
    canGoPrevious: o.canGoPrevious === true,
    length: length !== undefined && length > 0 ? length : undefined,
    position: readMediaPosition(o.position, at),
  };
}

const current: WritableSource<MediaPlayer, MediaPlayerWrite> = {
  family: "player",
  name: "player.current",
  read: readMediaPlayer,
  write: (value) => ({ action: value.action, player: value.player }),
};

/** The player family: the media player shown. */
export const player = { current } as const;

const standard: OwnSource<StandardFolders> = { family: "folders", name: "folders.standard", observe: observeStandardFolders };

/** The folders family: the person's Documents, Downloads and Projects. */
export const folders = { standard } as const;
