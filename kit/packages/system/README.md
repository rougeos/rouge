# @rouge-kit/system

System values for a TSX app: the battery (its history, its charge limit and the last sleeps), the sound output, automatic brightness, the media player shown, the
person's Documents, Downloads and Projects folders, the apps that run, how each of their starts ended, and
where the disk's space is. Each is
a typed source, read with
`useSystemValue` (and the output and the player set with `useSystemWrite`) in a controller hook of
the app's own (D209, [docs/app-structure.md](../../docs/app-structure.md)), so a canvas entry
fakes the controller and shows the screen in any state with no service running. The design is
D228; the study is [docs/proposals/system-values.md](../../docs/proposals/system-values.md).

Plain calls are here too: `appFolders()`, [the app's own folders](#the-apps-own-folders), `appHelper()`,
the path of [the app's own compiled program](../../docs/app-helper.md), and
`callService` and `followService`, [calls to the system's own services](#calling-a-service-of-the-systems), and
`openServiceStream`, [a call that becomes a stream](#a-call-that-becomes-a-stream).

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

### `keyboard.settings`

What the person has chosen for their keyboard, read and written
([the file and its rules](../../../desktop/system/README.md#keyboard)). An app needs none of this to follow the
choice. `noService` where there is no helper.

- `shortcutKey`, the key for shortcuts: `command` or `control`; `undefined` is not set, which is Command.
  `set({ shortcutKey: "control" })`, and `undefined` puts it back.
- `methods`, the ways to type that they have added, in their order: `{ typing: "korean" }`,
  `{ typing: "pinyin" }`, `{ layout: "ch", variant: "fr" }`. The account's own layout is always there, before
  them, and is not in the list. `set({ methods })` writes the whole list. The desktop passes over a layout
  for now (T1797).
- `isForgettingWords`: `set({ isForgettingWords: true })` has the methods forget the words that they
  learned from the person, and it is `true` until that is done. For Settings alone.

### `keyboardLayouts`

The keyboard layouts that the system has, each with its variants and its name: `layout` (`ch`), `variant`
(`fr`, or `""`), `name` in the app's language ("Französisch (Schweiz)"), and `englishName`. Where the list
has no translation, `name` is the English one. It starts no process: the list and one language's
translations are files of the system's, read once, at the first use.

`layoutName(layouts, keyboard)` is the name of a saved layout, as `accounts.list` has an account's own or
`computer.keyboard` the computer's. It is `undefined` for a layout that the system does not have, so say
something else there, such as "Your account's layout".

```tsx
const layouts = useSystemValue(keyboardLayouts);
const name = layouts.kind === "value" && saved !== undefined ? layoutName(layouts.value, saved) : undefined;
```

These are the names that the menu bar shows for someone with several ways to type. `noService` on a Mac.
In a sandbox it is the list of the app's runtime, if that has one: not meant for an app there.

### `screen.settings`

When the screen locks by itself, read and written ([the file and its rules](../../../desktop/system/README.md#screen)).
It is `screenLock.settings`: `lockAfter`, seconds from 30 to 86400 or `"never"`; `undefined` is not
set, which is 600. `set({ lockAfter: 300 })`, and `undefined` puts it back. `noService` where there is
no helper.

### `network.settings`

Whether the desktop looks for a sign-in page after joining a network, read and written
([the file and its rules](../../../desktop/system/README.md#network)). It is `networkSettings`, apart from
`network`, which is what the network service says.

| Value | |
| --- | --- |
| `value`, `isSignInCheckOn: true` | the person has left it on, or has never chosen |
| `value`, `isSignInCheckOn: false` | off: nothing is asked by itself |
| `unknown` | not read yet, or the choice cannot be read: ask nothing, and show it as not known |
| `noService` | no helper: in a sandbox, and on a Mac |

`set({ isSignInCheckOn: false })` changes it. `done` confirms the write alone: show what the source
says. `refused` (a full disk, a folder that cannot be written) and `unavailable` (the file cannot be
read, another writer holds it, no helper) leave the choice as it was.

### `appearance.settings`

What the person has set for how the system looks and moves, read and written
([the file and its rules](../../../desktop/system/README.md#appearance)):

| Field | |
| --- | --- |
| `colorScheme` | `dark` or `light`; `undefined` is no preference |
| `accentColor` | `#rrggbb` |
| `accentFollowsWallpaper` | the accent takes the wallpaper's color; `undefined` is nobody has chosen, as `false` |
| `contrast` | `high` or `normal` |
| `isMotionReduced` | |
| `isColoringOtherApps` | our colors in the apps built on libadwaita, for those opened from then on |

A write changes one of them (`set({ contrast: "high" })`), and `undefined` puts it back to the default.

While `accentFollowsWallpaper` is true, the computer gives the accent its color with each picture
chosen, by any app, and turning it on matches the present picture at once. Turning it off keeps the
color. **Any write of `accentColor` turns it off**, also of the color there is. A picture with no
clear color, and the gradient, leave the accent as it is
([how a picture's color is found](../../../desktop/system/README.md#the-accent-that-follows-the-wallpaper)).
An app needs none of this to look right: the settings portal tells it. It is `noService` where there
is no helper: in a sandbox, and on a Mac. A stand-in for this source and the next comes with
`startFakeComputer` (`@rouge-kit/system/testing`): `appearance`, `wallpaper`, and `pictureAccents`,
the color of each picture's path.

### `wallpaper.settings`

The picture behind everything, read and written
([the file and its rules](../../../desktop/system/README.md#wallpaper)). `picture` is the path of the desktop's own
copy, to show it with `Image`; `undefined` is the desktop's gradient. `choice` is `picture`,
`gradient` where the person has chosen it, or `undefined` where nobody has chosen.

`set({ picture: "/home/ann/Lake.jpg" })` takes a picture, by its path or by the path's bytes
(`Uint8Array`), and `undefined` goes back to the gradient. It is `done` once the desktop has its copy
and has drawn it once. `refused` leaves the wallpaper as it was, and its `detail` is a
`WallpaperRefusal`: `notFound`, `notAFile`, `notReadable`, `noSpace`, `tooLarge`, `unsupported`,
`damaged` or `outOfTime`. A page has a sentence for each. `noService` where there is no helper: in a
sandbox, and on a Mac.

### `power.battery`

The machine's battery, as the power service sums it up (`Battery`):

| Field | |
| --- | --- |
| `isPresent` | false on a machine with no battery. The service runs and says so: not `noService` |
| `percentage` | 0 to 100 |
| `state` | `charging`, `discharging`, `empty`, `full`, `notCharging` (on power, not charging: a charge limit) |
| `timeToEmpty`, `timeToFull` | seconds, in whole minutes |
| `health` | the battery's capacity now against its design, 0 to 100, where the hardware says it |
| `chargeCycles` | where the hardware says it |
| `warning` | how low the power service says it is: `none`, `low`, `critical`, or `action` (it is about to suspend or shut down) |

A change shows at once: nothing is polled. Where the service does not say whether there is a battery,
the source is `unknown`, never "no battery".

### `power.history`

The battery's level over the last seven days (`BatteryHistory`), as the power service keeps it, over
restarts too:

| Field | |
| --- | --- |
| `isPresent` | false on a computer with no battery, and `points` is empty |
| `points` | the oldest first, each `{ at, level, state, isAfterGap }`; empty where nothing is kept yet |

`at` is milliseconds since 1970, as `Date.now()` counts, `level` 0 to 100, and `state` as the
battery's. Every point is one the service took: none is made or averaged. Of several within five
minutes with one state, the last is kept.

- **`isAfterGap`: draw nothing between that point and the one before.** The service was not watching
  (the computer was off, or the service was), or the clock was changed.
- **No new point is no gap:** the service keeps a point when the level changes. **A sleep is not
  marked as a gap** here: `power.sleeps` says when the computer slept.
- It holds the first battery that powers the computer, and only while it is watched.

An app asks for a span and a number of points with `batteryHistoryOver`, which cuts the span into so
many parts and gives the last point of each part that has one:

```ts
const history = useSystemValue(power.history);
const day = history.kind === "value" ? batteryHistoryOver(history.value, { seconds: 24 * 3600, points: 48, now: Date.now() }) : undefined;
```

### `power.chargeLimit`

Whether the battery can stop charging short of full, to last longer (`ChargeLimit`):

| Field | |
| --- | --- |
| `isPresent` | false on a computer with no such limit, with no battery too: show no switch |
| `isOn` | |
| `start`, `end` | percent: charging starts again below `start` and stops at `end`, while on. `undefined` where the service does not say |

`useSystemWrite` turns it on and off (`set({ isOn: true })`); the percents are the system's, not the
app's to choose. `done` once the service reads back so; `refused` with its words; `unavailable` with
no limit or no service (nothing was sent); `unknown` with no answer. The power service lets the person
at the screen do it with no password, and refuses a session that is not in front. The choice is the
computer's, for every account, and is kept over restarts.

```ts
const limit = useSystemValue(power.chargeLimit);
const { set, refusal } = useSystemWrite(power.chargeLimit);
const isShown = limit.kind === "value" && limit.value.isPresent;
```

`noService` of the three that follow the power service means that none runs or can be started.

### `power.sleeps`

The last sleeps (`readonly SleepRecord[]`), the oldest first, from the system's record of them (at
most 100):

| Field | |
| --- | --- |
| `from`, `to` | milliseconds since 1970; `to` is `undefined` for a sleep that never came back, and where the clock was set back during it |
| `end` | `woke`; `failed`: it was refused and did not sleep; `lost`: it never came back (the battery ran out, or the power button was held) |
| `levelBefore`, `levelAfter` | 0 to 100; `undefined` with no battery, or where it did not say |
| `isOnMainsBefore`, `isOnMainsAfter` | true on a computer with no battery |

An empty list is no sleep yet. `noService` where there is no record: on a Mac, and in a sandbox.
A line of the record that cannot be read is left out, and so is one from before the clock was set
back, at a time that a later sleep says again. It starts no helper.

```ts
const sleeps = useSystemValue(power.sleeps);
const last = sleeps.kind === "value" ? sleeps.value.at(-1) : undefined;
// What it used, of a sleep on the battery alone.
const used = last?.isOnMainsBefore === false && last.levelBefore !== undefined && last.levelAfter !== undefined
  ? last.levelBefore - last.levelAfter : undefined;
```

**In a test,** `startFakeBattery()` of `@rouge-kit/system/testing` stands in for the four `power`
sources. Each is given as the app gets it, so that every answer has its case, and `result` says how a
write of the limit ends:

```ts
const fake = await startFakeBattery({
  history: { kind: "value", value: { isPresent: true, points: [] } },
  chargeLimit: { kind: "noService" },
  sleeps: { kind: "value", value: [] },
  result: "refused",
});
await fake.set({ chargeLimit: { kind: "value", value: fakeChargeLimit } });
fake.writes(); // [{ isOn: true }, …]
await fake.stop();
```

A canvas entry fakes the controller (D209), with `fakeBattery`, `fakeBatteryHistory(now)`,
`fakeChargeLimit` and `fakeSleeps(now)` for what it holds.

### `sound.output`

The default sound output (`SoundOutput`), which `useSystemWrite` also sets:

| Field | |
| --- | --- |
| `isPresent` | false when the sound server has no default output. Not `noService` |
| `name`, `kind`, `number` | what names it, as for a device of the list below; show `soundDeviceName(output)` |
| `volume` | on the scale volume controls show: 1 is full, above 1 amplified |
| `isMuted` | |

`noService` when no sound server or session manager answers. `unknown` too when the server holds
more outputs than the helper keeps (256) and the default is one it did not keep.

### `sound.devices`

The outputs and inputs there are (`SoundDevices`: `outputs` and `inputs`), each with its `id`,
`name`, `kind`, `number` and `isDefault`. `useSystemWrite` chooses one, `{ output: id }` or `{ input: id }`; the
session manager keeps the choice, over a restart too, and returns to a device that comes back. A
device that comes or goes shows at once. A socket with nothing connected is not in `outputs` or
`inputs`, unless it is the default; it is in `disconnectedOutputs` or `disconnectedInputs`, to show
gray (it cannot be chosen: the write is `unavailable`). Plugging it in moves it over at once, with its
`id` and `number`. Both lists are left out where the system's helper does not name them: that is not
"none". For a canvas or a test, `fakeSoundDevices` (`@rouge-kit/system/testing`). Served only while watched.

**The name to show is `soundDeviceName(device)`**, the same in every app and in the person's
language; undefined where a device has no name. The base system gives a socket of the computer its
`kind` (`headphones`, `line-out`, `speakers`, `digital-output`, `digital-input`, `microphone`,
`headset-microphone`, `line-in`, `screen`, `built-in`), and `number` to the second and later ones that
would read the same: "Headphones", "Headphones 2". A display (but one that tells no name), and what is
connected by USB or Bluetooth, has a name of its own and no kind: its `name` is shown as it came, any
number in it. So is that of a kind that this version does not know. The shown name changes with the
language: it is for a person to read, and nothing is sorted, kept or found by it.

### `sound.levels`

What the output plays now, as four numbers from 0 to 1, low frequencies to high (`readonly
number[]`), some twenty times a second; nothing is written while it does not change. It is served
only while watched: the helper records what the output plays for as long as something watches it,
so watch it only while what it moves can be seen (`useSystemValue(undefined)` watches nothing).

### `player.current`

The media player shown (`MediaPlayer`), among the players on the session bus (the media player
interface, MPRIS), which `useSystemWrite` also presses:

| Field | |
| --- | --- |
| `isPresent` | false with no player. Not `noService` |
| `player` | a number for the player shown; a write names it |
| `track` | a number for its song; `player.artwork` names the song by it |
| `appId` | the id of the app behind the player; `undefined` where it is not known (below) |
| `title`, `artist` | the item playing; the artists joined with ", " |
| `state` | `playing`, `paused`, `stopped` |
| `canPlay`, `canPause`, `canGoNext`, `canGoPrevious` | what the player says it can do now |
| `canSeek` | whether it can go to a place in its track; never in a stream |
| `length` | the track's length in seconds; `undefined` for a stream, or where the player does not say |
| `position` | `{ seconds, rate, at }`: where the track was at `at` (the app's `performance.now()`), moving at `rate` (0 when it does not); `undefined` where the player does not say or did not answer in 2 s |

The player shown is the last to start playing; when it goes, the one before it. With none seen to
start since the app began watching, the first playing one, then the first paused, then the first,
in the order of their bus names: so two apps can show different players until one starts playing.

**Which app plays** is found from the process behind the player: a sandboxed app, or an app of the
image in its own unit. Any program can take a player's name and say it is another app, so what a
player says of itself is not passed on. For a program that is no app (one started in a terminal)
`appId` is `undefined`: show the track, and no app.

The text is another app's: `title` and `artist` are cut to 256 characters, control characters
become a space, the bidirectional controls go, and nothing left is `undefined`. The
value changes at most ten times a second: a change after a quiet moment shows at once, and those
that follow it within 100 ms are held to the end of the 100 ms, the last one winning.

`noService` when there is no session bus, or none that answers. `unknown` while a player is there that the helper has not
read (it did not answer, or more than 32 are there) and none of those read is playing.

The position is a point in time, not a running count: a new one comes with each change of track,
state or rate and each seek, and none while the track merely plays on. The app advances it
itself with `mediaPositionAt(position, length, performance.now())` (the position moved on at its
rate, within 0 and the length), and only while it draws it: a timer that runs while the row is on
screen, at the step its text needs (a second for "1:23"), and stops with it, so that a playing
track costs an app that does not show it nothing. `at` is stamped once, as the helper's line
comes, on the app's own clock, and kept with the value: a component that mounts later advances
from the same moment, and no clock is shared with another process. A new track's position is
never the last one's.

What the app cannot know: a player that plays but does not move (buffering) says nothing, so the
position is ahead in the app until the player's next change or seek. Nothing guesses at it. A
length or position that cannot be (negative, not a number, past a week) is `undefined`, never
passed on.

A sandboxed app sees what its own bus shows it: its own player only, unless its manifest may talk
to the others'.

### `player.artwork`

The picture of the song that `player.current` shows (`MediaArtwork`):

| Field | |
| --- | --- |
| `player`, `track` | the player and the song it is of, by their numbers in `player.current` |
| `pixels` | `{ width, height, rgba }`, 128 by 128, as `decodedImage` takes them; `undefined` for none |

- **Show it only when its `track` is the song's.** The song comes first and its picture after:
  usually well within a second, but a browser may name one 2 seconds into the song.
- **None is not told apart** from one that has not come yet. An app shows its own stand-in for both.
- While the song is the same, its picture stays until another has come.
- It is asked for only while this source is watched, since each picture starts a program. So watch
  it where it is drawn, and nowhere else.
- What gives a picture: a player that sends it inside its message, and a sandboxed app that names
  a file of its own. A web address, or a file elsewhere, gives none for now.

### `apps.names`

The apps installed (`AppNames`), their names and their icons, for showing which app a window is of:

```tsx
const installed = useSystemValue(apps.names);
const name = installed.kind === "value" ? installed.value.names.get(window.appId) : undefined;
```

- `names` is a map from an app's id, as its window gives it, to its name: our apps' as they declare
  it, any other's from its desktop entry, in the session's language. At most 64 characters.
- `icons` is a map from the same ids to the icon's file (`AppIconFile`): its `folder`, its name in
  it, `file`, and a `stamp` that is another when the file is. An app with no icon is not in it. Draw it
  with `<AppIcon>` of `@rouge-kit/components`. The file comes from the app: nothing else may open it
  but by `openRegularFile`, or decode it but by `readPicture`.
- `apps` has each app once, by its own id: `isSystem` for one of the image, `isUnlisted` for one
  that a list of apps to start leaves out, and `staysWithoutWindow` for one of ours that declares
  `kit.runsWithoutWindow`. The two maps above have the other ids of its windows too, so never make a list of
  them.
- An app installed, renamed or removed while yours runs is a new value, a moment later.
- An id that is not there has no name to show. Show the whole id: a part of it could read as another
  app's name.
- **Show it, never trust it.** The id of a program in no sandbox is what its window says of itself, and
  an app outside the image names itself. Decide nothing by either.
- `noService` never comes. `unknown` until the image's apps are read, a few milliseconds after the
  helper starts. The first value holds those alone; the other apps' names come in the next, at most
  100 ms later. `isWhole` is false until every place was read, and stays so where one
  never answers. Take no app for removed before it is true.

### `folders.standard`

The person's Documents, Downloads and Projects (`StandardFolders`, D407), as their account's
settings name them (`user-dirs.dirs` in `XDG_CONFIG_HOME`, the file every toolkit reads):

| Field | |
| --- | --- |
| `documents`, `downloads`, `projects` | the folder's path from Files (`$HOME/files`, exported as `FILES_FOLDER`), exactly as on disk: `"Documents"`, `"Work/Incoming"`; `undefined` for none |

A path is given only for a directory that is there now, strictly inside Files. None is: no file, no
line for it, a folder missing or that is not one, Files itself, a place outside Files. A folder is
never guessed by its name: an older account with no file has none, whatever its Files holds.

- **Links are followed**, and the path is the real folder's: with `Downloads` a link to
  `Work/Incoming`, it is `"Work/Incoming"`. A link leading outside Files is none.
- **A name that is not UTF-8** makes the path a `Uint8Array` of its bytes, not a string: a string
  with replacement characters would name another folder. `typeof path === "string"` tells them
  apart.
- **Two of them may be one folder.** The app decides how to show that.
- **Changes are followed** while it is watched, within about 0.1 s: the file, the folders, any
  folder or link on the way. A folder being replaced may be none for a moment.
- `unknown` until the first read is over, so a screen draws before it and never waits; never
  `noService`.
- **`projects` is the newest of the three** (`XDG_PROJECTS_DIR`): an account whose file was written
  before it has no line for it, and gives none though a folder of that name may be there. The app
  decides what to do then.
- There is no translated name in it.

```ts
// src/useStandardFolders.ts
import { controller } from "@rouge-kit/react";
import { folders, useSystemValue, type StandardFolders } from "@rouge-kit/system";

export interface StandardFoldersController {
  /** Undefined until they are read. */
  readonly folders: StandardFolders | undefined;
}

export const useStandardFolders = controller(function useStandardFolders(): StandardFoldersController {
  const standard = useSystemValue(folders.standard);
  return { folders: standard.kind === "value" ? standard.value : undefined };
});
```

What it does not see: a change in a directory the app may not read, or once the system has no
watch left to give. What was there at the last read then stays until another change is seen.

On macOS, where all of an app's folder watches share one stream of the system's, a change made
within about 50 ms before another part of the app starts or ends a folder watch may also be missed,
until another change is seen.

### `apps.running`

The apps that run in the person's session, and what each uses now (T788): a list, by id, of

| Field | |
| --- | --- |
| `id` | the app's id: the name of its desktop entry's file, without `.desktop` |
| `cpu` | processor time since the last reading; 1 is one core kept busy, so an app on several cores passes 1 |
| `memory` | bytes held, without the files the system keeps in memory and can drop |

It is read from the control groups that the service manager keeps for the session's apps, about once a
second and only while it is watched. It changes nothing, and names no process and no command.

- **`cpu` and `memory` are each `undefined` where they are not known,** never 0: at an app's first
  reading there is nothing to count `cpu` from, and a small app that has just started may have no
  `memory` for a second or more, until the kernel has counted it.
- **An app of several units is their sum** (two windows started apart, a terminal's). While one of them
  is not known, neither is the sum: a unit that joins leaves the app's `cpu` unknown for one reading.
- **An app that ends is gone at the next reading;** started again, it is counted from nothing.
- **An id may have no desktop entry:** a program that was removed as it ran, or that no entry names.
  Names and icons are not here.
- **An app that has not started is not here** (T2649): while the desktop still asks the person what it may
  do, only Flatpak's own program runs. That launch adds nothing, also beside another copy of the app.
- **For showing only.** A program outside a sandbox can take any app's name (D183): decide nothing by it.
- What an app runs outside a unit of its own (the desktop's parts, a service) is not listed.
- `noService` where the session's units cannot be read: in a sandbox, and on a Mac.

```ts
// src/useBusyApps.ts
import { controller } from "@rouge-kit/react";
import { apps, useSystemValue, type RunningApp } from "@rouge-kit/system";

export interface BusyAppsController {
  /** Undefined until they are read, and where they cannot be. */
  readonly apps: readonly RunningApp[] | undefined;
}

export const useBusyApps = controller(function useBusyApps(): BusyAppsController {
  const running = useSystemValue(apps.running);
  return { apps: running.kind === "value" ? running.value.filter((app) => (app.cpu ?? 0) > 0.5) : undefined };
});
```

### `statusIcons.items`

For the desktop's bar alone (T2301): the icons that apps ask to have there, `icons`, the oldest first. While
it is watched, the session's apps are told that there is a place for them.

`isWhole` is false for the first ten seconds or so after the desktop has come back: an app that is not here
then may still have an icon. Nothing may be decided by an icon's absence before it is true. Each `StatusIcon`:

| Field | |
| --- | --- |
| `id` | a number, never given again |
| `appId` | the app's id, found from its sandbox. Name the icon by it |
| `title` | what the app says of it: any words, another app's name included. Shown beside the app's name, never in its place |
| `state` | `active`, `attention`, or `passive`: nothing to show now |
| `picture` | its pixels, a square of at most 48, or `undefined` |

`unknown` while another program has the name that apps look for: what runs is then not known, and nothing may be
decided by it. `noService` on a Mac. What is read and what is bounded is in the
[helper's README](../../../desktop/system/README.md#statusicons).

### `apps.runs`, and `forceQuit`

How each start of an app goes, and how it ended (T662), as the service manager says it: `runs`, those that
are not over, and `ends`, those that ended by themselves while this was watched. It is for the desktop, which
says of an app that it quit unexpectedly or could not open.

| Field | |
| --- | --- |
| `id` | the app's id, as in `apps.names` |
| `start` | the manager's own id of this start, which no other ever has |
| `state` (in `runs`) | `starting`, `running` or `ending`. A Flatpak's start stays `starting` until its sandbox is there, however long the person takes to answer what it may do |
| `isSandboxed` (in `runs`) | it is Flatpak's sandbox that runs, by its unit's name |
| `sandbox` (in both) | of a start from a desktop entry: the Flatpak app whose sandbox it runs, whose windows are told under that id |
| `how` (in `ends`) | `fault`: it crashed, or was ended for the memory it held. `exited`: it went by itself |
| `status` (in `ends`) | what it exited with, or the number of the fault's signal |

- **An end that somebody asked for is not there:** a stop, a normal quit by a signal, a kill.
- **An end stays until the app's next start.** Only those seen while something watched are there: what failed
  before is not told, nor what fails while the helper is away.
- **An app may have several runs:** a copy beside it, or a sandbox with a unit of its own.
- **A start's `id` is its entry's, which may not be its windows'.** Flathub's LibreOffice Calc is started as
  `org.libreoffice.LibreOffice.calc`, and its windows are `org.libreoffice.LibreOffice`'s: `sandbox` says so.
- **`exited` says little alone.** Many programs end with a status that is not 0 when all is well. What it means
  goes by whether a window of the app came, which is not known here.
- `noService` in a sandbox and on a Mac. For showing only, as `apps.running` is.

`forceQuit(start)` ends one start, and no later one of the same app. The manager is asked to stop it, and does
not start it again; what is left after 2 s is killed. It answers `done` once it is over. The person loses what
the app had not saved, so call it on their own word alone. Once called it is seen through, even if this app ends.

```ts
const runs = useSystemValue(apps.runs);
const quit = () => {
  if (runs.kind !== "value") return;
  for (const run of runs.value.runs.filter((run) => run.id === id)) void forceQuit(run.start);
};
```

### `quit`

`quit(copies)` asks running copies of an app to quit (T1151): their windows are asked to close, so each app can
still ask about what is not saved. For the system's Task Manager: the desktop takes the order from no other app,
and only at the person's press.

```ts
quit<C extends Pick<AppCopy, "starts">>(
  copies: readonly C[], onKept?: (copy: C, answering: QuitAnswering) => void,
): Promise<readonly QuitAnswer[]>
type QuitAnswer = "asked" | "gone" | "noWindow" | "refused";
type QuitAnswering = "answering" | "notAnswering" | "unknown";
```

Give the copies as `apps.copies` has them. Each is named by `starts`, the units of its launch that run; never by
`start`, whose unit may have ended while the sandbox lives. One call for one press, so give a whole group at once
(64 copies at the most). There is one answer for each copy, in the order given.

| Answer | What it means |
| --- | --- |
| `asked` | A window of it is asked to close. A copy that closed leaves `apps.copies`. |
| `gone` | None of its units runs any more. A later copy of the same app is left alone. |
| `noWindow` | It runs with no window that could ask. Only `forceQuit` ends it. |
| `refused` | No press, the screen is locked, the session is ending, or the caller is not Task Manager. |

`onKept` is called for a copy that stays open: its window stands some seconds with no question up (the person
said no, or the app is still saving), or its app does not answer. Its second argument is about that copy alone,
never about another copy of the app:

| `answering` | What it means |
| --- | --- |
| `answering` | It runs as it should: it may wait for the person, or be saving. |
| `notAnswering` | It hangs. Said within seconds, not after the wait above. Point to Force Quit; never do it for the person. |
| `unknown` | The desktop does not say (an older one). Say only that it is still open. |

It is called again when this changes, while the desktop still has the order: the app hangs after it was asked, or
goes on. So show the last call. Do not guess it from the time that has passed. An app that is paused as memory
runs out is not one that hangs. A hang is noticed when the desktop next asks the app: at the quit itself and at
the person's presses on it, so one that begins later and that nobody touches is not told. A call of `quit` for
another copy leaves this one's `onKept` as it is.

```tsx
const quitCopies = async (chosen: readonly AppCopy[]) => {
  const answers = await quit(chosen, (copy, answering) => setStays({ start: copy.start, answering }));
  setWithoutWindow(chosen.filter((_, at) => answers[at] === "noWindow"));
};
```

### `apps.copies`

The running copies of each app, for the system's Task Manager (T506, T2412): `copies`, one for each
launch. To read only: nothing is written to it.

| Field | |
| --- | --- |
| `id` | the app's id, as in `apps.names` |
| `start` | the manager's own id of the launch, which no other ever has; it stays for the copy's life |
| `starts` | the ids of the units' starts that are this launch and are not over; `start` is one of them until the desktop's unit ends |
| `isLaunchUnsure` | set where it cannot be told whether this is a launch of its own or part of another |
| `startedAt` | when the manager began it, milliseconds since 1970 |
| `name` | the app's name as the desktop saw it when this copy started |
| `isInstalled` | whether it runs the version that is installed now |
| `cpu` | cores kept busy over about the last second; 1 is one |
| `memory` | bytes, as `apps.running` counts them |

- **One launch is one copy.** A sandboxed app's launch has two units, the desktop's and the scope Flatpak
  makes. They are one only where the first one's process is in the second or started what is in it, never
  by their names or times. Flatpak's portal starts sandboxes for running apps and for themselves, and
  whose those are cannot be told.
- **A launch whose app has not started is no copy** (T2649), as above for `apps.running`.
- **Where any copy of an app has `isLaunchUnsure`, show the app's total** (`apps.running`) and count no
  copies.
- **What is not known is `undefined`,** never 0 and never a share of the total. A new copy has no
  `memory` for one reading and no `cpu` for two. The sum of the copies need not equal the app's total.
- **`name` is `undefined` where nobody saw the start:** it began before the desktop did, or while the
  desktop's program was starting again. The names are kept in the person's own runtime folder, which
  other programs of theirs can write: show it as text, and never choose what is acted on by it.
- **`isInstalled`** is, for a Flatpak, whether its commit is still the installed one; for another app,
  whether its desktop entry is the file it was when the desktop saw the start (an entry of the image
  cannot change while the computer runs). `undefined` where neither can be told.
- **No sandboxed app can read it:** it has neither the service manager nor the control groups, and gets
  `noService`. A program outside a sandbox could ask the manager itself.

### `brightness.automatic`

Whether the light around the computer sets the brightness of its display and its keys together
(`AutomaticBrightness`, T1137), which `useSystemWrite` also sets:

| Field | |
| --- | --- |
| `isPresent` | false on a computer that cannot. Not `noService` |
| `isOn` | the person's choice, as the power service has saved it |

```ts
// src/useAutomaticBrightness.ts
import { controller } from "@rouge-kit/react";
import { brightness, useSystemValue, useSystemWrite, type AutomaticBrightness, type SystemRefusal, type SystemValue } from "@rouge-kit/system";

export interface AutomaticBrightnessController {
  readonly value: SystemValue<AutomaticBrightness>;
  readonly isPending: boolean;
  /** The last change's refusal, until the next change. */
  readonly refusal: SystemRefusal | undefined;
  readonly onChange: (isOn: boolean) => void;
}

export const useAutomaticBrightness = controller(function useAutomaticBrightness(): AutomaticBrightnessController {
  const value = useSystemValue(brightness.automatic);
  const { set, isPending, refusal } = useSystemWrite(brightness.automatic);
  return { value, isPending, refusal, onChange: (isOn) => set({ isOn }) };
});
```

- **Show no control for `noService` and for `isPresent: false`.** They are found out within a moment, so
  leave its place empty while the first value is `unknown`.
- **`unknown` is never "off".** It comes again when the service is lost or starts again. Keep the row that
  is shown, disabled, until a value comes or `noService` does.
- **A refused change needs no undoing:** the value was the confirmed one all along. Say why in the page's
  own words: `refused` when the service could not save it, `unavailable` when it could not be asked (nothing
  was sent), `unknown` when it was asked and its answer was not seen.
- A change made elsewhere is a new value.
- When and how much is the service's. The levels, for sliders, are not a source yet.
- **It needs a power service that says whether the computer can** (`auto_brightness_capable`). One that
  does not leaves the value `unknown`.

In a test, `startFakePower` of `@rouge-kit/system/testing` is a stand-in for the service: `set` is a change
made elsewhere, `canSave: false` refuses the app's, `end` and `start` are the service going and coming back.
Start the app under test with its `folder` as `XDG_RUNTIME_DIR`. A canvas entry fakes the controller.

### `accounts.list`

The computer's accounts, as the accounts service writes them for the person the app runs as
([com.rougeos.Accounts](../../../os/accounts/com.rougeos.Accounts.varlink), "The file"): an
administrator gets everybody, anyone else their own account alone. It is read in the app's own
process, and one watch serves every window.

| Field | |
| --- | --- |
| `own` | the reader's account with `id`, `revision`, `signInName`, `displayName`, `isAdministrator`, `isSignedIn`, `hasAppDataChanges`, `maySwitchAppDataChanges`, `may`, and `language`, `moreLanguages`, `formats`, `keyboard`, `hasAdvancedProtection`, `hasDevMode`, `events`, `eventCounts`, `resetWaitsFor`, `privacy`, `isPersonalSetupDue` |
| `others` | everybody else, by sign-in name, with the fields through `may`, and `needsSignIn` |
| `isComplete` | false: somebody may be missing, and the screen says so |
| `canAdd` | whether the reader may add an account |

`may` lists what the reader may do with that account: `change`, `setPassword`, `newRecoveryKey`,
`remove`, `setAdministrator`, `setAppDataChanges`, `setAdvancedProtection`, `setDevMode`, `resetPassword`. Offer what is in
it and nothing else. A missing `resetPassword` says nothing about that person's advanced protection.

`events`, `eventCounts` and `hasAdvancedProtection` are the reader's own: shown nowhere but on that person's
page, and in no log or notice that others see. An event's `what` that this package does not know is `unknown`:
say that something about their account changed, not their password or recovery key. `privacyChanged` is a
line in the list of what happened and never an alert or a notice: its `isNew` is always false.

The saved languages and formats take effect at the next sign-in. `own.language` is the first
language, or `undefined` for the computer's. `own.moreLanguages` lists the rest in order.
`own.formats` is the locale for numbers, dates and paper. Older lists give an empty array for
`moreLanguages` and `undefined` for `formats`, which follows the language. If `displayName` is
unknown, the languages, formats and keyboard are also unknown until the person signs in again.

`hasAppDataChanges` is the saved value for that person's own app data in Files. Older lists omit
the field and read as off. `maySwitchAppDataChanges` says whether `may` includes `setAppDataChanges`,
permission to switch to the opposite value. This permission can change without a new revision.
In Files, use only `own` and check the latest `id`, `revision` and saved value before acting on a row.
If the reading goes away, discard the old row.

- **`unknown` and `noService` both mean that no row is shown.** A screen may say why; Settings
  treats them alike. A file that is missing, unreadable, of another version or not of the service's
  form is `unknown`, and the rows before it go at once: never an empty list in their place.
- **Draw this, never what a call said.** The service writes the file before it answers.
- **Replace what is drawn as a whole.** `may` and `isComplete` change with every revision as it was.
- A `displayName` is what a person typed: plain text, on one line, unchanged. Names are private:
  log none.

A test takes `startFakeAccounts` (`@rouge-kit/system/testing`); a canvas entry fakes the controller.

### Privacy answers and the personal setup

`own.privacy` is the person's own `isLocationOn`, `isUsageDataOn`, `areErrorReportsOn` and `place`, the city
they chose by hand (`city`, `name`, `latitude`, `longitude`). Each answer is true, false, or `undefined`:
never answered. **Whoever reads it treats `undefined` as off**; it stays apart so that a page can tell what
was asked. There is never a `place` with location on. All of it is private: no log line, error or notice
takes any of it. On a system from before these answers all four are `undefined`.

`own.isPersonalSetupDue`: the system made this account and its person has not finished their personal
setup. A word there that this package does not know is false. **A list that could not be read is `unknown`,
which is not false**: neither end the setup nor skip it then.

```ts
await accountsService.change({ revision, privacy: { isLocationOn: false, place }, isPersonalSetupDue: false });
```

- In `privacy`, name the answers to change. None goes back to never answered.
- `isLocationOn: true` takes the saved city away, so no `place` goes with it (the types refuse one).
  `place: "none"` takes the city away alone.
- A city while location is saved as on is refused as `locationOn`: give `isLocationOn: false` in the same
  call. A city of a wrong form is `value`, field `privacy`, and is not sent.
- `isPersonalSetupDue: false` ends the setup. Nothing makes it due again.
- On a system from before them a call that names `privacy` or `isPersonalSetupDue` is `notYet`, and nothing
  in it was done.
- After `notKnown`, read `accounts.list` before saying what happened. A stale revision is `changed`.

In a test, `startFakeAccounts(list, onCall, { isWithoutPrivacy: true })` is a system from before them.

### Checking the account before a file change

Keep `accounts.list` watched while work is pending. `current(accounts.list)` returns the last
observation. A change made in another process can already be in the file when that observation
still shows editing enabled. `await accounts.read()` starts a separate read immediately, even if
one is in progress. It returns an `AccountReading`. A checked list has `kind: "value"` and changes
reach every window watching the list.

The result is `{ kind: "unknown" }` if the watch is absent or lost, the read takes two seconds,
or another reading or a change notice supersedes it. A missing, unreadable or malformed file,
an unsupported version or a missing own row also gives `unknown`. Stop the action in all these
cases, even if the cached list still has a row.

In Files, keep the original `own` row from the person's confirmation. Cancel pending work in
all windows when that reading goes away, the account or revision changes, or editing turns off.
Check again after preparation, immediately before sending **each** file change.

```ts
for (const file of files) {
  const change = await prepare(file);
  const checked = await accounts.read();
  if (signal.aborted || checked.kind !== "value") return;
  const { own } = checked.value;
  if (own.id !== original.id || own.revision !== original.revision ||
      !original.hasAppDataChanges || !own.hasAppDataChanges) return;
  await sendChange(change);
}
```

Turning editing off and on can leave only a new revision. A canceled action stays canceled.
The account can still change between the read and dispatch. The OS checks revisions when
changing the setting. A file operation already sent can finish or fail. Keep its actual result.

### `storage.report`

Where the disk's space is, for the person signed in (`StorageReport`), as the system's account
service measures it (T803). `noService` means **no reading**, whatever the cause: no report was
ever there (a Mac, a Linux without the service, a sandbox), it is gone (the service stopped), it is
too old (over 30 s, also just after the computer wakes), or it is not understood. There is no last
known report: drop what was shown.

| Field | |
| --- | --- |
| `view` | `"own"`, or `"admin"` for an administrator |
| `capacity` | the disk's size |
| `used` | the person's own |
| `free` | what the person can write now |
| `shared` | unused space open to everyone signed in: an upper bound and no promise |
| `others` | the other accounts together |
| `system`, `kept` | the system; what is kept for updates |
| `accounts` | for an administrator only: each other account's `key`, `user` (undefined for a folder with no account) and what it `holds`. Undefined also where the list could not be read |

Each figure (`StorageFigure`) is `whole` (`bytes`; only here does 0 mean nothing), `partial` (at
least `bytes`, which may be 0, and a `reason`) or `missing` (a `reason`). A reason is `busy`,
`not-read` or `not-known` (one this package does not have yet). "Up to" `free` plus `shared` is
said only when both are whole. Nothing is filled in: an app draws what is not measured as that,
never as free or system.

A report replaces the one before it whole. Keep nothing of an earlier one, in state or in a cache:
when the view goes from `admin` to `own`, no line of an account may stay on screen. A report that
the service writes again unchanged gives no new value.

```ts
const report = useSystemValue(storage.report);
if (report.kind === "value" && report.value.used.kind === "whole") {
  report.value.used.bytes;
}
```

## Folders in the dock (`@rouge-kit/system/dock-folders`)

Which folders a person keeps in the dock, and one kept there or let go (T780, T2417):

```tsx
const kept = useSystemValue(dockFolders);
const standard = useSystemValue(folders.standard);
const isShown = kept.kind === "value";
const isKept = isShown && isInDock(kept.value, standard.kind === "value" ? standard.value : undefined, path);
// Chosen in the folder's menu:
const result = await keepInDock(path, !isKept);
```

- `path` is a `FolderPath` as `folders.standard` has it: from Files, the real path with every link followed,
  and its bytes where it is no text. A standard folder is given by its path too. The dock keeps it by its
  word, so that it follows the account's setting.
- `dockFolders` holds the list, in the dock's order, and tells each change. `noService` and `unknown` are no
  list: draw no line then. The check mark comes from it, not from the press.
- `isInDock` is right for two standard folders at one path, and for a folder that was kept before it became
  Downloads. Letting it go takes away both.
- `keepInDock` ends as `kept`, `letGo`, `full` (the dock holds 32), `notAllowed` (Files itself, outside it, on
  something mounted in it, or a path of more than 2,900 bytes), `notThere`, `noDock`, or `unknown`: it did not
  say, and the list has what is so. The dock tells the new list first and answers then, each over a connection
  of its own.
- A folder's menu in the dock has Remove from Dock, which lets it go as `keepInDock(path, false)` does;
  `dockFolders` tells that too.
- What is told is what the person keeps. A folder that is moved or renamed stays in it, and is out of the dock
  until there is one at its path again. Two changes close together may be told as one.
- The desktop's own program serves it, over a socket of its own in the person's runtime folder
  (`com.rougeos.Dock`, `desktop/apps/shell-dock/src/foldersService.ts`, which has its bounds). An app in a
  sandbox has no service there.

## External disks (`@rouge-kit/system/disks`)

**"It can be taken out" comes from `canBeTakenOut`, read when the sentence is drawn, never from how an
eject ended:**

```tsx
// Right: nothing of the disk is opening, open or closing at this moment.
{canBeTakenOut(state, attachment) !== undefined && <Text><Tr>You can take it out.</Tr></Text>}
// Wrong: somebody may have opened it again since.
{result.kind === "done" && <Text><Tr>You can take it out.</Tr></Text>}
```

`disks.state` (`useSystemValue`) is what the base's disk service (`os/services/disks`, T2034) tells
this person: `disks` (what is plugged in), `ejected` and `vanished` (the last 20 of each). `noService`
and `unknown` are not "no disks": say that disks are not available.

- A volume has no path here. No call takes one.
- `canBeTakenOut` gives the number of the eject that says so, or `undefined`. A notice that waits to
  be shown is shown only while the answer is still its number.
- `diskName` and `volumeName` make the words, the same in every app: the name in an isolate, its
  number when it is not 1, else its size and kind. Names are a stranger's text: log none, and put
  them into a message as a value. Printing a state does not show them.
- `wasWriting` is `no` when nothing was open for writing since the last eject that ended `done`,
  `yes` when the volume was being closed, and `notKnown` in every other case. Only `no` says that
  nothing was lost.
- A disk appears once its partitions are known, five seconds at most, so `notReadable` can be shown
  at once. (A disk whose partitions take longer than that may still turn readable.)

### Opening a volume, ejecting a disk

```ts
const opened = await disks.open(volume.volume);
if (opened.kind !== "opened") return opened;
// A folder of @rouge-kit/fs, proven to be of this opening: work from it, and close it.
const signal = opened.untilClosing();
const letGo = () => void opened.folder.close();
// Listened for before anything is awaited: an eject can begin during any await.
signal.addEventListener("abort", letGo, { once: true });
try {
  if (!signal.aborted) {
    // It lets go of itself on the same signal, and rejects where that aborted while it was made.
    const hold = await holdEntries(opened.folder, names, { signal });
    try {
      await act(hold);
    } finally {
      await hold.release();
    }
  }
} finally {
  signal.removeEventListener("abort", letGo);
  // Done with the folder, however it ended. A second close does nothing.
  await opened.folder.close();
}

const ended = await disks.eject(disk.attachment);
```

- `disks.open` ends as `opened`, `refused` (with its reason), `notOpened`, `unavailable` (nothing was
  done) or `notKnown`. The interface's three steps are inside it.
- `opened.untilClosing()` is asked for at each use, never kept: it gives the signal for what is held
  from then on. It aborts when an eject begins (or ended without that being seen), when the volume
  goes and at `folder.close()`; after a `busy` end it gives a new one. **At the abort, let go of what
  no running call uses**: a folder or a file that stays open makes the eject `busy`. A running copy
  takes no such signal. Do not use `releaseHeld` for a disk: it lets go in every window, of what was
  chosen since too. After `busy`, `disks.open` gives the same opening again.
- `disks.eject` takes a whole disk and has no limit in time. It ends as `done`, `busy` (with the
  volumes still held, and in `heldBy` the other accounts that hold one), `gone`, `failed` (`isAfterSleep`), `refused`,
  `unavailable` or `notKnown`. An eject that was in the list before the call is never its end.
  Aborting `signal` ends the wait, not the eject. There is no "force".
  The end is the newest one for that disk, which may be a later eject's than the one the call
  began: it does not say whose request succeeded.
- A test plays the service with `startFakeDisks()` (`@rouge-kit/system/testing`): `plugIn`,
  `unplug`, `setOthers`, `otherEjects`, `setBusy`, `failNextEject`, `holdEject`, `holdCall`,
  `holdState`, `loseReply`, `setRest`, `setTakingOut`, `restart`. `startFakeDisks({ isOlderService: true })` is
  the service without rests, which gives a disk to one person at a time.
- On a built system: `test/disksTrial.mjs`.

### Several people at one disk

Where the service allows it, several signed-in accounts have one disk open together, each after an
`open` of their own. The state is one person's view: a volume that only somebody else has open is
`closed`.

- `alsoOpenFor`: everybody else who has the disk open. While it is not empty, `canBeTakenOut` is
  undefined: say neither "free" nor "in use".
- `isUsedByAnother`: only of a service where people cannot share. The disk is theirs alone, lists no
  volumes and everything asked of it is refused (`inUse`). `alsoOpenFor` names them there too.
- `askedByOther`, on `closing`, on an entry of `ejected` and on each end of `disks.eject`: somebody
  else asked for the eject.
- `heldBy`, on an entry that ended `busy` and on the `busy` end of `disks.eject`: the others who hold
  a volume. After such an end the volumes that nobody holds are closed for everybody, so `disks.open`
  gives a new opening.

Each of these is an `AccountName`: `name.text` is the account's `signInName` in `accounts.list`, where
the name to show is. Where it is not found there, show `isolated(name.text)`. Log neither.

```ts
const others = disk.alsoOpenFor.map(({ text }) => list.others.find((a) => a.signInName === text)?.displayName ?? isolated(text));
```

In a test, `setOthers(attachment, [{ name: "bob", holds: [volume] }])` says who else has the disk, and
`otherEjects(attachment, "bob")` is their eject.

### Can it be taken out, and volumes that rest

Each disk has `takingOut: { now, since, why }`. `now` is `safe`, `notSafe` or `notKnown`, and only
`safe` is a yes. An older service, a newer word and a file older than one already read are
`notKnown`. What was said for an earlier `since` is over.

**Before a sentence such as "Safe to unplug" is drawn, ask `disks.isSafeNow(attachment, since)`**, with
the `since` of the state that it is made from. `disks.state` is a watch, which can be late, and
somebody else at the computer may have opened the disk a moment before.

```ts
import { useEffect, useMemo, useState } from "react";
import { controller } from "@rouge-kit/react";
import { disks, type Disk } from "@rouge-kit/system/disks";

/** Whether the disk's file still says `safe`, asked once for the showing that calls it. */
export const useIsSafeToUnplug = controller(function useIsSafeToUnplug({ attachment, takingOut: { since } }: Disk) {
  /** A new question for each disk and number: the answer to an earlier one is never taken for it. */
  const question = useMemo(() => ({ attachment, since }), [attachment, since]);
  const [confirmed, setConfirmed] = useState<typeof question>();
  useEffect(() => {
    let isOver = false;
    void disks.isSafeNow(question.attachment, question.since).then((isSafe) => {
      if (isSafe && !isOver) setConfirmed(question);
    });
    return () => {
      isOver = true;
    };
  }, [question]);
  return confirmed === question;
});
```

The sentence is a component of its own, which draws nothing until the hook says yes. It is mounted
anew for each showing:

```tsx
{disk.takingOut.now === "safe" && <SafeToUnplug key={`${disk.attachment}:${disk.takingOut.since}`} disk={disk} />}
```

- An answer is for one showing. Take the component away when the state is no longer `safe`, when the
  place that shows it is hidden, and when the disk is opened again; the next showing asks for itself.
  One that stays while it is hidden is not asked again when it is shown. A hook of your own must not
  keep the answer by its number alone: a disk that comes back under a late watch has the same one.
- It reads the file once more. The answer is yes only for `safe` with the same `since`. No disk
  service, an older one and a file older than one already read are each no yes.
- It says nothing of the next moment: go on following `disks.state`, which takes the sentence away.
- In a test, `holdState()` keeps what follows `disks.state` from being told anything until `release()`,
  while the file and the calls go on. `setOthers` meanwhile is somebody else who opens the disk.

The service closes a volume that nobody has used for a few seconds, so that the drive can be pulled
out without an eject. It does so only where **every** `open` of the opening said `canRest: true`. A
volume's `rest` in the state is `soon`, `closed`, `other` (a newer word) or absent.

Who only looks (a list of files, a preview) lets go at a rest:

```ts
const opened = await disks.open(volume, { canRest: true });
if (opened.kind !== "opened") return opened;
const signal = opened.untilRest(); // a rest, and also an eject
signal.addEventListener("abort", () => void opened.folder.close(), { once: true });
// Later, when the state shows the same opening with no `rest`: it was given up.
const next = await opened.again(); // no Open; a new folder, with signals of its own
```

- `again()` looks once. `resting`: the file says `soon`, so ask when `rest` is gone. `rested`: it was
  closed for the rest, or a newer word was seen, so `disks.open` at the person's next use, never by
  yourself. `refused` (`gone`, `closing`, `inUse`) and `notOpened` as they say.
- A handle from `disks.open` while a rest is being tried is not aborted for that try: its open folder
  is a use, and the rest is given up.
- **What a person works with** (an open document, a copy) takes its own `disks.open`, keeps that
  folder open, listens to `untilClosing()` alone and never to `untilRest()`. Say `canRest: true` there
  too: without it the opening never rests, also after the work has ended. Closing one opened volume
  touches no other. For a document that is only read by name, `keepFor` below does this.

### A document that is open

An app that reads a document by name again later, holding nothing open between (a viewer that reads a
page at a time), says that it is open, once for each document:

```ts
const kept = disks.keepFor(path); // at once; do not wait for kept.held before showing
// When the document is closed:
await kept.release();
```

- On an open volume of an external disk it holds that volume, so the drive does not rest. Anywhere
  else, and where there is no disk service, it holds nothing and asks nothing.
- `held` says which: `notNeeded`, `kept` or `notKept` with the volume. None is an error for the app:
  open the document all the same.
- It never wakes or opens a closed volume. Where the drive rested before the document was opened, or
  the volume's mount is gone, `held` is `notNeeded` and the app's own read of the path fails, as for
  any file that is not there.
- **A file dragged into another app's window** is not handed over by anything that could hold its
  drive. The app the drag starts in holds it with `keepFor` from the start of the drag until a little
  after the drop.
- An eject goes through as without it: the hold lets go when the disk begins to be ejected, and takes
  the volume again if the eject ends `busy`. It also lets go at a word about rest that is newer than
  this client.

## Bluetooth (`@rouge-kit/system/bluetooth`)

The client of the base's Bluetooth service (T2252, `os/services/bluetooth`). The service answers the
person at the screen outside a sandbox, and the setup of a new computer (keyboards and pointers only).
The service is not on any image yet.

- `bluetooth.state` (`useSystemValue`): `hasAdapter` and `isOn`, from a file, for an icon.
- `bluetooth.details`: the power, `offLeavesNoKeyboard` and `offLeavesNoPointer`, and the devices in
  the service's order. It is followed only while something reads it, so read it where the menu or the
  window is drawn. `unknown` and `noService` are never "no devices". After a break it comes back by
  itself.
- `bluetooth.setPower`, `connect`, `disconnect`, `forget`: each ends once, as `done`, `refused` (not
  accepted), `unavailable` (cannot be done now) or `notKnown`. Nothing is sent again by itself. Show
  what `details` says, never what a call said. A `done` waits until `details` shows it, a second at
  most.
- `useAddDevice(onPairingEnd)`: pairing, for as long as the component is on screen; leaving cancels
  everything. `state` is `asking`, `open` (searching, `found`, `pairing` with its question, `ended`) or
  `ended` with a reason. `pair`, `answer` (`gone`: say nothing), `cancel`, `searchAgain` (after an end it
  asks anew: call it on a press only) and `close`. `onPairingEnd` hears each end of a pairing once.
  Count no time: the service says when a question has ended.
- Read `may`, `isLastKeyboard` and `isLastPointer`; do not work them out.
- `deviceName` makes the words for a row: the name set apart, or the word for its kind where it gives
  none, and its number when that is not 1. `quotedDeviceName` is for inside a sentence, with the name in
  the language's quotation marks. Put either into a message as a value.
- A name is a stranger's text: log none. Printing a state does not show them.
- A canvas entry or a test plays the service with `fakeBluetooth()`
  (`@rouge-kit/system/bluetooth/testing`, no Node module); `startFakeBluetooth()` in
  `@rouge-kit/system/testing` puts the same behind a real file and socket.
- On a built system: `test/bluetoothTrial.mjs`.

## Development environments (`@rouge-kit/system/environments`)

The client of the base's environments service (spec 43; T2357, T2871), in two parts: the environments
themselves, for Terminal and Settings, and [their links to apps](#apps-linked-to-development-environments).

The service answers the person's programs outside a sandbox, and Terminal. Terminal may call `read`,
`newSession` and `waitForSetup`, and follow `developmentEnvironments.list`; all else is refused to it
(`notAllowed`), links too.

### What there is

- `developmentEnvironments.list` (`useSystemValue`): `{ kind: "read", environments }` or
  `{ kind: "refused", reason }`; `noService` and `unknown` are the source's own.
  `developmentEnvironmentsService.read()` reads it once, and can also say `noService` or `notRead`.
- Each environment has its `id`, `name`, `color`, `image`, `folders`, `state` (`stopped`, `running`),
  `sessions`, `ended` and `setup`. `color` and `image` can be left out: see
  [images, colors and apps](#images-colors-and-the-apps-that-can-be-linked).
- `setup` is its image, which is downloaded at its first use and not before, about 400 MB: `waiting`,
  `fetching` with `received` and `total` in bytes (either can be left out, and `total` can grow),
  `ready`, or `failed` with `noNetwork`, `diskFull`, `notFound`, `broken` or `failed`. A service that
  says nothing of it reads as `ready`.
- The followed list is read at each change the service tells of, and about once a second while something
  is `fetching`. Nothing is asked while nothing watches it.
- **In a sandbox** (Terminal) the service's file of changes is not there. The list takes the service's
  `Watch` instead (`links.list` too): one connection for the app while a list is followed, none after.
  An image without `Watch` tells nothing of a change: call `developmentEnvironments.refresh()` as the
  window becomes active, and keep that call for such images.

### A session, and the first download

```ts
const open = () => developmentEnvironmentsService.newSession(id, { rows: 24, columns: 80 }, { signal });
let start = await open();
if (start.kind === "preparing") {
  // The download has begun. onSetup hears { kind: "fetching", received, total } as it goes.
  const end = await developmentEnvironmentsService.waitForSetup(id, { signal, onSetup: showSetup });
  if (end.kind !== "ready") return showEnd(end);
  start = await open();
}
```

- `newSession` ends as `started` (attach to `session`), `preparing`, `refused` (certainly not done;
  `noEnvironment`, `notInDevMode`, `notAllowed`, `failed`, `busy`, `notStarted`, `restartNeeded`,
  `noService`, `notSent`, `other`) or `notKnown`.
- **`preparing` is no fault.** Show the download, and ask again once when it is ready. Should it say
  `preparing` once more, leave the next try to a press.
- **`notKnown` is a lost reply:** a session may have been made. Read the list and let the person choose.
  Never ask for a second one by itself.
- `waitForSetup` ends as `ready`, `failed` with its reason, `waiting` (the download was stopped from
  elsewhere), `noEnvironment` (it was removed), `unavailable` or `aborted`. The download has no limit.
  Readings that fail for 15 seconds in a row end it as `unavailable`, with the last one's reason.
- **Ending the wait never stops the download,** whether by its `signal` or by itself.
- **Retry** after `failed`: `newSession` again, which starts the download anew and says `preparing`.
  Settings uses `fetch`.

### Changes, for Settings

`create(name, folders, { image })` (`done` has the new `environment`), `rename`, `setColor`, `setFolders` (`done` has
`isRestartNeeded`: it runs with the old folders until stopped and started), `stop`, `remove` (the folders
stay) and `fetch`. Each ends as `done`, `refused` (certainly not done) or `notKnown` (read the list; never
send it again by itself). The refusals are `name`, `image`, `color`, `folder`, `noEnvironment`,
`notInDevMode`, `notAllowed`, `failed`, `unsupported`, `noService`, `notSent` and `other`. `folder` has the path that cannot be an
environment's in `folder`, and none when no folder was given. The words for the person are the app's.

### Images, colors and the apps that can be linked

These came with image 37 (T2937, T2951). The person's own programs may call them; to Terminal they are
refused, and it sees the color and the image in the list.

```ts
const images = await developmentEnvironmentsService.images({ signal });   // Settings, as a page opens
const made = await developmentEnvironmentsService.create(name, folders, { image: chosen });
await developmentEnvironmentsService.setColor(id, "teal");
const apps = await environmentLinksService.linkableApps({ signal });
```

- `images` reads `{ kind: "read", images }`, in the order to show, exactly one with `isDefault`. Each has
  `id` (for `create`), `name` (to show, with its version) and `image` (the full name). Without
  `{ image }`, `create` takes the default. An id that the service does not have is refused `image`, and
  nothing is made.
- **An environment's image never changes.** Its `image` in the list is the full name. Show the `name` of
  the image of `images` with the same `image`, and else the full name.
- `color` is one of `ENVIRONMENT_COLORS` (`red`, `orange`, `yellow`, `green`, `teal`, `blue`, `purple`,
  `pink`), words alone: the shades are the app's. It is **left out** by an older service and for a word
  that is none of these: draw no color then, and guess none. Every environment that the lists and the
  requests name has it, also those of a linked app. `setColor` touches no session, link or folder;
  another word is refused `color`.
- `linkableApps` reads `{ kind: "read", apps }`, the ids, sorted, of the installed apps whose package
  asks to run commands. An app that was given the right by hand is not among them, though `link` takes it.
  The service asks about each installed app, which takes a moment: call it when a page opens, never in a
  loop or at each change of the list.
- `images` and `linkableApps` can also say `refused` (with its `reason`), `noService`, `notRead`, and
  `unsupported`: the service is from before the call. **`unsupported` is not an empty list.** `setColor`
  says `refused` with `unsupported` then.
- An older service passes over `create`'s `{ image }` and takes its own. Offer the choice only where
  `images` was read.
- After `notKnown` from `create` or `setColor`, read the list before you say what happened.

### In a test

`startFakeEnvironments()` of `@rouge-kit/system/testing` plays the service. Give the app its
`developmentEnvironmentsService`, or set `XDG_RUNTIME_DIR` to its `folder` and use the package's own.

```ts
const fake = await startFakeEnvironments({
  environments: [{ id: "0123456789ab", name: "Development", folders: ["/p"], setup: { kind: "waiting" } }],
});
// newSession now says "preparing", and the setup is fetching, 0 of 400000000.
fake.setSetup("0123456789ab", { kind: "fetching", received: 120_000_000, total: 400_000_000 });
fake.setSetup("0123456789ab", { kind: "failed", reason: "noNetwork" }); // newSession starts it again
fake.setSetup("0123456789ab", { kind: "ready" });                       // newSession starts a session
```

The stand-in gives each environment a `color` that no other has and the default `image`, where left out.
`images` and `linkableApps` set what those calls say, `isOlder: true` is a service from before image 37,
and a canvas entry has `fakeEnvironmentImages` and `fakeEnvironmentLinks.linkableApps`.

`refusedFolders` names paths that are refused; `onCall` gives any call another end (`call.close()` is a
lost reply). A canvas entry fakes the controller with `fakeDevelopmentEnvironments`.

## Apps linked to development environments

The same entry point and service (T2357), for Settings and Software, and for the desktop's question. Dev
mode is per account.

- `environmentLinks.list` (`useSystemValue`): `{ kind: "read", apps, environments }`, or
  `{ kind: "refused", reason }` (`notInDevMode`, `notAllowed`, `failed`, `other`). `noService` and
  `unknown` are the source's own. **None of the three is "nothing is linked".** Each app has its `id`,
  `isRefused` (the person said "Don't Link") and its `environments` in the order linked: the first is
  where its commands run. An environment is its stable `id` and the `name` the person sees;
  `environments` has each with all of [the above](#what-there-is), its setup kept current. It is read
  again at each change, also one made elsewhere; `environmentLinks.refresh()` reads it at a press of
  "Try Again".
- `environmentLinksService.link(app, environment)` and `unlink(app, environment?)`: each ends as
  `done`, `refused` (certainly not done; `notInstalled`, `noEnvironment`, `notInDevMode`, `notAllowed`,
  `failed`, `noService`, `notSent`, `other`) or `notKnown`. Nothing is sent again by itself. Draw what
  the list says, never what a call said: it has been read again when the call ends.
- `unlink` ends what the app started in that environment, and nothing new begins there. What a program
  left inside the environment stays there: promise no more than this in your text. Without an
  environment it takes all of the app's links away and forgets a "Don't Link". The app has the folders
  until it closes, and a new link's folders from its next start: say so.
- Take the app's name and icon from `apps.names`, never from the app.
- A test plays the service with `startFakeEnvironments()` of `@rouge-kit/system/testing`; a canvas
  entry fakes the controller with `fakeEnvironmentLinks`.
- `environments` (`watchRequests`, `link`, `refuse`, `dismiss`) is the desktop's question alone.

## What the computer remembers

For setup and Settings (T1780, T2947): the computer's own keyboard, language, time zone and name,
`computer.keyboard`, `computer.language`, `computer.timeZone` and `computer.name`. A person's own keyboard is not one of them. Each is what is **in
force** and what is **kept** on the disk, and the two can differ: the system's service says yes to a change
that it could not write, and then repeats it.

```ts
import { computer, useSystemValue, useSystemWrite, type ComputerKeyboard, type Kept, type SystemRefusal, type SystemValue, type Remembered } from "@rouge-kit/system";

export interface KeyboardChoice {
  readonly value: SystemValue<Remembered<ComputerKeyboard>>;
  readonly isPending: boolean;
  /** The last choice's end, when it was not kept. */
  readonly refusal: SystemRefusal | undefined;
  readonly onChoose: (keyboard: ComputerKeyboard) => void;
}

export const useKeyboardChoice = controller(function useKeyboardChoice(): KeyboardChoice {
  const value = useSystemValue(computer.keyboard);
  const { set, isPending, refusal } = useSystemWrite(computer.keyboard);
  return { value, isPending, refusal, onChoose: set };
});
```

- **`inForce`** is what the computer goes by now. It is `undefined` where the service does not say: a language
  nobody has chosen (the computer then runs in `en_US.UTF-8`; choosing English is written like any other).
- **`kept.kind`** keeps three cases apart. `unknown`: there is no list to read, so wait. `unanswered`: the list
  has no such question yet, so ask it. `answered`: with its `value`, or with `undefined`, where no change can
  be confirmed.
- **Saved** is said of `kept` alone, never of `inForce`.
- **A write** is done once the choice is on the disk, which may take some seconds. There is no time in it to
  compare: the helper does the proof. `refusal` otherwise says:
  - `refused`: the service said no, `detail` in its words;
  - `unavailable`: it was not sent (no service, no helper to hand it to, or an earlier change has had no end
    for 30 seconds);
  - `invalid`: not a value of this source;
  - `notKept`: the disk still says something else. Only this may be told to a person as not saved;
  - `unknown`: it may or may not have been kept. Keep the draft; nothing is tried again by itself. A change
    can show as long as half a minute later, in `kept`. So ends, too, a write under way when the helper goes.
- **One change goes at a time.** A choice made while one is under way waits, and a newer one replaces it. The
  replaced one ends `superseded`, which is "not sent": `useSystemWrite` shows the end of the newest choice
  only, so a page never sees it.
- **The time zone:** see [the zones to choose from](#the-time-zones-to-choose-from).
- **Who may:** a session asks for an administrator's password, as the system decides. The first setup, before
  there is an account, needs the right from the base (T1757); without it the writes end `refused`.
- **A lost answer:** the helper reads the service again before it ends the write `unknown`, so `inForce` is
  fresh by then. It still proves nothing: only `kept` says saved.
- **Not here:** the lists of languages and keyboards to choose from
  ([the base's document](../../../os/docs/computer-answers.md) says where they are).

### The time zones to choose from

`computer.timeZones` (T2961) is what the computer itself accepts, before sign-in and after. It is read, never
written: the choice is written to `computer.timeZone`. Never offer the runtime's own list
(`Intl.supportedValuesOf`): under Node it has no `Etc/UTC` and says `Asia/Calcutta` for `Asia/Kolkata`.

```ts
import { computer, useSystemValue, type SystemValue, type TimeZoneList } from "@rouge-kit/system";

export const useTimeZones = controller(function useTimeZones(): SystemValue<TimeZoneList> {
  return useSystemValue(computer.timeZones);
});
```

| What it says | Meaning |
| --- | --- |
| `{ kind: "unknown" }` | no answer yet |
| `{ kind: "noService" }` | nothing to ask: no time service, no helper (a sandbox, a Mac) |
| `{ kind: "value", value: { kind: "failed" } }` | asked, and no list came: refused, no answer in 10 s, or no zone in it |
| `{ kind: "value", value: { kind: "listed", zones } }` | at least one identifier |

- The list is asked for when something first reads it, not at a start and not again while the helper runs.
  After `failed` or `noService`, stop reading it (`useSystemValue(undefined)`) and read again: that asks once more.
- `zones` is in the system's spelling and order, about 600 of them. Older spellings are in it beside the newer
  ones (`Asia/Calcutta` and `Asia/Kolkata`), and names that are no place (`Factory`, `Zulu`).
- At most 2048 names of at most 128 characters each are taken. A name that has not the form of a zone's is
  left out, alone.

**UTC.** Two rules, both from [the base's document](../../../os/docs/computer-answers.md):

1. Offer and send `Etc/UTC`, never `UTC`, which the service may take without writing. So `zones` leaves out
   the bare `UTC` where it has `Etc/UTC`.
2. `computer.timeZone` in force as `UTC` with `kept` `unanswered` is a new computer where nobody chose: ask,
   and do not show UTC as chosen.

**The name a person reads.** Keep the identifier as the value, and make the words from it only to draw them.
`Intl` does that for most, but knows some zones by another spelling: never write back what
`resolvedOptions().timeZone` says, and catch what it throws (it refuses `Factory`). Run under Node 26.15.1:

```ts
const words = (zone: string, style: "longGeneric" | "long") =>
  new Intl.DateTimeFormat("en", { timeZone: zone, timeZoneName: style }).formatToParts().find((p) => p.type === "timeZoneName")?.value;
words("Asia/Kolkata", "longGeneric"); // "India Standard Time"; the city, "Kolkata", is the identifier's last part
words("Etc/UTC", "long");             // "Coordinated Universal Time" ("longGeneric" says "GMT+00:00")
```

A test or a canvas entry gets a short list from `FAKE_TIME_ZONES`, and `startFakeComputer({ timeZones })` says
any of the four (`@rouge-kit/system/testing`).

### After `unknown`

Nobody is stranded, and there is nothing else to call.

1. **`unknown` locks nothing.** Read on, say that the change is not confirmed, keep the draft. The person may
   press again at once.
2. **The reading may settle it.** Where `kept` is answered with the value the person chose, it is on the disk:
   say saved and go on. This holds for a new helper too, which reads it from the disk's list.
3. **Another choice is a new write** with its own end. Its `done` is about its own value and call, never an
   earlier one. While an earlier call is still waited for it may end `unavailable` after 30 s: it was not
   sent, and may be pressed again.
4. **Why this is safe:** a call that was lost waits only for the system's permission check, so it can take
   effect 25 seconds later at the most. If it does, `inForce` and `kept` show it, as both are live. Nothing
   for a page to count or wait for.
5. **So compare, do not wait.** Before setup leaves the computer's part (before the account is made), compare
   the three `kept` values with what the person last chose. Where one differs, show what is there, and let the
   person accept it or choose again. A later change is like any other change of the setting.
6. **Before a password is typed, look at `inForce` too:** the disk can have the chosen keyboard while another
   variant is in force. It is what the computer's service says, not a word from what types: no source gives
   that.

```ts
const isSaved = (now: SystemValue<Remembered<ComputerKeyboard>>, chosen: ComputerKeyboard) =>
  now.kind === "value" && now.value.kept.kind === "answered" &&
  now.value.kept.value?.layout === chosen.layout && now.value.kept.value.variant === chosen.variant;
```

The same, played by the stand-in (made-up values; `watch`, `current` and `write` are what the hooks use):

```ts
const swiss = { layout: "ch", variant: "fr" }, plain = { layout: "ch", variant: "" }, german = { layout: "de", variant: "" };
const kept = (value: ComputerKeyboard) => ({ inForce: value, kept: { kind: "answered", value } }) as const;

const fake = await startFakeComputer({ keyboard: kept(swiss), result: "unknown" });
await write(computer.keyboard, plain);          // { kind: "unknown" }
await fake.set({ result: "done" });
await write(computer.keyboard, german);         // { kind: "done" }: about german alone
await fake.set({ keyboard: kept(plain) });      // the first call takes effect after all
// At the end of the computer's part: isSaved(current(computer.keyboard), german) is false, plain is there.
await fake.stop();
```

A test stands in for the computer and leaves the app's code as it is:

```ts
import { startFakeComputer } from "@rouge-kit/system/testing";

const fake = await startFakeComputer({
  keyboard: { inForce: { layout: "ch", variant: "fr" }, kept: { kind: "answered", value: { layout: "ch", variant: "fr" } } },
  result: "notKept",
});
// … watch and write as the app does; `fake.writes()` says what came …
await fake.stop();
```

### The computer's name

`computer.name` is the **static** name, read and written like the others. The pretty name ("Anna's laptop") is
neither read nor written: the computer does not keep it over a restart.

- **`inForce`** is `""` on a computer that was never named. That is no error. `undefined` means that the service
  does not say.
- **`defaultName`** is what the system calls such a computer (`rouge-d60f`, the same after every restart): offer
  it in the field. Saving it unchanged keeps it like any other name.
- **What can be a name:** 1 to 64 characters in all, `A`–`Z`, `a`–`z`, digits and `-`, in parts split by dots.
  A part has 1 to 63, and no `-` at either end. systemd's hostname1 also takes `?` (it puts digits there) and a
  part of 64; the computer does not keep those, so they end `invalid`, unsent, like a space or an apostrophe.
- **`checkComputerName(typed)`** says `isUsable`, and gives `suggestion`, a usable form: "Anna's laptop" gives
  `Annas-laptop`. `suggestion` is `undefined` where nothing can be made of it (empty, or other letters).
- **Who may:** the first setup may. A person in a session may not yet, administrator or not: the system would
  ask for a password, and the desktop's question does not cover this action, so the write ends `refused`. The
  keyboard, language and time zone end the same way.

The field, in Onboarding and in Settings. What the person types is theirs: nothing that comes later, a late
value or a failed write, goes over it.

```ts
import { useState } from "react";
import { checkComputerName, computer, useSystemValue, useSystemWrite, type SystemRefusal } from "@rouge-kit/system";

export interface ComputerNameField {
  readonly name: string;
  /** Offered beside the field where `name` cannot be used. */
  readonly suggestion: string | undefined;
  readonly canSave: boolean;
  /** This very name is on the disk. */
  readonly isSaved: boolean;
  readonly refusal: SystemRefusal | undefined;
  readonly onType: (name: string) => void;
  readonly onSave: () => void;
}

export const useComputerName = controller(function useComputerName(): ComputerNameField {
  const value = useSystemValue(computer.name);
  const { set, isPending, refusal } = useSystemWrite(computer.name);
  // Undefined until the person types; from then on the field shows this alone.
  const [draft, setDraft] = useState<string | undefined>(undefined);
  const now = value.kind === "value" ? value.value : undefined;
  const kept = now?.kept.kind === "answered" ? now.kept.value : undefined;
  const name = draft ?? (kept || now?.inForce || now?.defaultName || "");
  const check = checkComputerName(name);
  return {
    name,
    suggestion: check.isUsable ? undefined : check.suggestion,
    canSave: check.isUsable && !isPending,
    isSaved: kept === name,
    refusal,
    onType: setDraft,
    onSave: () => set(name),
  };
});
```

- **Onboarding** calls `onSave` when the person goes on, also with the offered name untouched, and goes past the
  computer's part only on `isSaved`. It keeps the draft where setup keeps its progress, as `useState` is lost
  with the program.
- **Settings** says on `refused` that the name cannot be changed here, and on `notKept` that it was not saved.
- **On `unknown`**, say that the change is not confirmed, keep the draft, and let `isSaved` turn true by
  itself (below, "After `unknown`").

A test, with the app's code as it is. `unavailable` is a service that is not there:

```ts
const unnamed = { inForce: "", defaultName: "rouge-d60f", kept: { kind: "unanswered" } } as const;

const fake = await startFakeComputer({ name: unnamed, result: "refused" });
await write(computer.name, "Annas-laptop");     // { kind: "refused", … }
await fake.set({ result: "unavailable" });
await write(computer.name, "Annas-laptop");     // { kind: "unavailable" }
await write(computer.name, "Anna's laptop");    // { kind: "invalid" }, whatever `result` says
await fake.stop();
```

A canvas entry fakes the controller: `<Fakes fakes={[fake(useComputerName, …)]}>`.

## Choosing a folder

`chooseFolder` asks the person for one folder with the desktop's standard dialog, and `folderChooser` says
whether there is one here. It is the request that every app makes (`org.freedesktop.portal.FileChooser`,
[the dialogs' page](../../../desktop/portal/docs/file-dialogs.md)): no other app is given access to
anything. An app of the system is in no sandbox, so what it gets is the folder's real path.

```ts
// src/useAddFolder.ts
export const useAddFolder = controller(function useAddFolder(environment: string): AddFolderController {
  const chooser = useSystemValue(folderChooser);
  const isAddOn = chooser.kind === "value" && chooser.value.isAvailable;   // off until known

  const add = async () => {
    const chosen = await chooseFolder({ title: t.string`Add a Folder` });
    if (chosen.kind === "chosen" && typeof chosen.folder === "string") {
      // Ask the service. It checks the folder again, and has the last word.
    }
  };
  return { isAddOn, add };
});
```

### Whether there is a dialog

| `useSystemValue(folderChooser)` | |
| --- | --- |
| `unknown` | not known yet: keep the button off |
| `value`, `isAvailable: true` | the desktop has file dialogs set up |
| `value`, `isAvailable: false` | it has none, there is no portal, or the app is in a sandbox. On a Mac too |

It is never `noService`. It opens no dialog and starts no app. The question is the portal's: the version of
its file chooser, which it has only where a service for file dialogs is set up. **It starts the portal** if
that does not run, which the desktop's session has done for any app that follows its colors; it is asked when
something watches the value, never at the app's start by itself. It is asked again when the portal is started
anew, and not otherwise.

**It cannot say that Files will show the dialog.** Where the desktop has dialogs set up and Files is missing,
does not start or serves none, only a request finds out, and it says `unavailable`: at once, or after up to 30
seconds where Files starts and never shows a dialog.

### Asking

`chooseFolder({ title, folder?, signal? })` settles when the person is done. There is no time limit.

| Answer | |
| --- | --- |
| `chosen`, `folder` | the real path: text, or the bytes where the name is not text. A service of the system takes text only, so say that it cannot use such a folder |
| `canceled` | by the person, by the `signal`, or as the window it was asked over closed |
| `unavailable` | no dialog could be had, or it ended with no choice. Also where the dialogs' service ended while the person was looking: the app may be asked again. Not an error: show nothing in red (the desktop says by itself what failed) |
| `busy` | a dialog from this process is open already. This call did nothing |
| `sandboxed` | the app is in a sandbox, where the portal gives a path of its own that no service can use. It is not handed out. A caller who looked at `folderChooser` never gets this |

**Which window it belongs to.** The one that has the keyboard at the call, else the one used last. It is over
that window and holds it. With no window open, or on a display server that gives no handle, the dialog is
asked for without one, and the desktop places it. A window that closes while the dialog is up takes it along
(`canceled`). A window that the app removes in the same press as it asks may still be picked: the request is then
answered `canceled` as that window goes, or the dialog is over a window of the app's that stays. Both were
seen (`choice.same-tick`), and neither leaves a request open. Keep the window that asks.

A folder that the answer names may be refused by the service that is to use it (Files as a whole, a hidden
folder): `chooseFolder` promises nothing about that. For a canvas entry: `fakeFolderChooser` and
`fakeChooseFolder` of `@rouge-kit/system/testing`.

## The app's own folders

`appFolders()` gives the folders the system keeps for this app alone (D513): `~/apps/<id>/data`,
`cache` and `tmp`, as absolute paths. It is a plain call, not a source: call it once as the app
starts, in `main.tsx`.

| Field | |
| --- | --- |
| `data` | what the app must not lose: its database. `undefined` where the system gives the app none |
| `cache` | what the app can make again. In no history and no backup, and empty after a restore. `undefined` where there is none |
| `temporary` | files of the moment. A Flatpak app's `/tmp` is this folder too. They stay when the app ends; the system clears the folder at the person's first sign-in after a restart, and deletes what nothing has touched for 10 days. The same as Node's `os.tmpdir()`, passed on as the system gives it, with no check of its place |

```ts
// src/openThumbnails.ts
import { appFolders } from "@rouge-kit/system";
import { ThumbnailFiles, ThumbnailMemory } from "./thumbnails.ts";

export function openThumbnails() {
  const { cache } = appFolders();
  return cache === undefined ? new ThumbnailMemory() : new ThumbnailFiles(cache);
}
```

- **No cache is an ordinary answer.** The app then keeps such things in memory. It never writes them in
  `data`, never in `XDG_CACHE_HOME` read by itself (that may be the person's shared cache), and never
  makes the folder.
- **What a cache holds may go at any time.** A read or a write that fails is a miss.
- **A folder counts only by its place:** named `data` or `cache`, in a folder named by the app's id, there,
  no link, the person's own. The person's shared folders, another app's, and the cache that a sandboxed
  app has inside its data today are all `undefined`.
- **In development** the folders depend on how the app is started:

  | Start | Its id | Its folders |
  | --- | --- | --- |
  | `kit-react dev`, on Linux | `<id>.Devel` | `~/.local/share/<id>.Devel/data` and `~/.cache/<id>.Devel/cache`, made by the launcher (T894); inside `XDG_DATA_HOME` and `XDG_CACHE_HOME` where these name the shared folders |
  | `kit-react dev`, on a Mac | `<id>.Devel` | the same, but only inside a folder those two variables name: nothing goes in the home folder unasked, so without them both are `undefined` |
  | `kit-react start` in a checkout | the installed app's | none, unless the environment gives them: it must not write in the installed app's |
  | the canvas | no app's | none |

- **A check that wants its own** makes `<somewhere>/<id>/data` and `<somewhere>/<id>/cache` and names them in
  `XDG_DATA_HOME` and `XDG_CACHE_HOME`, with the app's id in `KIT_APP_ID` when no launcher sets it. With
  `kit-react dev`, a new `HOME` is enough: the folders are made in it, and the installed app's are not touched.
- **A helper of the app's** inherits what this reads: one in JavaScript calls it too. One in another
  language is given the folder as an argument, so that this stays the one reader of the rule.
- **A finished file is written beside its destination** under another name and renamed there. A rename
  from `temporary` may fail: the three folders can be on different file systems.

**On the image** (T756) an installed app has all three, a Flatpak and an app of the image's own alike. `data`
and `cache` are still `undefined` when the system could not make them, so the answer is asked for each time.

## Calling a service of the system's

A service of ours (its page is in `os/docs`) is asked over its socket, with no socket code in the app
(T817, D237): `callService` for one answer, `followService` for a request that says how far it is.
Both are called in a controller hook, so a canvas entry fakes the controller and needs no service.

```ts
// src/useInstalledApps.ts
import { useCallback, useEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { appsService, callService, type InstalledApps } from "@rouge-kit/system";

export interface InstalledAppsController {
  readonly installed: InstalledApps | undefined;
  /** The last request did not get the list: `installed` is what an earlier one got. */
  readonly isOutOfDate: boolean;
  readonly readAgain: () => void;
}

export const useInstalledApps = controller(function useInstalledApps(): InstalledAppsController {
  const [installed, setInstalled] = useState<InstalledApps | undefined>(undefined);
  const [isOutOfDate, setIsOutOfDate] = useState(false);
  const request = useRef<AbortController | undefined>(undefined);
  const readAgain = useCallback(async () => {
    request.current?.abort();
    const own = new AbortController();
    request.current = own;
    const result = await callService(appsService.list, {}, { signal: own.signal });
    if (own.signal.aborted) return;
    if (result.kind === "done") setInstalled(result.value);
    setIsOutOfDate(result.kind !== "done");
  }, []);
  useEffect(() => {
    void readAgain();
    return () => request.current?.abort();
  }, [readAgain]);
  return { installed, isOutOfDate, readAgain };
});
```

A result says first whether the service may have acted:

| `kind` | |
| --- | --- |
| `done` | `value`, the answer. Only this can say that a list is empty |
| `failed` | the service's own error: `error`, its whole name, and `parameters`, as they came |
| `notSent` | nothing reached the service. `reason`: `noService` (there is none, or the app cannot see it, as in a sandbox), `notAllowed` (the system does not let the app open the socket), `busy`, `tooLong` (over 4,096 bytes), `noConnection` (also: the service closed before it had taken the call, and said nothing), `stopped` |
| `unknown` | the call went out and its end was not seen. `reason`: `closed` (the service ended, or was full), `timeout`, `unreadable`, `tooLarge`, `stopped` |

- **Nothing is ever sent again by itself.** After `unknown`, a request that only reads may be asked
  again. For one that changes something, the service's page says whether it may. The one exception does
  nothing twice: a service that has been renamed (`formerInterface`) is asked by its former name when it
  answers that it does not know the new one.
- **Stopping stops the answers, not the work.** Abort `signal` when the view goes: the connection ends,
  and nothing that comes later is delivered.
- **`followService` takes `onProgress`**, called with each answer before the last. The last one is the
  result.
- **The limits are the method's own** (`timeoutMs`, `maxBytes`): 10 s for one answer, 30 s of silence
  between two when followed, 1 MiB an answer.

`appsService` is the apps service, for every app that asks it: it reads (`list`, `read`, `look`, `access`, `about`,
`refresh`), changes apps by jobs (`install`, `update`, `updateAll`, `remove`, `cancel`, `watch`) and has the
switch for updates (`setUpdates`). `appsServiceError` turns a result's `error` into one of its own names. A field that the service could
not give is a `Given`: its value, or the reason there is none.

**No catalogue yet.** A source's `catalogueFetch` says why its catalogue is not here, or is not a newer
one: `fetching`, `offline`, `failed` (tried again later), `metered` (the connection costs: not fetched by
itself) or `not-known` (a later word). It can stand beside an old catalogue, which is still shown.
`undefined` says nothing, as an older service does. `list` starts the fetch itself and answers at once;
when the word changes, `watch` says another `sourcesMark`. Call `refresh` on a `metered` source only
when the person asks, since it fetches all the same.

**What Software may call** (from image 32): `list`, `watch`, `look`, `access`, `refresh`, `install`,
`update`, `updateAll`, `remove`, `cancel`, the text and the pictures. `read`, `about` and `setUpdates`
answer `NotAllowed`, as do the service's `Links` and `Settings`.

- `cancel` stops only a job that Software asked for, else `NotAllowed`.
- With ten of its jobs not ended, another one is `Busy`. A job fails with `NoRoom` when space is short.
- `install` takes `id`, `source` and `commit` as `look` answered them. On `Changed`, `look` again.
- A `refresh` of a source within 5 minutes of the last one answers as that one did.
- `access` does not tell Software what the person answered: see below.

**Installed apps and kept ones.** `list` answers the installed apps in `apps`, and in `kept` those that were
removed with their data kept. Unknown is never empty, and never "no":

- `kept` is missing when the service does not tell (an older one), or could not read its index and has
  none to show. With `keptApps: "not-known"` what is there may not be all. `keptLeftOut` counts those
  beyond the ones given.
- A kept app has its `name` and `icon` (the file in its folder), `removedAt`, and in `branches` each
  branch with its `source` and `installation`.
- `hasData`, on both, is `true`, `false`, or `undefined` for "cannot be told".
- `isRunning`, on both, is `false` only when what is open was read; else it is `true` or `undefined`.
  An older build of a removed app can still be open.
- Names and versions that an app gave itself come on one line, without the characters that turn the
  direction of writing, and cut to 200 characters. Draw them as text, never as markup.

**One app, read now.** `readApp(id)` answers one of four:

| `kind` | |
| --- | --- |
| `installed`, `kept` | `app`, and `incomplete`: what this reading could not see (`image-apps`, `kept-apps`, `open-apps`). With anything there, do not offer to remove the app or erase its data as if that were known to be safe |
| `neither` | in neither list. The service says so only when it read both. It does not say that data was erased |
| `failed` | no reading, and nothing is known, not even that the app is gone. `result` says why |

**When a reading stops holding.** A removal and a reinstall of the same build change neither the desktop
entry nor the commit, only the `installation`. `followAppChanges` tells which app may have changed, from the
jobs of `watch`, as the service pushes them; nothing is polled.

```ts
// In a controller hook.
const changes = followAppChanges((id) => {
  retire(id); // At once, before anything is drawn from it; `undefined` is every app.
  void readAgain(id);
});
const holds = changes.mark(); // Before the read.
const reading = await readApp(id, { signal });
if (holds(id)) show(reading); // Else it was on its way while the app changed: a newer read follows.
// Later, before acting on it: holds(id). And at the end: changes.stop().
```

- One mark serves a whole `list`: ask `holds` for each row, and the other apps stay usable.
- The first answer of the service and the loss of it call with `undefined`. While it is not being watched,
  `holds` is false: a reading may be shown as of then, and nothing is done by it. Read once at the start
  without waiting for a call.
- **Not told:** a change made with the `flatpak` command, and a kept app's folder that the person deleted.
  No job says either. So `readApp` again right before acting, and pass `installations` to `remove`, which
  the service holds against what is installed. Opening or copying a kept app's data has no such check yet.

**The first permission question for an installed app.** `appsService.access` gives three independent readings.

- `access` is the permission report for the installed build. Keep it when the first start is unknown.
- `isFirstStart` says whether the first permission question is still pending for this installation.
  Reinstalling can make this true again even if the person kept their data. A start at sign-in can
  skip questions, and an image that never asks always gives false.
- `asks` lists the permission names declared for that question, in order. An empty list means none.
  An older service can leave either new reading unknown.
- **Software** is not told: `isFirstStart` is always `not-known` to it, which is neither a yes nor a no,
  and `access` is what the build gets before any answer. Do not show a refusal there of something under
  `asks` as refused by the person.

Show a pending question only for a known true `isFirstStart` and a known, nonempty `asks`. While
the reading is pending or unknown, keep earlier answers out of the switches. When `watch` prompts a new `list`
and the installation changes, discard outstanding reads and read again, even for the same build.
The installation in `list` identifies a branch. The first start applies to the whole app folder.

**Who an installed app is from.** Ask `appsService.about` with `{ id }`. When `name` has a value,
keep its `text` and `from` together. Only `from: "source"` identifies a name from the signed
catalogue. An app can give itself any name. The source's own title is in `title`.

- `maker` is `ours`, `confirmed` or `not_confirmed`. An unfamiliar value counts as `not_confirmed`.
  A confirmed maker may have a `publisher`, the website or account that the source checked.
- Reading the local catalogue can take 20 seconds. The call allows 25 seconds. Cancel it with
  `signal` when leaving the page.

**The catalogue's text and the pictures** (Software, which cannot open a catalogue's folder).
`catalogueOf(source)` is what the other two take: a source and the two marks of one `list`, or
`undefined` while there is nothing to ask for (`refresh` it first).

```ts
const of = catalogueOf(source);
const end = await readCatalogueText(of, { signal, onPart: (part, size) => … });
const icons = await readCatalogueArt(64, of, ["org.gnome.Maps.png"], { signal });
const own = await readInstalledArt(64, [{ id, place, commit }], { signal });
```

- **Only `done` counts.** The parts of a text (`appstream.xml.gz`, at most 16 MiB) are provisional
  until then, and then they add up to `size`. Pictures are handed over only with `done`.
- The other ends: `changed` (call `list` again), `busy`, `interrupted` (no end came; `stopped` is
  your `signal`, which closes the connection), `notSent` and `failed`.
- A picture whose `art` is `undefined` is unavailable: show that row without one.
- `size` is the side the catalogue declares. The file is not measured.
- At once: one text, three calls for pictures and one more for a single picture. Software may have
  eight calls open, two of them `watch`. `list` and `watch` then answer `failed` with `Busy`
  (`appsServiceError`). Nothing is asked again by itself.

**Changing an app is a job** (the service's page is [os/docs/apps-service.md](../../../os/docs/apps-service.md)).

- The call answers at once with `job`, and the job goes on when the app leaves. Follow `watch` for how far it is:
  each answer is the whole list, at least every 10 seconds. It has no last answer, so its result is `unknown`.
- **Find your job by its id**, never by the order of things: `watch` can tell that it is done before the call
  that began it has returned.
- **After a lost answer to a job, make the same call again.** While its job waits or runs, that is the job you get.
- A job of the service's own can go from `downloading` back to `waiting`, and its percent then starts again.
- `updateAll` ends as `failed` when it had parts and none was done, with the first reason, `Offline` before the
  others. If some were done it ends as `done`, and each part that failed says so in its own row. The parts
  stay in the list as long as the whole runs.
- `Offline`, `SourceDown` and `BadSignature`, of `look` and of a job, can be about another source than the app's own.
  Which one is not told: say "try again later", and name no source.
- `cancel` works until the job is `installing` (or `removing`): after that, `TooLate`.
- `remove` takes `installationsOf(app)`, every branch's installation. Where that is `undefined`, offer no removal:
  no app puts the set together by itself. An older service tells no other branches, which is not "there are none".
- **The switch:** show `updates` as an answer gives it, not as it was pressed. After a `setUpdates` with no answer,
  open a new `watch` and believe its first answer.

**The apps that come with the system may not be readable** while the account's are (T1159). `list` still
answers, with `imageApps: "not-known"`. `known` with no such app is a system that comes with none.

| | while they cannot be read |
| --- | --- |
| `apps` | the account's; one that is only the system's may be missing |
| `isInImage` | `undefined`, or `true` for a copy that was seen. Show "not known", never "not there" |
| `hasUpdate` | the reason `not-known` where the answer depends on the system's copy |
| `look`'s `can` | `not-known` for an app that is not in the account. Only `yes` lets an app offer an install |
| `access` | the error `Failed` for an id that is not in the account, in place of `UnknownApp` |

Look goes by what the machine says when it is asked, so a page keeps no answer of `list` beside it. A
service older than the field gives `not-known` for every machine, as it cannot say that it saw them all.

**What the person said each app may do** (notifications, the microphone, confirming that it is you,
and being reached from another device at home: `AnswerWordName`) is `answers.list`, read with
`useSystemValue` and kept current, and `answersService`, which saves. Both are for Settings and the
desktop alone: the list names every app with an answer, so put it in no log. A switch, in a
controller:

```ts
const list = useSystemValue(answers.list);

const allow = (isOn: boolean) => {
  if (list.kind !== "value") return;
  // `answers.list` has been read again when this ends, whatever the end.
  return answersService.save(app, [{ word: "notifications", yes: isOn }], { revision: list.value.revision });
};
```

A save that is not `kept` may be `changed` (something else was, so the list shows it: let the person
press again) or `notKnown` (it may have been kept). Neither is saved again by itself.

- **`save` and `refresh` end when `list` shows a reading that began after them, or after two seconds.**
  Two seconds is a service that has not answered yet: the list may still show what was there before,
  and the save's own answer does not say so. Keep the switch off until `list` changes or says
  `unknown`. A save at the old `revision` is refused as `changed` and keeps nothing.
- **An answer that a newer change has passed on its way is not shown:** the next reading is. The third
  such in a row is shown all the same.
- **A change made elsewhere** (another window, the desktop's question, an app removed) is read: the
  service writes a number for the person in `/run/rouge/answers`, and the list is read when it says
  another one. Nothing polls and nothing asks on a timer.
- **`unknown` is never "refused".** A reading that fails leaves it, also the one for a service that
  has started again and does not answer. The file's next change ends it, or `answers.refresh()`.
- **`refresh` answers `{ isCurrent }`.** True: `list` shows a reading that began after the call. That
  reading may have failed, so look at what `list` says (`unknown`, `noService`). False: the two seconds
  ran out, or nothing watches `list`.
- **Call `answers.refresh()`** on a press of "Try Again" and when the app's window becomes active
  again, never on a timer.
- **Where nothing tells of changes** (a system without that folder) the list is read at its first
  watch, after the app's own save and at a `refresh`.
- A word that is missing from an app's `words` is not allowed, and `noService` is not a no.
- `answersService.read(app?)` reads once, for a program that shows nothing and goes on following
  nothing.

### Changing an account

`accountsService.change` takes the revision of [one's own account](#accountslist) and at least one of
`displayName`, `language`, `moreLanguages`, `formats`, `keyboard`, `privacy` or `isPersonalSetupDue`
([above](#privacy-answers-and-the-personal-setup)). It takes no password.
Omit a field to keep its value.

```ts
await accountsService.change({
  revision: own.revision, language: "en_US.UTF-8",
  moreLanguages: ["ko_KR.UTF-8", "fr_CH.UTF-8"], formats: "de_CH.UTF-8",
});
```

Up to eight additional languages can follow a language of one's own. Give `moreLanguages: []` to
clear them and `formats: "language"` to follow the language again. Give `"computer"` for the computer's
language or keyboard. When returning to the computer's language, clear any additional languages in
the same call or the service refuses the edit with `reason: "value"` and `field: "language"`.

`setPassword` and `removeOwn` are of one's own
account too; `remove`, `setAdministrator`, `add` and `resetPassword` are an administrator's.
`unprotect` turns advanced protection off, and `setPassword` also takes the recovery key where the password was
forgotten.

`newRecoveryKey`, `add` and `protect` answer with a `RecoveryKeyOffer`, which counts from `confirm`. Its
`recoveryKey` is not a text: the app never has the key. Once it is wiped the offer is over, and `confirm` ends
as `lapsed`. `<RecoveryKeyText of={offer.recoveryKey} />` of
`@rouge-kit/components` draws it. Until it has been on screen, `confirm` ends as `notShown`. It is wiped by
`confirm`, by `leave`, when the offer lapses, when the part that draws it leaves the tree (a window that closes
takes it along) and when the app's code is loaded anew. A screen reader is told it, a picture of the screen has
it, and copies may stay in the renderer's memory until it is used again.

`turnOnDevMode` and `turnOffDevMode` are of one's own account, an administrator's. On takes the password or the
recovery key; off takes none, and any revision. Offer the switch where `may` has `setDevMode`, and show what
`hasDevMode` says. Undefined: the account has no dev mode (an older system, or no administrator), so there is no
switch, and it is not on. **A list that is `unknown` is not "off"**: then begin nothing that needs dev mode and
end nothing that has it.

For the app data switch, send the account and revision the person saw and the desired value.

```ts
const end = await accountsService.setAppDataChanges({
  id: row.id, revision: row.revision, hasAppDataChanges: !row.hasAppDataChanges,
});
```

Administrators can switch any account on or off. Other people can switch their own account off.
At stage 5 the desktop will also ask for approval to switch their own account on. A refusal then
can be `declined`. This call never takes a password.

Switching on needs the current revision. A stale press can return `changed`. Switching off accepts
an older revision. An allowed request for the existing value leaves the revision unchanged.
A late `done` at revision 8 describes that request alone. If the latest list already shows off at
revision 9, keep showing off. After `notKnown`, follow the list and never retry automatically.

- **A call ends as `done`, `refused` with a `reason`, or `notKnown`, after the list has been read again,
  or after two seconds,** whether anything changed or not. So when it resolves, `accounts.list` shows what is
  so, or after two seconds of a slow disk will once it has been read: draw that, and nothing that was guessed
  from the fields. `removeOwn` that is `done` ends at once: see below.
- **`removeOwn` that is `done` has only begun.** The sign-in screen comes and the session ends after it. Say
  "Removing your account…" and leave the window open until then. The reader's own `may` has no `remove` for
  the last administrator; asked all the same, it is `lastAdministrator`.
- **`wrong` and `early` give `seconds` until the next try.** These passwords have a count of their own: three
  free, then 1 minute, 5, 15 and on. `memory` can end any call, `change` too.
- **Nothing is asked again by itself,** and the service has no time limit to answer in.
- **With `value` and `taken`, `field` is the parameter's name here,** such as `displayName` or `signInName`.
- **`isSignedIn` of `remove` is what the page showed as the person pressed,** not what the list says by then.
- `may` decides what a page offers. A call that it does not have still goes out, and ends as `notYet` or
  `notAllowed`.

In a test, `startFakeAccounts` (`@rouge-kit/system/testing`) is the file and the socket together: its
`service` and `accounts` are the app's two, and `onCall` can lose a reply, refuse, or never answer.

### A call that takes a password

The app has no password, only the handle of its field (`usePassword`, D248;
[the design](../../docs/proposals/password-field.md)). `accountsService` takes the handles, and the framework's
native part puts what is typed into the call.

```ts
const change = async () => {
  setIsPending(true); // The fields and the button are off.
  const end = await accountsService.setPassword({ revision, password: current, newPassword: next });
  setIsPending(false);
  if (end.kind === "done") return close(); // The fields are empty by now, the repeated one too.
  if (end.kind === "notKnown") return showUnsure(); // It may have been done: the list says what is so.
  setRefusal(end); // `reason`, with `field` or `seconds` where it has one. What was typed stays.
};
```

- **Go by `may`** in the accounts' file for what a page offers. `notYet` is a service that cannot do it yet: not an
  error to show, but something not to offer.
- **What goes out is what the fields hold as the call is made.** So call in the turn of the press, before the page
  waits for anything, and keep the fields and the button off until the end: a second call would be sent too. It goes
  out once or not at all: `busy` is for the person to press again.
- **There is no time limit,** and a removal can take minutes. The page may close meanwhile: the call goes on,
  and what was typed is wiped with the fields. Say what is under way where the person can see it. Abort `signal` to
  stop waiting: the end is then `notKnown`.
- **`done` empties the fields that the call took,** and those that repeat them. A page opened again since keeps its own.
- **`noPassword` and `notSame` come from the fields at the moment of sending.** A page that checks `isEmpty` and
  `isSame` first sees them only when a letter came in between: show the fields as they are, and let the person press
  again. A new password with no field that repeats it is always `notSame`.
- **Only an error that says by its name that nothing was done is `refused`.** Any other is `notKnown`.
- **A mistake rejects:** a password given as a text, or a call that the native part does not list.
- **A service for another password is a line of that list** (`crates/core/src/password_calls.rs`), and a client here
  whose `ServiceMethod` has `passwords: passwordCalls`. Its test holds it to the service's own file and
  examples.

A service that only one app asks is described in that app, as a `ServiceMethod`: the interface and the
socket as its page gives them, and `read`, which turns the answer's JSON into a type. `read` throws at
what is not an answer and passes over a field it does not know. One that a second app needs moves here,
with a test against the service's interface file.

**A service that tells its whole state at each change** is not followed by an app itself: it feeds a source,
like `brightness.automatic`. That is made here, with `serviceSource` (`src/serviceSource.ts`): the method
that tells, its reader, the method that changes, and when a change is shown.

`takeAppNotices` is not for an app: with it the desktop's one program fetches the notifications that apps
send, from the program that takes them from the portal
([its page](../../../desktop/portal/docs/notifications.md)). They go to whoever asks, once.

`@rouge-kit/system/testing` has `startFakeService`, a stand-in on a socket of its own for an app's
tests. It answers as the test says: steps, errors, half an answer, a close. For a service that runs for
each person, start the app under test with the fake's `folder` as `XDG_RUNTIME_DIR`.
`unreadableImage` there has the apps service's answers for a system whose own apps cannot be read.
`startFakeAnswers` there stands in for the answers service (`answers` and `service` are `answers` and
`answersService` asked of it; `forget` and `restart` are changes made elsewhere), and `fakeAnswers` has what it answers, for the fake controller of a canvas entry.

## A call that becomes a stream

Some methods of a service turn the connection into a stream of bytes both ways (Varlink's `upgrade`):
`openServiceStream(method, parameters, { signal })` (T2723). The method is declared as for `callService`,
and the answer is a call's: `failed`, `notSent` and `unknown` as above, or `open`, with `value` (the reply's
parameters) and `stream`.

| `stream` | |
| --- | --- |
| `read()` | waits for the next bytes: `{ kind: "bytes", bytes }`, a `Uint8Array` cut wherever the connection cut it, the ones that came with the reply first. Then the end, each time it is asked: `ended`, `lost` or `closed`. One read at a time |
| `write(bytes)` | `written`: the system has taken a copy, which does not say that the service has read it. `full`: none of it was taken, since 1 MiB waits already. `over`: the stream has ended, and how much got there is not known |
| `close()` | closes at once. What was not written or not read is dropped |

- **What the bytes mean is the app's.** A read may hold half a message, or several.
- **The end.** `ended`: the service closed the connection, and all it sent has been read. A service that
  was killed can look the same, so only the protocol's own last message says that something finished as
  it should. `lost`: the connection broke. `closed`: you closed it, or `signal` was aborted.
- **Read to keep it moving.** About 256 KiB is read ahead of you; after that the service is held back
  until you read. A service may drop a reader that stays behind for long.
- **Await each `write` of much data** (a paste, a file), so that it goes at the service's pace. Short
  ones, such as keys, need no wait; `full` then means that the service has stopped reading.
- **A service that refuses** answers with its error and closes: `openServiceStream` gives `failed`.
- **The reply has the call's limits** (`timeoutMs`, `maxBytes`); the stream has none of time.

### Example: a session of a development environment (Terminal)

The method is `Attach` of `com.rougeos.Environments`, and the frames are Terminal's own to read and write
(`sessionFrames.ts`, T507). The packaged app also declares
[`usesEnvironmentSessions`](../../docs/making-an-app.md#terminal-and-the-environments-sessions).

```ts
// src/attachSession.ts
import { openServiceStream, type ServiceMethod } from "@rouge-kit/system";
import { inputFrames, resizeFrame, sessionReader, type SessionEvent } from "./sessionFrames.ts";

interface AttachParameters {
  readonly environment: string;
  readonly session: string;
  readonly rows: number;
  readonly columns: number;
}

const attach: ServiceMethod<AttachParameters, undefined> = {
  service: { interface: "com.rougeos.Environments", socket: { perPerson: "rouge-environments/sessions.sock" } },
  method: "Attach",
  read: () => undefined,
};

export async function attachSession(parameters: AttachParameters, onEvent: (event: SessionEvent) => void, signal: AbortSignal) {
  const result = await openServiceStream(attach, parameters, { signal });
  if (result.kind !== "open") return result;
  const { stream } = result;
  const frames = sessionReader(onEvent);
  void (async () => {
    for (;;) {
      const read = await stream.read();
      if (read.kind === "bytes") {
        frames.push(read.bytes);
        continue;
      }
      // Nothing to say of a window that closed it itself. After the frame of the program's end this does
      // nothing; without that frame, the session may still run.
      if (read.kind !== "closed") frames.disconnect();
      return stream.close();
    }
  })();
  return {
    kind: "open" as const,
    type: async (input: Uint8Array) => {
      for (const frame of inputFrames(input)) {
        if ((await stream.write(frame)) !== "written") return false;
      }
      return true;
    },
    resize: (rows: number, columns: number) => stream.write(resizeFrame(rows, columns)),
    /** Closing the window: the session goes on. */
    detach: stream.close,
  };
}
```

- **The replay** is everything up to the frame that says it is over (`replayed`): the control draws it and
  answers nothing, and from then on acts as usual.
- **Exit or lost.** Only the frame of the program's end (`ended`) says that the program ended. A stream that
  stops without it is `disconnected`: list the sessions again and attach the same pair if it is there. Do
  not start a new one by itself.
- **A refusal** is `failed`, with `error` `com.rougeos.Environments.Refused` and `parameters.reason`
  (`not_allowed`, `no_session`, ...).
- **Before Terminal is signed**, run it outside a sandbox (`kit-react dev`) on an image that has the service.

## The end of a session, and sleep

For the desktop's program (T2200). `leave(leaveService.restart, { onBegun })`, and `signOut` and
`shutDown`, call the base's service ([os/services/leave](../../../os/services/leave/README.md)) and say
how it ended (`LeaveEnd`), if the program is still there to hear it. `onBegun` is the one moment to
cover the screen, for `LEAVE_COVER_MS` at most once the connection is lost. Nothing is asked twice.
The names and texts in an answer are other people's words: plain text, in no log.

`suspendComputer()` puts the computer to sleep; `refused` says which apps hold it. It locks nothing:
the menu bar's `sleepComputer` does that first. `loginSession.unfinishedWork` is the apps of this
person that have work under way (`setUnfinishedWork`), read before the calls above.

## Cities (`useCitySearch`, `useCity`)

Who keeps location services off types a city instead (T2962). The system carries a list of about 65,000
cities, `/usr/share/rouge-cities/cities.tsv`, and these two look in it. Nothing that is typed leaves the
computer, and nothing of it is written to a log, an error or a file. An app calls them in a controller hook
of its own, which a canvas entry fakes with `fakeCities`.

```ts
const search = useCitySearch(typed);
const saved = useCity(account.place?.city);
// To save a choice: privacy: { place: city.place }
```

| `useCitySearch(typed)` | |
| --- | --- |
| `idle` | nothing is typed |
| `unknown` | the first answer is on its way |
| `noList`, with `why` | there is no list to look in: `missing`, `version` (a form that this library does not know) or `broken` |
| `value` | `cities`, at most 24 (`CITIES_AT_MOST`), the largest first; none is no match. `hasMore`: there are more, so ask for more letters. `isOutdated`: these are of an earlier text, and the answer is on its way |

| A `City` | |
| --- | --- |
| `number` | its lasting number in the list |
| `name` | in the app's language (`de`, `fr`, `es`, `pt`, `it`, `zh`, `ko`), else in English |
| `region` | in English, `""` where the list has none |
| `country`, `countryName` | two letters, and the name in the app's language |
| `zone` | a time zone's name, or `undefined` where the list is not sure: the city can still be chosen, so ask for the zone |
| `place` | `{ city, name, latitude, longitude }`: what to save, exactly (`AccountPlace`) |

Show the region and the country with every name: thousands of names are there more than once.

`useCity(number)` is `idle` with no number, then `unknown`, then `city`, `notInList` (a newer list no longer
has it) or `noList`. For anything but `city`, keep and show the saved name, and replace nothing.

### What finds a city

- The start of its name, or of a later word of it ("Francisco"), in English, in any of the seven other
  languages or in the country's own, whatever language the app is in.
- Case, accents and dots do not count: "washington dc" finds "Washington D.C.". Nor does the difference
  between `ł` and `l`, `ø` and `o`, `đ` and `d`, `ß` and `ss`.
- A space, a hyphen, a slash, a bracket and an apostrophe count the same: "winston salem", "aix en
  provence". A name with an apostrophe is also found written as one word: "laquila", "ndjamena".
- A name with the word "Saint" is also found with "St": "st petersburg" finds Saint Petersburg and St.
  Petersburg.
- A German name with ä, ö or ü is also found with ae, oe or ue: "muenchen", "koeln", "zuerich".
- A second part narrows, after a comma or a space: the start of a word of the region or of the country's name
  in the app's language, or the country's two letters, and also "USA" and "UK". "Springfield Illinois",
  "Santa Cruz, US", "Cambridge UK".
- The cities whose name starts with all that was typed come first ("New York"), and then those that the
  narrowed readings find, each group the largest first.

A region has an English name only, and a country's name is matched in the app's language only. A person with a
German app finds "Springfield Illinois", since the region is written so, and "Springfield Vereinigte Staaten"
or "Springfield USA"; not "München Bayern" (the list says Bavaria) or "Springfield United States". A name that
the list does not have is not found: an old one ("Bombay"), or "Saint" for a city that it writes only "St".

### When it is read

The file is read at the first letter typed or the first number looked up, not when the app starts, and let go
ten seconds after no search holds it. A search holds it while its field has text. Reading it takes a fraction
of a second, off the app's main thread or in short turns of it; each search after that a few milliseconds.

In a test, `startFakeCities()` of `@rouge-kit/system/testing` gives this process a small made list, or a text
of the test's own, until `stop()`.

## The first account, for the setup program

`@rouge-kit/system/first-account` makes the first account of a new computer, shows its recovery key and signs
the person in (T1817). It is for the setup program only: the service's socket refuses any other, which
reads here as a computer that does not answer. It is an entry of its own, not part of the main one. The
design, with every way it can end, is
[docs/proposals/first-account.md](../../docs/proposals/first-account.md).

`useFirstAccount()` gives where the operation is, and with it the moves that are possible there: `create`
in `ready`, `leave` while the folder is made, `confirm` and `leave` while the key is shown, `askAgain` in
`notKnown`. A move of a state that has passed does nothing. Read it in a controller of the app's own.

- `create`'s answers may have `privacy`, as for [a change](#privacy-answers-and-the-personal-setup) but
  with no `"none"`: give what was answered and leave the rest out. The account is made with them or not at
  all. With location on there is no `place`. A system from before them refuses a `create` that has any, as
  `request`; the stand-in does so with `isWithoutPrivacy`.
- It belongs to the program and not to a page: a page that goes away ends nothing.
- Keep the password in a ref, never in state, a draft or a saved answer, and draw the key from the state.
  Neither is wiped from memory before the program ends.
- `before` in `ready` says how the last try ended. `undone` is that the key that was shown opens nothing: give
  the password page a new `key` then, as the example there does, so that its fields are empty. It is there from
  the first `ready` on if a key was shown before the program or the computer was started again. The operation
  keeps that in an empty file, `key-shown`, in the setup's folder: leave it there.
- `isSlow` in `confirming` and `signingIn`: it has taken a minute. Say so, and offer nothing: how it ends is
  not known.
- `notKnown` with `isKeyConfirmed`: the person is to keep the key.
- `over`: show the same picture on. The system ends the program.

`@rouge-kit/system/first-account/testing` has `fakeFirstAccount(script)`, the same operation over a
connection in memory, for the canvas and for tests, and `sampleRecoveryKey` for a single page. It refuses a
`create` of a wrong form as the service does, whatever the script says. `isKeyShownBefore` begins as after a
start again.

## The questions about what an app may do

`permissionQuestions` is for the desktop's own piece that draws them, and for nothing else: the service
([`com.rougeos.Permissions`](../../../os/services/permissions/README.md)) takes one follower, and a new one takes the
place of the old. `watch(onQuestion)` says the question to show now at once and at each change, `undefined` while
there is none or it cannot be known, and returns the end of the watch. `shown(number)` says that it is on the
screen; then `answer(number, [{ word, isYes }])` (a word left out is a no) or `close(number)`. Each ends as `done`,
`gone` (it does not stand any more), `notDone` (nothing was kept; `reason`) or `notKnown` (the connection ended
without a reply; nothing is sent again). A test takes `startFakePermissions()` of `@rouge-kit/system/testing`.

## Who records

`deviceUses` is for the desktop's own sign (D87): who records from the microphone now, who waits to, and who was
refused (`com.rougeos.Permissions`, method `Uses`). A source as any other, read with `useSystemValue`:

- A `value` that is an empty list says that nobody records.
- `unknown` says that it is not known who does: before the first answer, and once the connection ends. `noService`
  says that this system cannot tell. **Neither is ever to be shown as nobody.**

Each entry has `word` (`microphone`; others to come), `state` (`open`, `waiting`, `refused`), `since` (seconds of
`CLOCK_BOOTTIME`), and `app`, the app's id, or for a program without one `name`, what it calls itself, which nobody
checked: say "a program that calls itself …". The service takes three followers at a time.
`startFakePermissions` answers it too: `record(list)`, and `record(undefined)` for not known.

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
  missing, no helper). **It proves that nothing was sent**, so it may be offered again;
- `{ kind: "unknown", detail? }`: it was handed on and its end was not heard, so it may or may not have
  happened. Show the value read back; nothing is tried again by itself. Any source that takes writes can
  say it: the helper went with the write under way, or
  - the sound's tool did not answer (`detail` says so);
  - a player did not answer, or the connection failed after the call;
  - the service manager, or the bus, went after it was asked to end an app;
  - brightness: the service was sent the change and its answer was not seen;
- `{ kind: "invalid" }`: not a value the source takes (a volume outside 0 to 1).

A write made while another of its kind is waiting replaces it: dragging a slider sends the last
value, not every one, and a mute between two volume changes still happens.

A place in the track is `set({ action: "seek", player, track, seconds })`, from the track's start; past
its end is its end. It names the song it was pressed on, so that a press as the song changes moves
nothing in the next one. Ask once, as the pointer lets go: the value read back is where the player is.

A press on the player names the player it was made on, and is `superseded` if another is shown by
then: a pause pressed as the shown player changes pauses nobody. A play replaces a waiting pause
(or play); skips count, up to eight waiting. A press the player says it cannot do is refused at
once, in the helper's words.

`{ action: "pauseAll" }` is no press, and names no player: every player that plays is paused, whichever
is shown, as when somebody else's desktop comes to the front (T2489). Each is asked once and side by
side, so one that does not answer holds up no other. It is `done` once all have answered, 2 s at most.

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
  /** To a place in the track, in seconds; nothing where `player.canSeek` is false. */
  readonly onSeek: (seconds: number) => void;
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
    onSeek: seconds => {
      if (p?.player !== undefined && p.track !== undefined && p.canSeek) {
        write.set({ action: "seek", player: p.player, track: p.track, seconds });
      }
    },
  };
});
```

The position, advanced while the row is drawn: the hook runs in the row's component, so that its
timer starts with the row and ends with it.

```ts
// src/usePlayerTime.ts
import { controller } from "@rouge-kit/react";
import { mediaPositionAt, type MediaPlayer } from "@rouge-kit/system";
import { useEffect, useState } from "react";

export interface PlayerTimeController {
  /** Seconds into the track now; undefined when the player does not say. */
  readonly seconds: number | undefined;
  readonly length: number | undefined;
}

export const usePlayerTime = controller(function usePlayerTime(p: MediaPlayer): PlayerTimeController {
  const position = p.position;
  const [now, setNow] = useState(() => performance.now());
  useEffect(() => {
    setNow(performance.now());
    if (position === undefined || position.rate === 0) return;
    // Each tick on the next whole second of the track, the step "1:23" needs.
    let timer: ReturnType<typeof setTimeout>;
    const tick = () => {
      const t = performance.now();
      setNow(t);
      const seconds = mediaPositionAt(position, p.length, t);
      // At the track's end it stays: the next track is a new value.
      if (p.length !== undefined && seconds >= p.length) return;
      timer = setTimeout(tick, ((Math.floor(seconds) + 1 - seconds) / position.rate) * 1000 + 5);
    };
    tick();
    return () => clearTimeout(timer);
  }, [position, p.length]);
  return {
    seconds: position === undefined ? undefined : mediaPositionAt(position, p.length, now),
    length: p.length,
  };
});
```

## What runs

The values come from the framework's helper, `kit-system` ([desktop/system](../../../desktop/system/README.md)),
one process per family (`appearance`, `keyboard`, `network`, `power`, `sound`, `player`, `apps`, `units`, `storage`, `computer`), started at the family's first watch and ended after
its last. An app that reads no source starts nothing and loads nothing more. A helper that ends shows its
values as unknown, and is started again after a pause.

A page left and opened again at once starts a new helper while the old one is still ending. The old
one is no longer heard: nothing it says, and not its end, touches what the new one gives.

`folders.standard` starts no process: it is files alone, read in the app's own, one operation at
a time, with watches on the directories on the way and nothing running between changes. Measured on
the build machine (2026-12-23, aarch64): the first value 0.6 to 2.8 ms after the watch, which itself
returns at once, and one wakeup in 2 seconds at rest. A change by any program directly inside a
folder on the way (Home itself, the settings folder) wakes the app; one that is not of a name it
follows is passed over with nothing read.

`apps.running` starts no process either. It is read in a thread of its own in the app's process, started
at the first watch and ended after the last. The kernel now and then takes several milliseconds over one
unit (14 at the longest seen), and the app's own thread should not wait for that. Measured with 40 units on
a busy Linux machine (2026-12-23, aarch64, load 7 to 17): 7 to 9 ms of processor time a second for the whole
process, and 6 to 16 MB while it is watched. The app's own thread gets one finished value a reading, 0.02 ms
at the median. The first watch costs it 8 ms once (38 at the highest load), to start the thread: not at
each reading.

The helper is found through `KIT_SYSTEM_HELPER`, else beside the framework's native module
(`KIT_ADDON`), else, in a checkout, in `desktop/system/target/release`. Not found, the values stay unknown, and the app's
standard error says why, once.

## Checks

`tools/yarn workspace @rouge-kit/system run test`: first the package's typecheck (the node tests run with type
stripping, which checks no type), then the helper's processes as the package runs them, with a stand-in
helper (`test/fakeHelper.mjs`), and the values read from its lines; then the standard folders over
accounts made for the test, on Linux, and the app's own folders; then the running apps over a tree of
units made for the test, and, where the user has a service manager, over real units against its own
count; then the calls to a service, against the package's fake one, the apps service's readers
against its interface file and its recorded examples, and the answers service, with its stand-in, against its own;
`answers.list` is checked over that stand-in too. The trial
of the answers service against the real program, on a built system, is `test/answersTrial.mjs`; its
head says how it is run. The trial of the first account against the real service, on an image, is in
`trial/`: the suite runs its program, and `guest.py` there is root's side. The helper with an app's
side (Node with this package, its wakeups at rest) is checked by `desktop/system/tests/power.py`.
