# The helper for system values

`kit-system FAMILY` is the framework's helper process for system values (D228; the study is
[docs/proposals/system-values.md](../../kit/docs/proposals/system-values.md)). An app does not run it by
hand: the package [`@rouge-kit/system`](../../kit/packages/system) starts one per family at the first
watch of one of its values, and ends it after the last, by closing its input.

It is a child of the app, on a pipe. It listens on no socket, and holds no privilege of its own: it
reads the system bus and the session bus, and starts the sound server's tools, as the app's user.
One family has a name on the session bus, which every app may call: `statusIcons`. So a change to that
one goes to both outside readers (`agents/outside-reviews.md`); the others take calls from nobody.

Beside it is `kit-artwork`, which finds the picture of the song playing ("The artwork program",
below). That one is behind a socket of the account's and reads what a player names, so a change to
it goes to both outside readers. So does one to `rouge-menus`, which reads the apps' menus for the
desktop and takes a name on the session bus ("The menus program").

## The protocol

Lines of JSON on its standard output, one a message.

- The first line is `{"family":"power","protocol":1}`. The package refuses a helper of another
  number, and does not start it again: its values stay unknown, and the reason is on the app's
  standard error.
- Then a line for a source each time what it holds changes:
  `{"source":"power.battery","state":"value","value":{…}}`, or `"state":"noService"` (no service
  to ask: none running, or no system bus at all, as in a sandbox, or one that does not answer), or
  `"state":"unknown"` (it could not read it for another reason, said on its standard error).
- **What `unavailable` proves, in every family: nothing was sent.** A write that may have happened ends
  `unknown`, and so does every write under way when a helper that was running goes (the package says that one).
  Sound and player say `unavailable` for no output, no player, no tool or no service; appearance for a file it
  could not read, lock or make a folder for; units for no bus.
- Its standard input is how it is ended: closed, the helper ends. A write comes as a line there,
  `{"write":"sound.output","id":7,"value":{"volume":0.4}}`, and its answer as a line out:
  `{"source":"sound.output","write":7,"result":"done"}`. The result is `done`, `refused` (with
  `detail`, the service's own words), `unavailable` (nothing to write to: no service, no output,
  no tool, or one that did not answer), `invalid` (not a value the source takes; no tool is run)
  or `superseded` (a later write of the same kind replaced it before it ran, or, for the player,
  another player is shown). A write is a request: the value the app shows afterwards is the one
  read back.
- A source that costs more than listening is served only while it is watched, and the package says
  so: `{"watch":["player.artwork"]}`, the whole list each time it changes, `[]` for none. Until
  then the helper serves none of them. `player.artwork` is the only one.
- `units` is the one family that may outlive its input: an app that somebody said to end is ended, though who asked
  has gone. It writes nothing meanwhile, takes as long as the write would (below), and 30 seconds at the very most.
  For the same reason a line that nobody takes does not end it; its input does.
- When it ends for any other reason (the bus went, it failed), every value of its family is
  unknown in the app, and the package starts it again after a pause: 1 second, doubled at each
  end to 30, and 1 again once one has run a minute.

Nothing in the helper polls, but for the tries at a bus or a server that is not there, a minute
apart at most, and the apps' folders, read again every five minutes. Between two changes its threads
sleep in a read: for power the runtime's on the bus and the input's; for sound the monitor's reader,
the input's and the main loop's on its channel; for the player and the units the runtime's (which holds its
loop) and the input's; for the apps one a folder on its watches, the one that writes their names, and the
input's; for storage the one on its watch and timer, which the service's renewal wakes every 10 s, and the input's. The checks below count their wakeups.

## The families

### `keyboard`

One source, `keyboard.settings`, of `~/config/desktop/keyboard.json`:

- **`shortcutKey`**, which key is for shortcuts: `"command"` or `"control"`. Not set is Command. The portal
  service tells apps.
- **`methods`**, the ways to type that the person has added (T1922), in their order:
  `[{"typing": "korean"}, {"layout": "ch", "variant": "fr"}]`, 16 at most, each once. Not set is none.
  The account's own layout is always there, before them, and is not named here: nobody can take away the
  way that their password is typed. One that the compositor does not know is kept, and passed over there.
- **`isForgettingWords`**, only ever `true`: what the typing methods learned from the person is to be
  forgotten (Settings, "Forget Learned Words"). The compositor ends the methods' program, removes the
  program's own folder of words, starts it again and takes this out of the file, so that it is absent once
  it is done. No path is in it. Where the folder can't be removed it stays `true`, with a line in the
  session's log: who shows it stops waiting after some seconds and says that it did not work.

The compositor reads all three. The value, the writes and what becomes of a file that cannot be taken are as in
`appearance` below.

### `screen`

One source, `screen.settings`: how long with no input until the screen locks and goes dark,
`~/config/desktop/screen.json`, `{"lockAfter": 600}` (30 to 86400 seconds) or `"never"`. Not set, and
anything else, is ten minutes. The compositor reads the file. The value, the writes and what becomes of
a file that cannot be taken are as in `appearance` below.

### `display`

One source, `display.settings`: the screens connected now, with the sizes each has (T3209, D285). It
is not `screen.settings`, above, which is the time until the screen locks.

- **The value** is the screens in the compositor's file, `$XDG_RUNTIME_DIR/rouge-compositor/displays.json`:
  `{"screens": [{"id", "name"?, "isBuiltIn", "sizes", "default", "now", "chosen"?, "problem"?}]}`
  (the file's `answers`, for the writes, are not passed on).
  Sizes are `{"width", "height"}` in points. What each says:
  [the compositor's displays.rs](../compositor/src/displays.rs).
- **`unknown`** is no such file, or one that cannot be taken: the compositor has not written it, or is
  one without it. An empty `sizes` is another thing: the screen has one size alone.
- **A write** is `{"screen": ID, "size": {"width": 1680, "height": 1050}}`, or
  `{"screen": ID, "isDefault": true}`, which keeps nothing. It goes to
  `~/config/desktop/screen-size.json`, the size under the monitor's id; this program alone writes
  that file, and the compositor reads it.
- **Shown first, kept second.** For a screen that is there, the helper asks the compositor for the size
  (`$XDG_RUNTIME_DIR/rouge-compositor/wish.json`, [wish.rs](../compositor/src/wish.rs)) and writes the
  choice only once the answer in `displays.json` says `applied`: so the desktop never starts at a size
  that was never shown. `not_offered`, `too_large` and `failed` end `refused` with that word as the
  detail; `superseded` ends so; no answer within five seconds ends `unknown`; no `displays.json` to be
  read ends `unavailable`. None of these keeps anything. A screen that is not there has its choice
  kept unshown, and is no error. A helper that ends while it waits keeps nothing, and a screen that
  had taken the size keeps it until the next start.
- A size kept under a connector's name, as before, is the built-in screen's, and goes with the first
  choice made for that screen.
- **Who has it.** A program in a sandbox has neither folder, so it has no such value and can write
  nothing. The sign-in window's compositor reads no account's file.

### `reopen`

One source, `reopen.settings`: whether the apps that were open are opened again at the next sign-in
(T1806), `~/config/desktop/reopen.json`, `{"isReopeningApps": false}` or `true`. Not set, and anything
else, is yes. Settings writes it, the desktop's program tells the compositor, and the question before a
restart or a sign-out has no box while it is off. The value, the writes and what becomes of a file that
cannot be taken are as in `appearance` below.

### `network`

One source, `network.settings`: whether the desktop looks for a sign-in page after it joins a network,
`~/config/desktop/network.json`, `{"isSignInCheckOn": true}` or `false`. It is the person's choice,
not what the network service says. The writes are as in `appearance` below, and so is what a write does
with a file that cannot be taken. What is read is not:

- **No file, or no such key:** `{"state":"value","value":{}}`, nothing chosen, which readers take as on.
- **A file that is there and cannot be taken or read, a value that is not true or false, or a file
  where a folder of its path should be:** `{"state":"unknown"}`, also after a choice that was known.
  Nobody is to take that for on. The next file that can be taken is a value again.
- **A write** over a broken file puts it aside, and the person's new choice holds. A file that cannot
  be read is left, and the write is `unavailable`.

### `appearance`

One source, `appearance.settings`: what the person has set in `~/config/desktop/appearance.json` (Dark Mode,
the accent, contrast, motion). The file, its keys and what each says are in the
[portal service's README](../portal/README.md#where-the-setting-lives). That service reads it
and tells every app; this family is how it is written (the desktop's program and Settings).

- **The value** has the keys that are set to something understood: `colorScheme`, `accentColor`,
  `accentFollowsWallpaper`, `contrast`, `isMotionReduced`, `isColoringOtherApps`. An absent one is the default. With no file it is `{}`. A file that
  cannot be taken changes nothing: what was last understood stays, and at the start that is `{}`.
- **A write** changes one key: `{"colorScheme":"dark"}`, or `{"colorScheme":null}` for the default.
  Anything else is `invalid`. One that changes nothing writes nothing, so no app is told.
  `accentColor` and `accentFollowsWallpaper` are the two that change more than their own key, below.
- **Writers take turns** by an exclusive lock (`flock`) on the folder, and the file is read again under
  it. A writer of another kind takes the same lock. A write waits 2 s for it at most, then is
  `unavailable`. The wait is in this family's own process, on the thread that reads its input: no
  other family waits.
- **The file is replaced whole:** a new one, on the disk before it is renamed over the old. Keys that
  are not known are kept. On a full disk, or past the 16 KB that the portal service reads, the write is
  `refused` and the old file is as it was.
- **A file that cannot be taken** (not a JSON object, over 16 KB, a link, a pipe) is put aside by the
  next write as `appearance.json.broken` (one name, the last one wins), and the new file holds the one
  key. A link is never followed, and one line in the log says it. A file that cannot be read at all, or
  a folder in its place, is left, and the write is `unavailable`.
- The helper makes `~/config/desktop` if `~/config` is there.
- **An app in a sandbox has no helper.** The Framework that Flatpak apps use leaves `kit-system` out
  (`os/elements/delivery/framework.bst`), and such an app cannot reach the person's `~/config`: the
  source is `noService`. It learns the appearance from the settings portal, as every app does.

#### The accent that follows the wallpaper

`accentFollowsWallpaper`: absent is nobody has chosen, which does what `false` does.

- **While it is `true`**, each picture chosen, by any app, gives `accentColor` its color. The wallpaper
  family does it: both files are written under one hold of the folder's lock, and each new file is
  whole on the disk before either takes its place. On a full disk neither changes. Once the wallpaper's
  file is in its place the picture is chosen: an accent that cannot follow then is put right later. Where
  `appearance.json` cannot be read, the picture is chosen and the accent stays.
- **Turning it on** matches the picture there is, in the same write. **Turning it off** keeps the color.
- **A write of `accentColor`** sets it to `false` in the same write: also of the color there is, and of
  the default.
- **A picture's color** is the one in the file beside it where that is understood: the picture's whole
  name with `.json` behind it, `{"version":1,"accent":"#rrggbb"}`, 4 KiB at most, not a link. Else
  the nearest, in hue, of our six accents (`#f0b100`, `#00c950`, `#00bba7`, `#2b7fff`, `#8e51ff`,
  `#fb2c36`) to the picture's main color. That color is clear where the pixels within 60 degrees of
  hue of each other are at least 15% of the picture and 60% of its colored pixels; colored is an
  OKLab chroma of 0.04 and a lightness over 0.2. A gray picture, a black and white one, or one of
  many colors has none, and the accent stays. So does it with the gradient.
- **The color is kept** in `wallpaper.json` with the copy's name (`accent`), so the file beside the
  picture is read once, when the picture is chosen. A picture chosen before this has none kept:
  turning following on draws the copy small and reads it.
- **`accentMatchedTo`**, in `appearance.json`, is the helper's own note of the copy that the accent
  was matched to. Where a writer was ended between the two files, the next helper of either family
  sees that another copy is the wallpaper, and puts the accent right.
- **An older image** keeps these keys (writes keep what they do not know) and acts on none: a color
  chosen there does not turn following off, and it stays until the next picture is chosen.

### `wallpaper`

One source, `wallpaper.settings`: the picture behind everything, `~/config/desktop/wallpaper.json`,
`{"picture":"18a5b0c2d3e4f501"}`. The name is that of the desktop's own copy, in
`~/config/desktop/wallpapers/`. With no name it is the desktop's gradient. The compositor reads both
([its README](../compositor/README.md)).

- **The value** has `picture`, the copy's path, to show it, and `choice`: `"picture"`, or `"gradient"`
  where the person has chosen it. Nobody has chosen with `{}`: there is no file.
- **A write** is the path of a picture anywhere, from the root: `{"picture":"/home/ann/Lake.jpg"}`, as
  an array of its bytes where they are not UTF-8, or `null` for the gradient, which makes the file if
  there is none.
- **The copy** is made first: the picture can be moved, or its disk taken out, and no sign-in waits
  for it. It is the file as it is, readable by the person alone, and costs its size on the disk, once.
  Where the file system can share the blocks of two files, it costs nothing. The copy before it is
  removed once the new one is the choice.
- **What is in the copy** is all that is in the file, also what a camera wrote there: the place, an
  older small picture. The person's own programs can read it, as they can the picture, and an app in a
  sandbox cannot. It goes when another is chosen.
- **It is tried** before it is the choice: the base's picture helper draws it once for nobody to see, as
  large as a 4K screen. That took 0.2 to 0.6 s for photos of 12 to 48 megapixels on a hosted machine. A
  helper with no end is ended after 15 seconds. A picture that cannot be drawn is refused, and the
  wallpaper there was stays. The detail of the refusal says why:
  `notFound`, `notAFile`, `notReadable` (the picture), `noSpace` (the disk, for the copy), `tooLarge`
  (over 512 MiB, or over the helper's limits), `unsupported`, `damaged`, `outOfTime`.
- `unavailable` is a fault of ours: no picture helper, or a settings file that cannot be read.
- **A newer write** ends the one before it, which is `superseded`; a line that is not a write of this
  source ends nothing. A write takes as long as its file takes to be read, on a thread of its own.
- **Copies that are left**, by a helper that was ended, go at the next write, done or refused. Only files
  with a name of ours (16 of `0-9a-f`) are looked at, and one is removed only once it is locked.
- Pictures: JPEG, PNG, WebP, AVIF, JPEG XL, TIFF, BMP and GIF (its first). Not HEIC, SVG or PDF.
- The rest is as in `appearance` above: writers take turns, a file that cannot be taken is put
  aside, and an app in a sandbox has no helper, so it can neither read nor set it.

### `notices`

One source, `notices.session`: what the account service says to the session at its start, from
`/run/rouge/notices/<uid>.json` (T1621; the uid is the helper's own). It is read once: the service
writes it before the session starts, so there is nothing to watch, and who has read it stops watching,
which ends the helper.

The value: `lastChangesLost` (true where the file says `last_changes_lost: true`: the computer stopped
without shutting down, and the last changes may be missing) and `stamp`, the file's time of last
change, another at the next sign-in. `noService` with no file, or one that is a link, not a regular
file, not root's, over 4 KiB or not a JSON object. A field not known is passed over.

### `storage`

One source, `storage.report`: where the disk's space is, from the file the account service writes
for the account, `/run/rouge/space/<uid>.json` (T803; the uid is the helper's own). The helper
takes no writes and works out nothing: the figures, the view and the accounts' keys are passed on.

- **A value or `noService`.** `noService` is "no reading": no file, the folder gone, a file that is
  a link, not a regular file or not root's, one over 256 KiB, one that is not understood (a version
  other than 1, a figure with neither a number nor a reason, both, a key twice, `accounts` in an
  ordinary account's file), or one too old. An unknown reason is `not-known`; an unknown field is
  passed over. What was told before is replaced at once.
- **Age.** `taken` is whole seconds of CLOCK_BOOTTIME: at an age of 30 the reading is current, at 31
  it is gone. A timer on that clock waits for the moment, so a computer that slept says so as it
  wakes. A `taken` later than now is not understood.
- **Lines.** `serial` and `taken` are not in them, and a line is written only when it says something
  else than the last one. The service's renewal every 10 s renews the age and says nothing.
- **Watching.** The file is opened by its name each time, as it is replaced by a rename. Its folder
  is watched; with no folder, the nearest parent that is there. So the account must be able to
  read the folder. Where no watch can be had the helper ends (`unknown`, started again as above).

### `power`

One source, `power.battery`, read from the power service (UPower) on the system bus: its display
device, which sums up the machine, and the first battery that powers the machine, for what only a
battery says. The helper subscribes to its name's changes of owner and to every signal under the
service's objects from the connection that has the name, and reads the whole state again after that;
so the service going is a `noService` line, and its coming back (a restart, a reconnect) is read
again. A change of properties that the source does not tell (a voltage, a rate, an update time, and the
health or cycles of any device but the battery that is read) means no read. What is said while it reads is
taken as it comes, and means one more read, however much it was.

A connection or a subscription that fails, or has no answer in 3 seconds, is tried again by the
helper itself, after 1 second and then twice as long each time, to 60; so is a read with no answer in
that time. Meanwhile the source is `noService` (no bus, or a silent one) or `unknown` (the bus refused
the subscription, or the service does not answer), said once. In a sandbox with no system bus that is
a try a minute in the end; once the state is read no clock runs.

The value: `isPresent` (false on a machine with no battery: the service runs, and says so, which
is not the same as no service; where the service does not say, the source is `unknown`, never "no
battery"), `percentage` (0 to 100), `state` (`charging`, `discharging`, `empty`, `full`,
`notCharging`; a `full` battery at 95 or more is told as 100), `timeToEmpty` and `timeToFull` (seconds, to the whole minute below), `health` (the battery's capacity now
against its design, 0 to 100), `chargeCycles` and `warning` (UPower's `WarningLevel`: `none`, `low`,
`critical` or `action`, by the service's own settings). Each is `null` where the service does not know it: the service says "not known" with 0 for a time, with -1 (and on
some machines 0) for the cycles, and with 0 for the health. A null is never sent as 0.

### `sound`

`sound.output`: the default output's `name`, `kind` and `number` (below), `volume` (the slider's
**position**: 1 is full, above 1 amplified) and `isMuted`, with `isPresent` false when the server has no
default output.

**What a position means** (`helper/src/loudness.rs`, the one code of it, built into the compositor's volume
keys too; T2922). On every output it is macOS's curve: with *range* the dB that the output's volume reaches
over, dB = -range × (1 - position^e), e being ½ (the square root) for a range over 30 dB and 1 (a straight
line in dB) up to 30. Position 0 is silent (gain 0, whatever the lowest the card's control has), 1 is 0 dB,
and above 1 is the cube, as before.

- The range is the card's own control's, where the card has exactly one volume of playing that says it
  (ALSA's control device, read once as the card appears, read only), and the route in use does not say
  that the volume is made in software.
- Where it is not known (several controls, as built-in audio has; software volume; our own speakers'
  chain; HDMI) it is **63.5 dB**: what the built-in speakers of an Apple Silicon Mac report, -63.5 to 0 dB.
- A range over 63.5 dB is taken as 63.5, and one under 10 as unknown. **That is our choice, not macOS's**:
  by its rule a range of 96 dB would be -48 dB at a quarter.
- Bluetooth with the headset's own volume keeps the cube. The server sends the cube root of the gain as
  the headset's step, so the step is the position, which is what a Mac does. Bluetooth with volume made
  in software has the curve.

What was measured on a Mac (2026-12-31, reading only): the built-in speakers' answers of a dB as a position
fit the square root over 63.5 dB, and so does the live state (half is -18.599 dB). Its answers the other way,
a position as a dB, say a straight line and were not believed. The straight line up to 30 dB rests on **two
points only**, of a USB output of 25 dB (a quarter is -18.75 dB), and on Apple's published sample
`CAVolumeCurve`. No headphones, Bluetooth or HDMI output was measured.

The server keeps a gain, so a level kept from before plays as loud as it did and shows another position.
The curve asks more than the cube at the low end, and never more than 1 at or below 1.

`sound.devices`, served only while watched: `outputs` and `inputs`, each a list of `id` (the
server's number for the node), `name` (no control character, nothing that turns the text's
direction, 200 characters at most), `kind`, `number` and `isDefault`. A socket with nothing
connected is not in them but in `disconnectedOutputs` or `disconnectedInputs`, in the same form,
unless it is the default, which stays where it was. One line holds all four, so a plug moves a device
from one list to the other at once, with its `id`, name and number. Nothing is connected when the routes of its card's device that serve the node
(`EnumRoute`, `devices` with the node's `card.profile.device`) all say `available: "no"`. `kind` and `number` are what the
base system says beside the name (`os/docs/sound.md`): the word for a socket
of the computer (`headphones`), 40 characters at most and passed on whatever it is, and 2 for the second
that would read the same; each `null` where it says none. A write names one, `{"output":N}` or
`{"input":N}`: the number must be one of `outputs` or `inputs`, and it is given to `wpctl set-default`. The
session manager saves the choice in its state folder (`XDG_STATE_HOME/wireplumber`) and follows it
again after a restart, and when a device that had gone comes back. The sound server (PipeWire) has no
bus interface, so the helper starts its own tools, by their path (`/usr/bin`), with an argument
vector and never through a shell, and links no library of theirs:

- `pw-dump --monitor --no-colors` to follow it. Its output is another program's, read as
  untrusted text (`helper/src/dump.rs`): an object over 1 MB is skipped whole, one that does not
  parse is skipped, both are counted on standard error, nothing panics. Only what the source
  reads is kept: the `default` metadata's one entry for the default output, and of each node its
  names, its loudest channel's gain and its mute; every other object (clients, ports, links,
  devices) is dropped as it is read. What it says of a node or that metadata is merged by id, so
  a change that names only what changed is read right; the default output is the one the
  session manager's `default` metadata names. At most 256 nodes are kept (a desktop's server has
  some tens, but any local program can make it hold more): past that a new node is not kept,
  and a default output that is not among those kept is `unknown`, not absent, until the monitor
  starts again. When it ends (the server went away), the value is `noService` and it is started
  again after a pause, 1 second doubled to 60. Not installed, the value is `noService` and
  nothing is started again.
- `wpctl set-volume ID VOL` and `wpctl set-mute ID 0|1` to set it, the id being the default
  output's integer id and the volume the tool's own figure, the cube root of the gain (six decimals; the
  position itself, three decimals, for a headset's own volume), both checked before the tool is run. One write runs at a time; those that wait run in the order they
  came, and one is replaced by a later write of its own kind (volume, mute) only. A refusal is
  the tool's first line that is not the server's own log line. A tool that has not ended after
  2 seconds is ended and reaped, whether or not it has closed its output, its write answered
  `unknown` ("the session manager's tool did not answer in 2 s"), and the next write goes on;
  against a server that answers it takes 4 to 6 ms (20 runs, PipeWire 1.6.12 on aarch64).

With no session manager (no `default` metadata) the value is `noService`: the server answers, but
nothing says which output is the default.

#### `sound.levels.N`

What the default output plays as `N` numbers (1 to 8), for a visualizer
(`helper/src/levels.rs`; why, and what it costs:
[docs/proposals/live-visualizer.md](../../kit/docs/proposals/live-visualizer.md)). No sound is kept or
passed on. It is served only while watched: `{"watch":["sound.levels.5"]}`.

- The value: `{"bands":[…]}`, low to high, each 0 to 1 with two decimals. The bands are equally
  many octaves wide, from 40 Hz to 12 kHz. At most 25 lines a second, and none where nothing
  changed. A first line of zeros comes at once.
- **The tool.** `pw-record` reads the output's monitor, `node.passive`, so that it never keeps an
  output running: with nothing playing it writes nothing, and nothing wakes. 200 ms with no data
  is told as zeros, once. It runs while something is watched, and follows the default output by
  itself. It asks for a long cycle (`--latency 1s`), so that the server's stays what the players
  ask for.
- **The numbers.** A window of 2048 samples at 48 kHz (Hann), one transform of our own. A band's
  loudness is its power in dB below a full-scale sine, with 3 dB an octave added above 1 kHz.
  One reference for all bands follows the loudest, falling 2 dB a second, not below -40 dB; 30 dB
  under it is 0, and so is anything below -70 dB. A level rises at once and falls at most 2.5 a
  second.
- When the tool ends it is started again after 1 second, doubled to 60; an output that appears
  starts it at once. A tool that writes far faster than sound is ended. Not installed, the value is
  `noService`.

### `player`

Two sources. `player.artwork` is the song's picture (below). `player.current` is the media player
shown, among the players that announce themselves on the session bus by the media player interface
(MPRIS, names under `org.mpris.MediaPlayer2.`). The bus filters what the helper is sent: the
namespace's names changing owner, and, by a rule for each player it keeps, that player's signals on
the player's object (`PropertiesChanged`, `Seeked`), so that the bus's other traffic never wakes it.
It lists the players at the start, and reads each whole: `GetAll` of the player interface, and who the player is, asked of the bus.

What is known of a player is its last answer, and nothing else: what the answer leaves out is not
there, a song included. A signal is never taken for the state. It has its player read again, so that
nothing has to be put together from what a player said and what it answered.

- **Which player.** The last to start playing, by the order in which they said so and not in which they
  answered; when it goes, the one that started before it. With
  none seen to start since the helper started, the first playing one, then the first paused one,
  then the first, in the order of their names. So two apps' helpers can show different players
  until one starts playing; the bar's is the one that matters.
- **The value.** `isPresent` (false with no player), `player` (a number the helper counts for each
  player, never a bus name), `track` (a number it counts for each song: another when the title, the
  artist, the album, the song's `xesam:url` or the player's `mpris:trackid` changes, past what is
  shown of them too), `appId` (below), `title` and `artist` (`xesam:title`, and `xesam:artist` joined with ", "), `state`
  (`playing`, `paused`, `stopped`), and `canPlay`, `canPause`, `canGoNext`, `canGoPrevious`, `canSeek` (all
  false when its `CanControl` is); `length` and `position` (below).
- **The app behind it** (`artwork/src/process.rs`, D408). `appId` is found from the process that holds
  the player's connection, by the descriptor the bus gives. It is an app's in two cases:
  - it is in the scope of a running instance of a sandboxed app, whose facts say the same app;
  - it is in the unit the image ships for the app, `app-<id>.service`, in the account's `app.slice`.

  Every other is `null`, a program started in a terminal among them. Every doubt is too.
  - The names a player gives itself, on the bus and in its `Identity`, are not read or passed on: any
    program can take them.
  - A sandboxed app can enter no other app's scope or unit. A program outside every sandbox could, as
    it could do anything else in the person's name.
- **The length and the position.** `length` is the track's `mpris:length` in seconds (to the
  millisecond), `null` for a stream with none. `position` is `{"seconds","rate"}`: where the track
  is as the line is written, and how fast it moves from there, its `Rate` while it plays and 0
  otherwise; `null` where the player gives none or does not answer. The app advances it itself:
  the package stamps when the line came on the app's own clock, so no clock crosses a process.
  A player does not signal its position as it moves, and the helper never asks on a timer: the
  position comes with every answer, so a new track never has the last one's.
- **What is not believed.** A length or position that is negative, not a number (text, a
  boolean, an infinity), or past a week is `null`; so is a position more than 5 s past the
  length, and one up to 5 s past is the length. A rate
  outside 0.1 to 10 (0, backwards, absurd, not a number) is taken as 1. What the app's advancing
  cannot know: a player that plays but does not move (buffering) says nothing, and is ahead in
  the app until its next change or seek. Nothing guesses at that.
- **The reads** (`helper/src/reads.rs`). Each is a task of its own, one at a time a player. The player
  has 2 seconds to answer. The bus then has 2 more to say who it is, and with no answer the song is
  shown without its app. One table says when: twelve in a row with 100 ms between two, then one each
  half second. A change during a read has the player read once more after it.
  - So a player that never answers, or speaks without end, slows its own state and no other's.
  - **One that says too much is muted.** A player may send 200 signals at once and 100 a second from
    then on. Past that its rule is taken from the bus, so that nothing more of it is sent, and it is
    read twice a second instead: its changes show within half a second. After 1 second a read follows it
    again; over once more, the pause doubles, up to 32 seconds. What it has said and its pauses
    stay with its connection when it gives up its name and takes it again. No player a person uses
    comes near this; nothing is read by the clock while none is over.
  - The first line waits until each player there at the start has answered once, or its 2 seconds
    have ended. A player that comes later hides nothing until then.
  - The last to start is told by the order in which players say that they play, not by their answers.
    An answer counts as such a word only where the player has said nothing since it was asked.
  - A player that did not answer is not known, whatever it answered before. It is read again when it
    says anything.
  - An answer or a signal of more than 8 MB is not opened, and its memory goes back to the system. A player that answers so is as if it were not
    there, and is not read again until it goes. The bound is far above the largest picture taken inside
    a message (1 MB), so that a player that sends a larger one loses its picture and not its place.
  - Of an answer or a signal, only the properties asked for are read, each by the types the interface
    has for one (`kit-artwork`'s `says.rs`), and the first 256 texts of a list. One of another type is as
    if it were not said, and the rest is read.
  - A read is of a player by its number: one that leaves and comes back on its connection is another
    player, and the answer of a read begun before is not taken for it.
  - What waits is bounded: a mark a connection, the 64 messages zbus holds for the helper, 64 reads
    under way. A full queue holds back the bus, and loses nothing.
- **Another app's text.** `title` and `artist` are cut to 256 characters. Control
  characters (C0, C1, the line and paragraph separators) become a space, the bidirectional
  controls go, the ends are trimmed, and nothing left is `null`.
- **Ten lines a second at most.** A player can change its title as often as it likes; the app is told
  no more often. A line that comes 100 ms or more after the last line goes
  at once; one that comes sooner waits for the 100 ms to end, a later one replacing it. So a press
  of play after a quiet moment shows with no delay, and no change waits longer than 100 ms.
- **What is not known.** While a player is there that the helper could not read, the one to show may be
  that one: the value is `unknown`, unless one that it has read is playing.
- **The cap.** At most 32 players are kept, the first to come. What a person sees with more:
  - while one of the 32 plays, that one, as ever. One past them is not shown, even if it was the last to
    start;
  - while none of the 32 plays, no player at all: the value is `unknown`;
  - when one of the 32 goes, the bus's list is read again, and one that was past them has its place. A
    list the bus does not give is asked for once more, by the rules of the reads.
  - Of one player 16 names are kept. When it has given back those and had more, the list is read again.
- **The writes.** `{"action":"play"|"pause"|"next"|"previous","player":N}`, a call of the player
  interface's method, to the player shown and only if `N` is still its number: a write pressed on
  another player is `superseded` and calls nobody, and so are the waiting ones when the player
  shown changes or is not known any more. While the value is `unknown` a write is `unavailable`. One call at a time; a waiting play or pause is replaced by a later one, skips
  count, up to eight waiting. A press the player says it cannot do (its `Can` property) is refused
  at once in the helper's words, as the interface says such a call does nothing; an error of the
  player's is refused in its words; a player that has not answered in 2 seconds is `unknown`
  ("the player did not answer in 2 s"), and the next write goes on.
- **A place in the track.** `{"action":"seek","player":N,"track":M,"seconds":S}` is the interface's
  `SetPosition`. `canSeek` is true where the player's `CanSeek` is and its track has a length and an
  id (`mpris:trackid`) that can be given back.
  - It is for the song `M` alone: any other shown by then is `superseded`, with no call. The player is
    given its own id of the track, so one that has just gone on to another, unheard here, passes it
    over, as the interface says.
  - Past the end is the end: the interface has a player do nothing there.
  - Of the places waiting, the last one goes.
  - The position shown is read back: the player is read again once it has taken the call, whether it says
    `Seeked` or not. "Done" means that it took the call, not that it moved.
- **A pause of all.** `{"action":"pauseAll"}` names no player (T2489): the desktop says it as somebody
  else's desktop comes to the front.
  - Each player that plays and says that it can pause is asked once, whichever is shown, and so is one
    that has not answered yet. One known to be paused or stopped is told nothing.
  - They are asked side by side, apart from the one call at a time above: one that does not answer in
    2 seconds holds up no other, and the answer is `unknown` with how many did not say that they paused.
  - The presses that wait are `superseded`, so that no play starts one after it. Said before the players
    are known, it waits until they are; with no bus to ask, or one that goes first, it is `unavailable`.
- **The bus.** Where `DBUS_SESSION_BUS_ADDRESS` says; without it, zbus takes
  `$XDG_RUNTIME_DIR/bus`, else `/run/user/<uid>/bus`. No session bus, or one that takes the
  connection and never answers (3 seconds), is `noService`; one that lets nobody follow it is
  `unknown`. It is tried again as the power family does, and found by itself. Meanwhile each
  write is `unavailable`. A bus that goes before the helper has its first list is one of these tries;
  later, the bus going ends the helper, and the package starts it again.
- **A sandboxed app.** The helper runs as the app, on the app's own connection, through its
  sandbox's filter: it shows what that bus shows the app, and calls only the four methods on the
  player shown. Under Flatpak an app owns its own player's name with no grant and sees no other
  (os/docs/flatpak-ceiling.md), so the value is its own player or none; with a `talk` grant on the
  namespace it sees them all, as it would on the bus by itself.

#### `player.artwork`

The picture of the song shown: `player` and `track` (the numbers of `player.current`), `side` (128)
and `pixels`, that many rows of that many pixels of 4 bytes (red, green, blue, alpha, straight) in
base64, or `null` for none. Its line comes after the song's own, never before, and an app shows it
only with the song of its number.

The helper opens no picture. It asks `kit-artwork` for the player shown, by its unique name on the
bus and what it read of its song, and only while the source is watched (`helper/src/artwork.rs`):

- **When:** at a new song, and at a new address for the same one. The address itself is kept as a
  number, since it can be a megabyte of text; one longer than any that is followed is no address.
- **A picture is that of the song it was asked for.** The program reads the player again, later than
  the helper did. If the player then says another song or address, there is no picture and nothing is
  kept: the player's own word of the change is the next request. With none in a second (a player that
  changes with no signal) the helper reads it again and asks once more, by what it said then. A second
  time is final for that song.
- **What that does not cover:** a player that keeps one file and writes the next song's picture into
  it. The program reads the player once more when the picture is decoded, and gives none if it has
  gone on by then. A picture written long before the player says its song is still taken for the
  song before.
- **One run at a time.** A newer wish ends the run there is and waits for its end; the latest is
  the one served. An answer for another song or address than the one wanted is dropped.
- **Limits:** for each player three starts at once and then one a second, of twenty places that come
  back one every three seconds, and ten for one song. For all players together thirty places, which
  come back one every two seconds. Past a limit the newest song waits, and has the next place: when
  someone stops skipping, that song's picture is asked for within three seconds. No player alone
  keeps another's picture waiting.
- **What is right stays:** while the song is the same its picture stays until another has come.
- **A file named before it is written** is asked for twice more, a second and three seconds after.
- **The last 8 pictures** are kept, in memory only.

### `apps`

One source, `apps.names`: the name and the icon's file of every installed app, by its id. The menu bar
looks the focused window's id up in it. The design and the coordinator's rulings are in
[docs/proposals/app-names.md](../../kit/docs/proposals/app-names.md) and, for the icons,
[docs/proposals/app-icons.md](../../kit/docs/proposals/app-icons.md).

Its value is `{"apps":[<row>, …],"iconFolders":["<folder>", …],"isWhole":<yes or no>}`, a row for each id:
`["<id>","<name>",<what it is>]`, and three more where it has an icon: the number of its folder in
`iconFolders`, its file's name there, and a stamp. What an id is, added up: 1 for an app's own id, and
not only one its windows have; 2 for an app of the image; 4 for one that a list of apps to start has; 8 for one of ours that stays running with no window
(`kit.runsWithoutWindow`).
`isWhole` says that every folder was read since the helper started. Until then an id that is not there
may be installed all the same.

**What is read,** the first to name an id naming it:

1. our apps' declarations, `/usr/lib/rouge/apps/*/package.json` (`kit.id`, `kit.name`);
2. the image's desktop entries, `/usr/share/applications`;
3. the entries of the other folders, in this order: the person's (`$XDG_DATA_HOME`), those of
   `$XDG_DATA_DIRS`, the person's Flatpak apps (`$FLATPAK_USER_DIR`; else both `~/config/flatpak`,
   where our sessions put them, and Flatpak's own place), then the system's Flatpak apps
   (`$FLATPAK_SYSTEM_DIR`, else `/var/lib/flatpak`).

- **Flatpak's folders need no variable.** A program of the session has them in `XDG_DATA_DIRS`, but the
  compositor starts the shell's pieces without that variable, and the menu bar is one.
- **What is listed can be started:** the rule for these folders is one file,
  `../../kit/crates/core/src/app_folders.rs`, compiled into the helper and into what starts an app.
- **An id the image names keeps the image's name.** Any process of the person can write an entry in
  the person's folder, and by the specification's order that one would come first.
- **An entry** is an app's (`Type=Application`) and has a name. Its id is its file's name, with a
  subfolder's before it (`kde/x.desktop` is `kde-x`). It also names its `StartupWMClass`, where no
  file has that id. `NoDisplay` takes it out of the lists of apps to start, and nothing else: the
  window is there, and has its name.
- **An entry stands for every later one of its id,** whose `StartupWMClass` counts for nothing
  either. That holds in one folder too, where two files can have one id (`kde/editor.desktop` and
  `kde-editor.desktop`): the first in the order of their names. One that says `Hidden=true` removes the app of that id from the folders after it, though
  never the image's.
- **The language** is the session's, `LC_ALL`, `LC_MESSAGES` or `LANG`, as the specification matches
  it. Our own names are the declaration's in every language, until apps have catalogs
  (packages/intl, stage 4).
- **A name** is cleaned as a player's text is and cut at 64 characters. It is shown, never trusted.

**The icon** is given by the entry that names the id. The helper finds its file and opens none: who
draws it has it decoded in the base's sandbox.

| The entry is in | A name (`Icon=org.example.App`) is looked for in | A path |
| --- | --- | --- |
| the image's folder | the image's icons | taken |
| the person's folder | the person's icons, then the image's | taken |
| Flatpak's folders | that folder's icons, and only a name that is the app's id or begins with it | not taken |
| any other | that folder's icons | not taken |

- **A folder's icons** are the theme `hicolor` beside its entries (`../icons/hicolor`), `apps` only: the
  drawing (`scalable`), else the largest PNG of at most 1024 pixels. The widest is taken even if it is
  broken, and no other is tried in its place.
- **The file given is the one a link leads to,** since who opens an app's file follows no link and
  every icon Flatpak exports is one.
- **The stamp** is another when the file is: its number on the disk, its size, and the time of its
  last change, which a program cannot set.
- **An icon of the image's app is the image's,** or none: an entry of the person's changes neither.

**When.** The first line holds the image's names, told before any other folder is touched. The
others' come in the next, together, once all of them were read or 100 ms later. A name waits 100 ms for
its icon, and is told without it then: the icons may be on a file system that does not answer.

- **Each folder has a thread of its own,** the only one that touches it. A file system may never
  answer, and a link into one is enough to meet it. Such a folder stops itself alone and keeps the
  names last read of it. After 5 seconds the helper says so, once.
- **Each is watched** (inotify), its icons' folders too, then read. A change in it reads it all again,
  100 ms later at the soonest. A folder that is not there is awaited at its nearest parent.
- **A Flatpak app's entry is a link,** whose far end an update changes. It is read again when the
  folder's `mimeinfo.cache` is written, which Flatpak does after an update, unless no app of the
  folder opens any kind of file.
- **Every five minutes each is read again,** whatever happened, all in the same moment. That is for
  what no watch sees: that update, a folder above one of them replaced, a link to a folder turned, a
  link's far end written again. It is every minute for a folder that could not be watched or read
  whole.

**The bounds,** since any process of the person can write these files:

| What | At most |
| --- | --- |
| Ids named, the image's first | 1,000 |
| Read of a file | its first 256 KB, whole lines, and no further than its first group |
| Files and folders of a folder, with its subfolders' | 2,000, and 16 MB read, whatever comes of it |
| Names looked at in a folder and in its icons' | 20,000 |
| The icons, of the line | 256 KB, the image's first; an app past that has none |
| Subfolders | 3 deep; a link to a folder is not followed |
| Its time, whatever is written | a tenth of a core for all its threads together, each resting for what it did |

A pipe, a device or a folder with an entry's name is never opened. A bound that is met is said once
on the helper's error output.

**What it does not do:**

- The 1,000 ids are taken in the order of the folders, so a person's folder with that many entries
  leaves none for the site's and Flatpak's.
- A file that begins with a byte-order mark names no app.
- An entry with a name in the session's language alone has that name, though the specification asks
  for a plain one too.
- A link to a file of `/proc` or `/sys` is read as any other, with the person's own rights and the
  same bounds.

For the checks, `KIT_SYSTEM_IMAGE` stands for `/usr` and `KIT_SYSTEM_AGAIN` for the five minutes, in
seconds.

### `units`

One source, `apps.runs`: how each start of an app goes, and how it ended, as the service manager of the
person's session has it (T662). The design is [docs/proposals/app-states.md](../../kit/docs/proposals/app-states.md).

Its value is `{"runs":[…],"ends":[…]}`:

- a run, `{"id":"org.example.Photos","start":"<32 digits>","state":"running"}`, for each unit of an app that is not
  over: `starting`, `running` or `ending`. `start` is the manager's id of that one start (its invocation id).
  Each also has, where known, `unit` (its name), `since` (when it began, milliseconds since 1970) and `pid` (a
  service's main process), for `apps.copies`, which is made in the app's own process
  (packages/system/src/appCopies.ts), and `waits` where its app has not been started (below);
- an end, `{"id":…,"start":…,"how":"fault","status":11}`, for each start that ended by itself, until the app's
  next start. 64 at most, and 512 runs.

**How it follows.** It asks the manager to be told (`Subscribe`, once: a second time is refused), and only then lists
the units named after an app (`app-*.service`, `app-*.scope`), so that nothing falls between. From then on each
change comes whole in the manager's own signals, and nothing is read again but after a reload.

- **Only the manager's connection is heard,** by the unique name that has the manager's: any program of the session
  can send a signal that looks the same.
- **What is of a service comes first, and then what is of any unit,** so an end is judged at the second. The
  manager's source promises that order.
- **What was said comes before what was read:** the manager's signals are taken before the answers to calls, in the
  order they were received. So a unit that ends while the list is read ends as its signals say.
- **That a unit is new is not acted on.** The manager says each step of its start after that. Reading it would be
  worse than useless: a unit that has gone by then is loaded again under its name, said to be new, and so on
  without end.
- **A manager that reads its files anew** (`daemon-reload`) says `Reloading` with true, then that every unit it had
  is removed, then that each it has again is new, and `Reloading` with false. Of a unit that did not change nothing
  follows. So a removal in between counts for nothing: the runs, their ends and what is being ended stay as they are.
  Once it is done the list is read again, and what the list does not have, or has as over, is dropped, with nothing
  said of how it ended. A unit that the manager will not tell of stays as it was. This order is from the manager's
  source (systemd 261), and was recorded twice on an image on the test PC, on 2026-12-24.
- **A list that fails** makes the source `unknown`. It is read again after a pause, 1 second and doubled each time to
  60, and what was being ended still is: a manager that is slow is when that is needed.
- **512 units at most.** Those that run are read first, and one that is over gives way to one that runs.
- **A manager that comes back** has another connection, and all of it is read anew.

**A start that has not started its app** (T2649). The manager calls a unit up as soon as its program runs, and
for a Flatpak that program is `flatpak run`, which may wait for the person's answer about what the app may do
([Flatpak's patch](../../os/docs/flatpak-ceiling.md)), for an hour if it stands so long. So a service whose main
process is `flatpak run` and is in no Flatpak scope is told as `starting`, with `waits`. `apps.running` and
`apps.copies` leave such a unit out. It is `flatpak` by the file that the process runs, the image's own
`/usr/bin/flatpak`, never by what the process calls itself: a program could otherwise hide itself from Task
Manager. Where the file cannot be read, or is another, the start is as any.

- **What ends the wait** is the sandbox's scope: `flatpak run` moves into it before it starts the sandbox, and
  stays the unit's main process. Its unit's appearing is a signal that the helper follows.
- **The processes are read when a run is new or comes up,** and again when another run is new. Nothing is read
  on a timer.
- **No answer, no scope:** a no, or a closed question, ends `flatpak run`, and the start ends as any does.
- **Nothing is hidden for ever.** Only the unit that `flatpak run` itself sits in is left out. Once it is in its
  scope the scope is there for itself, whether or not the two can be tied.
- **A start from a terminal** has no unit of the app's until the scope is made.
- **Anything else as the main process** is as before: an app that is no Flatpak, a script that runs `flatpak run`
  and stays, a unit of `Type=simple` that was judged before its program ran.
- While the manager is still running the program of a start's own unit (`app-ID@….service`), which takes
  milliseconds, it is `waits` too, so that a Flatpak's is not counted before it is told apart.

**How an end is judged,** from the unit's result and its main process's:

| It ended by | Told as |
| --- | --- |
| a crash, the watchdog, the memory guard; a fault's signal; a status of 128 and a fault's signal, as a sandbox tells its program's | `fault`, with the signal's number |
| a status, 0 too; a limit of the manager's; a program that is not there | `exited` |
| a stop that was asked for, by us too, whatever then came of it; a signal that is a normal end or somebody's word (HUP, INT, KILL, PIPE, TERM) | nothing |
| a scope: the manager does not see how its programs end | nothing |

A unit that waits to be started again runs no longer, and its next start is another one.

**A write** is `{"end":"<start>"}`:

1. The manager is asked to stop that start's unit, by a path that is that start's alone. A manager that does not
   answer in 2 s is asked again, three times in all: it may be slow, or read its files anew.
2. What is left 2 s after it took that word is killed. Nothing is killed that it was not first told to stop: it
   would start some units again.
3. What is still there 3 s after that is given up.

With `"gently":true` the app is asked and no more: each process of its unit is sent SIGTERM, but the sandbox's own
(`bwrap`, `xdg-dbus-proxy`: one of them ending takes the app with it at once), and nothing is stopped or killed. So
it is not the manager's `Kill`, which reaches every process of the unit. The group is the unit's `ControlGroup`,
under `/sys/fs/cgroup` (`KIT_SYSTEM_CGROUP` for the checks). It is `done` once over, and `refused` with "it goes on"
after 10 s. A write without it for the same start takes its place.

It is answered `done` once the start is over: its run ends, the list lacks it, or the manager says that it knows no
such start (also if it was over already). `refused` has the manager's words, or that it does not answer, or that the
app does not end. `unknown`: the manager or the bus went, and it may have taken the word before. `unavailable`:
there was no bus to ask.

A write needs no list. One that comes before the first, or while the manager reloads, goes to the manager all the
same, which says whether there is such a start; one that is no app's is refused. So is the id of all zeros: for the
manager it means the unit of whoever asks, the app's own.

An app that no longer reads its pipe and does not close it holds its helper in the middle of a line, as in every
family: what it asked for then waits too.

### `session`

What the desktop asks before and at the end of a session (T2200), of the login service.

- `session.unfinishedWork`, served only while it is watched:
  `{"apps":[{"app":ID,"summaries":[TEXT]}],"hasOthers":false}`, the lines of `ListInhibitors` of this
  person, of the kind `shutdown` and the mode `block` or `block-weak` (spec 34 section 5). The app is
  found from the line's process and its unit below the person's `app.slice`, never from the name in the
  line. The text of a line of a program that is no app is not passed on: it only sets `hasOthers`. The
  list is read twice, around the look at the processes, and a line that is not in both is left out. 32
  apps at most, 4 lines of 120 characters each.
- The login service says nothing when one of several lines goes, so the list is read every second
  while it is watched. That is this family's one poll; unwatched it reads nothing.
- The write `session.sleep` calls `Suspend`, with no question for a password. Where that is refused,
  the value of `session.sleep` comes first: what holds a sleep, in the form above, another account's
  lines counted in `hasOthers`.

### `statusIcons`

Two sources (T2301): `statusIcons.items`, the icons that apps ask to have in the bar, so that one which runs
without a window can be seen and ended, and `statusIcons.menu`, the app's own menu of the one that is open. The family is `org.kde.StatusNotifierWatcher` on the session bus, the
name that apps look for; `helper/src/status_icons.rs` has the name and the limits, and `status_icon.rs` reads
one icon.

- **The value:** `{"icons":[{"id":4,"app":"org.example.Chat","title":TEXT|null,"state":"active"|"attention"|"passive",
  "picture":{"side":48,"pixels":BASE64}|null}],"isWhole":true|false}`, the oldest first. `id` is never given again. The pixels are red,
  green, blue and alpha, not multiplied, of a square of at most 48. `unknown` while another program has
  the name, which is tried for again, up to a minute apart; `noService` with no session bus.
- **Whose an icon is** comes from the control group of the process behind the connection that has it, and
  the facts Flatpak keeps of that sandbox (`kit-artwork`'s `process.rs`), never from what is said. A program
  outside a sandbox has none for now. An app may register an icon that is on another connection only where both are
  of the same running instance, as KDE's library does. The scope's number has to be the instance's, as our Flatpak
  names it: under one that puts a process's number there (1.14 does) no app is known, and none has an icon.
- **An app learns of its own icons only.** The list it can read has no other, no signal is sent, and nobody
  is taken as a host. A name that nobody has gets the same answer as another's, after the same steps, so that the
  answers do not say who runs.
- **The app's own menu** (`status_menu.rs`) is read by the reader of the windows' menus ("The menus program"), at the
  path in the icon's `Menu` and only on the connection that the icon is on, whatever the app says. One is open at
  a time, and an app is asked for its menu as a person opens it, never before.
  - The writes have the shell's number for the opening: `{"opening":7,"open":ICON}`, `{"opening":7,"press":ROW}`,
    `{"opening":7,"close":true}`. A press goes to the app once an opening, and is `refused` for a row that was
    not told last, or cannot be chosen.
    With a `"token":TEXT` beside the row the app is given that first (`ProvideXdgActivationToken`, at its icon), so
    that a window it opens for the press comes forward.
  - The value: `{"opening":7,"state":"ready"|"none"|"silent","items":[…]}`, or null once it is closed or another
    is opened. Of a menu 60 rows are told and 300 in all, 64 KB at most, those of the outer menus first; ten lines a
    second at most.
  - It is read by a task of its own: an app that hangs with its menu open holds up neither the icons nor another's
    menu. Each opening has a connection of its own, with no name, that answers nobody and ends with the menu: what
    an app sends there is in no other menu's way, and no app can tell by it that another's was opened.
  - It ends with its icon, and as the app registers that anew: a press is only for the icon that the menu was opened
    at. The app is told that its menu closed, before its next one opens.
- **What is read of an icon:** `Status`, `Title`, `IconPixmap`, and `AttentionIconPixmap` when it asks for
  attention, each by its type, once it registers and when it says that something changed. An icon named by a file or
  by a theme's name has no picture yet. What does not fit its type, its size or its limit is as if it were not said.
- **A change is known by the interface's own signals** (`NewIcon`, `NewTitle`, `NewStatus`, `NewAttentionIcon`).
  `PropertiesChanged` is not listened for: KDE's library, Ayatana's, Chromium's (so Electron's) and ksni send
  the own signals for all four that are read (looked up in their sources on 2026-12-28).
- **No file and no compressed picture is opened:** the pictures come as pixels, which are only measured and made
  smaller. One of which next to nothing can be seen counts as none, so that no icon is there unseen.
- **One that does not answer** in 2 seconds is told with what it said last, or with nothing said, and asked
  again after 2 seconds, then 4, up to 64. After that it is asked once each time it says something, so that an app
  that hangs for good wakes nothing. Each read is a task of its own, one at a time for an app: the
  loop that takes the messages waits for no app and not for the bus.
- **It goes** with its connection, with the name it was given by, or when its app answers twice, 2 seconds apart,
  that it is not there. No answer, or an app that was not reached, never takes it away: most apps register an icon
  once, so one that is lost is lost until the app starts again.
- **Registered again,** it stays the same icon, and the last registration is the one that counts, with its name:
  an answer to a read from before it is dropped.
- **They are kept over a restart of the desktop,** as most apps register once: a line for each in
  `$XDG_RUNTIME_DIR/rouge-status-icons` (`kept_icons.rs`), which is the account's alone (0600), is put in the place
  of the last as a whole, and goes with the session. A line has the connection the icon is on and its address,
  and nothing the app said. It is only a hint: it is looked up and read as a registration is, so that
  whoever writes one gets no more by it than by asking. One that is over 600 bytes is dropped, not cut.
  - They are looked up before all that apps ask for, and are not counted with it. Each keeps its place, whether
    the app has registered it anew by then or not.
  - One whose lookup the bus does not answer in 5 seconds is looked up once more, 2 seconds later; one that is
    answered with no is gone at once. A write that fails is tried again at the next change.
  - How often the file is written has no limit of its own: that of the registrations holds, and the folder is in
    memory. A program of the person's outside a sandbox can write any line into it, as it can ask for anything
    in the person's name, and an icon is still only shown as its sandbox's.
  - An app that registered an icon on another of its connections has it in its list there alone until it registers
    it anew: a line does not say who registered it.
- **`isWhole`** is true once 10 seconds have gone since the last of those was looked up, and each was read or
  registered anew. Before that, an app that is not told may still have an icon, and nothing may be decided
  by its absence. It comes whatever an app does, at most half a minute after the last lookup:
  - An icon is read twice at most, 2 seconds each and 2 between, and the four of an app one after the other:
    4 × 2 × 2 + 2 = 18 s. 32 icons, 16 at once, share the places: 32 × 2 × 2 / 16 = 8 s. They go before
    all other reads, one of which may be under way as they begin and as they are read again: 2 × 2 = 4 s.
  - The lookups take as long as the bus does: some milliseconds. With a bus that answers as late as it may, 32
    lines, 16 at once, each twice with 6 answers of 5 s and 2 s between, are 2 × (2 × 6 × 5 + 2) = 124 s.
- **The lines go out in turn with the rest.** A reader that stops reading them stops the family. It is the bar's
  program, and without that there is no bar.

| What is bounded | At |
| --- | --- |
| Icons | 4 an app, 32 in all |
| Registrations | 8 at once and one more every 5 s an app, whatever comes of them, then none for a minute; 4 not answered yet for a connection; 16 looked up at once, 8 of these places only for a connection's first; 1,024 first ones and 1,024 others wait for their turn |
| What a connection sends | 200 messages at once and 50 a second, then nothing heard for 10 s and its icons read once |
| A call | 1 KB, its address 255 bytes |
| A title | 128 characters, cleaned as a song's |
| A picture | 4 MB and 32 sizes an answer, 512 a side, and a size that is that of its pixels |
| Reads | four a second for an icon, 16 at once |
| Lines to the bar | ten a second |
| What is kept | 32 lines, of 600 bytes each |
| Calls before the name is had | 32 wait, of 2 KB each |

What one app sends holds up another's registration, and does not have it refused: for that more than 1,024
connections have to wait at once, each with its first. An icon that is there stays. What each connection has sent is
kept for 4,096 of them; past that those that are soonest paid for are forgotten, and nobody goes unheard for it.

Its memory is not bounded by the length of a message: the bus library reads each whole before it is
looked at, up to the bus's own limit, and it is let go at once.

### `computer`

Five sources. Four, `computer.keyboard`, `computer.language`, `computer.timeZone` (T1780) and `computer.name`
(T2947), are each `{"inForce":…,"kept":{"kind":"unknown"|"unanswered"|"answered","value":…}}`, the name with
`"defaultName"` beside them; how an app uses them is in the
[package's README](../../kit/packages/system/README.md#what-the-computer-remembers).

The fifth, `computer.timeZones` (T2961), is served only while watched (`{"watch":["computer.timeZones"]}`):
`{"kind":"listed","zones":[…]}` or `{"kind":"failed"}`, or the state `noService`.

- **The call** is `ListTimezones` on `timedate1`, once: a list that came is kept while the helper runs and told
  again at a later watch. A failure is not kept, so the next watch asks again. It has 10 s.
- **It is input:** at most 2048 names of at most 128 bytes, letters, digits and `_-+/`, no empty part. Another
  name is left out alone. No name left is `failed`.
- **Who may ask:** anyone, the first setup's user before an account too. systemd's bus policy lets every user
  send to `timedate1`, and `ListTimezones` asks for no right. Run as `nobody` on Fedora 44 (systemd 259);
  read, not run, for our image and for setup's user.
- **What it costs:** there, 598 names, 8.5 KB of names in all, the longest of 32 bytes; a call took 3 to 8 ms
  with the service running and 11 to 32 ms when it had to start.

- **In force** is from systemd's `locale1`, `timedate1` and `hostname1` (the static name) on the system bus:
  read at the start, at their signals, when a new connection has their name, and when what is kept changes.
  They end for lack of work and are not started again for that: the base looks at its files after each use of
  them, so asking at each look would start them for ever. Signals are hints: one
  question at a time, however many come. A read that gets no answer leaves in force not known, and keeps what
  was read before; a call to `locale1` goes only with what a read that answered said, so it is read once more
  first, and if that fails too the write ends `unavailable`.
- **Kept** is from the base's list, `/run/rouge-computer/answered.json`
  ([computer-answers.md](../../os/docs/computer-answers.md)): a plain file of root's, at most 64 KB, its
  folder watched.
- **A write** is one call, `SetX11Keyboard`, `SetLocale`, `SetTimezone` or `SetStaticHostname`, that lets the user be asked for a
  password. The model, the options and the `LC_` lines that are there go with it. It is `done` when the list
  has the value and was looked at after the call was sent (`looked` against CLOCK_MONOTONIC); 3 s after the
  answer without that, `notKept` or `unknown`. It is left out, and `done`, only when both have the value.
- **A lost answer.** The service is read before the write ends `unknown`.
- **One call at a time.** After one with no answer (120 s), nothing more goes to that service until the list
  shows its value or the service loses its owner; a write that has waited 30 s for that ends `unavailable`.

### What a family costs at rest

Measured on the remote build machine (aarch64), `apps` in the workflow's arm64 unit job, and `units`
on a hosted arm64 runner; the helper alone, after 10 seconds with no wakeup:

| Family | Threads | Resident | Anonymous | Beside it |
| --- | --- | --- | --- | --- |
| `power` | 2 | 5.4 MB | 2.4 MB | nothing |
| `sound`, a server of 122 objects (17 outputs and inputs) | 3 | 9.1 MB | 6.4 MB | its monitor, `pw-dump`: 6.9 MB, 2.6 MB anonymous |
| `player`, two players on the bus (stand-ins) | 2 | 4.5 to 7.6 MB | 0.3 to 4.4 MB | nothing |
| `apps`, five folders of entries beside the image's | 8 | 5.3 MB | 2.5 MB | nothing |
| `units`, one app running (a stand-in) | 2 | 5.6 MB | 2.4 MB | nothing |

The apps family has a thread a folder, asleep on its watch. Its folders are read again every five
minutes: with 500 apps, 8.4 ms of a core each time.

The player's figures are a helper started with two players there, one second after its first
line: 5.6 MB and 2.4 MB on the remote build machine (aarch64), 7.6 MB and 4.4 MB in the workflow's
arm64 unit job, and 4.5 MB and 0.3 MB in its x86_64 one (run 51225879831). The helper that ran all
of `tests/player.py`'s cases, with more than thirty players come and gone, measured 5.6 MB and
2.5 MB on the arm64 runner and 4.6 MB and 0.4 MB on the x86_64 one.

The sound helper's memory does not grow with the server: with the stand-ins, 400 clients of
100 KB and 300 more nodes (40 MB of objects) left its anonymous memory at 3.5 MB, as before them.

## The artwork program

`kit-artwork` (`artwork/`) finds one picture for one request, has it decoded, and ends. The design
and what it defends against are in
[docs/proposals/now-playing-artwork.md](../../kit/docs/proposals/now-playing-artwork.md) (T677). It takes
a picture inside the player's message (`data:`), a file of a sandboxed app's own (`file:`), and an
`https:` address for a sandboxed app whose instance has the network (`artwork/src/web/`): the name
is looked up once through systemd-resolved, the address judged, and a web client, the same file
started fresh and confined by Landlock and a system-call filter, is given the one connection.

- **How it is started:** by a socket of the account's service manager,
  `$XDG_RUNTIME_DIR/rouge-now-playing/artwork`, one instance a connection, which is its standard input.
- **The request** is a line: a player's unique name on the session bus, a space, and 64 hexadecimal
  digits, a digest of the song (its id, title, artists, album and address) and one of its picture's
  address (`artwork/src/song.rs`, which the helper uses too). Of a text its length and its first 4096
  bytes count, and of a list its length and its first 64. Never an address: it reads the player's own
  from the bus, with who the player is.
- **The answer** is `picture` on a line and 65,536 bytes; `none` on a line; or `changed` on a line,
  the player now says something else than was asked for, before anything is opened or, for a file,
  once its picture is decoded. It gives no other reason and prints nothing: a reason would tell what
  a person listens to.
- **Who may name a file:** a player whose process, by the descriptor the bus gives, is in the scope
  of a running instance of a sandboxed app, whose facts say the same app and name another process
  of that scope (`artwork/src/process.rs`). An app of the image in its own unit is not one. Every
  doubt is "no": such a player may send a picture inside its message, no more.
- **Which file:** in the app's own `/tmp`, in `data`, `cache` or `tmp` of `~/apps/<id>`, or in its
  runtime folder, found from the folder above that the app cannot replace, with no link followed at
  any step. `tmp` is the app's `TMPDIR`. Every step is the account's own; the top of a home may be
  root's, as on the system's image.
- **The bytes** are copied into a sealed memory file, 10 MB at most, and that is all the decoder is
  given. The decoder is the base's picture helper (T675), with a sandbox of its own. Its answer
  counts only if it is whole and the decoder then ends as a success.
- **Its time** is 5 seconds in all, a second for the request to come whole, and 2 for the bus and the
  player to answer.
- **The caller cancels by closing its writing side,** or all of it: the program ends at once, with no
  answer. So a caller that wants the answer keeps both sides open until it has it.

**In the image,** its socket and its unit are the base's ([os/services/now-playing](../../os/services/now-playing/README.md), T882).

What its unit must hold is in the design, "One run for one picture". Two things about it are easy to
undo by mistake:

- **Some hardening lines are left out on purpose:** `RestrictNamespaces` and a `SystemCallFilter` that
  refuses whole kinds of calls, since the decoder makes namespaces for its own sandbox (the unit has
  one narrow filter, `~@aio`), and `PrivateTmp` and the `Protect` ones, since
  they put the program in a user namespace from which it cannot read who the player is.
- **`OOMPolicy=continue`:** the decoder counts against the unit's memory, and when the kernel ends it
  for that, the program must live to answer `none`.

`fake-artwork/` is the same program with a stand-in for the decoder and for the control groups,
which a check can neither install nor choose. It is never shipped, and `kit-artwork` itself reads
no setting that changes them. `tests/artwork.py` checks it (its first lines list the cases), then
the helper's asking of it. For a web address the fake also stands in for the resolver and the
server (a TLS server of the check's own), and can be a probe in the web client's place.

**Not checked there:** a real sandboxed player, the real decoder, the unit's limits, the tenth
version of Landlock and the resolver service. They need the image.

## The menus program

`rouge-menus` (`menus/`) is the one program of the desktop that talks to the apps' menus (T741). The design is
[docs/proposals/app-commands-on-the-desktop.md](../../kit/docs/proposals/app-commands-on-the-desktop.md). The shell starts it
as a child on a pipe, tells it of the window in front as the compositor's feed has it, and draws what it answers. Its
lines, in and out, are at the top of `menus/src/lib.rs`.

- **Declared menus** (`menus/src/declared.rs`, `package.rs`, `instead.rs`; T2542, ../../kit/docs/proposals/declared-menus.md). A
  sandboxed app with no menu of its own may have them in its package, or in the image for one that we do not package. The
  file is read each time one of its windows comes to the front; a change shows then. Its rows are gray until the
  compositor can press them. `rouge-menus check FILE [--entry DESKTOP_ENTRY]` says which rules a file breaks.
- **Whose menu it is** (`menus/src/whose.rs`). An app names a bus address for its menus, and any program can name another's.
  So nothing is read or called at an address before the bus has said which process holds that connection, and that it is
  the window's: the same process or, for an app in a sandbox, the same running instance of it. Only that connection's own
  name is used, which the bus never gives again; when another connection takes the name that the app gave, it is looked up
  anew. In doubt there is no menu, and the log says which app and why.
- **A binding** is one window brought together with one menu, and has a number in every line, both ways. Another
  address, another owner of the name or another window in front is another binding. What the shell says of an older
  one is not done, and a press is answered `refused`: the same item's number may mean another command there.
- **Two connections, two names.** Menus are read and pressed on the connection that has `com.rougeos.Menus`, from the start of the
  program. Our own apps answer its owner alone. It refuses every call, from whomever: Flatpak's proxy keeps a sandboxed app from
  calling it, and our apps in a sandbox have the right to see the name, and no more. The registrar has the other connection, so that
  a program which calls it without end holds up no menu.
- **The registrar** (`menus/src/registrar.rs`), `com.canonical.AppMenu.Registrar`, by which Qt 5 and Electron say that
  they have a menu. It is taken only when the shell asks, since those apps then take the menu out of their windows.
  A caller touches only its own entries, and nobody can read any. It is one task that takes one message at a time, in the
  bus's order: it finds out whose connection it is, does what is asked, and answers, before it reads the next. Nothing of a message is
  kept, and no call is refused for another program's.
  If the bus does not say in time whose a connection is, what it registered is kept all the same, and so is what the shell kept
  of it: told to the shell, taken back and forgotten like any other, and shown for no window. The bus is asked again after 1, 2, 4 and 8 s.
- **What is trusted:** the bus itself, and the person's own programs. A program outside a sandbox can take either name before this one does,
  as with every name on this bus. Then the log says so: without the first there are no menus of our own apps, and without the
  second none of Qt 5's and Electron's. Once taken, nobody can take one over.
- **What a program may register:** 32 menus on each of 8 connections, however many it has. One that finds no room gets an
  error, keeps nobody else out, and can come again when its program gives up a place.
- **Which window a registered menu is for** nobody says: the number an app gives is its own count. So it is used only while
  the window in front is its program's only main window, and that program registered one menu.
- **What an app sends** is held to limits (`helper/src/menus/menu.rs`): 2,000 items a reading, 5 levels, 255 characters a title,
  1 MB an answer, and 1 MB as it is told. A menu below the fifth level is shown as a gray item. Of a menu that nobody has open
  its title alone is passed on, however much the app says, and each is read four times a second at the most. Control and direction characters are taken out,
  and none of it goes in a log.
- **Its own memory** is limited to 64 MB, five times what it needs for the largest menus that it reads. Past that it ends, and the shell starts it again after a pause.
- **An app that does not answer** in a second is `silent`, and holds up nothing: the menu of the window in front is a task
  of its own, which ends as another window comes to the front. Whatever opening a menu takes, it takes a second in all, and the whole
  menu for the launcher three, with what there is by then. Of an app that says more than 20 changes in a second, the rest
  is read once, a second later.
- **What did not work is tried again** after 1, 2, 4 and 8 seconds, and then no more: the reading of a menu, since an app may be on
  the bus before its menu is, the subscription to its changes, and a question that the bus did not answer in time. A change that the app
  tells of does not go round those pauses, and after the last one it has the menu read again 8 seconds after the last time at the earliest.
- **A menu that the person opens** is read with the menus in it, and again as the app changes it, four times a second at
  the most. The app is told that it opened, and not of a menu in it. A menu in it that comes empty is asked for
  (`AboutToShow`), once an opening and again if the app empties it: some apps fill one only then, and Electron only some
  time after the menu around it opened. The menu waits 50 ms for that, and then is told as it is, and once more when
  they are filled. It is closed in the app whatever happens: also if the app was slow, if it could not be read, or if
  another window came to the front.
- **A press** is sent once, to the window in front only, and never again. One that surely was not sent is answered `refused`.
- **It ends** with its input, and with the bus. A menu that is open as its input ends is closed in its app first, if that
  takes no longer than 200 ms. What a connection has registered is told to the shell within a second of a
  change, a line for each connection, and the shell gives those lines to the program it starts next, since Qt 5 registers only once.
  They are in before the first call is read. Only the bus's word that a connection has gone deletes one: while the bus says nothing it is asked
  again, and in the end the line stays with the shell.

**The reader is in the helper's library** (`helper/src/menus/`), since the menu of an app's icon is read by it too. That one is
itself a menu that the person has opened: the app is told so, it is read with all that is in it, and it is closed in the app as it closes here.
What an app is told of a menu, `opened` and `closed`, is sent to its end once it is begun, whatever the person does meanwhile.

`fake-menus/` is the same program with stand-in control groups, a stand-in app with menus, whose menu is a library for other
stand-ins, and a reader of one menu as an icon's. None is ever shipped.
`tests/menus.py` checks each point above, with a window that names another program's menu first.

**It is not in the image yet.** It comes with the shell's part, the menus in the bar and the launcher. Not checked here:
an app in a real sandbox (T2367), and Qt and Electron themselves, whose menus were read in a trial before this was written.

## How it is built and checked

A Cargo workspace of its own, with its own `Cargo.lock`: none of its crates enters kit's
workspace, the renderer's build or the compositor's. It builds with the toolchain kit's build
uses (`rust-toolchain.toml`).

```sh
cd desktop/system
cargo build --release --locked              # target/release/kit-system, and the stand-in
cargo test --release --locked               # the value's rules (helper/src/power.rs)
python3 tests/power.py target/release       # the family against the stand-in, on a private bus
                                            # (and an app's side: needs `tools/yarn install` at the root)
python3 tests/sound.py target/release       # the sound family against stand-ins of its tools
python3 tests/levels.py target/release      # its levels, with sounds made in the check
python3 tests/units.py target/release       # the units family against a stand-in manager
python3 tests/apps.py target/release        # the apps family, on folders made for it
python3 tests/status_icons.py target/release # the status icons, against stand-in apps on a private bus
python3 tests/storage.py target/release     # the storage family, on files written as the service writes them
python3 tests/artwork.py target/release     # the artwork program, and the helper asking it
python3 tests/menus.py target/release       # the menus program, against stand-in apps
python3 tests/licences.py --metadata        # the crates against the list below
```

`bash tests/run.sh` does all of it. It runs the families' checks side by side, each with a bus
and folders of its own, and prints each one whole, in the order above; one that fails, is killed or
passes no line makes it fail, under its name (`FAIL system.player`). A new check of this kind must
share no bus, path or process name with another.

- `fake-power/` is a stand-in for the power service, for the checks only; it is never shipped.
  `tests/power.py` starts a private bus, the stand-in and the helper, and checks each case: no
  service, a value, a change, what is not known as null, the battery device gone, no battery, a
  battery the service does not speak of, the service going and coming back, signals of others among
  its own, an answer that does not come in time, a helper that stood still meanwhile, the bus going, no bus
  at all, a bus that comes, answers or takes the subscription only later, the input closed; and at
  rest no line and not one wakeup of any of the helper's threads in 10 seconds. Then an app's side
  (`tests/app.mjs`: Node with the package, after `tools/yarn install` at the repository's root): the app
  starts its helper, sees a change, and neither wakes in 10 seconds at rest; the app's end ends
  its helper; and an app that imports the package and watches nothing starts no process and does
  not wake. The 10 seconds begin once every process has been still for 3 seconds: Node's runtime
  posts one worker job about 2 seconds after an app starts, and is still after it. An app's
  wakeups are counted on its own threads; the JavaScript engine's (its scheduler of delayed tasks
  and its workers, which run the engine's own housekeeping at times of its choosing, seen once
  more after 5 seconds on a hosted runner) are told beside them and held to at most 4.
- `fake-units/` is a stand-in for the session's service manager, for the checks only; it is never shipped. It says
  a unit's changes in the manager's order, only to who subscribed, and answers by the path of a start. It also
  reloads, in the order that the manager's source has, and refuses who subscribes twice.
  `tests/units.py` checks: no bus, no manager, one that comes; what runs already and what failed before; a start
  step by step and each way to end; a change said in the manager's name by another connection; a reload, with an app
  that runs, that went meanwhile, that is being ended, that is ended before the list is there again and that cannot
  be read; a list that fails; six hundred units that are over; an end at once, after the kill, never, refused, of a
  start that is over, asked for before the list, of a manager that is slow, that does not answer and that goes, and
  seen through once the app has gone or nobody reads any more; the manager going and coming back; forty starts in a burst told in few lines; the bus going, also before the helper has read that the manager came or went; and at
  rest no line and no wakeup in 10 seconds. The unit tests' steps are those recorded from the image's own manager.
- `fake-status-app/` is a stand-in app with status icons, for the checks only; it is never shipped.
  `tests/status_icons.py` starts a private bus and gives each stand-in a sandbox's control group and facts. It
  checks: the name taken by another, given back and not taken over; whose an icon is, by its path, by a name
  and on another connection, and never another app's, another instance's, a program's outside a sandbox or one's whose
  facts say another; what an app is told; each change; what is no picture and no text; the memory at its peak with
  large answers; an app that never answers, one that falls silent, an icon that is not there; the limits; an app that
  changes, floods, or comes and goes without end, with another beside it; no word of an app's in the log; and at rest
  no line and no wakeup in 10 seconds.
- `fake-helper/` is the helper with stand-in control groups and units, for the player family's checks
  only; it is never shipped, and `kit-system` itself reads no setting that changes them.
- `tests/storage.py` runs the helper's storage family on files written as the account service writes
  them (a new file, mode 0440, renamed over the old one), in a folder and with an owner the stand-in
  helper takes from it (`KIT_FAKE_SPACE`, `KIT_FAKE_SPACE_OWNER`). The cases: no folder, one that
  comes; the three states of a figure; a replacement at equal totals; a renewal that says nothing and
  renews the age; an administrator's lines, two with no account, and none left when the role goes;
  no figure carried over; files it does not understand or must not believe; the file and the folder
  going and coming back; 400 replacements while it reads; the ages 30 and 31; the timer's clock;
  and at rest not one wakeup in 3 seconds.
- `fake-player/` is a stand-in media player, for the checks only; it is never shipped: one process
  a player, so that a check can stop one (SIGSTOP) to make a player that never answers, or hold
  its reads from its first moment (`--hold`). `tests/player.py` starts a private session bus and
  checks: no bus, one that comes later, one that never answers, one that lets nobody follow it and
  one that goes as it is asked who is there (each said, then found by itself, and the helper ended
  during each); a list of players not answered in time, and a bus slow to say whose a connection is; a
  player that says something during every read, one that comes back on its connection, and one of more
  names than are kept; the bus found with no address given, no player, one, two (the last to start
  playing shown), the shown one ending; the writes (done, pressed on another player, refused in
  the player's words, one the player cannot do, in order behind a slow call, none while nothing is
  known); a call and a read that are not answered (2 seconds each); text of 10,000 characters cut and control characters
  cleaned; 1000 changes held to ten lines a second and a held change shown within the gap; the
  length and position read with the track, moving while it plays with no line meanwhile, and
  where the player says at a pause, as the app would have advanced it (within 50 ms); a seek, and
  1000 in a second held to ten lines with the last winning; a new track with its own position
  from its first line; a stream; lengths, positions and rates that lie; a position not answered
  (`null` in 2 seconds, the rest standing) or refused; a seek of a player not shown, which writes
  no line; the cap; and at rest, a player playing, no line and not one wakeup in 10 seconds. The
  stand-in seeks, streams and lies on its input (`fake-player/src/main.rs`).
- `tests/sound.py` runs the helper's sound family with stand-ins for `pw-dump` and `wpctl`
  (`tests/standin/`), which replay the real tools' output recorded under PipeWire 1.6.12 and
  WirePlumber with two null outputs (`tests/sound-recording.json`: the outputs and the default
  metadata only, with the process, user and host fields taken out). The cases: the default output
  read; a volume and a mute set, the tool called with the output's id, and the value read back; the
  default changed elsewhere, and amplified above 1; a refusal in the tool's words, the value
  unchanged; values checked before any tool; a screen's output in the list only while something is
  connected, or while it is the default (the card's routes written by hand); a malformed and an oversized object skipped; 10 s at
  rest with no wakeup; the session manager gone and back; the server gone (no service), the
  monitor started again, the server back; the input closed ending the monitor too; no tool at all.
- `tests/levels.py` runs `sound.levels` with a stand-in `pw-record` that writes sounds made by the
  check: a low tone moves the low band and not the high one, a high tone the other way, silence
  none, half as loud reads lower, quiet music reads well; the fall and the rate; data that stops;
  no tool unwatched; a tool that ends, floods or is not installed.
- `tests/sound-real.sh SCRATCH` is the same family against the real server, run by hand on the
  remote build machine or a hosted runner (the workflow's container has none): PipeWire and WirePlumber fetched into
  SCRATCH from the container's distribution, nothing installed.
- `tests/apps.py` runs the helper's apps family on folders made for it, laid out as on our image
  (`KIT_SYSTEM_IMAGE` stands for `/usr`). The cases: who names an id; the session's language; a
  folder that comes, an entry added, changed and removed, its rights taken and given back, a Flatpak
  app by its link, a folder removed and there again; 200 entries at once in a few lines; at rest,
  10 s with no wakeup; what no watch sees, read by the clock; folders that never answer; folders
  written to without end, with news and with none (the share of a core); hostile files and folders,
  with the time and the memory they cost and what is opened of them; more files, and more in them,
  than are read; 500 apps, timed. `tests/calls.py` sees each call the helper makes about a file
  before the kernel does it, and can leave one unanswered. The reading of one entry has its own tests
  (`helper/src/entry.rs`), 200,000 entries made of hostile pieces among them.
- `tests/menus-real.sh` runs the menus of an app of ours from a real Flatpak sandbox, behind its bus
  filter, by hand on a hosted runner, which it installs Flatpak on (`os/tools/hosted`; T2981).
- `tests/licences.py` holds the crates to the list below. Without `--metadata` it reads only the
  lock and this file, with no network (the unit job); with it, it also compares each licence with
  the one cargo reads from the crate itself.

Where the app finds it: `KIT_SYSTEM_HELPER` if set; else `kit-system` beside the framework's
native module (the folder of `KIT_ADDON`), where the framework will install it; else, in a
checkout, this workspace's `target/release/kit-system`. Not found, its values stay unknown and the
app says so once on its standard error.

## Crates

What is asked for, and nothing more:

- `zbus` 5 with its default features off and `tokio` on: the bus, on Tokio rather than its default
  executor, whose pool thread wakes twice a second for ever (measured in the study, section 7).
- `tokio` 1 with its default features off and `rt`, `sync`, `time`: a runtime of one thread; and
  `net` and `io-util`, for the helper's connection to the artwork program.
- `rustix` 1 (already one of zbus's) with `event`, `fs`, `process` and `time`, with no unsafe code of
  ours: for `kit-artwork`, its walk to a file, its memory file and its waits; for the `apps` family,
  the watches of its folders (inotify), which so need no crate of their own, and the clock of what a
  thread used of the processor.
- `futures-lite` 2 (already one of zbus's): to merge two streams of messages.
- `serde_json` 1: the lines.

zbus's `tokio` feature turns on more of Tokio than the helper uses. zbus's own manifest asks Tokio
for `rt`, `rt-multi-thread`, `net`, `time`, `fs`, `io-util`, `process`, `sync` and `tracing`
(and `process` brings `signal-hook-registry`), and zbus offers no finer choice. The helper uses the
Unix socket of `net` and a runtime of one thread; the multi-threaded runtime, the files, the
processes and the rest are compiled in and never started. Measured: 2 threads at rest, the
runtime's and the input's.

The list of record: the two tables headed `| Crate | Version | Licence |` below, and no other table
of this file. `tests/licences.py` fails when a crate of `Cargo.lock` is not here at its
version, when one here is not in the lock, or when a licence offers no MIT, Apache-2.0, ISC, BSD
or Unicode choice. An update of the lock changes this list in the same commit, after the
framework's coordinator has seen the new crates and their licences.

These 58 are built, the same on x86_64 and aarch64:

| Crate | Version | Licence |
| --- | --- | --- |
| `async-broadcast` | 0.7.2 | MIT OR Apache-2.0 |
| `async-recursion` | 1.2.0 | MIT OR Apache-2.0 |
| `async-trait` | 0.1.95 | MIT OR Apache-2.0 |
| `bitflags` | 2.13.3 | MIT OR Apache-2.0 |
| `bytes` | 1.12.2 | MIT |
| `endi` | 1.1.1 | MIT |
| `enumflags2` | 0.7.12 | MIT OR Apache-2.0 |
| `enumflags2_derive` | 0.7.12 | MIT OR Apache-2.0 |
| `equivalent` | 1.0.3 | Apache-2.0 OR MIT |
| `errno` | 0.3.15 | MIT OR Apache-2.0 |
| `event-listener` | 5.4.2 | Apache-2.0 OR MIT |
| `event-listener-strategy` | 0.5.4 | Apache-2.0 OR MIT |
| `fastrand` | 2.5.0 | Apache-2.0 OR MIT |
| `futures-core` | 0.3.34 | MIT OR Apache-2.0 |
| `futures-io` | 0.3.34 | MIT OR Apache-2.0 |
| `futures-lite` | 2.7.0 | Apache-2.0 OR MIT |
| `hashbrown` | 0.17.2 | MIT OR Apache-2.0 |
| `hex` | 0.4.3 | MIT OR Apache-2.0 |
| `indexmap` | 2.15.0 | Apache-2.0 OR MIT |
| `itoa` | 1.0.19 | MIT OR Apache-2.0 |
| `libc` | 0.2.192 | MIT OR Apache-2.0 |
| `linux-raw-sys` | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `memchr` | 2.8.4 | Unlicense OR MIT |
| `mio` | 1.2.6 | MIT |
| `ordered-stream` | 0.2.1 | MIT OR Apache-2.0 |
| `parking` | 2.2.1 | Apache-2.0 OR MIT |
| `pin-project-lite` | 0.2.19 | Apache-2.0 OR MIT |
| `proc-macro-crate` | 3.5.0 | MIT OR Apache-2.0 |
| `proc-macro2` | 1.0.113 | MIT OR Apache-2.0 |
| `quote` | 1.0.47 | MIT OR Apache-2.0 |
| `rustix` | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `serde` | 1.0.230 | MIT OR Apache-2.0 |
| `serde_core` | 1.0.230 | MIT OR Apache-2.0 |
| `serde_derive` | 1.0.230 | MIT OR Apache-2.0 |
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 |
| `serde_repr` | 0.1.21 | MIT OR Apache-2.0 |
| `signal-hook-registry` | 1.4.9 | MIT OR Apache-2.0 |
| `socket2` | 0.6.7 | MIT OR Apache-2.0 |
| `syn` | 2.0.119 | MIT OR Apache-2.0 |
| `syn` | 3.0.12 | MIT OR Apache-2.0 |
| `tokio` | 1.55.1 | MIT |
| `toml_datetime` | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| `toml_edit` | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 |
| `toml_parser` | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| `tracing` | 0.1.45 | MIT |
| `tracing-attributes` | 0.1.32 | MIT |
| `tracing-core` | 0.1.37 | MIT |
| `unicode-ident` | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| `uuid` | 1.30.0 | Apache-2.0 OR MIT |
| `winnow` | 1.0.5 | MIT |
| `zbus` | 5.19.2 | MIT |
| `zbus_macros` | 5.19.2 | MIT |
| `zbus_names` | 4.3.5 | MIT |
| `zcheapstr` | 1.4.0 | MIT |
| `zmij` | 1.0.23 | MIT |
| `zvariant` | 5.15.2 | MIT |
| `zvariant_derive` | 5.15.1 | MIT |
| `zvariant_utils` | 4.2.1 | MIT |

These 23 are in the lock but never built for Linux: they serve other systems (Windows,
WebAssembly, UEFI) or features and tests that are off. Cargo writes every one a dependency could
ask for, whatever the target.

| Crate | Version | Licence |
| --- | --- | --- |
| `autocfg` | 1.5.2 | Apache-2.0 OR MIT |
| `bumpalo` | 3.20.4 | MIT OR Apache-2.0 |
| `cfg-if` | 1.0.5 | MIT OR Apache-2.0 |
| `futures-task` | 0.3.34 | MIT OR Apache-2.0 |
| `futures-util` | 0.3.34 | MIT OR Apache-2.0 |
| `getrandom` | 0.4.4 | MIT OR Apache-2.0 |
| `js-sys` | 0.3.108 | MIT OR Apache-2.0 |
| `memoffset` | 0.9.1 | MIT |
| `once_cell` | 1.21.4 | MIT OR Apache-2.0 |
| `r-efi` | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| `rustversion` | 1.0.23 | MIT OR Apache-2.0 |
| `slab` | 0.4.12 | MIT |
| `tempfile` | 3.27.0 | MIT OR Apache-2.0 |
| `uds_windows` | 1.2.1 | MIT |
| `wasi` | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| `wasm-bindgen` | 0.2.131 | MIT OR Apache-2.0 |
| `wasm-bindgen-macro` | 0.2.131 | MIT OR Apache-2.0 |
| `wasm-bindgen-macro-support` | 0.2.131 | MIT OR Apache-2.0 |
| `wasm-bindgen-shared` | 0.2.131 | MIT OR Apache-2.0 |
| `windows-link` | 0.2.1 | MIT OR Apache-2.0 |
| `windows-link` | 0.101.0 | MIT OR Apache-2.0 |
| `windows-sys` | 0.61.2 | MIT OR Apache-2.0 |
| `windows-sys` | 0.101.0 | MIT OR Apache-2.0 |
