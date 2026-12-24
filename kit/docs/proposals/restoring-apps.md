# After a restart, the apps and their windows come back (T426, T423)

**Status: a design, accepted by the kit coordinator on 2026-12-23. Nothing of it is built,** and the owner
answers the questions at the end before anything is. The owner, 2026-12-21: "The compositor should also be able to restore apps and
their windows on restart, like macOS does."

How claims are marked: **(R)** read in our code or our documents; **(S)** read in a public specification;
**(W)** reported on the web, not checked; **(A)** assumed.

## In short

- **Each side remembers its own part.** The desktop knows which apps were open and where each window was.
  The app knows its windows and what was in them (D501). They share one thing: the window's `id`.
- **The desktop's record is kept as things change,** and not at the end. So a power cut leaves the same
  record as a sign-out.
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
| Which windows the app has, and what each shows | the app, in its database | the app's `onClose` retires it |

- **One small file in the person's own folder,** in the state folder, written by the compositor alone: at
  most every 2 s while something changes, aside and then renamed.
- **It holds app ids, window ids and numbers.** Never a title, a path or a picture. So an app's window `id`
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

1. The person signs in. The desktop's program starts, and the desktop can be used at once.
2. The program reads the list on its feed and starts the app that was in front. When its window shows, or
   after 10 s, or when it ends, the others follow in their order, two at a time.
3. Each is started as any app is, by its id. The icons say "opening" meanwhile (T662).
4. The app reads its database and renders its windows. The framework gives each `id` to the compositor
   before the window's first commit, and the compositor answers with its place and size. So the first frame
   is drawn at the right size, in the right place, and no window opens blank (D230).
5. Each window takes its old place in the order, never in front of one that the person has used since. No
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
- **A window that is not to come back is given no `id`:** a chooser, Quick Look, a transfer. One of these open
  at the end brings no other window back: Files, with only a transfer open, gets an empty list and opens no
  folder.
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
  `data` folder (D513). An app without that folder, as in development, is placed as new.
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
  one hook, on our fork.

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
| An app is not installed any more | it is left out, and leaves the list |
| An app ends by a fault as it comes back | its icon says so (T662). Nothing starts it again |
| An app hangs as it comes back | after 10 s the others go on. It is "taking long to open", with Force Quit |
| The desktop's program dies on the way | the compositor starts it again, and it goes on with what is left |
| The compositor dies | every app ends with it. It comes back, and so do the apps, as after a restart |
| It dies again within 60 s of that, or the machine does | nothing is started by itself. The menu bar offers "Open the apps you had" |
| The file cannot be read, or is of a newer version after going back to an older system | nothing is restored. The file is put aside, and the log says so |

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
  its windows without a name (above), and the others are placed as new.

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
place by its `id`. What T112 adds is the picture, the app's word that it can be stopped now, and when to do it.

## How it is built

1. **The compositor:** the protocol, the places and the file (T423). Any app can reach it, so both outside
   readers read it first.
2. **The framework:** a window's `id` goes to the compositor, the session's id is kept, the size's rule. From
   here a window that is opened again is where it was.
3. **The compositor:** the list of open apps on the feed, how it stands at the end, the mark.
4. **The desktop's program:** starting the apps in order, `restore`, the offer, the setting.
5. **The proof the task asks for:** two apps, several windows, an unfinished draft, a restart, and the same
   again with a display missing.

It stands on several windows in one app (T820) and, for steps 3 and 4, on T662's list of apps.

## For the owner

1. **After which ends does everything come back?** Recommended: after all of them, a restart, an update, a
   sign-out, a crash and a power cut. The other: not after a sign-out, which then means "I am done".
2. **How does the person choose?** Recommended: a setting that is on, a box "Open these apps again" wherever
   the desktop asks before a restart or a sign-out, which remembers the last choice, and Shift held at
   sign-in to come back to an empty desktop once ("Shift at sign-in", above).
3. **Do apps of other makers start again as well,** though most cannot show what they had open?
   Recommended: yes. An app that is missing is worse than one that opens afresh.
4. **What is seen while an app comes back?** Recommended at first: nothing in its place until its window is
   ready, and its icon says that it is opening. The other: a picture of the window as it was, under a
   loader, as the Mac does, which the owner named for the busy state ([threads.md](../threads.md)). That
   keeps pictures of the person's windows on the disk, in their locked folder. It fits better with T112, which needs the same pictures.

Whether a window that was closed comes back to its place is already in the owner's inbox (T423).
