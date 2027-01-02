// The sources an app may read, one typed value each (D228, desktop/system/README.md). A source names
// the helper's family that serves it and turns the helper's JSON into its type, or, where the
// value is in files alone, reads it in the app's own process; the list grows by need, and is never
// a general binding to the bus.
import type { WriteResult } from "./family.ts";
import { automaticBrightness, displayBrightness } from "./powerService.ts";
import { readAppMenuRows, type AppMenuRow } from "./appMenuRows.ts";
import { isScope, observeCopies, ownPlaces, type AppCopies, type StartedRun } from "./appCopies.ts";
import { current as valueNow, watch } from "./family.ts";
import { observeRunningApps, type RunningApp } from "./runningApps.ts";
import { observeStandardFolders, type StandardFolders } from "./standardFolders.ts";

/** What a source holds: not known yet (or the helper is away), no service to ask, or a value. */
export type SystemValue<T> =
  | { readonly kind: "unknown" }
  | { readonly kind: "noService" }
  | { readonly kind: "value"; readonly value: T };

export type Source<T> = HelperSource<T> | OwnSource<T>;

/** A source read in the app's own process, from files or a service of ours: no helper. */
export interface OwnSource<T> {
  /** A family of its own: it holds this source and no other. */
  readonly family: string;
  readonly name: string;
  /** Calls `onValue` with the value once it is read, never at once, and with each new one, until
   *  the returned function is called; `onNoService` where what it reads is not there, and
   *  `onUnknown` where what was read may be so no longer, until a next `onValue`. */
  readonly observe: (onValue: (value: T) => void, onNoService: () => void, onUnknown: () => void) => () => void;
}

export interface HelperSource<T> {
  /** The helper's family (`kit-system FAMILY`). */
  readonly family: string;
  /** The source's name on the helper's lines. */
  readonly name: string;
  /** The value from the helper's JSON. `at` is when its line came, on this process's
   *  `performance.now()`: stamped once, as the line is read, and kept with the value. */
  readonly read: (json: unknown, at: number) => T;
  /** Served only while it is watched, which the helper is told: serving it costs more than
   *  listening does. */
  readonly isOnDemand?: boolean;
  /** `noService`, not `unknown`, where there is no helper to ask: on a Mac. */
  readonly isAbsentWithoutHelper?: boolean;
}

/** A source that takes writes of `W`: a request, whose answer is the value read back. */
export type WritableSource<T, W> = WritableHelperSource<T, W> | WritableOwnSource<T, W>;

export interface WritableHelperSource<T, W> extends HelperSource<T> {
  /** The write as the helper's JSON. */
  readonly write: (value: W) => unknown;
}

export interface WritableOwnSource<T, W> extends OwnSource<T> {
  /** Asks for `value`. A `done` comes once the source has the value it led to. */
  readonly request: (value: W) => Promise<WriteResult>;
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
  /** How low the power service itself says the battery is, by its own settings: `action` is when it
   *  is about to act (to suspend, to shut down). */
  readonly warning: BatteryWarning | undefined;
}

export type BatteryWarning = "none" | "low" | "critical" | "action";

const WARNINGS: readonly BatteryWarning[] = ["none", "low", "critical", "action"];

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
    warning: WARNINGS.find((w) => w === o.warning),
  };
}

const battery: HelperSource<Battery> = { family: "power", name: "power.battery", read: readBattery };

/** The power family: the battery. */
export const power = { battery } as const;

const SOUND_DEVICE_KINDS = [
  "headphones", "line-out", "speakers", "digital-output", "digital-input", "microphone", "headset-microphone", "line-in", "screen", "built-in",
] as const;

/** What a socket of the computer is, in the base system's words (os/docs/sound.md). */
export type SoundDeviceKind = (typeof SOUND_DEVICE_KINDS)[number];

/** The default sound output. Each field is undefined where the sound server does not say. */
export interface SoundOutput {
  /** False when the server has no default output (the server runs, and says so). */
  readonly isPresent: boolean;
  /** Its name, as the server gives it ("Speakers"): `soundDeviceName` gives the one to show. */
  readonly name: string | undefined;
  /** As a device of the list has them. */
  readonly kind: SoundDeviceKind | undefined;
  readonly number: number | undefined;
  /** 0 to 1, on the scale volume controls show. */
  readonly volume: number | undefined;
  readonly isMuted: boolean | undefined;
}

/** What a write to the output sets: its volume (0 to 1), or its mute. */
export type SoundOutputWrite = { readonly volume: number } | { readonly isMuted: boolean };

/** What names a device. A kind that is not known here is none: the name is shown as it came. */
const readDeviceName = (o: Record<string, unknown>): Pick<SoundDevice, "name" | "kind" | "number"> => ({
  name: typeof o.name === "string" ? o.name : undefined,
  kind: SOUND_DEVICE_KINDS.find((kind) => kind === o.kind),
  number: numberOf(o.number),
});

function readSoundOutput(json: unknown): SoundOutput {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  return {
    isPresent: o.isPresent === true,
    ...readDeviceName(o),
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

/** One output or input the sound server has. */
export interface SoundDevice {
  /** The server's number for it, for as long as it is there: what a write names. */
  readonly id: number;
  /** Its name, as the server gives it ("Speakers"); undefined where it gives none.
   *  `soundDeviceName` gives the one to show. */
  readonly name: string | undefined;
  /** For a socket of the computer; undefined for what has a name of its own. */
  readonly kind: SoundDeviceKind | undefined;
  /** 2 for the second that would read the same, and so on; undefined for the first. It stays with the
   *  device when another goes. `name` holds it already ("Headphones 2"). */
  readonly number: number | undefined;
  /** Sound goes there, or comes from there. */
  readonly isDefault: boolean;
}

/** The outputs and inputs there are now. */
export interface SoundDevices {
  /** Those that can be chosen. */
  readonly outputs: readonly SoundDevice[];
  readonly inputs: readonly SoundDevice[];
  /** Sockets with nothing connected: none can be chosen. A plug moves one between these and the
   *  lists above, and its `number` stays. Left out where the helper does not name them. */
  readonly disconnectedOutputs?: readonly SoundDevice[];
  readonly disconnectedInputs?: readonly SoundDevice[];
}

/** What a write chooses: the output or the input of that id. The session manager keeps the choice. */
export type SoundDevicesWrite = { readonly output: number } | { readonly input: number };

function readDeviceList(json: unknown): readonly SoundDevice[] {
  return (Array.isArray(json) ? json : []).flatMap((entry) => {
    const o = (typeof entry === "object" && entry !== null ? entry : {}) as Record<string, unknown>;
    const id = numberOf(o.id);
    return id === undefined ? [] : [{ id, ...readDeviceName(o), isDefault: o.isDefault === true }];
  });
}

// Served only while watched: an app that shows no list is told of no device.
const devices: WritableSource<SoundDevices, SoundDevicesWrite> = {
  family: "sound",
  name: "sound.devices",
  isOnDemand: true,
  read: (json) => {
    const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
    return {
      outputs: readDeviceList(o.outputs),
      inputs: readDeviceList(o.inputs),
      // Left out, not empty, where the helper says nothing of them: an empty list says there are none.
      ...(Array.isArray(o.disconnectedOutputs) && { disconnectedOutputs: readDeviceList(o.disconnectedOutputs) }),
      ...(Array.isArray(o.disconnectedInputs) && { disconnectedInputs: readDeviceList(o.disconnectedInputs) }),
    };
  },
  write: (value) => ("output" in value ? { output: value.output } : { input: value.input }),
};

function readLevels(json: unknown): readonly number[] {
  const bands: unknown = (typeof json === "object" && json !== null ? (json as Record<string, unknown>) : {}).bands;
  return Array.isArray(bands) ? bands.map((band) => numberOf(band) ?? 0) : [];
}

// Served only while watched: the helper records what the output plays for as long as it is.
const levels: HelperSource<readonly number[]> = { family: "sound", name: "sound.levels.4", read: readLevels, isOnDemand: true };

/** The sound family: the default output, `devices`, the outputs and inputs there are, and `levels`, what it plays now as four numbers from 0 to
 *  1, low frequencies to high, some twenty times a second. */
export const sound = { output, devices, levels } as const;

/** The file of an app's icon, an SVG or a PNG by its name. It comes from an app, so it is opened with
 *  `openRegularFile` and decoded with `readPicture`, never otherwise. */
export interface AppIconFile {
  /** The folder's absolute path. */
  readonly folder: string;
  readonly file: string;
  /** Another text when the file is another: what a decoded icon is kept by, with the file. */
  readonly stamp: string;
}

/** What is known of an app installed, beside its name and its icon. */
export interface NamedApp {
  /** Part of the system, whatever the person has installed under the same id. */
  readonly isSystem: boolean;
  /** Left out of a list of apps to start. It still has windows to name. */
  readonly isUnlisted: boolean;
  /** One of ours that stays running with no window (`kit.runsWithoutWindow`): with none, it is shown
   *  as one that does not run. */
  readonly staysWithoutWindow: boolean;
}

/** The apps installed: ours by their declarations, every other by its desktop entry. */
export interface AppNames {
  /** Each app once, by its own id. The two maps below have the other ids of its windows too. */
  readonly apps: ReadonlyMap<string, NamedApp>;
  /** Each app's name by its id, as a window gives it, in the session's language where the app has
   *  one. At most 64 characters. A name is what an app says of itself, and a window's id is the
   *  window's claim: to be shown, never trusted. */
  readonly names: ReadonlyMap<string, string>;
  /** Each app's icon by the same ids, of the apps that have one. */
  readonly icons: ReadonlyMap<string, AppIconFile>;
  /** Every place apps are installed in was read. While it is false, as in the first value, an app that is
   *  not there may be installed all the same. */
  readonly isWhole: boolean;
}

function readAppNames(json: unknown): AppNames {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const rows: readonly unknown[] = Array.isArray(o.apps) ? o.apps : [];
  const folders: readonly unknown[] = Array.isArray(o.iconFolders) ? o.iconFolders : [];
  // Maps and not objects: an id may be any word, `constructor` too.
  const installed = new Map<string, NamedApp>();
  const names = new Map<string, string>();
  const icons = new Map<string, AppIconFile>();
  for (const row of rows) {
    const [id, name, kind, at, file, stamp]: readonly unknown[] = Array.isArray(row) ? row : [];
    if (typeof id !== "string" || typeof name !== "string") continue;
    names.set(id, name);
    // The helper's bits: an app's own id, an app of the image, one that is not listed.
    if (typeof kind === "number" && (kind & 1) !== 0) {
      installed.set(id, { isSystem: (kind & 2) !== 0, isUnlisted: (kind & 4) !== 0, staysWithoutWindow: (kind & 8) !== 0 });
    }
    const folder = typeof at === "number" ? folders[at] : undefined;
    if (typeof folder === "string" && typeof file === "string" && typeof stamp === "string") {
      icons.set(id, { folder, file, stamp });
    }
  }
  return { apps: installed, names, icons, isWhole: o.isWhole === true };
}

const names: HelperSource<AppNames> = { family: "apps", name: "apps.names", read: readAppNames };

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
  /** A number the helper gives the song: another when its title, its artist or the player's own id
   *  for it changes. `player.artwork` names its song by it. */
  readonly track: number | undefined;
  /** The id of the app behind the player, found from its process and never from what it says of
   *  itself, which any program can say. Undefined for a program that is no app (one started in a
   *  terminal), or where it is not certain: show its track, and no app. */
  readonly appId: string | undefined;
  readonly title: string | undefined;
  /** The artists, joined with ", ". */
  readonly artist: string | undefined;
  readonly state: MediaPlayerState | undefined;
  readonly canPlay: boolean;
  readonly canPause: boolean;
  readonly canGoNext: boolean;
  readonly canGoPrevious: boolean;
  /** Whether it can go to a place in its track (the `seek` write): never in a stream. */
  readonly canSeek: boolean;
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

/** A press on the player shown: what, and on which (its `player`). `seek` goes to a place in its
 *  track, in seconds from its start (past its end is its end), and names the song it was pressed on
 *  (its `track`): one that has gone since is `superseded`, and nothing moves. `pauseAll` is no press:
 *  every player that plays is paused, whichever is shown. */
export type MediaPlayerWrite =
  | { readonly action: MediaPlayerAction; readonly player: number }
  | { readonly action: "seek"; readonly player: number; readonly track: number; readonly seconds: number }
  | { readonly action: "pauseAll" };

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
    track: isPresent ? numberOf(o.track) : undefined,
    appId: text(o.appId),
    title: text(o.title),
    artist: text(o.artist),
    state: PLAYER_STATES.find((s) => s === o.state),
    canPlay: o.canPlay === true,
    canPause: o.canPause === true,
    canGoNext: o.canGoNext === true,
    canGoPrevious: o.canGoPrevious === true,
    canSeek: o.canSeek === true,
    length: length !== undefined && length > 0 ? length : undefined,
    position: readMediaPosition(o.position, at),
  };
}

const current: WritableSource<MediaPlayer, MediaPlayerWrite> = {
  family: "player",
  name: "player.current",
  read: readMediaPlayer,
  write: (value) => {
    switch (value.action) {
      case "seek":
        return { action: value.action, player: value.player, track: value.track, seconds: value.seconds };
      case "pauseAll":
        return { action: value.action };
      default:
        return { action: value.action, player: value.player };
    }
  },
};

/** The picture of the song shown. It comes after the song: until its `track` is that of
 *  `player.current`, it is another song's. */
export interface MediaArtwork {
  /** The player and the song it is of, by their numbers in `player.current`; undefined with none. */
  readonly player: number | undefined;
  readonly track: number | undefined;
  /** Undefined while there is none: not come yet, or none to come, which nothing tells apart. */
  readonly pixels: MediaArtworkPixels | undefined;
}

/** A square picture's pixels, as the renderer's `decodedImage` takes them: red, green, blue and
 *  alpha, a byte each, the alpha straight, the top row first. */
export interface MediaArtworkPixels {
  readonly width: number;
  readonly height: number;
  readonly rgba: Uint8Array;
}

/** The longest side taken from the helper, in pixels. */
const MAX_ARTWORK_SIDE = 512;

function readMediaArtworkPixels(side: unknown, base64: unknown): MediaArtworkPixels | undefined {
  if (typeof base64 !== "string" || typeof side !== "number" || !Number.isInteger(side) || side < 1 || side > MAX_ARTWORK_SIDE) {
    return undefined;
  }
  const rgba = Buffer.from(base64, "base64");
  return rgba.length === side * side * 4 ? { width: side, height: side, rgba } : undefined;
}

function readMediaArtwork(json: unknown): MediaArtwork {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  return { player: numberOf(o.player), track: numberOf(o.track), pixels: readMediaArtworkPixels(o.side, o.pixels) };
}

const artwork: HelperSource<MediaArtwork> = { family: "player", name: "player.artwork", read: readMediaArtwork, isOnDemand: true };

/** The player family: the media player shown, and its song's picture. */
export const player = { current, artwork } as const;

/** An icon that an app asks to have in the bar, so that a person sees that it runs. */
export interface StatusIcon {
  /** Never given to another icon while the helper runs. */
  readonly id: number;
  /** The app's id, found from its sandbox and never from what it says: name the icon by it. */
  readonly appId: string;
  /** What the app says of the icon, on one line, bounded and with no control characters. Any words, another
   *  app's name included: to be shown beside the app's own, never in its place. */
  readonly title: string | undefined;
  /** `passive`: the app has nothing to show now. `attention`: it asks to be looked at. */
  readonly state: "active" | "attention" | "passive";
  /** The app's picture for it; undefined where it sends none that can be drawn. */
  readonly picture: MediaArtworkPixels | undefined;
}

export interface StatusIcons {
  /** The oldest first. */
  readonly icons: readonly StatusIcon[];
  /** False for the first seconds after the desktop has come back, while an app that is not here may still
   *  have an icon. Nothing may be decided by an icon's absence before it is true. */
  readonly isWhole: boolean;
}

const ICON_STATES: readonly StatusIcon["state"][] = ["active", "attention", "passive"];

function readStatusIcons(json: unknown): StatusIcons {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const rows = (Array.isArray(o.icons) ? o.icons : []) as readonly (Record<string, unknown> | null)[];
  const icons = rows.flatMap((row): StatusIcon[] => {
    const id = numberOf(row?.id);
    const state = ICON_STATES.find((s) => s === row?.state);
    if (id === undefined || typeof row?.app !== "string" || state === undefined) {
      return [];
    }
    const picture = (row.picture ?? {}) as Record<string, unknown>;
    return [{ id, appId: row.app, title: typeof row.title === "string" ? row.title : undefined, state, picture: readMediaArtworkPixels(picture.side, picture.pixels) }];
  });
  return { icons, isWhole: o.isWhole === true };
}

const items: HelperSource<StatusIcons> = { family: "statusIcons", name: "statusIcons.items", read: readStatusIcons, isAbsentWithoutHelper: true };

/** What an app's icon has in its own menu, while that is open (`openStatusMenu`). */
export interface StatusMenu {
  /** Which opening it is of. */
  readonly opening: number;
  /** `none`: the app has no menu there, or none any more. `silent`: it did not answer in time. */
  readonly state: "ready" | "none" | "silent";
  /** The app's own words, bounded: at most 60 rows a menu and 300 in all. */
  readonly rows: readonly AppMenuRow[];
}

type StatusMenuWrite = { readonly opening: number } & ({ readonly open: number } | { readonly press: number; readonly token?: string } | { readonly close: true });

function readStatusMenu(json: unknown): StatusMenu | undefined {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const opening = numberOf(o.opening);
  return opening === undefined ? undefined : { opening, state: o.state === "ready" || o.state === "silent" ? o.state : "none", rows: readAppMenuRows(o.items) };
}

const menu: WritableHelperSource<StatusMenu | undefined, StatusMenuWrite> = {
  family: "statusIcons", name: "statusIcons.menu", read: readStatusMenu, write: (value) => value, isAbsentWithoutHelper: true,
};

/** The statusIcons family: the icons of the apps that ask for one. For the desktop's
 *  bar alone: while it is watched, this session tells its apps that there is a place for them.
 *  `unknown` while another program has that name. `menu` is that of the one icon whose menu is open:
 *  `openStatusMenu` opens it. */
export const statusIcons = { items, menu } as const;

const standard: OwnSource<StandardFolders> = { family: "folders", name: "folders.standard", observe: observeStandardFolders };

/** The folders family: the person's Documents, Downloads and Projects. */
export const folders = { standard } as const;

/** The starts as they are told, for what reads them beside the control groups. `onNoService`: there is
 *  nothing to tell them. */
function watchStarts(onRuns: (runs: readonly StartedRun[] | undefined) => void, onNoService: () => void): () => void {
  const tell = () => {
    const read = valueNow(runs);
    if (read.kind === "noService") onNoService();
    onRuns(read.kind === "value" ? read.value.runs : undefined);
  };
  const stop = watch(runs, tell);
  tell();
  return stop;
}

const running: OwnSource<readonly RunningApp[]> = {
  family: "running", name: "apps.running",
  observe: (onValue, onNoService) => observeRunningApps(onValue, onNoService, undefined, undefined,
    // Without them, every unit counts.
    (onStarts) => watchStarts((next) => next && onStarts(next), () => onStarts(undefined))),
};

/** The brightness family: the built-in screen's light, and whether the light around the computer
 *  sets it. */
export const brightness = { automatic: automaticBrightness, display: displayBrightness } as const;

/** One start of an app that is not over. An app has several while a copy runs beside it, or where it
 *  runs in a sandbox that has a unit of its own. */
export interface AppRun {
  /** The app's id, as in `apps.names`, by the name of its unit: to be shown, never trusted. */
  readonly id: string;
  /** The service manager's own id of this start, which no other start ever has (`forceQuit`). */
  readonly start: string;
  readonly state: "starting" | "running" | "ending";
  /** It is Flatpak's sandbox that runs, by the name of its unit. A start from here has a unit of its own too,
   *  which ends with it. */
  readonly isSandboxed: boolean;
  /** Of a start from a desktop entry: the Flatpak app whose sandbox it runs, whose windows are told under
   *  this id, which may be another than the start's. Absent: none was seen. */
  readonly sandbox?: string;
}

/** A start that ended by itself. One that somebody asked for is never told: a stop, or a signal
 *  that is a program's normal end or somebody's word. */
export interface AppEnd {
  readonly id: string;
  readonly start: string;
  /** `fault`: it crashed, or the system ended it for the memory it held. `exited`: it went by itself. */
  readonly how: "fault" | "exited";
  /** What it exited with, or the number of its fault's signal. */
  readonly status: number;
  /** As of its run. */
  readonly sandbox?: string;
}

export interface AppRuns {
  readonly runs: readonly AppRun[];
  /** Those seen to end while this was watched, each until its app's next start. */
  readonly ends: readonly AppEnd[];
}

/** Apps of this person that have work under way, which a sign-out, a restart or a shutdown would
 *  cut short (`setUnfinishedWork`). */
export interface SessionWork {
  /** Each app once. Its id is found from its process, by the name of its unit: to be shown, never
   *  trusted. Each summary is what the app says it is doing, one line, plain text; none where it says
   *  nothing. */
  readonly apps: readonly { readonly app: string; readonly summaries: readonly string[] }[];
  /** A program that is no app has a line too. What it says is not passed on. */
  readonly hasOthers: boolean;
}

function readSessionWork(json: unknown): SessionWork {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const rows = (Array.isArray(o.apps) ? o.apps : []) as readonly (Record<string, unknown> | null)[];
  const apps = rows.flatMap((row) =>
    typeof row?.app === "string" && Array.isArray(row.summaries)
      ? [{ app: row.app, summaries: row.summaries.filter((s): s is string => typeof s === "string") }]
      : []);
  return { apps, hasOthers: o.hasOthers === true };
}

const unfinishedWork: HelperSource<SessionWork> = {
  family: "session", name: "session.unfinishedWork", read: readSessionWork, isOnDemand: true, isAbsentWithoutHelper: true,
};

// Its value is what holds the computer awake, said before the answer of a sleep that was refused
// (`suspendComputer`).
const sleep: WritableSource<SessionWork, true> = {
  family: "session", name: "session.sleep", read: readSessionWork, write: (value) => value,
};

/** The session family: the work under way, and sleep. */
export const loginSession = { unfinishedWork, sleep } as const;

const RUN_STATES: readonly AppRun["state"][] = ["starting", "running", "ending"];

function readAppRuns(json: unknown): AppRuns {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const rows = (v: unknown) => (Array.isArray(v) ? v : []) as readonly (Record<string, unknown> | null)[];
  const runs = rows(o.runs).flatMap((row): AppRun[] => {
    const state = RUN_STATES.find((s) => s === row?.state);
    if (typeof row?.id !== "string" || typeof row.start !== "string" || state === undefined) return [];
    // What `apps.copies` reads beside it.
    const { unit, since, pid, sandbox, waits } = row;
    return [{
      id: row.id, start: row.start, state, isSandboxed: typeof unit === "string" && isScope(unit),
      ...(typeof sandbox === "string" && { sandbox }),
      ...(typeof unit === "string" && { unit }), ...(typeof since === "number" && { since }), ...(typeof pid === "number" && { pid }),
      ...(waits === true && { isWaiting: true as const }),
    }];
  });
  const ends = rows(o.ends).flatMap((row): AppEnd[] =>
    typeof row?.id === "string" && typeof row.start === "string" && typeof row.status === "number"
      ? [{
          id: row.id, start: row.start, how: row.how === "fault" ? "fault" : "exited", status: row.status,
          ...(typeof row.sandbox === "string" && { sandbox: row.sandbox }),
        }]
      : []);
  return { runs, ends };
}

/** Written to, it ends the start named (`forceQuit`), or asks it to end (`askToEnd`). */
const runs: WritableSource<AppRuns, string | { readonly start: string; readonly isGentle: true }> = {
  family: "units", name: "apps.runs", read: readAppRuns,
  write: (value) => (typeof value === "string" ? { end: value } : { end: value.start, gently: true }),
};

const copies: OwnSource<AppCopies> = {
  family: "copies", name: "apps.copies",
  observe: (onValue, onNoService) => observeCopies((onRuns) => watchStarts(onRuns, onNoService), ownPlaces(), onValue, onNoService),
};

/** The names and the icons of the apps installed, and how each start of an app goes and ended, by
 *  helpers; and the apps that run in the person's session, with what each uses, read in the app's
 *  own process. */
export const apps = { names, running, runs, copies } as const;

/** Why a storage figure is not all there: the account or folder was busy, or it was not read. */
export type StorageReason = "busy" | "not-read" | "not-known";

/** A number of bytes, in one of three states. Only a `whole` 0 means that there is nothing. */
export type StorageFigure =
  | { readonly kind: "whole"; readonly bytes: number }
  /** At least this much, which may be 0. */
  | { readonly kind: "partial"; readonly bytes: number; readonly reason: StorageReason }
  | { readonly kind: "missing"; readonly reason: StorageReason };

/** Another account's folder, in an administrator's report. */
export interface StorageAccount {
  /** Tells the lines of one report apart, also two with no account. Good while the service runs. */
  readonly key: string;
  /** Undefined for a folder with no account. */
  readonly user: string | undefined;
  readonly holds: StorageFigure;
}

/** Where the disk's space is, for the person signed in (T803). Each byte is in one of `used`,
 *  `others`, `system`, `kept`, `free` and `shared`, where all of them are whole. */
export interface StorageReport {
  readonly view: "own" | "admin";
  /** The disk's size. */
  readonly capacity: StorageFigure;
  readonly used: StorageFigure;
  /** What the person can write now. */
  readonly free: StorageFigure;
  /** Unused space open to everyone signed in: an upper bound and no promise. "Up to" `free` plus
   *  `shared` is said only when both are whole. */
  readonly shared: StorageFigure;
  readonly others: StorageFigure;
  readonly system: StorageFigure;
  /** Kept for updates. */
  readonly kept: StorageFigure;
  /** The other accounts, for an administrator only. Undefined otherwise, and where their list
   *  could not be read. */
  readonly accounts: readonly StorageAccount[] | undefined;
}

const STORAGE_REASONS: readonly StorageReason[] = ["busy", "not-read"];

function readStorageFigure(json: unknown): StorageFigure {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const reason = STORAGE_REASONS.find((r) => r === o.reason) ?? "not-known";
  const bytes = numberOf(o.bytes);
  // Never a 0 that was not said.
  if (bytes === undefined || (o.kind !== "whole" && o.kind !== "partial")) return { kind: "missing", reason };
  return o.kind === "whole" ? { kind: "whole", bytes } : { kind: "partial", bytes, reason };
}

function readStorageReport(json: unknown): StorageReport {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const view = o.view === "admin" ? "admin" : "own";
  const accounts = view === "admin" && Array.isArray(o.accounts) ? (o.accounts as readonly Record<string, unknown>[]) : undefined;
  return {
    view,
    capacity: readStorageFigure(o.capacity),
    used: readStorageFigure(o.used),
    free: readStorageFigure(o.free),
    shared: readStorageFigure(o.shared),
    others: readStorageFigure(o.others),
    system: readStorageFigure(o.system),
    kept: readStorageFigure(o.kept),
    accounts: accounts?.map((a) => ({
      key: String(a.key),
      user: typeof a.user === "string" ? a.user : undefined,
      holds: readStorageFigure(a.holds),
    })),
  };
}

const report: HelperSource<StorageReport> = { family: "storage", name: "storage.report", read: readStorageReport, isAbsentWithoutHelper: true };

/** The storage family: where the disk's space is. `noService` means "no reading": no report was
 *  ever there (a Mac, a Linux without the service, a sandbox), it is gone (the service stopped),
 *  it is too old (over 30 s), or it is not understood. Drop what was shown before. */
export const storage = { report } as const;

/** What the person has set for how the system looks and moves. Undefined is not set: the default. */
export interface AppearanceSettings {
  readonly colorScheme: "dark" | "light" | undefined;
  /** `#rrggbb`. */
  readonly accentColor: string | undefined;
  /** Whether the accent takes its color from the wallpaper. Undefined is nobody has chosen, which
   *  is as false. While true, the computer gives the accent its color with each picture chosen;
   *  turning it on matches the picture there is; a write of `accentColor`, also of the color there
   *  is, turns it off. A picture with no clear color, and the gradient, leave the accent. */
  readonly accentFollowsWallpaper: boolean | undefined;
  readonly contrast: "high" | "normal" | undefined;
  readonly isMotionReduced: boolean | undefined;
  /** Our colors in the apps built on libadwaita. Those that run keep what they have. */
  readonly isColoringOtherApps: boolean | undefined;
}

/** A write changes one setting; undefined puts it back to the default. */
export type AppearanceWrite =
  | { readonly colorScheme: AppearanceSettings["colorScheme"] }
  | { readonly accentColor: AppearanceSettings["accentColor"] }
  | { readonly accentFollowsWallpaper: AppearanceSettings["accentFollowsWallpaper"] }
  | { readonly contrast: AppearanceSettings["contrast"] }
  | { readonly isMotionReduced: AppearanceSettings["isMotionReduced"] }
  | { readonly isColoringOtherApps: AppearanceSettings["isColoringOtherApps"] };

function readAppearance(json: unknown): AppearanceSettings {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  return {
    colorScheme: o.colorScheme === "dark" || o.colorScheme === "light" ? o.colorScheme : undefined,
    accentColor: typeof o.accentColor === "string" ? o.accentColor : undefined,
    accentFollowsWallpaper: typeof o.accentFollowsWallpaper === "boolean" ? o.accentFollowsWallpaper : undefined,
    contrast: o.contrast === "high" || o.contrast === "normal" ? o.contrast : undefined,
    isMotionReduced: typeof o.isMotionReduced === "boolean" ? o.isMotionReduced : undefined,
    isColoringOtherApps: typeof o.isColoringOtherApps === "boolean" ? o.isColoringOtherApps : undefined,
  };
}

const settings: WritableSource<AppearanceSettings, AppearanceWrite> = {
  family: "appearance",
  name: "appearance.settings",
  read: readAppearance,
  // Null is the helper's word for the default: a line of JSON has no undefined.
  write: (value) => Object.fromEntries(Object.entries(value).map(([key, set]) => [key, set ?? null])),
  isAbsentWithoutHelper: true,
};

/** The appearance family: Dark Mode, the accent, contrast and motion. A change reaches every app by
 *  the settings portal. `noService` where there is no helper: in a sandbox, and on a Mac. */
export const appearance = { settings } as const;

/** A way to type that the person has added: a typing method (`korean`, `pinyin`), or a layout. */
export type AddedMethod = { readonly typing: string } | { readonly layout: string; readonly variant?: string };

export interface KeyboardSettings {
  /** The key the person has chosen for shortcuts (D257). Undefined is not set: the default, Command. */
  readonly shortcutKey: "command" | "control" | undefined;
  /** In their order. The account's own layout comes before them, always, and is not one of them. */
  readonly methods: readonly AddedMethod[];
  /** From the time that it is asked for until what the methods learned from the person is gone. */
  readonly isForgettingWords: boolean;
}

/** A write changes one setting; undefined puts it back to the default. */
export type KeyboardWrite =
  | { readonly shortcutKey: KeyboardSettings["shortcutKey"] }
  | { readonly methods: KeyboardSettings["methods"] | undefined }
  | { readonly isForgettingWords: true };

function readKeyboardSettings(json: unknown): KeyboardSettings {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  return {
    shortcutKey: o.shortcutKey === "command" || o.shortcutKey === "control" ? o.shortcutKey : undefined,
    // (The helper passes on none that is not as it should be.)
    methods: Array.isArray(o.methods) ? (o.methods as readonly AddedMethod[]) : [],
    isForgettingWords: o.isForgettingWords === true,
  };
}

const keyboardSettings: WritableSource<KeyboardSettings, KeyboardWrite> = {
  family: "keyboard",
  name: "keyboard.settings",
  read: readKeyboardSettings,
  write: (value) => Object.fromEntries(Object.entries(value).map(([key, set]) => [key, set ?? null])),
  isAbsentWithoutHelper: true,
};

/** The keyboard family: which key is for shortcuts, and the added ways to type. `noService` where there is no helper: in a
 *  sandbox, and on a Mac. */
export const keyboard = { settings: keyboardSettings } as const;

/** How long with no input until the screen locks, in seconds, or never. Undefined is not set: ten
 *  minutes. */
export interface ScreenSettings {
  readonly lockAfter: number | "never" | undefined;
}

/** Undefined puts it back to the default. */
export interface ScreenWrite {
  readonly lockAfter: ScreenSettings["lockAfter"];
}

function readScreenSettings(json: unknown): ScreenSettings {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  return { lockAfter: o.lockAfter === "never" || typeof o.lockAfter === "number" ? o.lockAfter : undefined };
}

const screenFile: WritableSource<ScreenSettings, ScreenWrite> = {
  family: "screen",
  name: "screen.settings",
  read: readScreenSettings,
  write: (value) => ({ lockAfter: value.lockAfter ?? null }),
  isAbsentWithoutHelper: true,
};

/** The screen family: when it locks by itself. `noService` where there is no helper: in a sandbox,
 *  and on a Mac. */
export const screenLock = { settings: screenFile } as const;

/** A size of a screen, in points. */
export interface DisplaySize {
  readonly width: number;
  readonly height: number;
}

/** Why a screen is not at the size chosen for it: it is too large to be drawn here, the screen is
 *  not offered it, or it could not be drawn. */
export type DisplayProblem = "too_large" | "not_offered" | "failed";

/** A screen connected now. */
export interface DisplayScreen {
  /** The monitor's own, the same after it is unplugged and after a restart; not the plug's. */
  readonly id: string;
  /** What the monitor calls itself. Undefined where it says no name. */
  readonly name: string | undefined;
  readonly isBuiltIn: boolean;
  /** The sizes offered, from larger text to more space. Empty where the screen has one size alone. */
  readonly sizes: readonly DisplaySize[];
  /** What it is with nothing chosen. */
  readonly default: DisplaySize;
  /** What it is at. It changes only when the desktop says that the screen has changed. */
  readonly now: DisplaySize;
  /** What the person has chosen. Undefined is nothing. */
  readonly chosen: DisplaySize | undefined;
  /** Why `now` is not `chosen`, where that is a fault. */
  readonly problem: DisplayProblem | undefined;
}

/** The main screen first. */
export interface DisplaySettings {
  readonly screens: readonly DisplayScreen[];
}

/** Chooses a screen's size, or takes the choice back so that the screen has its default. The
 *  screen need not be connected. For one that is, the choice is kept only once it is shown: `done`
 *  is both, `refused` has the `DisplayProblem` as its detail, and neither then nor at `unknown` is
 *  anything kept. */
export type DisplayWrite =
  | { readonly screen: string; readonly size: DisplaySize }
  | { readonly screen: string; readonly isDefault: true };

const PROBLEMS: readonly DisplayProblem[] = ["too_large", "not_offered", "failed"];

function sizeOf(json: unknown): DisplaySize | undefined {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const width = numberOf(o.width);
  const height = numberOf(o.height);
  return width !== undefined && height !== undefined && width > 0 && height > 0 ? { width, height } : undefined;
}

function readDisplaySettings(json: unknown): DisplaySettings {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const screens = (Array.isArray(o.screens) ? o.screens : []).flatMap((screen: unknown): DisplayScreen[] => {
    const s = (typeof screen === "object" && screen !== null ? screen : {}) as Record<string, unknown>;
    const now = sizeOf(s.now);
    const usual = sizeOf(s.default);
    if (typeof s.id !== "string" || now === undefined || usual === undefined) return [];
    return [{
      id: s.id,
      name: typeof s.name === "string" && s.name !== "" ? s.name : undefined,
      isBuiltIn: s.isBuiltIn === true,
      sizes: (Array.isArray(s.sizes) ? s.sizes : []).flatMap((size: unknown) => sizeOf(size) ?? []),
      default: usual,
      now,
      chosen: sizeOf(s.chosen),
      problem: PROBLEMS.find((problem) => problem === s.problem),
    }];
  });
  return { screens };
}

const displayFile: WritableSource<DisplaySettings, DisplayWrite> = {
  family: "display",
  name: "display.settings",
  read: readDisplaySettings,
  write: (value) => value,
  isAbsentWithoutHelper: true,
};

/** The display family: the screens and their sizes (not `screenLock`, which is when the screen
 *  locks). `unknown` where the desktop has told nothing of them; `noService` where there is no
 *  helper: in a sandbox, and on a Mac. */
export const display = { settings: displayFile } as const;

/** Whether the apps that were open are opened again at the next sign-in. Undefined is not set:
 *  they are. */
export interface ReopenSettings {
  readonly isReopeningApps: boolean | undefined;
}

/** Undefined puts it back to the default. */
export interface ReopenWrite {
  readonly isReopeningApps: ReopenSettings["isReopeningApps"];
}

function readReopenSettings(json: unknown): ReopenSettings {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  return { isReopeningApps: typeof o.isReopeningApps === "boolean" ? o.isReopeningApps : undefined };
}

const reopenFile: WritableSource<ReopenSettings, ReopenWrite> = {
  family: "reopen",
  name: "reopen.settings",
  read: readReopenSettings,
  write: (value) => ({ isReopeningApps: value.isReopeningApps ?? null }),
  isAbsentWithoutHelper: true,
};

/** The reopen family: whether the apps that were open are opened again. `noService` where there is
 *  no helper: in a sandbox, and on a Mac. */
export const appReopening = { settings: reopenFile } as const;

/** The desktop's wallpaper: the desktop's own copy of the picture chosen, by its path, to show it.
 *  Undefined is the desktop's gradient. */
export interface WallpaperSettings {
  readonly picture: string | undefined;
  /** What the person has chosen. Undefined is nobody has: the gradient is shown, as when it is
   *  chosen. */
  readonly choice: "picture" | "gradient" | undefined;
}

/** The picture to take, by its path from the root: text, or the path's bytes where they are not
 *  UTF-8. The desktop keeps a copy, so the file can be moved or removed afterwards. Undefined is
 *  the gradient. */
export interface WallpaperWrite {
  readonly picture: string | Uint8Array | undefined;
}

/** Why a picture is not taken: the `detail` of a refused write. The wallpaper there was stays. */
export type WallpaperRefusal =
  /** Nothing is at that path. */
  | "notFound"
  /** A folder, or something else that is no file. */
  | "notAFile"
  /** It may not be read, or could not be to its end. */
  | "notReadable"
  /** The disk has no room for the copy. */
  | "noSpace"
  /** The file, or the picture in it, is over the limits of the desktop's decoder. */
  | "tooLarge"
  /** Not a kind of picture that is taken. */
  | "unsupported"
  | "damaged"
  /** It took too long to decode. */
  | "outOfTime";

function readWallpaper(json: unknown): WallpaperSettings {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  return {
    picture: typeof o.picture === "string" ? o.picture : undefined,
    choice: o.choice === "picture" || o.choice === "gradient" ? o.choice : undefined,
  };
}

const wallpaperSettings: WritableSource<WallpaperSettings, WallpaperWrite> = {
  family: "wallpaper",
  name: "wallpaper.settings",
  read: readWallpaper,
  write: ({ picture }) => ({ picture: picture instanceof Uint8Array ? [...picture] : picture ?? null }),
  isAbsentWithoutHelper: true,
};

/** The wallpaper family: the picture behind everything. `noService` where there is no helper: in a
 *  sandbox, and on a Mac. A write is `done` once the copy is made and is the choice, which takes as
 *  long as the file takes to be read; a later one ends it, `superseded`. */
export const wallpaper = { settings: wallpaperSettings } as const;

/** Whether the desktop looks for a sign-in page after joining a network. */
export interface NetworkSettings {
  readonly isSignInCheckOn: boolean;
}

export type NetworkSettingsWrite = NetworkSettings;

// With no choice made it is on. A choice that cannot be read is not a value at all: the helper says
// `unknown`.
function readNetworkSettings(json: unknown): NetworkSettings {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  return { isSignInCheckOn: o.isSignInCheckOn !== false };
}

/** The person's choice about sign-in pages: what a network itself says is `network`. Ask a network
 *  only on a `value` that is on; `unknown` also means that the choice cannot be read. `noService`
 *  where there is no helper: in a sandbox, and on a Mac. */
export const networkSettings: WritableSource<NetworkSettings, NetworkSettingsWrite> = {
  family: "network",
  name: "network.settings",
  read: readNetworkSettings,
  write: (value) => ({ isSignInCheckOn: value.isSignInCheckOn }),
  isAbsentWithoutHelper: true,
};

/** What is kept on the disk of one question. `unknown`: there is no list to read, so wait.
 *  `unanswered`: the list has no such question yet, so ask it. `answered` with no `value`: it was
 *  answered and the list does not say with what, so no change can be confirmed. */
export type Kept<T> =
  | { readonly kind: "unknown" }
  | { readonly kind: "unanswered" }
  | { readonly kind: "answered"; readonly value: T | undefined };

/** One thing the computer remembers: what is in force, and what is kept. They can differ. */
export interface Remembered<T> {
  /** What the computer goes by now; undefined where its service does not say (no service, or a
   *  language nobody has chosen). It proves nothing about the disk. */
  readonly inForce: T | undefined;
  readonly kept: Kept<T>;
}

/** The computer's own keyboard, as the X keyboard database names it. Several layouts are one list
 *  with commas (`us,ch`), and so are their variants (`,fr`). `variant` is `""` for none. A person's
 *  own keyboard is not this. */
export interface ComputerKeyboard {
  readonly layout: string;
  readonly variant: string;
}

function readKeyboard(json: unknown): ComputerKeyboard | undefined {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  return typeof o.layout === "string" && typeof o.variant === "string" ? { layout: o.layout, variant: o.variant } : undefined;
}

function readName(json: unknown): string | undefined {
  return typeof json === "string" && json !== "" ? json : undefined;
}

function remembered<T>(name: string, read: (json: unknown) => T | undefined): WritableHelperSource<Remembered<T>, T> {
  return {
    family: "computer",
    name,
    read: (json) => {
      const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
      const kept = (typeof o.kept === "object" && o.kept !== null ? o.kept : {}) as Record<string, unknown>;
      return {
        inForce: read(o.inForce),
        kept: kept.kind === "answered" ? { kind: "answered", value: read(kept.value) }
          : { kind: kept.kind === "unanswered" ? "unanswered" : "unknown" },
      };
    },
    write: (value) => value,
    isAbsentWithoutHelper: true,
  };
}

/** The zones the computer accepts, once it has answered: `zones` holds at least one, in the
 *  system's spelling and order, older spellings of a place among them (`Asia/Calcutta` beside
 *  `Asia/Kolkata`). `failed`: it was asked and no list came; stop reading and read again to ask
 *  once more. */
export type TimeZoneList =
  | { readonly kind: "listed"; readonly zones: readonly string[] }
  | { readonly kind: "failed" };

// The rule for UTC (os/docs/computer-answers.md), for what is offered here: `Etc/UTC` is the choice.
// The bare `UTC` is what the system says with nothing chosen, and a write of it may change nothing,
// so it is not offered beside `Etc/UTC`.
function readTimeZones(json: unknown): TimeZoneList {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  const given = Array.isArray(o.zones) ? o.zones.filter((zone): zone is string => typeof zone === "string" && zone !== "") : [];
  const zones = given.includes("Etc/UTC") ? given.filter((zone) => zone !== "UTC") : given;
  return o.kind === "listed" && zones.length > 0 ? { kind: "listed", zones } : { kind: "failed" };
}

// Served only while watched: the list is long, and few apps offer it.
const timeZones: HelperSource<TimeZoneList> = {
  family: "computer", name: "computer.timeZones", read: readTimeZones, isOnDemand: true, isAbsentWithoutHelper: true,
};

/** The computer's name, the static one. */
export interface ComputerName extends Remembered<string> {
  /** `""` where no name was ever set, which is no error; undefined where the service does not say. */
  readonly inForce: string | undefined;
  /** What the system calls a computer that was never named (`rouge-d60f`): the name to offer then. */
  readonly defaultName: string | undefined;
}

function computerName(): WritableSource<ComputerName, string> {
  const source = remembered("computer.name", readName);
  return {
    ...source,
    read: (json, at) => {
      const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
      return {
        ...source.read(json, at),
        inForce: typeof o.inForce === "string" ? o.inForce : undefined,
        defaultName: readName(o.defaultName),
      };
    },
  };
}

/** The computer family: the computer's keyboard, language (a locale name, `fr_CH.UTF-8`), time
 *  zone (`Europe/Zurich`) and name (`checkComputerName` says what can be one). A write is `done`
 *  once the choice is on the disk, else `refused`, `unavailable` (not sent), `invalid`, `notKept`
 *  or `unknown`. `timeZones` is read only: the zones there are to choose from.
 *
 *  UTC: offer and send `Etc/UTC`, never `UTC` (`timeZones` does so). `timeZone` in force as `UTC`
 *  with `kept` `unanswered` is a new computer where nobody chose: ask, do not show it as chosen. */
export const computer = {
  keyboard: remembered("computer.keyboard", readKeyboard),
  language: remembered("computer.language", readName),
  timeZone: remembered("computer.timeZone", readName),
  timeZones,
  name: computerName(),
} as const;

/** What the account service says to a session at its start (T1621). */
export interface SessionNotices {
  /** The computer stopped without shutting down, and what was changed in the last moments before
   *  may be missing. */
  readonly lastChangesLost: boolean;
  /** Another text at the next sign-in; the same while this session's word stands. */
  readonly stamp: string;
}

function readSessionNotices(json: unknown): SessionNotices {
  const o = (typeof json === "object" && json !== null ? json : {}) as Record<string, unknown>;
  return { lastChangesLost: o.lastChangesLost === true, stamp: typeof o.stamp === "string" ? o.stamp : "" };
}

const session: HelperSource<SessionNotices> = { family: "notices", name: "notices.session", read: readSessionNotices, isAbsentWithoutHelper: true };

/** The notices family: what is said to a session at its start, read once. `noService` where
 *  nothing is said. */
export const notices = { session } as const;
