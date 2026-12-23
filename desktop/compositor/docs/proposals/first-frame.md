# Other toolkits' windows and their first frame

Research and a trial for task T620. Nothing here is built.

The owner's rule (2026-12-22): "I never want to have a window open blank. We need to have UI painted
from the first frame. Of course, for 3rd party apps that slightly out of our control. Though Electron
on Mac can decide to keep a window hidden until the content is ready. I hope the same thing will be
possible for Electron apps on rouge."

Our own framework's half is decided
([D230](../../../../decisions/D230-no-window-opens-blank.md)). This note is the other half: what
apps built with other toolkits show first on our compositor, what each toolkit gives its app's
author, and what the compositor could do by itself.

Claims are marked **(M)** measured in section 2, **(D)** read in the project's own documentation or
source in December 2026, **(R)** read in our compositor's source, **(E)** an estimate or a
judgement, not tried.

## 1. In short

MEASUREMENTS PENDING.

## 2. What the apps show today

MEASUREMENTS PENDING.

## 3. What each toolkit offers its app's author

On Wayland a window is on the screen from the first picture its app hands over, so every toolkit
offers an author the same thing in the end: do not ask for the window until there is something to
draw in it. They differ in whether they tell the author when that is.

| Toolkit | The window waits by | Who says the content is ready | What is left blank |
| --- | --- | --- | --- |
| Electron | `show: false`, then `win.show()` on `ready-to-show` (D) | Electron, at the page's first drawing | A page that draws its content later from its own script: the event comes at the first drawing, whatever is in it |
| GTK 4, GTK 3 | not calling `present()` (`show_all()` in GTK 3) until the data is there (D) | the app | An app that presents first and loads after |
| Qt Widgets | not calling `show()` (D) | the app; `QSplashScreen` covers a long start (D) | the same |
| Qt Quick | `visible` is false by default (D): bind it to the data's state | the app | an app that sets `visible: true` and loads after |
| Firefox | nothing for a page's author | Firefox | the page, until it loads |
| Chromium, web apps (`--app`) | nothing for a page's author | Chromium | the page, until it loads |

- **Electron**: the documentation gives two ways. `ready-to-show` is the first. For an app where
  that comes too late, it advises showing the window at once with a `backgroundColor` near the
  app's own (D). The second way is a blank window by the owner's rule, only not a white one. The
  default is to show at once, with a white background (D).
- **The event never comes** if the app also sets `paintWhenInitiallyHidden: false` (D). An app that
  waits for it and never shows its window is a fault of the app, and is the same on every system.
- **Firefox has a blank first window on purpose.** `browser.startup.blankWindow` shows an empty
  window as early as possible, "for quick startup feedback". On Linux it is on in Nightly builds
  only, and it is off on macOS "because the bouncing dock icon already provides feedback" (D).
  That is the owner's own answer on T590: the dock shows that an app is starting, not an empty
  window.

## 4. What the compositor could do by itself

Today it shows a window at its first picture, whatever is in it, gives it the keyboard, and never
waits (R: `map_if_ready` in `src/state.rs`). The protocol allows it to wait: "a mapped surface is
not guaranteed to be visible once it is mapped" (xdg-shell, D).

### (a) Nothing

The window appears when its app first draws. No cost and no risk. Apps that open blank do so here as
on every other desktop.

### (b) Hold back a first picture of one flat color

A new window whose first picture is one color is kept off the screen until a picture comes that is
not, or until a longest wait has passed.

**What it takes (E):**

- *Reading the picture.* One in shared memory is read by the processor. It can stop at the first
  pixels that differ, so only a flat one is read whole. One on the graphics card has to be drawn
  small and read back, which must not hold up a frame.
- *Drawing on while hidden.* An app draws its next frame when it is told the last one was shown. A
  hidden window must still be told, or it never gets past its first picture and every hold lasts
  the longest wait.
- *The keyboard* stays with the window that has it until the new one is shown, so that keys do not go
  to a window nobody can see.
- *Popups, a move, a close or full screen asked during the hold* each need an answer.
- Several days with its checks, in the path every window takes.

**What goes wrong:**

- *A title bar hides the blank.* GTK and the browsers draw their own title bar in the same picture.
  Such a window with an empty body is not one color, and is not caught. Looking only below the title
  bar means guessing its height.
- *An app that is one color on purpose is made slow.* It waits the longest wait at every opening,
  for nothing: an empty document in an editor, a terminal before its prompt, a video player or a game
  that starts black, a drawing canvas, a full-screen presentation. The compositor cannot tell these
  from an app that is still loading.
- *An app that says something with an almost flat window* (one line of small text) can be taken for
  flat if the picture is read shrunk.
- *A blank that lasts longer than the wait* is shown blank all the same.

### (c) Hold every window of another toolkit for a fixed time

No pixels are read, and it also covers windows with a title bar. But every app opens later by that
time, those that are right from their first frame included. That is against the rule that apps open
instantly.

### (d) Let a new window appear over a short time

A new window goes from clear to solid over about 100 to 150 ms. A blank that lasts a few frames is
then hardly seen, because it is there while the window is still nearly clear.

- No pixels are read, no app is judged and none is held: an app flat on purpose suffers nothing.
- The window is there, with the keyboard, from its first picture.
- It hides short blanks only, and it does not keep the rule to the letter.
- It is a choice of look, which goes through a design round with the owner. The cost is small (E):
  one opacity a window, for as long as it lasts. How our own apps' windows open would have to be the
  same.

### Not looked at further

A sign from the app that its content is ready (a protocol of our own): the first picture already is
that sign, and an app that would send ours can as well wait before it draws.
