# An app that is opening, does not answer, or quit by a fault (T662)

**Status: a design, accepted by the kit coordinator on 2026-12-23. Its first three steps are built, the hook of
the fourth, and in the dock what is said of an app that runs** ("How it is built", below). Three questions at the end are the owner's. The owner, that day: "You're right that we need a mechanism to show an app that hangs in the dock."

How claims are marked: **(R)** read in our code or the renderer's; **(S)** read in a public
specification or manual; **(A)** assumed, not tried.

## In short

- Four things can be said of an app beyond running or not: it is **opening**, it is **taking long to
  open**, it is **not answering**, it **quit unexpectedly**.
- "Not answering" needs proof: the app was asked, and its code did not turn once in 3 seconds. An app
  that is only slow to open is "taking long to open", which is also true of a healthy one.
- One change makes the compositor's question reach the code of our apps: the framework answers the
  ping when the app's code has turned, and no longer from the drawing thread.
- What is said comes from the compositor, the launch and the user manager. None of it is an app's word
  about another app.
- **Force Quit is there for every app, in every state.** So a mark that is missing or wrong never keeps
  the person from ending an app, and the desktop never ends one by itself for being slow.

## The states

| State | It holds | Who knows | What is said | The menu offers |
| --- | --- | --- | --- | --- |
| Opening | from the launch until the app's window shows | the compositor, from the launch's token | "Photos is opening" | Force Quit |
| Taking long to open | after 10 s, while a window was made and has not shown, or the unit is still starting | the compositor; the user manager | "Photos is taking long to open" | Force Quit |
| Not answering | from 3 s without an answer until the next answer | the compositor's ping | "Photos is not answering" | Force Quit |
| Quit unexpectedly | from a fault until the app is started again, or the mark is dismissed | the user manager | "Photos quit unexpectedly" | Open, Dismiss |
| Could not open | from the end of a start that never showed a window, until the app is started again, or the mark is dismissed | the user manager; the compositor | "Photos could not open" | Open, Dismiss |

- **Where it is said in the dock:** by the icon's look, and in words in the first line of its menu. The name over an
  icon stays the app's name while it is opening (the owner on T780, 2026-12-26: "I don't love that the tooltip
  changes on an app while opening, it visible as soon as the user clicks and looks glitchy. Keep it as the app
  name."). The dock's round takes that for the other states too, which the owner has yet to see.
- These are the states of T780's prototype, under the names it already uses. Its `late` moves from 3 to
  10 s (below, "Times").
- An app that has a window is never "opening": a second window that takes long changes nothing on its
  icon.
- An icon that shows any of the five stays in the dock until the state ends, kept there or not.

## Who tells, and how it reaches the desktop

### 1. The launch names the app

The launch asks the compositor for a token at the person's press. The token may name the app that is
being started, and the protocol has this for "a visual hint about what application is being started"
**(S)**. We do not fill it in today **(R)**.

- `startApp`, `openFileWith` and `openSettings` give the app's id with the token (step 3). That covers the dock,
  the launcher, and a launch that reaches a running app with no window.
- A launch from an ordinary window (Files opening a photo) names the app too, `openFile` included: the press is
  taken at the call, and the token asked for once the file is read.
- **Not yet:** `openFile` from a surface of the shell names no app.
- The compositor then has an **open launch** of that app. It ends when a window of the app shows, or one
  that took the token.
- A second press gives it its time anew. If the app's programs came and all went, it ends 1 s later, unless one
  comes again. Some programs look at the display once, with a short connection or a helper of its own, before they
  really start; ended at once, their icon would stop just as they do.
- A launch with no press has no token, so nothing is shown as opening. The app's dot still appears.

### 2. The ping reaches the app's code

The compositor already asks a client whether it answers, when the person acts on its window, and marks
it after 3 s **(R)**. Our apps answered from the drawing thread, which is free while the app's code is
stuck. So the mark never came, and only the window's own busy layer showed it.

**The change, built** ([threads.md](../threads.md), "The compositor's ping")**:** the framework keeps the ping
and answers it once the app's code has taken an event sent after it.

- **Any turn of the code counts.** An app that works through a long queue answers.
- **Until its first window has shown, the framework answers for the app.** Loading is not hanging. An
  app started without a window is answered for until its code has loaded.
- **An app whose code has ended is no longer answered for.** Its window is busy for good today.
- Nothing new is sent and no rule of the protocol changes. Under another compositor our apps are then
  judged as others are.
- The renderer hands the ping over through a hook, one commit on our fork.

**The compositor asks at three more moments**, all of them the person's: a launch of an app that runs,
a press on its icon or its menu, and once a second while a list of apps to force quit is open. The last
two are the desktop's to say, on its feed. The compositor has no timer of its own, so an idle machine is not
woken. An app that hangs unseen is found when someone wants something of it.

**Two layers, one shown.** Our window darkens itself at 1 s; the compositor would add its own at 3 s.
The window says in our private protocol (`rouge_window_shape_v1`), with the frame that has the layer,
that it shows it (`set_own_mark`). The compositor then leaves out its own layer, still sends the close its
button asks for, and does the rest: the window moves from anywhere, and takes no input. If the drawing thread hangs too, nothing was said and the compositor draws.

**What follows for free:** a dialog of an app that hangs no longer holds the window under it. The
compositor already lets go when a client is marked **(R)**, so the same planned for Files' dialogs in
the framework (T935) is not needed.

### 3. The user manager says how an app ended

Every app runs in a unit named after it. The manager says when a unit starts, that it is still starting,
and how it ended **(S)**.

- **For a Flatpak "started" is more than the unit being up** (T2649). Its unit runs `flatpak run`, which may wait
  for the person's answer about what the app may do. The start is `starting` until the sandbox's scope is there,
  and is in neither `apps.running` nor `apps.copies` before
  ([how it is told](../../../desktop/system/README.md#units)). The dock and the menus go by the compositor, and
  show the launch as before.
- **It says so before it removes the unit,** also for the ones we make for a start, which go the moment they
  fail. A crash and a status are told apart. Tried on the image.
- **Only to who listens at that moment,** on a connection that stays open. So the desktop's one program
  listens from its start, and an app that fails while that program is away gets no mark.

| It ended by | Said |
| --- | --- |
| a signal other than a normal stop, a crash, the memory killer, after it had a window | quit unexpectedly |
| any of these, or a status that is not 0, with no window shown in a start that a launch asked for | could not open, and a dialog says so ([below](#an-app-that-does-not-open-is-said-in-a-dialog-t2794)) |
| a status after it had a window | nothing: many programs end with one that is not 0 when all is well |
| SIGTERM, a stop that was asked for, the session's end | nothing |

- **"Could not open" needs a launch:** a program that the session starts by itself may do its work and go, with no
  window and no word.
- **Nothing is said while another copy of the app runs:** a second start that hands over to the open app ends with
  status 0 and no window.
- Some apps from Flathub go at once and say nothing of why (tried on the image: six of them). Without this the
  person would press again and again.

A kept app with no window that crashes is started again by its unit, and nothing is said: the person had
nothing of it on the screen.

**An app that closed is not said to have failed** (T2883). Once its last window went because the app took it
away, or because it was asked to close (the dock's Quit, Command-Q, the close button of a frame of ours) and
went within 5 s, nothing that its program does afterwards is told: no mark, no notice, however late the end
comes. The compositor says which apps those are (`closed` in the lines below), until a window of theirs shows
again. A window that goes with its program's connection, unasked, is a crash's way, and is told. And a start
that had a window is never "could not open", whatever was pressed since. **What this costs:** an app that goes
on in the background after its last window closed, and crashes there hours later, is not heard of.

### 4. One place joins them

The desktop's one program (D236) joins the two sources, by app id, in one hook that the dock, the menu
bar and the Force Quit list all read. The rule for apps with no window (D173, spec 32 section 3.1) needs
the same table later.

- **From the compositor,** on the shell's feed, for a piece whose file says `apps = yes`: each app with its
  windows, whether it answers, and since when a launch is open. The id is the one of the unit the client
  runs in, as "Keeping the screen on" does it, and never the one the window claims. What is in no app's unit
  is in a list of its own. The lines are in the
  [compositor's README](../../../desktop/compositor/README.md) ("How each app is").
- **The hook** is `useAppStates` of `@rouge-kit/shell-app-states`
  ([shell-surfaces.md](../shell-surfaces.md#how-each-app-is)).
- **A launch that starts nothing** is not the compositor's to know: it does not see units. The hook leaves out an
  open launch whose app has no unit 2 s after it began.
- **Both the list and the word that ends a process are for the shell's own pieces only.** No app is offered
  them.
- **From the user manager,** as a value of `@rouge-kit/system`, `apps.runs`
  ([README](../../packages/system/README.md#appsruns-and-forcequit)): each start of an app that is not over, and
  each that ended by itself, by a fault or with a status. The hook says what it means, since only it knows both
  whether a launch asked for the start and whether a window came.

## An app that does not open is said in a dialog (T2794)

A dock mark alone leaves a person wondering whether to wait or press again. So where the person opened an app
and it ended with a fault (a signal, or a status that is not 0) before it showed any window, a dialog in the
middle of the screen says it, with the app's installed name and two buttons, **Close** and **Try Again**.
Try Again opens the app alone: how a start ended says nothing of what it was given to open. The owner chose this
over a notice (2026-12-30); "Details" is left out of the first version.

| It is said | It is not |
| --- | --- |
| a fault or a status that is not 0, with no window of this start ever shown, and a launch asked for it | a status of 0, and then the app has no mark either |
| also where it worked for minutes first, up to 10 minutes from its start; a question of the system that held the start does not count | after 10 minutes: what ran was working out of sight |
| | a start that hands over to a copy that ran before it |
| | an end that somebody asked for (Quit, Force Quit, a sign-out, a restart), which the service manager never tells |
| | an app that had a window: a fault is "quit unexpectedly", unless it had closed (T2883) |
| | a start that no press asked for; a fault is still a notice |
| | a question of its first start that the person closed, or that could not be asked (the mark says that) |

- **One end, one telling.** The notices get the ends from the same place that decides the dialog
  (`joinAppStates.ts`), so no notice says an end that the dialog has. A fault that nobody asked for is given to
  them a second late, so that a launch told after its end is still the dialog's.
- **One at a time, one for an app, the newest.** It is put as the system's other questions are
  (`startFailFlow.ts`): it takes no keyboard by itself (Control-Command-N goes to it), it is not drawn behind
  the lock, a press counts only half a second after it is in sight, and it waits for the question of an app's
  permissions, of a disk and of a link. Answering it takes the dock's mark away.
- **One telling from the launcher too.** The launcher's "could not be opened" is for an app that was never
  started. One that had started and closed before it was loaded is answered "failed" as well: the launcher
  then leaves it to the dialog. A program that could not begin (the service manager's statuses 200 to 243)
  has no dialog and no notice.
- **Not covered.** A start that only has a scope (one that Flatpak's portal started) has no status, so nothing
  is said of it. A window is told under the app of its unit; an app installed outside `/usr` and outside a
  sandbox has windows that the compositor names by no app, which count where it says the unit they run in.

## Times

| Time | What | Why |
| --- | --- | --- |
| at once | opening | an opening quicker than 0.3 s draws nothing: the dock's to settle (T780) |
| 1 s | the window's own busy layer; the journal's line about a held window | as today |
| 3 s | not answering | D202's recommendation; the owner has named no number |
| 10 s | taking long to open | the framework's own waits for an app to load and for its unit are 10 s **(R)**. Our first start on the image took about 0.8 s, so this leaves a slow machine room |
| 2 s | from Force Quit to the kill | below |

An app that does not take up the question before a quit (T858) is this state too, at the same 3 s.

## Why a healthy app is not called hung

- Before its first window it is only ever "opening" or "taking long to open", and both are true.
- After that, one turn of its code in 3 s is enough.
- A mark goes with the next answer, and nothing was done to the app meanwhile.
- **When the machine is what is slow:** if the compositor's own timer fires more than 0.5 s late, it
  gives the app the 3 s once more instead of marking, and no third time.
- **One that has just started** is not asked while it has no window: for 10 s from its first connection, and for
  10 s from when it made a window that waits to be shown, or as long as the launch goes on that it waits for. Without
  this, an app that opens slowly with nobody having asked for it would be called stuck before it was there.
- **When the desktop paused the app** (out of memory, D197), it is not judged. The memory guard has to
  tell the compositor before it pauses. It is not built, so this is for its design.
- Sleep does not count: the timers stand still **(A)**.

An app of ours that computes for 3 s in its own thread is marked, and that is right: the person has a
window that takes no press. A program that its developer has stopped in a debugger is marked like any
other, and nothing is ended for it.

## An app that lies, or says nothing

| What it does | What comes of it |
| --- | --- |
| It never answers, though it works | its own windows are marked; nobody else's |
| It answers, though what the person sees is stuck (a browser's page, some programs with several threads) | no mark. Force Quit is there all the same |
| It names another app in a launch | from a sandbox, the name is not taken. From outside one, that app is "opening" for 10 s at most, only if it runs and has no window. Nothing is ended for it |
| It puts itself in a unit named after another app | it is shown as that app and ended with it. Only a program outside a sandbox can (D183), and that one can do as much without us |
| Its window claims another app's id | nothing: the id comes from the unit |

## Particular cases

- **A start that ends before a window.** "Could not open" at once, whatever it ended with. If another copy of
  the app runs, "opening" just goes: a second start that hands over to the open app ends so.
- **A start that the question of an app's first start kept closed** (T2422). `flatpak run` says why by its
  status ([flatpak-ceiling.md](../../../os/docs/flatpak-ceiling.md)), told in the same place and with the same menu:
  - 194, no question came on the screen: "Photos could not ask what it may do";
  - 195, the app was removed, updated or installed anew meanwhile: "Photos changed while you were asked about it";
  - 193, the person closed the question: nothing.
  - Where the desktop's program ends while the question stands, the start goes on waiting and the question is
    drawn again.
- **A launch that starts nothing.** The caller is told already (`startFailed`). If no unit has appeared
  2 s after the token, the open launch is dropped. A piece of the desktop that starts an app for a press gives
  the answer to `noteStart` (`@rouge-kit/shell-launcher/starts`): one that says the app was not started is
  "could not open" too, until the app runs, is started again, or the mark is dismissed. With no answer in time
  nothing is said, since it may still open.
- **Two windows, one process.** One state: both windows are marked, since they share the code. The icon
  shows it once.
- **An app with several processes.** It is marked if one of them that has a window does not answer. Only that
  one's windows are darkened. What else runs in its unit says nothing of it: a program stopped in a terminal is
  not the terminal.
- **A kept app with no window** (Files), its code stuck. The launch asks it and it does not answer: "not
  answering" after 3 s. Today nothing is shown.
- **Files does not answer another app's file dialog** (T935). The portal's service finds that out by
  asking Files itself. Whether the desktop then shows a notice is the question already put to the owner.
- **An app that takes a launch and opens no window.** It has made none and it answers, so after 10 s the
  mark goes and nothing is said.
- **An app that cannot be killed** (it waits for a disk that is gone). It stays "not answering", and its
  menu says that it cannot be ended yet.

### An app of another maker

The same five states, from the same sources:

- **Opening** works for any app we start, whether or not it uses the token: its window ends it.
- **Taking long to open** needs a window that was made and not shown. Few make one early, so most go from
  "opening" to nothing after 10 s, and keep the dot.
- **Not answering** is what its toolkit answers. X11 apps wait for Xwayland, which is not in the
  compositor yet.
- **Quit unexpectedly** needs a unit that saw the app end. For a Flatpak that is the unit of ours that ran it,
  and never the scope Flatpak makes, which says that all went well after a crash and after a kill. A crash
  inside comes out as a status, 128 and the signal's number: 139 for a bad memory access. It
  counts as that signal. Tried on the image.
  One started from elsewhere has only the scope, and nothing is said of how it ended.

## Force Quit

| Where it is pressed | What it ends |
| --- | --- |
| the icon's menu, the bar, the list | every unit of the app |
| a window that does not answer | the unit that window's process is in |
| a window whose process is in no app's unit, or in the unit of another app than the window says (a copy started in a terminal) | that process alone, never the terminal. The compositor does it (below) |

How a unit is ended:

1. The desktop asks the user manager to stop it, by the id of that one start: another start of the same app is
   never ended for it. An app of ours whose code still turns has its `onClosing`; one whose code is stuck ends
   0.2 s later **(R)**.
2. After 2 s, whatever is left in the unit is killed. The unit's own limit is 5 s, and the manager's
   default for others 90 s, which is long for someone who has just pressed Force Quit.
3. Nothing starts it again: the manager does not restart what it was asked to stop **(S)**. Killing
   without asking first would bring a kept app back a second later.
4. Files is the exception. It is part of the desktop, and every other app's Open and Save needs it, so it
   is started again at once, with no window.

- **A single process is ended through a handle on it** (a pidfd), taken when it connected, and never by its
  number. By the time the person presses, the number can be another process's. The compositor reads such a
  handle today to name the app **(R)**, and would keep it.
- **The kill after 2 s is for a Force Quit only.** Signing out, an update and an ordinary Quit keep their own
  times.

It gives no program a new power: any program of the person's outside a sandbox can ask the manager this,
and none inside one can. "Quit unexpectedly" does not follow, since the desktop knows that it asked.

## The menu bar

As the owner settled it in three rounds (2026-12-26 to 2026-12-31). Only an app that does not answer is said there; the
other states are the dock's.

- **The app in front does not answer:** its name and its menus are gray and take no press, and a menu of theirs that was
  open closes. No words. They come back as soon as it answers. ("We can just gray out the menus or something".)
- **One button for all apps that do not answer,** before what stands at the bar's end, so that nothing else moves as it
  comes and goes: their icons side by side, the one in front first. ("Two icons side by side, one button with a dropdown
  with sections. The app in front also has an icon.") Its menu has a section for each: "Photos is not answering" and
  Force Quit, which ends it at once. While the menu is open nothing in it changes its place: an app that answers again
  or ends keeps its section, with Force Quit disabled.
- A press on the name or a menu's title of the app in front has it asked whether it answers.
- An app that quit by a fault is a notification (desktop/apps/shell-notices).

## How it is built

Each step has its checks, and each check is seen to fail once.

1. **The framework, built** (kit; one commit on the fork; a small half in the compositor): the ping waits for the
   app's code, and the window says that it shows its own layer. Checked: stuck, loading, slow but turning, code
   ended, two windows.
2. **The compositor, built:** the app a token names, the three more moments to ask, its own lateness, the
   list on the feed, and the end of a single process on a piece's word. Read by both outside readers before
   it lands.
3. **`@rouge-kit/system`, built:** how units start and end, and `forceQuit(start)`, one function by the id of a start,
   for the Task Manager too. And the app's id in the token of a launch, which needs a line in the renderer.
4. **The desktop's program:** the hook that joins them (`@rouge-kit/shell-app-states`) and the menu bar's part, built.
5. **The dock** reads the same hook (T780), built: all five states. An app that ended has a red mark at its
   icon's corner; a press on the icon opens it again.

T858's open point (an app that does not take up the question before a quit) waits for steps 1 and 4 only.

The base system tried on the image what step 3 rests on: how a unit's end is told, and what a Flatpak's says
(both above). It also agreed to the rest of its part: the kill 2 s after Force Quit goes through the manager,
and the memory guard tells the compositor before it pauses an app.

## For the owner

1. **Does Force Quit ask first?** Recommended: no question when the app does not answer or has no window
   yet. One question while it still answers, since work may be lost, with the app's own line about its
   work if it gave one (T858). The others: always ask, or never.
2. **How is a stuck window closed when its app draws its own frame?** D202 left this open: that window's
   close button is dead. Recommended: a press on any darkened window, or on the close button of a frame of
   ours, shows "Photos is not answering" on it with Wait and Force Quit. The other: only from the bar and
   the dock.
3. **Is a mark on the icon enough when an app quits by a fault?** Recommended: yes, until the next start.
   The other: a notification as well, once there are notifications.

The two times (3 s and 10 s) are named to the owner in the same round, and are not a question of their own.
