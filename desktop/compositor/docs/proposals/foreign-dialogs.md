# A dialog that belongs to another app's window (T664)

**Status: proposed, 2026-12-23.** No code is written yet. This is the compositor's half: what it offers, and what it
does with a dialog and the window it belongs to. What the dialog shows is Files' and the framework's
(`kit/docs/proposals/file-dialogs.md`, section 7).

**(R)** marks what was read in the source or a public document. **(U)** marks what is not verified. The rest is design.

## In short

- An app can give out a handle of its window. Another program can then place its own window above that one. Both
  protocols are standard, and every app may use them.
- A modal dialog **holds** the window it belongs to. The window takes no press, never gets the keyboard, and a press on
  it brings the dialog forward.
- The hold is never stored. It is worked out from what is on the screen each time it is needed, so no missed event can
  leave a window locked.
- An app in a sandbox can never hold another app's window, nor take the keyboard from it. It gets the place above it.

## 1. The two protocols

| Protocol | What it gives | Offered to |
| --- | --- | --- |
| `xdg-foreign` v2 | a window's handle, given out by its app and used by another | every app |
| `xdg-dialog` v1 | a window says that it is a dialog, and that it is modal | every app |

**What a handle is.** 32 random letters and digits from a generator made for secrets, about 190 bits, as an activation
token. It is never written to a log.

**It ends** when its window closes, when its app withdraws it, or when its app goes. By the protocol the holder is told
so **(R)**. A window that is hidden keeps its handle, but loses its dialogs, and they are not given back when it is
shown again **(R)**.

**What someone who has a handle can do:**

- place windows of their own above that window;
- hold it, if they may (section 4);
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

**A window is held while a modal dialog of its own is on the screen, may hold it (section 4), and its app answers.**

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

**One case differs from "no key from the moment it is shown".** If the person is typing in the window as the dialog
appears, the dialog opens without the keyboard (D225). Their keys then still go to the window, until the next press on
either of the two. Otherwise the letters would go nowhere, in the middle of a word. A window that is held never *gets*
the keyboard; one that has it is not robbed of it while the person types.

### Closing, moving and resizing a held window

**Its close button does not close it. It brings the dialog forward.**

- The app could not ask "Save changes?": that window would be held too, or lie under the first dialog.
- The dialog would be left without the window it was opened for.
- Nobody is stuck by it: the dialog can be closed, and if its app does not answer, the hold ends and the button works.

The compositor has no shortcut of its own for closing a window. The app's shortcut goes to the dialog, which has the
keyboard, and closes that.

This changes the file dialogs' page, which says that the window can be closed from its frame.

**The rest of our frame works:** the bar moves it, the edges resize it, zoom zooms. None of these is the app's to answer
for. A window that draws its own title bar cannot be moved by that bar while it is held, because the bar is the app's
content. The modifier drag still moves it.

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

| Whose dialog | Above the window | Holds it, and may take the keyboard from it |
| --- | --- | --- |
| The app's own | yes | yes |
| Another program's, outside any sandbox | yes | yes |
| Another app's, in a sandbox | yes | **no** |

The first row is safe because an app can only lock itself.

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

- **The window has the keyboard and the person is not typing:** the dialog takes it.
- **Otherwise:** it opens above its window without the keyboard, and asks for attention.

A dialog that may not hold (section 4) is always the second case. Otherwise a handle would be a way to take the
keyboard.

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

**It moves along when its window is moved.** Moving the dialog moves only the dialog.

| System | Documented |
| --- | --- |
| macOS | A sheet is attached to its window, "ensuring that a user never loses track of which window the dialog belongs to" ([Apple](https://developer.apple.com/library/mac/documentation/Cocoa/Conceptual/Sheets/Concepts/AboutSheets.html)). It floats on top of it ([guidelines](https://developer.apple.com/design/human-interface-guidelines/sheets)). That it moves along, and what the close button does, is not said there (U) |
| Windows | An owned window is always above its owner, and goes when the owner goes. A disabled window gets no mouse and no keys ([Microsoft](https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features)). Nothing there says that it moves along |
| GNOME | A setting attaches modal dialogs to their window, so that both move together ([report](https://bugzilla.gnome.org/show_bug.cgi?id=787844), second-hand) |
| GTK's documentation | A window manager may keep the dialog on top and center it over the window ([GTK](https://docs.gtk.org/gtk4/method.Window.set_transient_for.html)) |

Why along: the held window and its dialog are one thing to the person (D63). Why the dialog alone can be moved: the
person may need to read what is under it.

**A fullscreen window** stays fullscreen under its dialog: the menu bar does not appear because a dialog has opened.
Today only the front window counts for that, so this needs a line of its own.

## 7. Our own second windows (T820)

They use the same hold, without a handle. What they need:

- **From the compositor:** nothing more than the above. A dialog of the same app always may hold.
- **From the framework:** a window that names its parent and says that it is modal, both before it is first shown; and a
  way to drop the mark while it is shown, for when the app's own code hangs.
- **From the renderer:** both requests are there for a parent of the same process (**R**, in an earlier commit of our
  fork; at today's pin still to check). A handle of our own window, for our apps as the asking side, is missing.

An app that hangs hangs with all its windows, so the hold ends for all of them.

## 8. What changes for apps that exist

GTK and Qt may begin to use both protocols as soon as they are offered (U). Their dialogs would then hold their windows
through the compositor too. By the protocol an app must ignore input to the held window by itself **(R)**, so nothing
should be lost by it. It is measured with the programs in `test/toolkits` before landing.

## 9. The checks

Each is seen to fail with its cause put in. On both painters where a picture is compared.

1. **Handles:** used by another client; a wrong one, one too long, one of a closed window, one withdrawn; the 65th of an
   app, while another app's still works; none in the log.
2. **Several dialogs:** two of one handle, and two handles of one window. The handle goes: all are let go. One modal
   dialog closes: still held. The last one closes: free.
3. **The hold:** press, scroll, hover, key and drop; an open menu; the app's other window, the bar and the desktop stay
   free.
4. **Its end:** the dialog closes; drops the mark; its client is killed; its client stops answering, found by a press
   on the *held* window; and it answers again.
5. **Close, move, resize, zoom** of a held window.
6. **Who:** the same dialog from a sandboxed client holds nothing and gets no keyboard, but is above.
7. **The keyboard:** each row of section 5; typing as the dialog opens; back to the window, and not when the person is
   elsewhere.
8. **The place:** at every edge, over a window half off the screen, too large, a second one, a fullscreen window, at
   1.5.
9. **Hostile orders:** a window and its parent destroyed in every order; loops, 33 deep, two chains joined; a dialog
   object used after its window. The compositor must not end or hang.
10. **Work:** 1,000 windows of one app with parents, a raise of the lowest.

Then GTK, Qt, Firefox and Chromium, one hosted job, and both outside readers.

## 10. Open

| | Whose | Lean |
| --- | --- | --- |
| Is any program outside a sandbox allowed to hold (section 4) | the kit coordinator | yes |
| The close button of a held window brings the dialog forward (section 2) | the kit coordinator, with the file dialogs' page | yes |
| The person who types keeps the keyboard, though the window is held (section 2) | the kit coordinator | yes |
| Whether a held window is dimmed. Apple's guidelines dim it **(R)** | the owner, a design round | not in the first version |
| What the menu bar shows while a file dialog has the keyboard: it would name Files, not the app that asked | the owner, a design round | the app that asked |
