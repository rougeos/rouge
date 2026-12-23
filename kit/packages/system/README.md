# @rouge-kit/system

System values for a TSX app: the battery, the sound output and the media player shown. Each is a
typed source, read with `useSystemValue` (and the output and the player set with `useSystemWrite`) in a controller hook of the
app's own (D209, [docs/app-structure.md](../../docs/app-structure.md)), so a canvas entry fakes
the controller and shows the screen in any state with no service running. The design is D228;
the study is [docs/proposals/system-values.md](../../docs/proposals/system-values.md).

```ts
// src/useBatteryStatus.ts
import { controller } from "@rouge-kit/react";
import { power, useSystemValue } from "@rouge-kit/system";

export interface BatteryStatusController {
  readonly status: "unknown" | "noService" | "noBattery" | "battery";
  readonly level: number | undefined;
}

export const useBatteryStatus = controller(function useBatteryStatus(): BatteryStatusController {
  const battery = useSystemValue(power.battery);
  if (battery.kind !== "value") {
    return { status: battery.kind, level: undefined };
  }
  return battery.value.isPresent
    ? { status: "battery", level: battery.value.percentage }
    : { status: "noBattery", level: undefined };
});
```

## What a value is

`useSystemValue(source)` gives one of three:

- `{ kind: "unknown" }`: not known yet (before the first answer, and while its helper is away);
- `{ kind: "noService" }`: there is no service to ask (none running, or the app cannot reach the
  system bus, as in a sandbox);
- `{ kind: "value", value }`: the source's value, the same object until it changes.

Within a value, a field the service does not know is `undefined`, never 0.

## The sources

### `power.battery`

The machine's battery, as the power service sums it up (`Battery`):

| Field | |
| --- | --- |
| `isPresent` | false on a machine with no battery. The service runs and says so: not `noService` |
| `percentage` | 0 to 100 |
| `state` | `charging`, `discharging`, `empty`, `full`, `notCharging` (on power, not charging: a charge limit) |
| `timeToEmpty`, `timeToFull` | seconds |
| `health` | the battery's capacity now against its design, 0 to 100, where the hardware says it |
| `chargeCycles` | where the hardware says it |

A change shows at once: nothing is polled.

### `sound.output`

The default sound output (`SoundOutput`), which `useSystemWrite` also sets:

| Field | |
| --- | --- |
| `isPresent` | false when the sound server has no default output. Not `noService` |
| `name` | as the server gives it ("Speakers") |
| `volume` | on the scale volume controls show: 1 is full, above 1 amplified |
| `isMuted` | |

`noService` when no sound server or session manager answers. `unknown` too when the server holds
more outputs than the helper keeps (256) and the default is one it did not keep.

### `player.current`

The media player shown (`MediaPlayer`), among the players on the session bus (the media player
interface, MPRIS), which `useSystemWrite` also presses:

| Field | |
| --- | --- |
| `isPresent` | false with no player. Not `noService` |
| `player` | a number for the player shown; a write names it |
| `name` | the player's own ("Music") |
| `title`, `artist` | the item playing; the artists joined with ", " |
| `state` | `playing`, `paused`, `stopped` |
| `canPlay`, `canPause`, `canGoNext`, `canGoPrevious` | what the player says it can do now |

The player shown is the last to start playing; when it goes, the one before it. With none seen to
start since the app began watching, the first playing one, then the first paused, then the first,
in the order of their bus names: so two apps can show different players until one starts playing.

The text is another app's: `name` is cut to 128 characters, `title` and `artist` to 256, control
characters become a space, the bidirectional controls go, and nothing left is `undefined`. The
value changes at most ten times a second: a change after a quiet moment shows at once, and those
that follow it within 100 ms are held to the end of the 100 ms, the last one winning.

`noService` when there is no session bus. `unknown` while a player is there that the helper has not
read (it did not answer, or more than 32 are there) and none of those read is playing.

A sandboxed app sees what its own bus shows it: its own player only, unless its manifest may talk
to the others'.

## Setting a value

```ts
// src/useSoundOutput.ts
import { controller } from "@rouge-kit/react";
import { sound, useSystemValue, useSystemWrite, type SystemRefusal } from "@rouge-kit/system";

export interface SoundOutputController {
  readonly volume: number | undefined;
  readonly isMuted: boolean | undefined;
  /** The last write's refusal, until the next write. */
  readonly refusal: SystemRefusal | undefined;
  readonly onVolume: (volume: number) => void;
  readonly onMute: (isMuted: boolean) => void;
}

export const useSoundOutput = controller(function useSoundOutput(): SoundOutputController {
  const output = useSystemValue(sound.output);
  const write = useSystemWrite(sound.output);
  const o = output.kind === "value" ? output.value : undefined;
  return {
    volume: o?.volume,
    isMuted: o?.isMuted,
    refusal: write.refusal,
    onVolume: (volume) => write.set({ volume }),
    onMute: (isMuted) => write.set({ isMuted }),
  };
});
```

A write is a request. The value shown stays the one read back, so a change made elsewhere and a
refused one show the same way. `useSystemWrite` gives `set`, `isPending`, and `refusal`, the last
write's, until the next:

- `{ kind: "refused", detail }`: the service said no, `detail` in its own words;
- `{ kind: "unavailable", detail? }`: nothing to write to (no service, no output, the tool
  missing), or the tool did not answer (`detail` says so);
- `{ kind: "invalid" }`: not a value the source takes (a volume outside 0 to 1).

A write made while another of its kind is waiting replaces it: dragging a slider sends the last
value, not every one, and a mute between two volume changes still happens.

A press on the player names the player it was made on, and is `superseded` if another is shown by
then: a pause pressed as the shown player changes pauses nobody. A play replaces a waiting pause
(or play); skips count, up to eight waiting. A press the player says it cannot do is refused at
once, in the helper's words.

```ts
// src/useNowPlaying.ts
import { controller } from "@rouge-kit/react";
import { player, useSystemValue, useSystemWrite, type MediaPlayer } from "@rouge-kit/system";

export interface NowPlayingController {
  /** The player shown, or undefined with none (or none known). */
  readonly player: MediaPlayer | undefined;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
  readonly onPrevious: () => void;
}

export const useNowPlaying = controller(function useNowPlaying(): NowPlayingController {
  const value = useSystemValue(player.current);
  const write = useSystemWrite(player.current);
  const p = value.kind === "value" && value.value.isPresent ? value.value : undefined;
  const press = (action: "play" | "pause" | "next" | "previous") => {
    if (p?.player !== undefined) {
      write.set({ action, player: p.player });
    }
  };
  return {
    player: p,
    onPlayPause: () => press(p?.state === "playing" ? "pause" : "play"),
    onNext: () => press("next"),
    onPrevious: () => press("previous"),
  };
});
```

## What runs

The values come from the framework's helper, `kit-system` ([kit/system](../../system/README.md)),
one process per family (`power`, `sound`, `player`), started at the family's first watch and ended after
its last. An app that reads no source starts nothing and loads nothing more. A helper that ends shows its
values as unknown, and is started again after a pause.

The helper is found through `KIT_SYSTEM_HELPER`, else beside the framework's native module
(`KIT_ADDON`), else, in a checkout, in `kit/system/target/release`. Not found, the values stay unknown, and the app's
standard error says why, once.

## Checks

`npm test -w @rouge-kit/system`: first the package's typecheck (the node tests run with type
stripping, which checks no type), then the helper's processes as the package runs them, with a stand-in
helper (`test/fakeHelper.mjs`), and the values read from its lines. The helper with an app's side
(Node with this package, its wakeups at rest) is checked by `kit/system/tests/power.py`.
