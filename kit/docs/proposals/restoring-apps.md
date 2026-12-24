# After a restart, the apps and their windows come back (T426, T423)

**Status: a design. Nothing of it is built.** The kit coordinator accepted it on 2026-12-23, and the owner on
2026-12-24, with the windows' pictures from the start (their answers are at the end; D242). The section on those
pictures came after that and is accepted by the coordinator too; one question of it is with the owner ("Open", at the
end).

The owner, 2026-12-21: "The compositor should also be able to restore apps and their windows on restart, like
macOS does."

How claims are marked: **(R)** read in our code or our documents; **(S)** read in a public specification;
**(W)** reported on the web, not checked; **(A)** assumed.

## In short

- **Each side remembers its own part.** The desktop knows which apps were open and where each window was.
  The app knows its windows and what was in them (D501). They share one thing: the window's `id`.
- **The desktop's record is kept as things change,** and not at the end. So a power cut leaves the same
  record as a sign-out.
- **The desktop looks as it did, at once.** Each window's last picture is in its place, grayed out and with a
  spinner, until the window itself is there.
- **The app in front comes back first,** the others after it, two at a time. Nothing waits for them, and one
  that fails holds up no other.
- **A restore that brings the desktop down is not repeated by itself.** The next time it is offered.
- **The window's `id` travels by the public protocol for this,** so apps of other makers that use it come
  back in their places too.

## Who remembers what

| What | Who | Until |
| --- | --- | --- |
| Which apps have windows open, their order from front to back, and which had the keyboard | the compositor | the window closes, or the app ends |
| Where a window was: display, desktop, place, size, maximized or not, by the app and the window's `id` | the compositor | it is among the 500 windows used last (T423 asks the owner about a window that the person closed) |
| What each open window looked like | the compositor | the window closes, or its app ends |
| Which windows the app has, and what each shows | the app, in its database | the app's `onClose` retires it |

- **One small file in the person's own folder,** in the state folder, written by the compositor alone: at
  most every 2 s while something changes, aside and then renamed.
- **It holds app ids, window ids and numbers.** Never a title or a path. The pictures are files of their own,
  beside it (below). So an app's window `id`
  must not be a path or a name: the page for authors says so. Files makes a random one for each window
  (T1113).
- The folder is locked until sign-in **(R)**, so the sign-in screen knows nothing of it.
- The app is the one whose unit the window's process runs in, as in
  [app-states.md](app-states.md) (T662), and never the id that the window claims.

### When an app leaves the list

- **The person quits it, or closes its last window:** it leaves.
- **It quits by a fault:** it leaves. It is not started again at the next sign-in, and its icon says what
  happened (T662). Its places stay, so Open brings its windows back.
- **The session ends:** nobody leaves. The desktop says so to the compositor before it asks for the end, and
  the list stands from then on.
- **An end that came with no warning** (a sign-out from elsewhere, a power cut): an app that has gone stays in
  the list for 2 s. If the compositor is ended itself in that time, the app is still there.

## Coming back

1. The person signs in. The windows' pictures are in the desktop's first frame, each in its place. The
   desktop's program starts, and the desktop can be used at once.
2. The program reads the list on its feed and starts the app that was in front. When its window shows, or
   after 10 s, or when it ends, the others follow in their order, two at a time.
3. Each is started as any app is, by its id. The icons say "opening" meanwhile (T662).
4. The app reads its database and renders its windows. The framework gives each `id` to the compositor
   before the window's first commit, and the compositor answers with its place and size. So the first frame
   is drawn at the right size, in the right place, and no window opens blank (D230).
5. Each window takes the place of its picture, there and in the order, never in front of one that the person has used since. No
   window takes the keyboard but the one that had it, and only if nobody has typed or pressed anything yet.
   None asks for attention.

- **An app that the person opens before its turn** has its turn at once. Nobody loses their windows for being
  quick: it starts with its `restore`, and the person's own launch follows right after, as a second one. That
  one acts as on a running app: it comes forward, or opens the file it carries.
  - The press decides who gets the keyboard. The restore never does.
  - When nothing is restored this time (Shift was held, the setting is off, the last restore went wrong), the
    app gets the person's launch alone.
- **How long:** our first start on the image took about 0.8 s **(R)**. With ten apps that is about 5 s in
  all by calculation, the first of them after 1 s. To be measured.
- **When memory is short,** the next app is not started. The rest are offered as below. The sign for it is
  the memory guard's to give, which is not built (D173, D197).

### Shift at sign-in

Held, it leaves the apps closed this once.

- **It is read one time: as the desktop shows its first picture,** before the first app is started. It has to
  be down then. Down as Return is pressed is not enough, since a password can end in a capital.
- Shift pressed after that moment does nothing here, and Caps Lock is not Shift.
- **Only a sign-in reads it.** The lock screen and an unlock do not: they start no app. Nor does a compositor
  that comes back after its own end.
- The keyboard is asked which keys are down at that moment, because a key that went down before the
  compositor opened the keyboard is told to nobody **(A)**.
- A mistake costs nothing: the menu bar offers "Open the apps you had", as after a restore that went wrong.

### The picture of each window

The owner, 2026-12-24: "Picture of the window, grayed out + a spinner. Like on mac."

**What is seen.** The compositor draws the window's last picture in its old place, gray, with the spinner that it
draws for an app that does not answer.

- All pictures are there from the desktop's first frame, also those of apps whose turn has not come. They lie in
  the windows' old order, under the bar and the rest of the desktop's own chrome.
- **With no picture, the frame alone:** the window's shape in its place, gray, with the spinner. That is what a
  window has that is never pictured, or whose picture is missing or cannot be read.
- **It takes no press but Close,** and no key. No list of windows has it, and a screen reader hears from the
  icon that the app is opening.
- **Close takes the app off the list,** with all its pictures. An app that has been started by then goes on; only
  the picture goes, and the icon has Force Quit.
- **It gives way to the window's own first picture,** with the fade that the windows' animation settles (T1116).
  If the window comes at another size, its own size wins.
- How gray it is belongs to a design round.

**An app that does not come back in time:**

| What happens | What the picture turns into |
| --- | --- |
| 10 s after its start, no window | the frame alone, with the app's icon and "Photos is taking long to open" in place of the spinner. Close still works. It stays until one of the lines below |
| its window shows after all | the window, as ever |
| the app ends, or cannot be started | it goes, and the icon says why (T662) |
| the app has shown other windows of its own, and not this one | it goes 2 s after the last of them |

Nothing goes away without a word, and no old picture stands there as if it were about to come alive.

**The display is another one now:** the picture goes where the window will go, by the rules below ("A display that
is gone"). It is scaled to the window's size there, and never cut.

**When it is taken:**

- **At an end on purpose, always:** one of every open window, as the desktop announces the end and before an app
  is told of it. The end waits 1 s for them at most; a window that was not done by then keeps its older picture.
- **For a crash or a power cut:** while the desktop is in use, a window that changed is pictured again once it has
  rested for 5 s, at most every 5 minutes. A window that never rests, such as a film, is
  pictured every 5 minutes as it is. **So the picture is about 5 minutes old at most.** One that has none yet gets
  its first as soon as it rests.
- A window that did not change is not pictured again, and an idle machine does nothing.
- Never on the thread that draws the desktop: the copy is made with a frame, and packed and written elsewhere at
  the lowest priority.

**What it costs to keep one fresh.** Measured on a hosted arm64 runner, with 14 of our own designs drawn at a
sharp display's size (zstd, level 1; gh-51472651873). They are designs of the desktop and not real windows, most
of them 2976 by 1956 pixels, the size of a large one:

| Kept at | In memory | On the disk | To pack | To unpack |
| --- | --- | --- | --- | --- |
| full size | 23 MB | 0.3 to 0.6 MB | 7 to 11 ms | 5 to 7 ms |
| half | 6 MB | 0.1 to 0.3 MB | 2 to 4 ms | 1 to 2 ms |

- One with a busy background took more, 1.6 MB whole and 0.6 at half, and two that are nearly empty almost nothing.
- **Half it is.** It lies under gray, and twenty windows then take 120 MB for the moments after sign-in and
  not 460. If the change from soft to sharp can be seen in the round, the windows in front are kept whole.
- **A window that changes all day** is pictured 96 times in 8 hours: about 30 MB written and half a second of
  one processor, by calculation. Three of them, 90 MB.
- **Photographs hardly pack.** A window full of them can take 4 MB at half size, by estimate. All pictures
  together get 200 MB at most, and past that the windows used longest ago have the frame alone.
- Not measured: the copy out of the graphics card, and what it takes from a frame. It is measured before
  anything else of this step, and the 5 minutes follow from it.

**Where it is, and for how long:**

- In a folder of its own beside the record, in the person's own folder. That is locked until sign-in **(R)**, so
  the sign-in screen can show none. Only the person can read it.
- **One file for each window,** replaced by the next and never collected. The record names no picture: a file is
  found by the window's app and `id`.
- **It is deleted** when the window is back, when the window closes, when the app leaves the list, and when the
  setting is turned off. With the setting off none is taken. After an end without "Open these apps again" ticked
  there are none.
- When nothing came back by itself (Shift, or the last restore went wrong), they stay for as long as the menu bar
  offers "Open the apps you had".
- What is found there and belongs to no window of the record is deleted at sign-in.
- Its size is checked before it is unpacked, as with any data from the disk.

**What is never pictured:**

- The lock screen, and anything of the desktop's own. Only apps' windows are.
- Menus, dialogs, a chooser, Quick Look: what does not come back has no picture (below).
- **A window that its app has left out of the return.** Once an app has given one of its windows a name, a window
  without one is not coming back, and has neither picture nor frame. This holds for any app that speaks the
  protocol of the next section. A browser that does would leave its private windows unnamed **(A)**.
- Of an app that names nothing, one window at most is pictured: the one whose place is kept. Whether the
  compositor can tell there that a window is a private one is being measured (T1139). If it can, that window is
  passed over, and the place and the picture are those of the last ordinary one.
- **A window that asks not to be captured.** There is one word for it, which a screen recording and a screenshot
  heed too: a prop of `<Window>`, told to the compositor by our window protocol. Neither exists yet, and it is
  built once, with whichever of the two comes first (T1139 designs it).
- **A window with a password field in it.** The framework says the same word for the window by itself, for as long
  as such a field is in it. A picture taken before is deleted then.
- **An app of another maker cannot say it.** There is no agreed Wayland protocol for it, only a proposal that is
  not merged. The marks that KDE, niri and Hyprland have are set by the person or in a settings file, not by the
  app **(W)**. The owner's answer makes no exception for them, so their windows are pictured, a browser's private window and a
  password manager's too.
  - An app in a sandbox cannot read the pictures. A program outside one can, as it can the rest of the person's
    folder.
  - What is new is that such a window leaves a trace on the disk until it is closed or back, and is seen again, in
    gray, after a restart.
  - The other way is the frame alone for every app that cannot say the word. The owner is asked ("Open", at the
    end).

### What an app of ours writes

Nothing new for its windows: it renders those in its database, each with its `id`, as
[several-windows.md](several-windows.md) has it.

Some apps need to be told which ones. Files is started at every sign-in with no window, and must not show
yesterday's by itself. Its database also keeps folders whose windows were left behind by an earlier start
(T1113). So a launch gains a kind, with the windows to bring back:

```ts
type Launch =
  | …
  | { readonly kind: "restore"; readonly windows: readonly string[] };
```

- **`windows` holds the ids of the app's windows that were open,** as the desktop's record has them: the
  `id` of each `<Window>`, handed back as it came. All of them come in this one launch, so the app draws them in
  one commit. ([app-lifetime.md](app-lifetime.md) reserved a launch for each window.)
- **The app brings back those and no other.** An id that it no longer knows is passed over.
- **The list can be empty:** none of the windows that were open had an `id`. It then means "open none of the
  old ones", and never "all that you have".
- **It comes once, as the app's first launch,** when the desktop starts it to come back. A running app never
  gets it. When the person opened the app before its turn, their launch is the second (above, "Coming back").
- An app that ends with its last window, and whose database holds the open ones alone, has nothing to write: it
  shows them for `restore` as for `activate`. Nor has an app with one window, which needs no `id`.

**A window without an `id` is not in the list,** since the desktop has no name for it.

- Its place is kept for the app, one place for all its windows without an `id`: the one used last. The next
  window of the app without an `id` opens there. So an app with one window is back in its place. A dialog
  of a window is placed by that window, as today.
- It never takes the place of a window that has an `id`, nor gives its own to one.
- **A window that is not to come back says `isRestorable={false}`:** a chooser, Quick Look, a transfer. The desktop
  is given no name for it, so it opens as a new one each time. One of these open at the end brings no other window
  back: Files, with only a transfer open, gets an empty list and opens no folder. (Leaving its `id` out, as this
  page first had it, would have given it the place of the windows without one.)
- The windows that are to come back need theirs. Files gives its folder windows none yet.

What an app shows for it has its limits:

- **An app that shows no window for it gains nothing by it.** It ends, unless it may stay without a window
  as any app may: it shows a status icon (D173), or it declares that it runs without one, under the same
  rule and named in the same place as every app that does (D225; spec 32, section 3.1). Coming back is no
  way to run unseen from sign-in.
- Such an app also leaves the list. The next sign-in does not start it.
- **The size:** where the compositor has a place for the window, its size wins. Else the app's
  `initialSize` (T565), as today.

## The window's id, from the app to the compositor (T423)

The public protocol `xdg-session-management` is made for this **(S)**:

- A client gets a session with an id, a text that it keeps, and names each of its windows in it.
- It names a window before the window's first commit. The compositor says that it knows it, and sends the
  first size with the place already settled.
- The compositor decides what it remembers and for how long.
- It has three reasons to come back: a plain start, after a crash, and with the whole session.

**Proposed: we use it as it is,** in the compositor and in the framework, and add nothing of our own.

- KWin 6.7 and Mutter 51 are listed with it. GTK has it from 4.24 and Qt from 6.10, neither switched on for
  every app; Chromium has it behind a flag; Firefox not yet **(W)**. Our apps get it on those desktops too.
- **The session's id** is made by the compositor. The framework keeps it in a file of its own in the app's
  `data` folder (D513), `.window-session`. An app without that folder is placed as new.
- **A window's name** is its `id` with `id/` before it, and `window` for those without an `id`: so no `id` can be
  that one. The two differ in the framework alone, which takes the word off again where the desktop hands an `id`
  back.
- **On our desktop alone at first:** the framework asks no other for a session until it was tried there.
- **Trust:** a session belongs to the app that made it. Another app that shows its id gets a new one. As
  everywhere, a program outside a sandbox can pose as any app (D183): it could then learn where a window
  was, and nothing else.
- **Its version:** 1, for all three of its interfaces, and it is in its testing stage (staging) **(S)**. In
  that stage it can gain things under a higher version. A change that breaks it has to come under a new
  name, so what we speak stays as it is.
- **If that happens:** our copy of its description is pinned, as every input is. The compositor then offers
  both names for as long as an app asks for the first, and the framework moves to the new one. The file of
  places is ours and no part of the protocol, so no place is lost.
- Smithay does not have the protocol **(R**, spec 02**)**. It is ours to write, as the others were.
- The renderer makes its first commit as it makes the window **(R)**. So the name has to go in before it:
  one hook, on our fork (`first-commit-hold.patch`, [the notes](../../patches/rune/README.md)). It costs 0 to
  1 ms to the first frame.
- **A name is free again** as its window closes, or as the app lets go of the object that stands for it. An app
  that closes a window and opens it again at once needs the second: the old window lives a moment longer.

## A display that is gone

- The place is kept with its display's own identity (maker, model, serial number) and the room it had.
- **The display is there:** the window goes back to its place, fitted if the room is smaller, by the rule that
  a change of scale follows today (T361).
- **It is not:** the window opens on a display that is there, within reach. The kept place stays as it was
  until the person moves the window. When the display returns, the window goes back.
- The compositor drives one display today **(R)**. The identity is kept from the first day, and the move
  back comes with several displays (T121, T122).

## When it goes wrong

| What | What happens |
| --- | --- |
| An app is not installed any more | it is left out with its pictures, and leaves the list |
| An app ends by a fault as it comes back | its icon says so (T662). Nothing starts it again |
| An app hangs as it comes back | after 10 s the others go on. It is "taking long to open", with Force Quit |
| The desktop's program dies on the way | the compositor starts it again, and it goes on with what is left |
| The compositor dies | every app ends with it. It comes back, and so do the apps, as after a restart |
| It dies again within 60 s of that, or the machine does | nothing is started by itself. The menu bar offers "Open the apps you had" |
| A picture is missing or cannot be read | the frame alone, in the same place |
| The file is not understood, or is of a newer version after going back to an older system | nothing is restored. The file is put aside, and the log says so |
| The file cannot be read at all | nothing is restored. It is left as it is and not written over that time: the disk may answer the next |

For the last but one: a mark is written to the file before the first app is started, and taken out 60 s
later. If it is there when the file is read, the last restore did not go well.

**An end on purpose takes the mark out too.** That is one the desktop announced (a sign-out, a restart, an
update, switching off), and any other in which the compositor is asked to stop rather than dying. So a
person who restarts half a minute after signing in finds the apps back. The mark stays only when nothing
could take it out: the compositor crashed or was ended for not answering, or the power went.

## Other makers' apps

- They are started again if they are installed apps. A program started by hand in a terminal is not, nor is
  a development copy of an app of ours.
- They get a plain start: no file is opened again for them, and what they show is their own affair.
  Browsers bring their own pages back.
- With the protocol, each window goes to its place. Without it, the app's first window takes the place kept for
  its windows without a name (above), with its picture until then, and the
  others are placed as new.

## What does not come back

- Menus, dialogs and what the pointer was doing (D501).
- An app with a status icon and no window: whether it starts at sign-in is its own permission (D173).
- Development environments and agents: their own service brings them back **(R)**.
- What runs inside a terminal: that is the Terminal app's to design.

## For the base system

- The relaunch needs nothing new of the base: the user manager starts an app as at any other time.
- **An app that comes back counts as started by the person.** It was open, and they left it open. It gets no
  permission it did not have, and it carries no press, so it cannot take the keyboard. This is the base's
  open question; the answer here is a proposal.
- An app that starts at sign-in by its own permission and was open too starts once: it is one process, and
  that start carries `restore`.

## Updating an app behind a picture (T112)

The same parts serve it later: the app ends, starts with `restore` and its open windows, and each finds its
place by its `id`, under its picture until then. What T112 adds is the app's word that it can be stopped now,
and when to do it.

## How it is built

Both outside readers read this page before the first step is built.

1. **The compositor:** the protocol, the places and the file (T423). Any app can reach it, so both outside
   readers read the code too.
2. **The framework:** a window's `id` goes to the compositor, the session's id is kept, the size's rule. From
   here a window that is opened again is where it was.
3. **The compositor:** the list of open apps on the feed, how it stands at the end, the mark.
4. **The pictures:** taking and keeping them, the word against it, and drawing them until the window is there. The
   look comes from a round with the owner before it.
5. **The desktop's program:** starting the apps in order, `restore`, the offer, the setting.
6. **The proof the task asks for:** two apps, several windows, an unfinished draft, a restart, and the same
   again with a display missing.

It stands on several windows in one app (T820), for steps 3 and 5 on T662's list of apps, and for the way a
window takes over from its picture on T1116.

## The owner's answers

2026-12-24, to the four questions in T426: "Yes, with the picture of the window from the start". With it:
"Picture of the window, grayed out + a spinner. Like on mac."

1. **After which ends does everything come back?** After all of them: a restart, an update, a sign-out, a
   crash and a power cut.
2. **How does the person choose?** A setting that is on, a box "Open these apps again" wherever the desktop
   asks before a restart or a sign-out, which remembers the last choice, and Shift held at sign-in to come back
   to an empty desktop once ("Shift at sign-in", above).
3. **Do apps of other makers start again as well?** Yes, though most cannot show what they had open. An app
   that is missing is worse than one that opens afresh.
4. **What is seen while an app comes back?** The picture of each window ("The picture of each window", above).
   The recommendation was nothing in its place at first, and the picture later, with T112. The owner chose the
   picture from the start.

## Open

With the owner:

- **Is a window pictured whose app cannot say that it must not be?** That is every app of another maker, and so a
  browser's private window. As the page has it: yes. The other way: the frame alone, gray and with the spinner,
  for all such apps. The pictures are not built before the answer.
- Whether a window that was closed comes back to its place (T423).
