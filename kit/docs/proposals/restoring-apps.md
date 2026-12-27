# After a restart, the apps and their windows come back (T426, T423)

**Status: being built** ("How it is built" says how far). The owner accepted it on 2026-12-24, with the windows' pictures from
the start (their answers are at the end; D242). Two outside readers have read it since, and this version has what
came of that, as the kit coordinator ruled.

The owner, 2026-12-21: "The compositor should also be able to restore apps and their windows on restart, like
macOS does."

How claims are marked: **(R)** read in our code or our documents; **(S)** read in the public protocol's own text;
**(W)** reported on the web, not checked; **(A)** assumed, not tried.

## In short

- **Each side remembers its own part.** The desktop knows which windows were open and where. The app knows what was
  in them (D501). They share one thing: the window's `id`.
- **The compositor keeps one record, with a state for each window:** still waiting, being started, here, set aside.
  So a second restart in the middle of the first loses nobody.
- **The desktop looks as it did, at once.** Each window's last picture stands in its place, gray and with a
  spinner, until the window is there. The desktop never waits for one.
- **The app in front comes back first,** the others after it, two at a time. One that hangs holds up the others for
  3 s and no longer.
- **A restore that brings the desktop down is not repeated by itself.** It is offered in the menu bar.
- **An app asks the compositor which of its windows wait.** So it makes no difference who starts it.
- **Names travel by the public protocol for this,** so apps of other makers that use it come back in their places.

## The record

| What | Until |
| --- | --- |
| **Entries:** each window that is open or is to come back, with its state, its place, its order from front to back, and whether it had the keyboard | the window closes, or its state ends it (below) |
| **Places:** where a window was, by app, session and name, also of closed ones | the app's share is full ("Limits"), or the app has it forgotten |
| **The room for windows** on each display, less the bar and the dock | it changes |
| **The setting,** as the desktop's program last told it | it changes |

What was in a window is the app's own, in its database.

- **One small file in the person's own folder,** in the state folder. The compositor alone writes it. The folder is
  locked until sign-in **(R)**, so the sign-in screen knows nothing of it.
- **It holds app ids, session ids, names and numbers.** Never a title or a path.
- **It is written off the compositor's thread:** at most every 2 s while something changes, and always once more
  after the last change. Aside, synced, then renamed. At an end it is written and synced before the compositor
  leaves.
- **After a crash or a power cut it is the same as after a sign-out, but for the last seconds.**
- **The app is the one whose sandbox or unit the connection comes from,** as in [app-states.md](app-states.md)
  (T662), and never the id that a window claims.

### The states

| State | It means | On the screen | At the next sign-in |
| --- | --- | --- | --- |
| waiting | its app's turn has not come | its picture | it comes back |
| starting | its app is being started, or has asked for its windows | its picture | it comes back |
| here | the window is open | the window | it comes back |
| set aside | it did not come back by itself this time | nothing; the menu bar offers it | it is offered again |
| dismissed | the person closed its picture | nothing | it is gone |
| failed | its app ended or could not start, or 60 s went by | nothing; the icon says why (T662) | it is gone |

- **An app is on the list for as long as it has an entry.** It leaves with its last window, with a quit, or with a
  fault. Its places stay, so Open brings its windows back where they were.
- **A window that comes after all is here,** whatever its entry was.
- **The compositor decides, the desktop's program does.** The compositor says on the feed which apps to start now.
  The program starts them and reports what became of each. When the program dies, its next one is told the same
  again. A second start does no harm: an app is one unit, and the start itself carries nothing.
- **What is set aside is offered as "Open the apps you had",** until the person takes the offer or dismisses it, and
  for 7 days at most. Its pictures are gone by then, so what comes back that way has the frame alone. Opening other
  apps meanwhile changes nothing in it.

### When the session ends

The compositor is told before the first app is. It then notes what is open, stops a restore that is under way, writes,
and answers, all within 1 s. At a restart and a shutdown it takes the windows' pictures in that time too.

| The end | Who tells it |
| --- | --- |
| A restart or a shutdown, whoever asks: the menu, `systemctl reboot`, an update | the login service. The compositor holds a line of its own there ("delay"), and nothing is stopped until it lets go, for 5 s at most |
| A sign-out, from the menu or by `rouge-accounts signout` | the account service, before its first signal: `com.rougeos.Session.Ending()` on `$XDG_RUNTIME_DIR/rouge-compositor/session`. It waits 1 s |
| `loginctl terminate-session` | the order to stop that the compositor gets itself, while the apps still run |
| `rouge-session stop` | the same order. The units of the session's target are ended first, so some of the apps may have gone by then |
| A forced restart, or the user manager stopped by hand | nobody. Everything stops side by side |
| A crash, a power cut | nobody |

These come from the base system's coordinator, by reading, and go into the image's tests.

- **What closes during an end changes neither entries nor places.** Nor is an app's `onClose` called by it: an app
  that is ended gets `onClosing("ended")` **(R)**. So its database keeps its windows.
- **When nobody told it,** an app that went in the 5 s before the compositor was itself asked to stop counts as
  open, however it ended, with those of its windows that were still to come. A window that the compositor saw the
  person close does not. One that the person quit in those 5 s, or that ended by a fault of its own, comes back once.
- **Taken back:** the login service says so before anything was stopped, and the record goes on. After a sign-out's
  word there is no way back. If the compositor is still there 45 s later, it goes on recording, and sets aside the
  windows that went. (All of a person's programs together have 30 s to end, by spec 34, and the login service waits
  for 5 s before.) A bus that goes takes nothing back, since it may be ending too.
- **Told a second time,** by the same service or the other: what opened since the first word is added. Nothing that
  was written goes, and the 45 s begin anew.
- **The word must come from the login service itself:** the compositor compares the sender. The socket is the
  person's alone; a program of theirs that calls it stops the recording for 45 s after its last call, and no more.
- **The box's answer** ("Open these apps again") comes from the desktop's program as the person confirms. Without
  the tick, the end leaves places and no entries.

## Coming back

1. **Before the desktop's first picture,** a thread reads the record, writes the guard ("When it goes wrong"), and
   unpacks pictures from the front to the back. Shift, the setting and the guard are settled before anything of the
   old session is drawn.
2. **The first picture waits for that 100 ms at most.** What is ready is in it. The other pictures come in as they
   are done, a few a frame, and until then the frame alone stands in their place.
3. **The app that was in front is started,** then the others in their order, two at a time. The next one waits for
   the one before until its window shows or it ends, and for 3 s at most. Two that hang do not count any more after
   that.
4. **Each is started as any app is, by its id.** Its icon says "opening" (T662).
5. **Our framework asks the compositor which windows wait,** and hands the app one launch, `restore` (below). Apps
   of other makers show what they show.
6. **Each window takes the place of its picture,** there and in the order. A window that the person has opened or
   used since is in front of all pictures.

- **How long:** our first start on the image took about 0.8 s **(R)**. With ten apps that is about 5 s in all by
  calculation, the first of them after 1 s. To be measured.
- **When memory is short,** no further app is started, and what waits is set aside at once, with its pictures. The
  sign for it is the memory guard's to give, which is not built (D173, D197).
- **An app whose turn has not come after 2 minutes** is set aside. So no picture waits for ever for a program that
  never starts it.

### What the person does meanwhile

| The person | What happens |
| --- | --- |
| opens an app before its turn | it has its turn at once, by asking. Its windows come back, and the person's launch follows as its second one |
| opens a file with an app that is not back | the same, wherever they open it from. An app of another maker gets the file alone, and its windows take their places as they come |
| closes a picture | that one window does not come back. If its app was told of it already, the window is asked to close before it is shown, and shown after all if it is still there after 1 s |
| presses a picture elsewhere | the picture takes the press and hands it to nobody |
| types | the keys go to nobody. It does not count as going elsewhere |
| signs out again | the restore stops. What was waiting comes back the next time |
| unplugs a display | pictures and windows are placed again ("Places and sizes") |

A window closed as a picture before its app started stays in the app's database, since the app never heard of it.
The app does not show it for `restore`; what it does with such rows later is its own rule, as in Files (T1113).

### The keyboard

A window that nobody asked for has the keyboard only when nobody has it (T455). A restore follows that rule:

- **Only the window that had the keyboard may take it,** and only while nobody has it.
- **Not once the person has gone elsewhere:** opened an app, pressed something, or used a shortcut of the desktop.
  Typing at nobody is not that, nor is a press on that window's own picture.
- **It is handed over with no key down,** so that no window gets the end of a key that began before it.
- No window that comes back asks for attention.

### Shift at sign-in

Held, it leaves the apps closed this once, and they are set aside.

- **It is read as the compositor opens the keyboards,** which is as its session comes to the front. After a sign-in
  it starts behind the sign-in screen and has no keyboard until then, so no app is started before that. Shift has to
  be down at that moment. Down as Return is pressed is not enough, since a password can end in a capital.
- The library for input tells nothing of a key that went down before. The kernel can be asked which keys are down, on
  the keyboard that we have just been given. Tried on the test PC on 2026-12-24: it says so. The machine lists two
  keyboards and only one of them does, so all are asked and any counts.
- **Only a sign-in reads it.** An unlock starts no app, and a compositor that comes back after its own end does not
  look. The sign for a sign-in is the permit that the session's start is given (T1306), while it is still good.
- A mistake costs nothing: the menu bar has the offer.

## Places and sizes

**The size.** The compositor offers the kept one, the window's own smallest and largest size hold, and what the app
then draws is taken as it is and brought within reach. With no kept place it is the app's `initialSize` (T565).

| The window was | How it comes back |
| --- | --- |
| maximized | to today's room. The room is in the record, so the first picture has it before the bar is there |
| full screen | its picture stands at its ordinary place, then the window is full screen |
| minimized (once that exists, D202) | minimized. It has no picture |
| a dialog of another window | not by itself. It neither gives nor takes a place |

**The display.**

- **It is known by its maker, model and serial number.** When two say the same, or one says nothing, the connector
  decides, as in [several-screens.md](../../../desktop/compositor/docs/proposals/several-screens.md).
- **Two places are kept:** the one the window had, and the one it has now because its display is gone. When the
  display is back, the window goes back, unless the person has moved it since.
- **On another display** the window opens within reach, fitted if the room is smaller, by the rule that a change of
  scale follows today (T361).
- **This is looked at again at every change of the displays,** during a restore too, for pictures and for windows
  that have been offered a size and not drawn yet.
- The compositor drives one display today **(R)**. The identity is kept from the first day; the move back comes with
  several displays (T121, T122).

## The picture of each window

The owner, 2026-12-24: "Picture of the window, grayed out + a spinner. Like on mac."

**What is seen.** The compositor draws the window's last picture in its old place, gray, with a spinner.

- **The frame around it is ours,** with the app's icon from the start. The picture is the app's own drawing and can
  look like anything, as an open window can. How the frame and the gray look belongs to a design round.
- **With no picture, the frame alone:** the window's shape, gray, with the icon and the spinner.
- **The picture keeps its proportions.** If the window's place has another shape today, the rest of it is gray.
- **It lies among the windows,** in their old order, under the bar and all else that is the desktop's.
- **It has one control, Close.** No list of windows has it, and a screen reader hears from the icon that the app is
  opening.

**How it ends:**

| When | What happens |
| --- | --- |
| its window has its first frame | in that very frame the picture is gone and its place is the window's, presses too. A fade may be drawn over that (T1116), but it is only seen |
| the app has answered `restore`, and did not draw this window | it goes |
| 10 s after its app's start | the frame alone, behind every open window, with "Photos is taking long to open". If the app has brought back another window by then, it goes instead |
| 60 s after its app's start | it goes, and the icon says the rest |
| the app ends, or cannot be started | it goes, and the icon says why |

The times run from the start and nothing makes them longer. Drawing any window ends no other window's picture before
the 10 s are over.

**A window that its app names and never asks for again,** as Firefox's private one ("The window's name", below), is
what this rule is for, since no app tells us which windows it gives up. Only what is seen goes then. The entry stays
for its 60 s, so a window that comes later is still at its place and in its order, and raises nothing. An app that is
slow with one of its windows loses a frame by it, and no more.

**When it is taken: only as the computer shuts down or restarts** (the owner, 2026-12-27: "let's only store the pictures
on actual shutdown, and clear them on start").

- **Then one of every window that comes back,** the front one first. What is not done within the end's 1 s has the
  frame alone. A window that still waits from the last start has its picture written again.
- **After a sign-out, a crash or a power cut there is none,** and every window comes back behind the frame alone.
- **A shutdown that is called off** deletes them at once.
- So nothing is captured while the person works.

**What one costs.** Measured on a hosted arm64 runner, with 14 of our own designs drawn at a sharp display's size
(zstd, level 1; gh-51472651873). They are designs of the desktop and not real windows, most of them 2976 by 1956
pixels, the size of a large one:

| Kept at | In memory | On the disk | To pack | To unpack |
| --- | --- | --- | --- | --- |
| full size | 23 MB | 0.3 to 0.6 MB | 7 to 11 ms | 5 to 7 ms |
| half | 6 MB | 0.1 to 0.3 MB | 2 to 4 ms | 1 to 2 ms |

- **Half it is.** It lies under gray, and twenty windows then take 120 MB for the moments after sign-in.
- **They are packed as PNG, and not with zstd,** by a comparison on both hosted types (gh-52051440788,
  gh-52051446970). At half size a window of photographs is 2.8 MB instead of 4.6 in the same 7 to 9 ms, and that is the
  case that counts. A window of text is 0.7 MB instead of 0.1, in 2 ms instead of 3 to 4. It needs no new library.
- **The copy out of the graphics card, the packing and the writing** of twenty windows were measured on two real
  machines with a program for that (T426), and fit into that second many times over. On the one with a real disk the
  sync that keeps them through a power cut was part of it; the other's disk is still to be measured.
- **All windows are copied at once,** four threads pack, or one for one or two windows, and one file takes them all: a
  file for each takes the disk longer than all the rest.

**Where it is, and for how long:**

- **In the person's cache folder,** `~/config/cache/rouge-compositor/`, and not beside the record. Only the person's own
  programs of the system can read it: no app is given that folder today **(R)**.
- **So it is in no snapshot and in no backup.** That folder is a btrfs subvolume of its own. A snapshot of the folder
  around it shows an empty one there, and the backup reads snapshots (specs 09, section 5.4, and 20). The account
  service makes it **(R)**, `os/accounts/src/session.rs`.
- **All are in one file,** the front window's first, `windows.pictures`. Whose each is stands beside it there: the
  app's id, and what the app calls the window. It is not in the record, since a desktop from before an update that was
  taken back would not know that word, and would put the whole record aside. An entry with no picture, or with one
  that is missing, has the frame alone.
- **At the next sign-in that file is deleted before it is read,** and before the first app is started: once it is open,
  it needs no name any more. That holds with the setting off and with Shift too, and for a file that cannot be read.
  From then on a picture is in memory only.
- **When no sign-in comes** (the computer is started and turned off again), they wait for the next one. They lie in
  the person's folder, which is encrypted and locked until then. Such a start neither reads nor adds any.
- **When a window never comes back,** its picture goes from memory with its entry, by the table above.
- **When the desktop ends in the middle of a restore,** they are gone, and the next start has the frame alone.
- With the setting off, or without the tick in the box, none is taken.
- What is deleted can stay on the disk's cells until they are written again. It is encrypted there as before.

**What is never pictured:**

- The lock screen, and anything else of the desktop's own. Menus, and dialogs.
- A window that does not come back (below).
- **A window that is hidden from captures** ([hidden-from-captures.md](hidden-from-captures.md), T1139). A password
  field of ours is covered in every picture, the field alone and not its window.
- **Of browsers and password managers,** which have the frame alone (the owner, 2026-12-27). How the desktop knows
  them is on that page. All other apps are pictured, terminals and messengers with them.
- **Of an app that the desktop cannot place by its sandbox or its unit,** or whose kind it has not been told yet.

## What an app of ours writes

```ts
type Launch =
  | …
  | { readonly kind: "restore"; readonly windows: readonly string[] };
```

- **`windows` holds the `id`s of the windows to bring back,** all in one launch, so that the app draws them in one
  commit. An `id` that it no longer knows is passed over. ([app-lifetime.md](app-lifetime.md) had reserved a launch
  for each window.)
- **The app brings back those and no others.** Its other rows are left as they are: they may still be on offer.
- **An app with one window** needs no `id` and shows its window. The list is then empty.
- **An app that keeps a row for each open window** has little to write: it shows for `restore` the rows that the list
  names.
- **It is the app's first launch.** It comes to a running app only when the person presses "Open the apps you had"
  and some of its windows are among them.
- **A window that is not to come back says so:** `<Window isRestorable={false}>`, for a chooser, Quick Look or a
  transfer. One with a `parent` never does. An app with only such windows open is not started again, if it has shown
  another since it started. One that has only ever shown such windows is: for the desktop it is like an app that
  names none. Leaving out the `id` cannot say it, because two windows without one count as the same window (T820).
- **An `id` is never used again for something else.** Else yesterday's picture of one document stands where another
  opens. It is no path and no name of a file. Files makes a random one for each window (T1113).
- **An `id` holds from the window's first picture.** With another `id` it is another window
  ([several-windows.md](several-windows.md), section 3). One that is first given later is not taken, and a line in
  development says so.
- **An app that shows no window for `restore` gains nothing by it.** It ends, unless it may run without a window as
  any app may (D173, D225). Coming back is no way to run unseen from sign-in.

### How `restore` reaches it

**The framework asks the compositor,** on the app's own connection and before it hands over any launch: do windows of
this app wait, in its session? The compositor knows whose connection it is, so nobody has to say it, and no app in a
sandbox can ask for another.

- **Every start gives the same:** the desktop's, the dock's, a file opened from another app, and Files' own at
  sign-in with no window.
- **The first to ask has them.** Their entries turn from waiting to starting, so the desktop does not start the app
  again.
- **When none wait,** or what waits is set aside, there is no `restore`, and the app gets its launch as today.
- **The start's own `activate` is taken in** when no press came with it: `restore` stands for it. Without that, the
  app would be asked to come forward and would ask for attention.
- **The next launch waits until `restore` is done:** the app's handler has answered, as for any launch, and what it
  drew is there. After 3 s it is handed over all the same. So a file opened early finds its window and is not opened
  twice.
- **The answer also goes back to the compositor.** What the app did not draw is over, and no picture waits for it.
- **It costs one question and answer** while the app's code still loads. An app cannot open a window before the
  compositor answers anyway, so the app sets no time limit on it. Right after a sign-in the compositor may take a
  moment, and never more than 5 s (step 4, below). Under another compositor the question does not exist.
- It is a small protocol of ours beside the public one, which has no list to ask for **(S)**. A program outside a
  sandbox can pose as any app (D183), and would learn the names of its windows.

### Which windows are forgotten

An app that keeps a row for each window has to know when a row can go (T1771; Files had 47 on a test computer). The
age of a row says nothing: an offer that is taken on its last day, and set aside anew at the next sign-in, starts
another week. The answer is the desktop's, with no day counted:

- **An id gets into the record only by a window that the app opens with it.** So one that the desktop does not hold,
  and that the app has not opened since it asked, can never be asked for again.
- **`rouge_restore_manager_v1.get_held`** (version 2) answers with all that it holds: the windows that are open, shown
  or not; those that wait, were told, or are set aside; those that went less than 5 s ago; those that an end keeps;
  **and all that the file on the disk may still say.** The file is behind the rest by a write, and by more when writes
  fail, and after a power cut it is what comes back.
- **It takes no turn,** unlike the question for `restore`, and changes nothing.
- **`unknown` is never an empty list:** the record is not read after 5 s, or cannot be, or was put aside; nobody knows
  what a write that failed has left; nothing is kept on the disk; there are more than 1,024 names; or the session was
  not known as the app came. That last one looks like a session with no window, and its windows may be in a record
  that is somewhere else.
- **The framework's `forgottenWindows(ids)`** turns it around: the app gives the ids that it has, and is told which are
  forgotten. A list of what is held would lose every row of an app that takes "nobody knows" for "none". It leaves
  out what this run of the app has opened, and what a `restore` has named: 3 s after that one the desktop holds an id
  no longer that the app may still be loading.
- **What cannot be repaired:** the desktop's state folder put back from an older copy than the app's data. The desktop
  then asks for a window that the app has let go, and the app passes over it.
- **Checks:** every order of up to nine events, and 20,000 longer ones, in the unit tests of `disk.rs`; `windows_come_back`
  in the compositor's check; `test/restore.py` in the components; `forgotten-windows.test.mjs` in the React package; and
  the example in [app-structure.md](../app-structure.md#windows-that-are-forgotten), run by `forget-windows.test.mjs` in the
  live query's.

## The window's name (T423)

The public protocol `xdg-session-management` is made for this. We use it as it is, in the compositor and in the
framework, by its text of December 2026 **(S)**:

- An app has a session, with an id that the compositor makes and the app keeps. It names each window in it.
- **The key is the app, the session and the name.** A new session of the app finds nothing of the old one.
- Our framework keeps the session's id in a file in the app's `data` folder (D513), `.window-session`. An app without
  that folder is placed as new. It asks no other desktop for a session until that was tried there.
- KWin 6.7 and Mutter 51 are listed with it. GTK has it from 4.24 and Qt from 6.10, neither switched on for every
  app **(W)**. Our apps get it on those desktops too.

| What an app does | What it gets |
| --- | --- |
| asks for a session with no id, an unknown one, or another app's | a new session. The three look the same to it |
| asks for one that another connection of the same app has | the session. The other connection is told that it was replaced, and its windows stay as they are |
| asks twice on one connection | the protocol's error (`in_use`) |
| **restores** a window by a name that we know | "restored", then its size and its place, before it draws |
| restores one that we do not know | the same as adding it, and no "restored" |
| restores after its first commit | the error `already_mapped` |
| **adds** a window under a name that we know | the error `name_in_use`, also when that window is closed. So our framework only ever restores |
| restores or adds a name that an open window has | the same error |
| **removes** a name | it is forgotten: place, picture and entry. If the window is open, it stays, and does not come back |
| removes the session | all of it is forgotten |
| renames a window | its place and its picture stay |
| gives a reason ("launch", "recover", "session restore") | nothing. What comes back is in our record, not in the app's word |
| sends a name longer than our limit | no error, and nothing is remembered |

- **Firefox 162 uses it as it comes,** tried on our compositor on 2026-12-27: it names each window, and after a new start
  it asks for each by its name. **It names a private window too, and never brings it back.** So a frame stands in
  that window's place, for 10 s if another of its windows is back by then, and else for up to 60 s. Chromium 159 knows
  only the protocol's earlier form, behind a flag **(R)**, so it does not use ours.
- **The size comes after the first, empty commit.** The window is made, named and committed with nothing in it. Then
  it is told its size, and draws. "Restored" may not come, so nobody may wait for it.
- **The renderer sends that commit as it makes the window, and an app's first window is made before its code has
  run (R).** So the name comes too late there. Our fork needs one change: the first window's commit waits until the
  app has said its `id` (`first-commit-hold.patch`, [the notes](../../patches/rune/README.md)). It costs a question
  and an answer after the first render: 0 to 1 ms to the first frame, measured on 2026-12-24.
- **An app that has named a window names what comes back.** From then on, and until its connection ends, a window
  without a name is left out, and has neither picture nor frame.
- **The names are ours:** our framework gives the window without an `id` a name of its own,
  `window`, and the others their `id` with `id/` before it, so that no `id` can be that one. It takes the word off
  again where the desktop hands an `id` back.
- **A name is free again** as its window closes, or as the app lets go of the object that stands for it. An app that
  closes a window and opens it again at once needs the second: the old window lives a moment longer.
- **One sentence can be read in two ways:** a name "previously granted to another" window is an error **(S)**. We
  take that as a window that is still open. Should another compositor mean closed ones too, an app of ours that opens
  a window again there would be ended. That is tried under KWin and Mutter before our apps use the protocol there.
- **Its version is 1,** in the testing stage. A change that breaks it comes under a new name **(S)**; we then offer
  both for as long as apps ask for the first. The record is ours, so no place is lost.
- Smithay does not have it **(R)**. It is ours to write, as the others were.

## Limits

Any app can make windows, names and sessions without end. So each has a share, and all together have a limit. The
numbers are proposed.

| What | One app | All together |
| --- | --- | --- |
| A name | 128 bytes | |
| Sessions known | 16 | |
| Places, those of open windows included | 64 | 500 |
| Pictures on the disk | 16, and 50 MB | 200 MB |
| Pictures unpacked, as they are taken and at sign-in | 16, and 128 MB | 256 MB, from the front; the rest have the frame alone |
| One picture | half of its display's pixels each way | |
| Captures | one of each window, at the end | one under way |

- **They hold for what is unpacked.** The picture's size stands at the head of the file and is checked first; the
  unpacking stops at that size.
- **An app that fills its share loses its own oldest.** When all together are full, the app that was used longest ago
  loses all its places. So an app cannot see from its own that others have opened windows. Entries never go this way:
  a window that waits while its place goes is where it was, at the size that its app gives it.
- **Past 200 MB of pictures,** no more are written: the front windows have theirs. No app is told whether it has one.

What the rules do not cover, known and left so:

- **The order after an end that nobody told** is that in which the windows went, the last one in front. As they lay
  is known only of those that were open still.
- **An app on two connections of which one names its windows.** A window of the other is left out while one with a name
  is open or waits, and else it is the app's one window. If the app goes just before an end that nobody told and
  another connection of its is still there, it counts as an app that runs, and what went is not missed.
- **A window that its app calls by another name between its question and its answer** ("What step 4 finds") is waited
  for until it shows, or for its 60 s, whatever the answer was.
- **A clock that is far behind as the session starts.** What is offered then counts as of that day, and is old at the
  next start with the right one. A clock that is set during a session changes nothing.

## When it goes wrong

**The guard** is a tiny file of its own, with two marks and a count in it. It is written and synced before anything
comes back, and again before a picture is unpacked or an app started. If it cannot be written, nothing comes back by
itself. Where the windows were is had before that, as soon as the record is read.

- **The first mark: a restore is under way.** It is set just before the first app may start, and none starts before it
  is on the disk. It goes 60 s after the last entry has settled, when none is waiting or starting any more. If it is
  there at the next start, the restore went wrong, and everything is set aside. One crash is enough. It stays until
  the record on the disk says what was set aside, so a second crash right after the first restores nothing either.
- **A start that ends before any app may start** has not set that mark. It counts as one of the three faults below.
- **The second mark: the compositor runs.** If it is there at the next start, the last one ended by a fault, or the
  machine went down. Three of those within 10 minutes, and everything is set aside, however long after a restore they
  came.
- **"Open the apps you had" sets the first mark too.**
- **An end on purpose takes both out,** as it is told, right after the record. So a person who restarts half a minute
  after signing in finds the apps back. What an earlier failure set aside stays aside, since that is in the record.
  If that end does not come, the marks are put back before anything else is written. An end that nobody told has 1 s
  for both files: a disk that takes longer makes a fault of it.
- **An end that nobody told, in the middle of a restore,** takes the second mark out alone: it may have been stopped
  for what came back. All of it is offered at the next start. If the first mark was not on the disk by then, nothing
  had started, and none is set. A sign-out, a restart and a shutdown are always told.

| What | What happens |
| --- | --- |
| An app is not installed any more | it failed. Its pictures go |
| An app ends by a fault as it comes back | it failed, and its icon says so (T662). Nothing starts it again for its windows |
| An app hangs as it comes back | the others go on after 3 s. Its picture follows the table above, and its icon has Force Quit |
| The desktop's program dies on the way | the compositor starts it again, and tells it again what is to be started |
| The compositor dies, with no restore under way | every app ends with it. It comes back, and so do the apps, as after a restart |
| An app's old program is still ending then | its start waits for that, as any start does. If it is still there after 10 s, its windows failed. We never end it ourselves |
| The compositor dies during a restore, or the machine does | everything is set aside, and the menu bar offers it |
| A picture is missing or cannot be read | the frame alone |
| The record is not understood, or is of a newer version after going back to an older system | nothing comes back. The file is put aside, and the log says so |
| An app asks for its windows' places before the record is read | its answer waits, and so do the windows that it opens by their names, for 5 s at the most. After that they open as new ones. The app keeps its session, so that its other windows are where they were once the record is read |
| The record is read late | it is as good for 5 s, while no window is open and nothing was pressed. After that everything is set aside |
| The record cannot be read at all | nothing comes back. It is left as it is and not written over that time: the disk may answer the next. While that lasts, each start is like the first of a new person: no app opens, nothing is offered, and windows are placed as new. If a restore had gone wrong before, the apps are offered, and not opened, once it can be read |
| The disk is full | the last record that was written stays, and counts for what it says. The next change tries again |

## Other makers' apps

- They are started again if they are installed apps. A program started by hand in a terminal is not, nor is a
  development copy of an app of ours.
- They get a plain start, with no file. What they show is their own affair; browsers bring their own pages back.
- **With the protocol,** each window goes to its place.
- **Without it,** one place is kept for the app: that of the window used last. The app's first window that belongs to
  no other gets the place and never the size, since it may be a splash or a question. The others are placed as new.

## What does not come back

- Menus, dialogs and what the pointer was doing (D501).
- An app with a status icon and no window: whether it starts at sign-in is its own permission (D173).
- Development environments and agents: their own service brings them back **(R)**.
- What runs inside a terminal: that is the Terminal app's to design.

## For the base system

- **The word before a sign-out** (above), and the image's tests of all the ends. Agreed with the base's coordinator
  on 2026-12-24.
- **The line at the login service** is the compositor's to hold. It is its first connection to a bus, on a thread
  of its own. That it is given the line from the user manager, outside the login session, was tried on the test PC on
  2026-12-24. The 5 s are for all lines together.
- **An app that comes back counts as started by the person,** as a proposal. It was open, and they left it open. It
  gets no permission it did not have, and it carries no press.

## Updating an app behind a picture (T112)

The same parts serve it later. The app's entries are set to waiting, it ends, and it starts again under its pictures.
What T112 adds is the app's word that it can be stopped now, and when to do it.

## How it is built

The code of steps 1 and 3 goes to both outside readers, since any app can reach it.

Steps 1 to 4 are built. What the third is to the desktop's program and to an app is in the compositor's
[README](../../../desktop/compositor/README.md), "The windows of the last session come back".

1. **The compositor:** the protocol, the places, the record and its limits (T423).
2. **The framework:** a window's name and the session's id, the change on our fork, `isRestorable`. From here a
   window that is opened again is where it was.
3. **The compositor:** the entries and their states, the guard, the words at the end, and the question that an app
   asks.
4. **The framework:** the question, `restore`, and the launches that wait for it.
5. **The desktop's program:** the starts, the offer, the setting, the box.
6. **The pictures.** Their look comes from a round with the owner before it.
7. **The proof the task asks for:** two apps, several windows, an unfinished draft, a restart, and the same again with
   a display missing.

It stands on several windows in one app (T820), on T662's list of apps for steps 3 and 5, and on T1116 for a fade.

### What step 4 built

The framework asks (`kit/crates/backend-rune/src/restore.rs`), and `launches.rs` hands the app `restore` and holds
what comes meanwhile. An app's side of it is in [app-structure.md](../app-structure.md), "Launches".

- **The question** is `rouge_restore_manager_v1.get_waiting(id, session)`, with the id in `.window-session`. It is
  asked only where the desktop offers the protocol and that file is there: a new session has no windows. Else there
  is no thread, no timer and no wait.
- **The answer may take a moment** right after a sign-in: until the record is read, the session is in front and the
  guard is written. After 5 s it is `done` with no window. The framework waits 3 s, and the desktop's program then starts
  the app in its turn, which asks again.
- **It goes on a connection of its own**, since an app may start with no window. The compositor knows the app by its
  process either way. It is asked as the app starts, and at each launch that comes to the running app, since that
  one is not told of an offer that was taken.
- **`brought`** is said as the app has answered `restore` and each open window has told the desktop its name, or after
  3 s. The windows' connection is made to answer first, so that the compositor has read the names.
- **To ask is to take the turn.** Nobody starts the app from then on, and its windows have 60 s to show.
- **A start with a press** gets `restore` and then its `activate`: the press's token is the first window's, as at any
  start. Without a press `restore` stands for the `activate`. A running app's pressed `activate` brings the window
  that is open forward as `restore` is handed over.
- **No window that comes back asks to come forward.** The compositor keeps the keyboard with the window that had it.
- **Bounds.** The answer is waited for 3 s; 64 names are kept of it, and none longer than 128 bytes. A desktop that
  goes away, or never says `done`, costs the launches 3 s at most.
- **A window that is not to come back** has no name (`isRestorable={false}`). The compositor leaves it out of the
  record as long as the app has a session in use, so an app with only such windows is not started again.
- **Where there is no such protocol,** the app starts as before: on another desktop, and in a sandbox for now ("Open").
- **Files** shows one window: that of the front row that the list names and that it still has.
- **Checks:** `test/restore.py` in the components, `launches.test.mjs` in Files, `restore-launch.test.mjs` in the
  React package.

### What step 5 finds

- **The piece** says `restores = yes` in its file, beside `feed = yes`. One piece can. What it is told and what it says
  back is in the compositor's README.
- **`start` is what is to be started now,** in that order. Each app stays there until the piece says `started` or
  `failed`. A piece that starts anew is told the same, and to start an app twice does no harm.
- **`started` is when the clocks begin:** 3 s until the next app, 60 s until its windows are given up. It is said as the
  unit runs, and `failed` as that ends with no window.
- **The start carries no token of a press.** With one, the app would come forward as the person's own.
- **`open` and `dismiss`** are the offer's two answers. `end` is the box in the question before a restart or a sign-out,
  and is best said before the end is asked for. Said later it counts too, until the session is gone.
- **Until this step is there nobody starts the apps.** What was open waits for 2 minutes after a sign-in and is offered
  from then on, for 7 days, to nobody. An app that the person opens finds its windows' places as before.

### What step 5 built: the starts

The offer, the setting and the box are not built. The desktop's program starts what is listed
(`apps/shell/src/restoreStarts.ts`, `test/apps_again.py`).

- **Each app is started once, with no press.** `started` is said as its unit runs, or as the start
  answers. `failed` is said when it could not be started, or a start of it ended. The program cannot
  know that a window showed: a `failed` after that changes nothing here, since only what still
  waits is given up, so an app that the person quits is neither written as broken nor offered.
- **An app that runs already** (Files, from the sign-in on) is said to be `started` and nothing
  more. It is still listed, so it has not asked: one that is reached on the bus is asked once more,
  which makes it ask and starts no second one; one that only its command line reaches is left.
- **One that has its windows hears nothing.** It may have asked for them by itself between the list
  and the call (opened by the person, or by the session). The call says that nobody pressed
  (`x-rouge-without-press` in its platform data), and an app of ours that was not started for it
  asks the desktop once more instead of being given a launch: `restore`, or nothing, never an
  `activate` that could raise a window or open one. One that the bus started for that very call has
  it as its launch.
- **Nobody is started before the apps' runs are known,** or known not to be had. If the helper that
  reads them does not answer at all, the runs stay unknown and nobody is started: the compositor's 120
  seconds then turn the list into the offer.
- **The person's press at the same moment** is one app: the program takes the launcher's start
  that is not answered yet.
- **What is left.** An app that only its command line reaches, started by the image's own autostart
  or pressed in the very moment in which the program starts it, can be there twice.

**The checks,** besides the proof. Each is seen to fail once:

- The compositor and the desktop's program are killed, one at a time, before and after every write and every change of
  a state.
- A second end in the middle of a restore. Shift, then an app opened, then the offer.
- An app that ends the compositor after 1 s, and one that does it after 61 s.
- An app that makes hundreds of names, windows and sessions; names that hold a path; a picture file with a false size.
- A picture closed before its app starts, while it starts, and as its window comes. A password field that appears
  while a capture is being packed: nothing of it stays on the disk.
- The pictures' folder after each end and each start: full only between a shutdown and the next sign-in, and empty
  after a sign-out, a crash, a shutdown that is called off, a start with Shift and one with the setting off.
- A file opened with an app before its turn, from Files and from the dock.
- A display taken away between a window's size and its first frame.
- The time to the desktop's first picture with no record and with a full one: at most 100 ms apart.

### What step 6 built: all but what is seen

The compositor takes the pictures, keeps them and deletes them (`shots.rs`, `pictures.rs`). Nothing draws one yet, so it
does not go to `main` before the look is settled.

- **Which apps may be pictured** is the desktop's program's to say, one line for each app:
  `{"restore":"pictures","id":"org.example.Mail","on":true}`. Until it has, that app has the frame alone. A
  program that starts says it of every app anew, and what the one before it said counts no more. How it knows is in
  [hidden-from-captures.md](hidden-from-captures.md): from the launcher files and a list of ours, read by the system
  helper (`kit/system`, `apps.pictured`).
- **Which app a window is of** is what its sandbox or its unit says, and never the window itself. One that calls itself
  by another app's id is judged by where its program runs. So an app that is known by its unit alone, as ours are, can
  have pictures too.
- **A picture has the window's own surfaces and its fill.** Where the window has a material, and so shows what is behind
  it, the picture is clear, and the gray frame is seen there.
- **The computer stops** by the login service's word alone. When that comes on top of a sign-out they are taken as well.
- **It waits for them** as for the record, for 1 s at the most. The windows behind go without if that is over.
- **A session that is behind another one** as the computer stops takes none of what is open, since the graphics card is
  not its to draw with. Its windows have the frame alone.

## The owner's answers

2026-12-24, to the four questions in T426: "Yes, with the picture of the window from the start". With it:
"Picture of the window, grayed out + a spinner. Like on mac."

1. **After which ends does everything come back?** After all of them: a restart, an update, a sign-out, a crash and a
   power cut.
2. **How does the person choose?** A setting that is on, a box "Open these apps again" wherever the desktop asks
   before a restart or a sign-out, which remembers the last choice, and Shift held at sign-in to come back to an empty
   desktop once.
3. **Do apps of other makers start again as well?** Yes, though most cannot show what they had open. An app that is
   missing is worse than one that opens afresh.
4. **What is seen while an app comes back?** The picture of each window. The recommendation was nothing in its place
   at first, and the picture later, with T112. The owner chose the picture from the start.

2026-12-27, on the pictures (T1139): "Ok for all but browsers and password managers, and let's only store the pictures on
actual shutdown, and clear them on start."

## Open

With the owner:

- **Whether an app of another maker is told which of its own windows were open** (T426, step 3). Such apps are started
  again (D242). Our protocol to ask is offered to no app in a sandbox for now, and none speaks it today, so nobody
  loses anything by it. What an app gets that is not ours is the owner's ruling, one thing at a time (D184).
- Whether a window that was closed comes back to its place (T423).
