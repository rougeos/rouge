# How a TSX app reads and sets system values (T556)

**Status: a study for the kit coordinator, 2026-12-22, kept for its reasons. What was decided from it
is D228, and what is built is `@rouge-kit/system` ([its README](../../packages/system/README.md)).** D224 holds: an app is all TSX or all Rust. So the third way
below, an app's own Rust, is described and costed, not built.

**How claims are marked.**
- **(R)** read in our files at the commit this was written on.
- **(M)** measured by the throwaway prototype of section 7, on the remote build machine.
- **(OS)** the base system's coordinator's answer of 2026-12-22, recorded in T556.
- **(A)** the apps coordinator's answer of 2026-12-22, recorded in T556.
- **(D)** another project's documentation or behaviour, as I know it; not re-read for this study.
- **(C)** conjecture: a design not tried, or an estimate.

## 1. In short

- **What an author writes is the same for the first two ways:** a controller hook of the app's
  own over a typed source of the framework's (`useSystemValue(power.displayDevice)`), faked on the
  canvas like any controller. No bus, process or protocol shows (section 3).
- **Both were prototyped and measured** on one read, the battery's level with its change signal
  (section 7). Both answer in a few milliseconds, carry a change in about a millisecond, and wake
  0 times at rest, once the D-Bus library runs on Tokio; on its default executor it wakes twice a
  second for ever. An app that asks for neither pays nothing measurable.
- **The volume has no bus interface;** its library is C with its own loop. A helper keeps a
  fault there out of the bar. PipeWire's own monitor costs 0 wakeups and about 1 MB at rest
  (section 8).
- **A sandboxed app reaches the same with any of the three ways:** what its sandbox gives. The
  system bus is not in it. A portal or a broker of ours would be needed, and nothing asked today
  needs one (section 5).
- **Recommendation: the second way, a helper of ours per family of values, behind the interface
  of section 3** (section 9). The third way, an app's own Rust, is not needed for system values,
  so D224 is not touched and there is no question for the owner.

## 2. What is asked for

The menu bar and Settings need values no TSX code can read today. Kit has no D-Bus or PipeWire
binding **(R)**. The bar reads its battery from the kernel's files in TypeScript today
(`apps/shell-menubar/src/useBattery.ts`), and Caps Lock comes on the compositor's feed **(R)**.

| Value | Who needs it | Where it lives | Read | Told of a change | Set |
|---|---|---|---|---|---|
| Volume, mute, the output's name and kind | bar, Settings' Sound | PipeWire with WirePlumber; no D-Bus interface **(OS)** | the default sink's node: its volume, mute, description, port | PipeWire's own events on its socket | the node's parameters, through WirePlumber |
| The players: title, artist, state, position | bar | MPRIS names on the session bus **(D)** | `Player` properties | `PropertiesChanged`, `Seeked` | `PlayPause`, `Next`, `Previous` |
| Screen brightness | bar, Settings | the kernel's backlight files; logind on the system bus **(OS)** | `brightness`, `max_brightness` | no signal: a device event (udev) | logind's `SetBrightness`, for the active session |
| Battery and power: presence, level, state, the two times, health, cycles | Settings' first read **(A)**, bar | the power service (UPower) on the system bus **(OS)** | the display device's properties, each of which may be absent **(OS)** | `PropertiesChanged` **(OS)** | nothing |
| Caps Lock | bar | the compositor | the piece's feed **(R)** | the feed | nothing |

What Settings asks first **(A)**: reading Battery and Power, with no battery told apart from a
missing service, after a reconnect too; then writing Sound (the default output, volume and mute,
shared with the bar, following changes made elsewhere, and showing a refusal). Settings stays
unprivileged.

Who runs these apps: the bar and Settings ship in the image, unsandboxed, as the user, with no
privilege of their own (D203, `specs/03-app-model.md` **(R)**). An app from the store is a
Flatpak: a filtered session bus, no system bus **(OS)**, and the sound server's socket if it asks
for it **(D)**.

## 3. What an app's author writes

The same TSX for the first two ways. The framework's package (here `@rouge-kit/system`; the name
is a placeholder) gives one typed source per value. The app reads it in a controller hook of its
own (D209, `docs/app-structure.md`), so a canvas entry or a test fakes the controller and shows
the screen in any state, with no service running.

The battery, as Settings would read it:

```ts
// apps/settings/src/useBatteryStatus.ts
import { controller } from "@rouge-kit/react";
import { power, useSystemValue } from "@rouge-kit/system";

export interface BatteryStatusController {
  /** `unknown` until the first answer; `noService` when the power service is not running;
   *  `noBattery` on a machine with none. */
  readonly status: "unknown" | "noService" | "noBattery" | "battery";
  readonly level: number | undefined;
  readonly state: "charging" | "discharging" | "full" | "notCharging" | undefined;
  /** Seconds; undefined when the service does not say. */
  readonly timeToEmpty: number | undefined;
  readonly timeToFull: number | undefined;
  readonly cycles: number | undefined;
}

export const useBatteryStatus = controller(function useBatteryStatus(): BatteryStatusController {
  // Subscribes while a component that calls it is mounted; the source is opened at the first
  // subscriber and closed after the last.
  const device = useSystemValue(power.displayDevice);
  if (device.kind !== "value") {
    return { status: device.kind, level: undefined, state: undefined, timeToEmpty: undefined, timeToFull: undefined, cycles: undefined };
  }
  const d = device.value;
  return d.isPresent
    ? { status: "battery", level: d.percentage, state: d.state, timeToEmpty: d.timeToEmpty, timeToFull: d.timeToFull, cycles: d.chargeCycles }
    : { status: "noBattery", level: undefined, state: undefined, timeToEmpty: undefined, timeToFull: undefined, cycles: undefined };
});
```

The volume, as the bar and Settings' Sound would both read and set it:

```ts
// apps/settings/src/useSoundOutput.ts
import { controller } from "@rouge-kit/react";
import { sound, useSystemValue, useSystemWrite } from "@rouge-kit/system";

export interface SoundOutputController {
  readonly name: string | undefined;
  readonly volume: number | undefined;
  readonly isMuted: boolean | undefined;
  /** The last write's refusal, in the service's words, until the next write. */
  readonly refusal: string | undefined;
  readonly onVolume: (volume: number) => void;
  readonly onMute: (isMuted: boolean) => void;
}

export const useSoundOutput = controller(function useSoundOutput(): SoundOutputController {
  const output = useSystemValue(sound.defaultOutput);
  // A write is a request: the value shown is the one read back, so a change made elsewhere
  // and a refused change show the same way.
  const write = useSystemWrite(sound.defaultOutput);
  const o = output.kind === "value" ? output.value : undefined;
  return {
    name: o?.description,
    volume: o?.volume,
    isMuted: o?.isMuted,
    refusal: write.refusal,
    onVolume: (volume) => write.set({ volume }),
    onMute: (isMuted) => write.set({ isMuted }),
  };
});
```

A canvas entry, with no sound server:

```tsx
<Fakes fakes={[fake(useSoundOutput, () => ({ name: "Speakers", volume: 0.4, isMuted: false,
  refusal: undefined, onVolume: () => {}, onMute: () => {} }))]}>
  <SoundPage />
</Fakes>
```

What the author never sees: a bus name, an object path, a PipeWire id, a process, or anything of
the renderer or of the windowing protocol. The sources are the framework's: a typed list that
grows by need (the power service's device, the default output, the players, the screens'
brightness), not a general D-Bus binding.

Under the first two ways, `useSystemValue` is the same hook: a store that the source's native
side feeds, read with React's external-store subscription. What differs is only where the native
side runs. So the choice between them can change later without one app's line changing **(C)**.

The third way is different for the author: the app writes the read in Rust (section 4.3).

## 4. The three ways

### 4.1 The framework's own module, in the app's process

A second Node-API module of the framework's, beside the one every app loads, required by the
package the first time an app watches a value. One thread of its own reads the source; each value
reaches JavaScript as a call from that thread.

- **Who owns the native code.** The framework: one Rust crate, built for both architectures with
  the rest of the framework.
- **A crash.** In the app's process. A Rust panic on its own thread can be caught there and said
  as an error value. A fault in a C library under it (the sound server's, section 8) ends the
  app, the bar included.
- **A change.** The bus's signal wakes the module's thread, which hands the value to the app's
  loop. With the D-Bus library on a Tokio runtime: 0 wakeups in 10 s at rest; on its default
  executor: 2 a second, from one idle thread of a pool that never ends (section 7) **(M)**.
- **What it adds to the image for good.** The module, 1.9 MB stripped for aarch64; the D-Bus
  library and what it brings, 77 crates on Tokio, vendored, each licence checked (all MIT or
  Apache-2.0 or a choice including one; section 7); for the sound, libpipewire and libwireplumber,
  which are in freedesktop-sdk (`bar-center-piece.md`) **(R)**.
- **What an app that asks for it pays (M):** about 3 to 7 ms from its first watch to the first
  value, the module's load included; 5 more threads; about 3 MB more resident memory, of which
  its anonymous private memory is less than the spread between runs.

### 4.2 A helper process of ours, read as lines of JSON

A small program of ours, started by the framework's package the first time an app watches a
value of its family, and read as lines of JSON on a pipe, as the compositor's feed already is
(`readsShellFeed`) **(R)**. A write goes the other way, a line with a number, answered by a line.

- **Who owns the native code.** The framework: the helper is a binary of ours, shipped with the
  framework (the image's copy and the framework Flatpak's, D203) **(R)**.
- **A crash.** The helper ends; the app reads the end of the pipe, shows the value as unknown,
  and starts the helper again after a pause. The app does not end. A fault in a C library under
  the helper is the helper's.
- **A change.** The bus's signal wakes the helper, which writes a line; the app wakes on the line.
  On Tokio: 0 wakeups in 10 s at rest in the app and in the helper **(M)**.
- **What it adds to the image for good.** The helper, 1.8 MB stripped for aarch64, and the same
  crates and libraries as the first way: the read's code is the same, only its process differs.
- **What an app that asks for it pays (M):** about 3 ms from the spawn to the first value
  (median; up to 15 ms); no thread more in the app, about 3 MB more resident in it (Node's child
  process and line reading); and the helper: 5.6 MB resident, 2.4 MB of it its own anonymous
  memory, 5 threads. Two apps that read the same family (the bar and Settings) run two helpers.

### 4.3 An app's own Rust for data (deferred by D224)

The app ships a library per architecture beside its TSX; the framework loads it and the TSX calls
it, typed. The hybrid study's shape would carry it (`kit/docs/proposals/hybrid-components.md`,
its option B: the app's Rust on the app's thread, loaded by the framework's module) **(R)**.

- **What the author writes.** The read itself, in Rust, with any crate the app picks; and the TSX
  controller that calls it. The app's build compiles it for x86_64 and aarch64.
- **Who owns the native code.** The app. The framework owns only the loading and the types.
- **A crash.** In the app's process: a fault ends the app.
- **A sandboxed app.** Reaches what the app reaches, no more: the same as the first two ways.
- **A change.** As the app's Rust wants it: a signal, or a poll if its author writes one. The
  framework cannot hold an app to zero wakeups at rest.
- **A write.** Authorized by the service, as in the first two ways.
- **What it adds to the image.** Nothing for good; each app brings its own library.
- **What it costs.** It is the hybrid question that D224 put later, so it is the owner's to open.
  For system values it gives nothing the first two ways do not: the values are few and common to
  every app, so the framework is the place to write each read once.

## 5. What a sandboxed app can reach, and how it would ask

All three ways run the read with the app's own rights: in its process, or in a child it starts,
which inherits its sandbox. None of them reaches more than the app may. So what a sandboxed app
can read is set by its sandbox, not by the way chosen.

| Source | The bar and Settings (in the image, unsandboxed) | An app from the store (a Flatpak) |
|---|---|---|
| The power service (system bus) | reads it, with signals **(OS)** | cannot: no system bus in the sandbox **(OS)** |
| The sound server | reads and sets it as the user | only through the sound server's socket, if its manifest asks for it; that socket gives the whole server, not one value **(D)** |
| The players (MPRIS, session bus) | read every player | may own its own player's name with no grant **(OS)**; reading others' needs a talk permission in its manifest **(D)** |
| Brightness (kernel files, logind) | reads the files; sets through logind for the active session **(OS)** | cannot: no system bus, no `/sys` write **(C)** |

How a sandboxed app would ask, if one ever needs these:

- **A portal.** The portal frontend checks the caller and forwards to a backend of ours
  (`specs/03-app-model.md`, section on portals **(R)**). The upstream set has a power-profile
  monitor and a network monitor, none for the battery's level or the volume **(D)**. A new portal
  interface is an upstream proposal or one of our own; either is the OS coordinator's.
- **A broker of ours on the session bus.** A small session service that answers a fixed set of
  read-only values (the battery's level and state, say), identifies its caller as the portal
  frontend does, and refuses writes. The sandbox's bus filter would let the app talk to it
  by name. This is a new service that any local process can reach, so it goes to both outside
  reviewers before it merges (AGENTS.md); it is not proposed now.

Nothing asked for today needs either: the bar and Settings are in the image. The hooks of
section 3 would stay the same over a broker: only the native side would change **(C)**.

## 6. How a write is authorized

The framework adds no permission of its own: each service authorizes the writes it takes, and
the framework only carries the request and brings back the answer.

- **The volume and mute.** WirePlumber and PipeWire take a change of the default output's
  parameters from a client connected as the user **(D)**; the bar and Settings are such
  clients. How PipeWire's access rules treat a sandboxed client was not tried here **(C)**.
- **The brightness.** logind's `SetBrightness`, allowed with no root for the active session's
  own processes **(OS)**. True of logind in general; not tried on our image: the base system's
  test machine has no backlight device, so neither the kernel's files nor the call have been
  exercised there. Untried until a machine with a panel reads it.
- **The battery.** Nothing is written.

A write is a request, not a state: the hook shows the value read back from the service, so a
change made elsewhere and a refused change show the same way, and a refusal comes back in the
service's words as the write's result (`refusal` in section 3). A write that reaches no service
(the helper or the bus gone) is a refusal too, said as such.

## 7. The prototypes

Throwaway, not committed: under the worktree's gitignored `build/t556/`, outside kit's Cargo
workspace, run on the remote build machine in the workflow's container (aarch64, Node 26.15, the
process pinned to 4 CPUs, `MALLOC_ARENA_MAX=2` as the launcher sets it). Five jobs on 2026-12-22;
the numbers below are from the last two.

**What was built.**
- **One read, written once:** the power service's display device, its `Percentage` now, then at
  each `PropertiesChanged`, subscribed before the first read so that no change is lost between
  the two. On zbus 5.19 (pure Rust, MIT), in two builds: its default executor (async-io) and a
  Tokio runtime.
- **Way 1:** a Node-API module (napi 3.17, as the framework's own), required at the first watch;
  its thread hands each value to JavaScript.
- **Way 2:** a helper binary writing each value as a line of JSON; the app spawns it and reads
  the lines.
- **A stand-in for the power service** on a private bus (`dbus-daemon` with the session
  configuration), since the container has no system bus and no battery; it changes the value
  when told, with the signal a real service sends.
- **Four kinds of process**, measured alike: an app that imports nothing; one that imports the
  package and asks for nothing; one that watches through the module; one that watches through
  the helper. Each waits 2 s, then is measured over 10 s at rest; then the value is changed.

**Results (M)**, medians of five runs (seven for the first two rows), times in ms:

| | First value after the call | Wakeups in 10 s at rest | Threads | Resident (MB) | Anonymous private (MB) |
|---|---|---|---|---|---|
| Asks for nothing, imports a stand-in package | — | 0 (7 of 7) | 7 | 54.1 | 14.4 |
| Asks for nothing, imports the package | — | 0 (7 of 7) | 7 | 53.6 | 13.9 |
| Module, default executor | 5.4 (5.0 to 9.0); its load 2.5 | 19 to 20 | 11 | 55.9 | 14.1 |
| Module, Tokio | 7.3 (3.1 to 14.5); its load 4.9 | 0 | 12 | 56.6 | 14.4 |
| Helper, default executor: the app | 11.2 (10.7 to 27.5) | 0 | 7 | 55.6 | 14.4 |
| the helper itself | | 19 to 20 | 4 | 5.1 | 2.4 |
| Helper, Tokio: the app | 3.3 (3.0 to 15.2) | 0 | 7 | 56.3 | 15.1 |
| the helper itself | | 0 | 5 | 5.6 | 2.5 |

- **An app that asks for neither pays nothing measurable.** Against a baseline that imports a
  stand-in of the same shape: no module mapped, no child process, no thread more, 0 wakeups,
  and its memory inside the baseline's own spread (resident 53.1 to 54.6 MB against 53.1 to 55.0;
  anonymous 13.4 to 14.8 against 13.3 to 15.3). Its time to ready, 21 to 24 ms, is inside the
  baseline's 11 to 27 ms, which is Node's own start.
- **A change** reached the app with the right value in every run of every mode, in 0.3 to 5.6 ms
  (under 1 ms in most). In the second after it the app woke 0 to 3 times, once 13 (the module on
  the default executor, its first run).
- **Where the 2 wakeups a second come from:** the thread pool for blocking work under zbus's
  default executor (the `blocking` crate, 1.7.0). Its idle thread waits with a 500 ms timeout and
  ends only when the pool holds more threads than its limit (read in its source, `main_loop`), so
  it wakes twice a second for ever. Under Tokio no thread woke at rest.
- **Memory is the weakest number.** The anonymous memory of one mode varies by about 1.5 MB
  between runs, more than what the module adds; the resident memory varies less, and the module
  or the helper adds about 2.5 to 3 MB of it to the app (the module's file, its threads' stacks,
  Node's code for child processes), a reading rather than a measure.
- **Not measured:** in a real app with a window (only a Node process at rest); on x86_64; on a
  real system bus and a real battery; a write.

**Sizes and crates (M).** Stripped, release, aarch64:

| | Default executor | Tokio |
|---|---|---|
| Module | 1.79 MB | 1.92 MB |
| Helper | 1.65 MB | 1.78 MB |
| Crates in the module's closure | 102 | 77 |

Of the 102 with the default executor, 32 are already in kit's lock at the same version, 25 at
another, and 45 are new; neither zbus nor Tokio is in kit's or the compositor's lock today
**(R)**. Every licence in the closure is MIT, Apache-2.0, ISC or Unicode-3.0, or a choice that
includes MIT or Apache-2.0; one crate offers LGPL-2.1 as a third choice beside MIT and
Apache-2.0. The Tokio closure's licences were not listed one by one.

## 8. The volume: a source with no bus interface

The sound server has no D-Bus interface **(OS)**. Its own library speaks its protocol on a
socket of the session, with its own loop, and WirePlumber's library adds the default output and
the policy on top. Both are C, in freedesktop-sdk **(R)**.

**The helper fits it better.** The read of the volume needs a C library with a loop and threads
of its own in whatever process holds it. In the app's process (the first way) a fault there ends
the bar; in a helper it ends the helper, which starts again. The helper also speaks the same lines
to the app as the power read does, so the package has one way to read every family.

**The monitor's cost at rest (M).** PipeWire's own monitor (`pw-dump --monitor`, in the image
**(OS)**), connected to the server and listening for every change, under PipeWire 1.6.12 with
WirePlumber and a null output (the version the measuring job fetched from a distribution's packages; the
workflow's container has no sound server of its own, and the image carries 1.6.11 **(OS)**):

| | Result |
|---|---|
| Wakeups in 10 s at rest | 0, three runs out of three |
| Private memory | 0.9 MB, 0.9 MB, 2.8 MB |
| Threads | 1 |
| A volume set elsewhere (`wpctl set-volume`) | seen at once, as a change of the output node |
| The server itself at rest | 0 wakeups in 10 s |

`pw-dump` writes the whole object on each change, about 14 KB here. A helper of ours would link
the same libraries, keep only the default output's few values, and write a line when one changes
**(C)**. Its cost should be near this monitor's; it is not built.

## 9. Recommendation

**Way two, behind the interface of section 3, for every value asked for today. D224 is not
touched, so there is no question for the owner.**

- **One interface for the author, whatever runs underneath.** The app reads a typed source in a
  controller hook of its own and fakes it on the canvas; no bus, process or protocol shows. So
  the way underneath can change later (to a shared service, to the first way for one family)
  with no app's line changing **(C)**.
- **The helper, because a fault stays in it.** The sound needs a C library with its own loop;
  the bar is a piece of the shell. Measured, the helper costs about what the module costs, and
  both cost nothing at rest **(M)**.
- **On Tokio, not on the D-Bus library's default executor.** The default executor wakes twice a
  second, for ever, from one idle thread (section 7). On Tokio, the same read woke 0 times.
- **One helper per family of values**, power and sound first, each started at its first watch
  and ended when no component watches it any more. Two apps watching the same family run two
  helpers, about 2.5 MB of anonymous memory each **(M)**; a session service shared by the apps
  would save that, and is the shape a broker for sandboxed apps would take (section 5), but it is
  a new service and not needed for the bar and Settings.
- **What it adds to the image for good.** One helper binary of ours (about 1.8 MB for aarch64);
  the D-Bus library on Tokio, 77 crates, vendored with a licence check; libpipewire and
  libwireplumber from freedesktop-sdk, which the base already has (`bar-center-piece.md`) **(R)**.

What it costs:
- A process per app per family, and its start: about 3 ms to the first value **(M)**.
- A line protocol between the package and its helpers, to be versioned with the framework.
- A write is a round trip through the helper; its answer is the value read back.

The first way stays the better one if a value must be read at a high rate in the app's own frame
(the spectrum of the bar's step 4, 26 bands 20 times a second): lines on a pipe would carry it,
but its cost is not measured here **(C)**.

## 10. Open

- **The spectrum** (the bar's step 4): a capture stream, 20 readings a second while something
  plays. Whether it goes through the sound helper's lines is to be measured at that step.
- **Brightness** has no change signal: a device event (udev) tells of another's change **(OS)**.
  The power helper or a third one would watch it; not prototyped.
- **The players** (MPRIS) are on the session bus, which the bar reaches: the same helper shape,
  with one more family.
- **No battery told apart from a missing service, after a reconnect** **(A)**: the helper watches
  the service's name on the bus (`NameOwnerChanged`) and reads again when it comes back. Not in
  the prototype, which reads one value.
- **A sandboxed app's reach** is the OS coordinator's to set (section 5); nothing here needs it.
- **What the package is called** and where its sources are listed: the kit coordinator's.
