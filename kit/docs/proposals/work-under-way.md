# Work under way: a window that stays, a question before the app quits, and one before the session ends (T858)

**State: partly built** (T858). Steps 1 to 4 are built: [app-structure.md](../app-structure.md).
Step 5, the desktop's dialog, begins with a design round.

Agreed on 2026-12-23 by the coordinators of the apps (Files: T799, T856, D524), of the OS
(T859, spec 34 section 5) and of Kit; their answers are under each one's points below. It holds only the interface, what each side does, and the steps.

How claims are marked: **(R)** read in our code or the renderer's at our pin; **(S)** read in the
login service's source, systemd 261, not tried; **(A)** assumed.

## What an app writes

Two things, from `@rouge-kit/react`: whether its window may be closed, and that it has work under way.

```tsx
<Window isClosable={false} isMinimizable={false} onClose={…}>…</Window>
```

```ts
/** What the app is doing that a quit would cut short. */
export interface UnfinishedWork {
  /** One line in the person's language: what, and how many. Never the name of a file, a folder, a
   *  disk or a person: any program on the computer can read it. */
  readonly summary: string;
  /** The person asked the app to quit. Nothing has been taken down: the app shows its question,
   *  or finishes, and calls `quit()` when it is ready to end. */
  readonly onQuitRequest: () => void;
}

/** The app's unfinished work, all of it in one value. `undefined` when there is none. The last call wins. */
export function setUnfinishedWork(work: UnfinishedWork | undefined): boolean;

/** Ends the app now, without a question. `onClosing` runs with "quit". */
export function quit(): void;
```

For Files' transfers:

```ts
setUnfinishedWork({ summary: t.string`Copying 214 photos`, onQuitRequest: () => showQuitQuestion() });
// The person chose to finish first: when the queue is empty, quit().
// The person chose to stop: stop safely, then quit().
// All done, and nobody asked to quit:
setUnfinishedWork(undefined);
```

- One call serves the quit and the session's end. An app never calls the login service itself.
- It is a plain function and not a hook: Files' queue outlives its windows.
- `summary` says what the work is and not how far it is. The same text again changes nothing there, and
  a change reaches the list at most once a second.
- An app that sets nothing sees no change at all.

## The window that stays

`isClosable` and `isMinimizable` are true unless the app says otherwise.

| The person | `isClosable={false}` |
| --- | --- |
| presses the close control, or Command-W | nothing happens; `onClose` is not called |
| closes it from the dock or the overview (neither is built) | the same; the item is drawn disabled there |
| quits the app | the quit is asked as below: this prop is about the window only |
| force quits, or the session ends | it ends |

- **The app's side decides, and the desktop shows it.** The refusal is made where the close arrives
  in the app's process, on the drawing thread. So it holds under any compositor and on a Mac, and a
  slow app cannot miss it. **(R)** The renderer lets us refuse a close today (`close_requested`,
  `closing.rs`).
- **It is true from the commit that says it.** A close that came just before is a close: `onClose`
  is called as always, and the app opens another window if it needs one.
- **It never holds the person.** The window can be moved, covered and left. When an app has stopped
  answering, the compositor no longer honors what it said.
- **From the last browser window to the transfer window, something stays on screen the whole time**
  (the apps coordinator's correction). With one window an app, two can not overlap, so the window
  itself carries over. It needs nothing new from an app:
  - While work is set (step 2), the close of the last window of an app that runs without one is held:
    `onClose` is called as always, and the window stays on screen meanwhile.
  - If the app's answer renders another `<Window>`, that content is shown in the same window. Files
    takes its browser's `<Window>` away and renders its transfer window's, in one commit.
  - If the answer renders none, the window goes with that commit, a few milliseconds after the press.
    With no answer at all it stands as it was for 500 ms, and then goes.
  - The new `<Window>` has a `key` of its own, or React keeps the closed one.
  - Its size stays the browser's. A window of its own size comes with two windows at once (T820).

### How a disabled control looks

As the compositor already draws minimize until there is a dock (D202): the grey light of an inactive
window, on an active one too. No glyph under the pointer, no press, and announced as disabled.

- **In the app's real window** the lights are the platform's or our compositor's, and `<Window>`
  tells them. `WindowFrame isAppWindow` takes nothing.
- **In a drawn frame** (the canvas, a prototype) `WindowFrame` takes the same two props,
  `isClosable` and `isMinimizable`. A frame given no `onClose` stays drawn as live, as it is now.

## The question before a quit

| A quit comes from | With no work | With work |
| --- | --- | --- |
| the Quit command (`role("quit")`, Command-Q), a Mac's Quit and its Dock | ends at once | `onQuitRequest`, and the app goes on |
| closing the last window of an app that does not run without one | ends, as today | the window stays, and `onQuitRequest` |
| a Mac's log out, restart or shut down | ends | `onQuitRequest`; the Mac then stops its log out and says so itself **(R)** |
| the app's own `quit()` | ends | ends: the app has decided |
| SIGTERM: the session's end, an update, memory | `onClosing("ended")` | the same: it stops at once, and shows nothing |
| force quit, a crash, a power cut | nothing runs | nothing runs |

- **No answer is waited for.** With work set, the app simply stays. With none, a quit does not wait
  for the app's code, so an app that hangs with nothing to lose quits at once.
- **An app that does not take the question up.** The framework sees whether the app's thread has
  taken the event. After 3 s without, it is not answering, which the desktop shows with the app's name
  and a way to end it ([app-states.md](app-states.md), T662, not built). Until that exists, a second
  Quit ends the app, 2 s after the first as the code has it now.
- **Found while reading: an app of ours has no way to quit.** **(R)** `role("quit")` is drawn
  disabled unless the app handles it, and nothing public ends the app. `role("close")` is the same
  for its window. This gives both roles their handler and exports `quit()`.

## The first work, just as the app quits (T1055)

**Status: agreed with the apps coordinator on 2026-12-23.** With nothing set, a quit is accepted at once. Until the app
hears of it (`onClosing`), it can still start its first work, which the end then cuts short. So the
announcement gets an answer:

```ts
/** Whether the app may start it: false once the app is quitting, and then nothing is kept. */
export function setUnfinishedWork(work: UnfinishedWork | undefined): boolean;
```

```ts
if (!setUnfinishedWork({ summary, onQuitRequest })) return; // The app is quitting: start nothing.
startTransfer();
```

- **The answer is there when the call returns.** No promise, so no older answer can be taken for a
  newer job's: a job canceled and its line cleared, then a new one with the same summary, is a call of
  its own with its own answer.
- **One place decides:** one lock on the host's side, which holds what is under way and whether a quit
  was accepted.
  - The work came first: the app may start, and the quit is held (`onQuitRequest`), as today.
  - The quit came first: false. The app starts nothing, and `onClosing` follows.
- **Every call with work asks,** the same summary too, so a second job is not started in an app that is
  ending. A false leaves what was set before as it was. `undefined` always gives true.
- **A quit that is held was never accepted.** When the person cancels the question, the next
  announcement gets its yes.
- Also false: after the app's own `quit()`, and once SIGTERM has asked the app to end.
- Not a quit, so still true: the close of the window of an app that runs without one.
- Nobody is asked, as today: force quit, and the second Quit of an app that is stuck.

**(R)** The order, as the code has it:

1. The app's call goes from its worker straight into the backend and comes back with the result; it does
   not wait for the drawing thread. It is also how it works with the app's code on that thread.
2. Quit from a menu, a Mac's Quit, its Dock and its log out all come to one function on the drawing
   thread, `holds_quit` (`unfinished.rs`). So does the close of the one window of an app that ends with
   it, on both systems (`close_requested`, `closing.rs`). Today it reads "no work" and lets go of the
   lock before the quit is noted anywhere: that is the gap. The answer and the note become one step.
3. Nothing takes an accepted quit back: the renderer can cancel one, and we never ask it to.
4. The close of a kept app's window does not come to that function, and the renderer does not ask about
   a quit there.

**The check** holds the backend between the accepted quit and the closing it sends, and has the app
announce its first work there and start it if it may: a file appears without the repair, and none with
it. Then the other rows above.

## The session's end

What T859 settled stands. The parts, with who does each:

1. **The framework** takes one line for the app while work is set: `Inhibit("shutdown", <the app's
   id>, summary, "block-weak")`. A new text takes its line before the old one is let go, once a second
   at most. It runs on a thread of its own; if the login service refuses, the log says so once and the
   app goes on.
   Nothing on a Mac. In a sandbox it is not tried: see "Open".
2. **The desktop** reads the list when the person chooses to sign out, restart or shut down. It keeps
   the lines of the kind `shutdown`, finds each app from its process number's unit, then reads the
   list again and drops the lines that have gone.
3. **With a line of this account, it asks**, one row an app with its name and its text cut to one
   line: "Finish First", "Stop and Sign Out", "Cancel". The dialog is the desktop's.
   - Finish First: the desktop goes on when this account's lines are gone, however long that takes.
     The person can see that it waits, stop the work, or cancel, all the while. The question closes
     meanwhile, because the app may itself need an answer (two files of one name).
   - Stop and Sign Out: the end as today. Nothing is told to the app but SIGTERM.
4. **At SIGTERM** the app has the 200 ms that every app has (`onClosing("ended")`), then its process
   ends. So an app of ours does not use the unit's time. That time is 5 s for our apps
   (`service-files.mjs`), not the 90 s of the user manager's default.

## Points for the OS coordinator

**Agreed; steps 1 to 3 need nothing of the OS.** The text is public, and the guide says so (1). Another
account's line does stop a restart (2), so signing out, restarting and shutting down become one call
of a service of the OS's own, and the desktop never asks the login service itself (5). A line taken
from `app-<id>.service` works with no password and goes when the unit stops: tried (3). The memory
guard is not built; the point is noted on its task (4).

1. **The text is public.** **(S)** Any program of any account may call `ListInhibitors`, and gets every
   line's text with its account. Hence the rule above against names. Please say it in the guide for
   apps too. The desktop leaving out other accounts' text does not hide it from a program.
2. **Another account's line can stop a restart.** **(S)** A `block-weak` line is ignored only for its own
   account. For anyone else, a restart or a shutdown then needs `…-ignore-inhibit`, which asks for an
   administrator's password by default. So "a line never holds the person" is not true yet with two
   accounts signed in. It needs a rule in the image or a call made by a service of yours.
3. **Was the trial made from an app's own unit?** A process under the user manager is in no login
   session, and the login service's rule asks a password of a caller without one. **(A)** The policy
   service falls back to the person's session, so it should pass. An image check from
   `app-<id>.service` would show it.
4. **The memory guard** ends a system app with no window first, since it holds no work to lose (D225,
   point 3). It should read this list, and pass over an app that has a line.
5. **What the desktop calls** to sign out, restart and shut down, and whether you want it to be one
   call of yours that takes the choice.

## Points for the apps coordinator

**Agreed.** One value for the entire queue: conflicts, preparing, finalizing and safe stops still pending
(1). 200 ms are enough (2). Close and minimize are both refused while the window is the only way to see
the work (3). Quit stays out of Files' menus, and the close of the last browser window is a handover,
never a quit (4). The text is the operation and the count only (5). A second Quit reuses the question
that is open. The memory guard must never take the queue for idle.

1. Is one value for the whole app right for Files, set from the queue?
2. Are 200 ms enough to stop a copy safely at SIGTERM? A copy must survive a power cut in any case,
   so the lean is yes, with the leftover cleared at the next start. If not, say what must run and how
   long it takes; the bound could then be longer while work is set, under the unit's 5 s.
3. Does the transfer window refuse minimize too, or only close? Minimized, it is still in the dock.
   The owner said "unclosable" and "visible somewhere", so both can be read in it.
4. **Quit in Files.** The owner accepted that Files has no Quit, like Finder (T486, Q6); D524 speaks
   of an explicit Quit. Both hold if Files' menus have no Quit, and the question comes from a Mac's
   Quit and, later, the dock's menu (T780). Is that your reading?
5. The text without names: "Copying 214 photos", not "to Backup". The window can say the rest.

## The steps

Each lands on its own, with its checks in the behaviour suite (`lifetime`, `closing`, `launches`), and
each rule is seen to fail once with its code taken out.

| | What | Files waits for it |
| --- | --- | --- |
| 1 | `isClosable`, `isMinimizable`: the refusal, a Mac's buttons, `WindowFrame`'s look and its canvas entry | yes |
| 2 | `setUnfinishedWork`, `quit()`, the Quit and Close Window roles: every row of the quit table, on Linux and a Mac | yes |
| 3 | Our compositor draws the controls disabled: one request more in `rouge_window_shape_v1`, for windows with its frame too. It still sends the close, and the app refuses it: that is how an app that hangs is found out, after which its window can be closed | no: until then the control looks live and does nothing |
| 4 | The line in the login service's list, against a stand-in; the real one is the image's check (T859) | no |
| 5 | The desktop's dialog: a design round with the owner first, then the build in the desktop's program | no |

On a Mac, the renderer sets a window's buttons only as it is made **(R)**, so step 1 sets them with a
call of our own on the window, and needs no patch.

## Open

- **A sandboxed app, and any app that is not ours.** Whether it may ask the person to wait before the
  session ends is the owner's to say, once the portal's backend exists (T340, T341). Until then it is
  closed: in a sandbox `setUnfinishedWork` guards the quit and adds no line.
- **What shows that the session is waiting** after "Finish First", and where: the design round of
  step 5.
