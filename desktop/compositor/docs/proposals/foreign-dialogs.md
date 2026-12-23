# A dialog that belongs to another app's window (T664)

**Status: accepted by the kit coordinator, 2026-12-23, and built** (`src/foreign.rs`, `src/dialogs.rs`). This is the
compositor's half: what it offers, and what it does with a dialog and the window it belongs to. What the dialog shows is Files' and the framework's
(`kit/docs/proposals/file-dialogs.md`, section 7).

**(R)** marks what was read in the source or a public document. **(U)** marks what is not verified. The rest is design.

## In short

- An app can give out a handle of its window. Another program can then place its own window above that one. The
  protocols are standard.
- Every app may give out a handle. Only a program outside a sandbox may use one.
- A modal dialog **holds** the window it belongs to. The window takes no press, never gets the keyboard, and a press on
  it brings the dialog forward.
- The hold is never stored. It is worked out from what is on the screen each time it is needed, so no missed event can
  leave a window locked.

## 1. The two protocols

| Protocol | What it gives | Offered to |
| --- | --- | --- |
| `xdg-foreign` v2, the exporter | an app gives out a handle of its window | every app |
| `xdg-foreign` v2, the importer | a program uses a handle of another app's window | programs outside a sandbox |
| `xdg-dialog` v1 | a window says that it is a dialog, and that it is modal | every app |

**What a handle is.** 32 random letters and digits from a generator made for secrets, about 190 bits, as an activation
token. It is never written to a log.

**It ends** when its window closes, when its app withdraws it, or when its app goes. By the protocol the holder is told
so **(R)**. A window that is hidden keeps its handle, but loses its dialogs, and they are not given back when it is
shown again **(R)**.

**What someone who has a handle can do:**

- place windows of their own above that window;
- hold it (section 4);
- learn when the handle ends.

Nothing else: no picture, size, place, title or name of the app, and no way to move, resize or close it.

**Limits**

| | Limit | Past it |
| --- | --- | --- |
| Handles of one app | 64 | a handle of the same form that opens nothing |
| Windows of others that one app refers to | 64 | told at once that the handle has ended |
| Length of a handle that is used | 32 | the same |
| Dialogs of dialogs, counted up and down | 32 | the window has no parent |

"One app" is counted as for activation tokens: a process with all its connections, or an app in a sandbox with all its
processes. No limit ends a connection, because an app cannot know that it is near one.

### What we take from the library

`xdg-dialog`, yes. We keep the modal mark by window: the library keeps it by surface, so an old dialog object could
still mark the next window on the same surface **(R)**.

`xdg-foreign`, no. We write that part ourselves, in the way our own protocols are written. The library's **(R)**:

- remembers only the last dialog of a handle, and lets go of that one only;
- keeps the handle of a closed window until its app withdraws it;
- has no limits, and reads through all handles to find one.

The first is the fault already known. The other two would have to be worked around from outside, and a patch on the
library is what we avoid.

## 2. The hold

**A window is held while a modal dialog of its own is on the screen and its app answers.**

| | What happens |
| --- | --- |
| A press, a scroll or a hover on the held window | its app gets nothing; a press brings the dialog forward, with the window behind it |
| A key | goes to the dialog, once it has the keyboard |
| A menu it had open | closes when the hold begins |
| Something dropped on it | refused |
| Its app or a token asks for it to come forward | the dialog comes forward |
| The app's other windows, the menu bar, the desktop | free, always |

**It begins** when the dialog is shown. **It ends** when the dialog closes, drops its modal mark or loses its parent,
when its app ends, or when its app does not answer for 3 seconds.

**A press on the held window also asks the dialog's app whether it is there.** Today only the app that was pressed is
asked. Without this, a dialog that hangs would be found out only by a press on the dialog itself.

**When the app answers again** the window is held again. If the person is in the window by then, it keeps the keyboard
as described next.

**There is one exception, and it is for the person who types.** If they are typing in the window as the dialog appears,
the dialog opens without the keyboard (D225). Their keys then still go to the window, until the next press on either of
the two.

- Why: the letters would otherwise go nowhere, or into the dialog, in the middle of a word.
- What stays: a window that is held never *gets* the keyboard. One that has it is not robbed of it while the person
  types.

**What was begun before the hold ends as it began.** Only new presses are held.

| Under way as the dialog appears | What the app gets |
| --- | --- |
| A button that is down | its movements and its release. A second button, or a scroll, goes nowhere |
| A drag out of the window | it goes on, and ends where the person lets go |
| A key that is down | the keyboard leaves, if the dialog takes it |
| Fingers that rest on the touchpad | their end, as cancelled; a glide ends too |
| A menu | it closes |

**The lock screen and the system's prompts are above all of it.** A surface of the system that has the keyboard for
itself keeps it: from the dialog as it appears, from a press on the held window, and as the dialog closes.

### Closing, moving and resizing a held window

**Its close button does not close it. It brings the dialog forward.**

- The app could not ask "Save changes?": that window would be held too, or lie under the first dialog.
- The dialog would be left without the window it was opened for.
- Nobody is stuck by it: the dialog can be closed, and if its app does not answer, the hold ends and the button works.

The compositor has no shortcut of its own for closing a window. The app's shortcut goes to the dialog, which has the
keyboard, and closes that.

**Quitting the app is another matter.** The menu bar's Quit and the dock's are never held. If the app then asks "Save
changes?", that is a second dialog of the same window, in front of the first.

A press on the close button counts as a press on the window, so it also finds out a dialog whose app does not answer.

**The rest of our frame works:** the bar moves it, the edges resize it, zoom zooms. None of these is the app's to answer
for. A window that draws its own bar is moved by it too, if it has told the compositor where that bar is, as our own
apps do. One that has not cannot be moved by it while it is held, because the bar is the app's content. The modifier
drag still moves it.

## 3. Several dialogs of one window

Each dialog is remembered by itself, whichever handle or app it came with. When a handle ends, every dialog that came
with it is let go. The window is held while one modal dialog is left.

A press on the window brings the topmost of its modal dialogs forward. If that one is held by a dialog of its own, it
is that one's turn, and so on.

**Raising goes for the whole group, as the protocol asks (R):** a window's dialogs stay above it, and a dialog that
comes forward brings its window along. This also holds inside one app, and for dialogs that are not modal. Today a
dialog can end up behind its own window.

## 4. Who may hold

**The danger:** a program that has a handle opens a modal dialog of one transparent pixel. The window is locked, and
nothing on the screen says why.

| Whose dialog | Above the window, and holds it |
| --- | --- |
| The app's own | yes |
| Another program's, outside any sandbox | yes |
| Another app's, in a sandbox | **no: it cannot use a handle at all** |

The first row is safe because an app can only lock itself.

The last row is the coordinator's, narrower than first proposed. An app in a sandbox has to give its handle out, for the
portal. Nothing it needs asks it to place a window above another app's, and a stranger's window above one's own is no
small thing to a person. If an app needs it one day, that is a question for the owner.

**This is wider than "only our own services", on purpose.** Files is an ordinary program of the person's, and the
compositor does not start it. Anything that would tell it from another such program, its name, its unit or its file, can
be imitated by a program that runs outside a sandbox. Such a program can also do far worse than hold a window. The
sandbox is a line that the compositor can really see: it is how the connection came in.

It also lets other makers' file dialogs work, where someone installs them.

What bounds a hold even then: the dialog's app must answer, the dialog must be on the screen, and it is placed whole
inside the usable part of it. The person can move it away or close it.

Files runs outside any sandbox: it is a plain program of the image (D203, **R** in `os/elements/apps/files.bst`). If that
changes, this rule has to be looked at again.

## 5. The keyboard

The rule is D225's, in the two rows of `activation.md` that are marked "not built":

- **The window has the keyboard and the person is not typing:** the dialog takes it. Tab to "Open…" and Space is not
  typing, however quick.
- **Otherwise:** it opens above its window without the keyboard, and asks for attention.

A dialog goes by the window it belongs to, not by its own app. The person may be in a window of Files as another app's
file dialog appears: that dialog does not come forward for it.

**The token.** The portal's file request has none: its public description, version 4, lists no such option **(R)**. So
the dialog of an app that asks through the portal always goes by the rule above. If Files is given a token by another
way, there is nothing to add. Files uses it for the dialog's window before showing it, and the compositor reads it where
it reads every token (`request_activation`, then again when the window appears).

**When the dialog closes,** the keyboard goes back to its window if the dialog had it, or to the next modal dialog of
that window. If the person is elsewhere, nothing moves.

## 6. Where the dialog is put

**Centered over its window, frame on frame, then moved as little as needed to be whole inside the usable screen.** One
that is too large is fitted, as every new window is. A second dialog of the same window goes one step (32 points) down
and to the right, so that it does not hide the first.

**It moves along when its window is moved,** if it is modal. Moving the dialog moves only the dialog. When the move ends,
a dialog that is not whole inside the usable screen comes back by as little as needed. Its window stays where the person
put it.

| System | Documented |
| --- | --- |
| macOS | A sheet is attached to its window, "ensuring that a user never loses track of which window the dialog belongs to" ([Apple](https://developer.apple.com/library/mac/documentation/Cocoa/Conceptual/Sheets/Concepts/AboutSheets.html)). It floats on top of it ([guidelines](https://developer.apple.com/design/human-interface-guidelines/sheets)). That it moves along, and what the close button does, is not said there (U) |
| Windows | An owned window is always above its owner, and goes when the owner goes. A disabled window gets no mouse and no keys ([Microsoft](https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features)). Nothing there says that it moves along |
| GNOME | A setting attaches modal dialogs to their window, so that both move together ([report](https://bugzilla.gnome.org/show_bug.cgi?id=787844), second-hand) |
| GTK's documentation | A window manager may keep the dialog on top and center it over the window ([GTK](https://docs.gtk.org/gtk4/method.Window.set_transient_for.html)) |

Why along: the held window and its dialog are one thing to the person (D63). Why the dialog alone can be moved: the
person may need to read what is under it.

**A fullscreen window** stays fullscreen under its dialog: the menu bar does not appear because a dialog has opened.

## 7. Our own second windows (T820)

They use the same hold, without a handle. What they need:

- **From the compositor:** nothing more than the above.
- **From the framework:** a window that names its parent and says that it is modal, both before it is first shown; and a
  way to drop the mark while it is shown, for when the app's own code hangs.
- **From the renderer:** both requests are there for a parent of the same process (**R**, in an earlier commit of our
  fork; at today's pin still to check). A handle of our own window, for our apps as the asking side, is missing.

An app that hangs hangs with all its windows, so the hold ends for all of them.

## 8. What changes for apps that exist

Tried with the real programs (`test/toolkits/dialogs.py`; Fedora 44's packages, aarch64): each opens a modal dialog of
its own window at a click, the browsers the file dialog of a page.

| | What it uses | What the person sees |
| --- | --- | --- |
| GTK 4.22, Qt 6.11 | `xdg-dialog`; GTK also gives out its window's handle | the dialog holds its window; a click on the window leaves the dialog with the keyboard |
| GTK 3.24, Firefox 162 | `set_parent` alone | as before: the dialog is above its window, and the app itself takes no click there |
| Chromium 159 | the handle: its file dialog comes over a connection of its own | the dialog is now above its window and has the keyboard. It is not marked modal, so nothing is held |

- After Escape each window has the keyboard, and opens its dialog again.
- **In a sandbox**, with the importer missing, GTK 4, GTK 3, Qt and Firefox do the same as outside one.
- **Chromium in a sandbox** without a file portal draws that dialog itself. It has no parent then, opens under the window
  that has the keyboard and asks for attention. With the portal (T935) the dialog is that of Files, and this does not
  arise.
- Another program's modal dialog, put above the GTK 4 window by the handle GTK gave out, holds it the same.

## 9. The checks

The step `dialogs` of `test/headless-check.py`. Each check was seen to fail with its cause put in. The place is checked
with both painters, the rest once.

1. **The place:** at every edge, over a window half off the screen, too large, a second one, over a fullscreen window
   that stays above the bar; moving along, and coming back at the move's end. At 1 and at 1.5.
2. **Handles:** used by another client; a wrong one, one too long, one of a closed window, one withdrawn; the 65th of an
   app, while another app's still works; a surface that is no window; none of them in the log.
3. **Several dialogs:** two of one handle, and one more by another. One closes: still held. The handle goes: free.
4. **The hold:** press, scroll, hover, key, token and drop; an open menu, and one it asks for; the app's other window,
   the bar and the desktop stay free. A dialog that is not modal; the app's own dialogs, and a dialog of a dialog.
5. **What was begun before:** a button, a drag, a key, resting fingers.
6. **Its end:** the dialog closes, is hidden, loses its parent; `unset_modal` on a shown window; its client is killed; its
   client stops answering, found by a press on the *held* window; and it answers again.
7. **Close, move, resize, zoom** of a held window.
8. **Who:** an app in a sandbox is not offered the importer, and a program outside uses its handle.
9. **The keyboard:** each row of section 5; typing as the dialog opens; back to the window, and not when the person is
   elsewhere; under a surface of the system that has the keyboard for itself.
10. **Hostile orders:** three dialogs of one another closed in every order; loops by handles, 40 deep, two chains joined;
    a dialog object used after its window; a parent set 2,000 times in a row.

Then the programs of section 8, one hosted run, and both outside readers.

### What it costs

Measured with `--only dialogs_cost`: one window and 1,000 more, the compositor's processor time in ms, its
frames in it (pixman, 800 by 600, a build machine).

| The 1,000 | A motion over the window | A motion over the desktop | A press and its release on the window | The same from behind another window | All of them close |
| --- | --- | --- | --- | --- | --- |
| windows of their own | 3.9 | 5.7 | 0.5 | 4 | 520 |
| its dialogs, not modal | 3.4 | 5.6 | 8.3 | 16 | 541 |
| its modal dialogs | 5.9 | 5.8 | 6.2 | 14 | 555 |
| modal, 32 above one another | 5.9 | 5.7 | 0.9 | 4 | 552 |

- **The hold adds nothing that shows.** A motion over a held window costs what one over the desktop does, with
  windows that are no dialogs too.
- **The cost seems to be the search for what is under the pointer** (read in the code, not profiled; T1039). It was there
  before: it asks each window from the top for its place, and each answer is a search of its own. A press on a window
  under 1,000 dialogs pays for it too; one on the frontmost window does not.
- Bringing the window forward with its dialogs is 0.2 ms of a press when they are in order already.

## 10. Open

Both are the owner's, and go with the dialogs' design round (T659), when there is a real one to look at.

| | Lean |
| --- | --- |
| Whether a held window is dimmed. Apple's guidelines dim it **(R)** | not in the first version |
| What the menu bar shows while a file dialog has the keyboard. As built it goes by the keyboard, so it names Files and not the app that asked | the app that asked |
