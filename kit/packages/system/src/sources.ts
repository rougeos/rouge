// The sources an app may read, one typed value each (D228, kit/system/README.md). A source names
// the helper's family that serves it and turns the helper's JSON into its type; the list grows by
// need, and is never a general binding to the bus.

/** What a source holds: not known yet (or the helper is away), no service to ask, or a value. */
export type SystemValue<T> =
  | { readonly kind: "unknown" }
  | { readonly kind: "noService" }
  | { readonly kind: "value"; readonly value: T };

export interface Source<T> {
  /** The helper's family (`kit-system FAMILY`). */
  readonly family: string;
  /** The source's name on the helper's lines. */
  readonly name: string;
  /** The value from the helper's JSON. */
  readonly read: (json: unknown) => T;
}

/** A source that takes writes of `W`: a request, whose answer is the value read back. */
export interface WritableSource<T, W> extends Source<T> {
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

const battery: Source<Battery> = { family: "power", name: "power.battery", read: readBattery };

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
}

export type MediaPlayerAction = "play" | "pause" | "next" | "previous";

/** A press on the player shown: what, and on which (its `player`). */
export interface MediaPlayerWrite {
  readonly action: MediaPlayerAction;
  readonly player: number;
}

const PLAYER_STATES: readonly MediaPlayerState[] = ["playing", "paused", "stopped"];

function readMediaPlayer(json: unknown): MediaPlayer {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const text = (v: unknown) => (typeof v === "string" ? v : undefined);
  const isPresent = o.isPresent === true;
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
