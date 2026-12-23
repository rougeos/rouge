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

- **GTK, Qt and FeatherPad windows come with their content** in their first frame (M).
- **Firefox, Chromium, GNOME Text Editor and Electron do not.** From a cold start the page or the
  text comes 19 to 191 ms after the window (M).
- **Electron's way of hiding a window until its page is ready works here** (M). While a page took 1 s
  to come, no window of the app existed for the compositor. It came with the app's `show()`.
- **One blank frame is left, about 18 ms, when that window has the system's frame** (M, every start).
  With `frame: false` there was none: the first frame held the page in 6 starts of 6 (M).
- **That one frame is the case the compositor can take away safely**: every pixel of it has the same
  color, which was true of no window tried here that was not blank (M).
- **Recommendation (E):** hold back a new window only while its picture is wholly one color, 100 ms
  at most (section 4, b). **It does not cure Firefox**, whose page is blank for 191 ms under its own
  toolbar, nor Chromium or the text editor.

## 2. What the apps show today

Measured on 2026-12-23 with `test/toolkits/first_frame.py`, in the kit container on the remote build
machine: our compositor's headless backend, Fedora 44's own packages (aarch64), Electron 45.8.2 from
the project's own release. Three starts each, the median given. "Content after" is the time from the
window's first frame to the first frame that looks as the settled window does. "One color" is the
share of the whole first picture that is its most common color.

| App | Cold start: blank | content after | one color | Second window: blank | content after |
| --- | --- | --- | --- | --- | --- |
| GTK 4 (ours, small) | 0 of 3 | at once | 45% | 0 of 3 | at once |
| GTK 3 (ours, small) | 0 of 3 | 20 ms, a small shift | 45% | 0 of 3 | 18 ms, a small shift |
| Qt Widgets (ours, small) | 0 of 3 | at once | 45% | 0 of 3 | at once |
| Qt Quick (ours, small) | 0 of 3 | at once | 41% | 0 of 3 | at once |
| FeatherPad (Qt 6) | 0 of 3 | at once | 64% | 0 of 3 | at once |
| GNOME Text Editor (GTK 4), a text | 3 of 3 | 56 ms | 98.5% | not tried | |
| GNOME Text Editor, an empty file | empty on purpose | | 98.5% | empty on purpose | |
| Firefox | 3 of 3 | 191 ms | 97.1% | 3 of 3 | 58 ms |
| Chromium | 3 of 3 | 19 ms | 87.6% | 1 of 3 | 18 ms |
| Chromium, a web app (`--app`) | 3 of 3 | 37 ms | 98.0% | 0 of 3 | at once |
| Electron, shown at once | 3 of 3 | 36 ms | 94.2% | 3 of 3 | 37 ms |
| Electron, hidden until `ready-to-show` | 3 of 3 | 19 ms | **99.98%** | 3 of 3 | 17 ms |
| Electron, shown at once, content 300 ms late | 3 of 3 | 284 ms | 94.2% | 3 of 3 | 296 ms |
| Electron, until `ready-to-show`, content 300 ms late | 3 of 3 | 272 ms | **99.98%** | 3 of 3 | 295 ms |
| X11: GTK 3 (ours, small) | 0 of 3 | at once | 42% | 0 of 3 | at once |
| X11: Electron, shown at once | 3 of 3 | 56 ms | **99.9%** | 3 of 3 | 21 ms |
| X11: Electron, until `ready-to-show` | 3 of 3 | 19 ms | **99.9%** | 3 of 3 | 18 ms |

- **"Blank"** is a window whose part below its top 100 points is 98% one color and is not what it
  settles to. Chromium's cold start is counted by its picture: a strip of its toolbar reaches lower
  than 100 points, so the figure there is 97.3%, but its page is empty.
- **In Firefox, Chromium and the editor the window's own bars are there** in the first frame. Only the
  page or the text is missing.
- **`ready-to-show` does not wait for an app's own data.** With content that comes 300 ms late, the
  window is up just as early as when it is not hidden at all.
- **X11** goes through xwayland-satellite 0.8.3 and Xwayland 24.1.15, both Fedora's, as clients of our
  compositor, which has no Xwayland of its own. GTK 3 was as good there as on Wayland.
- **Firefox's own blank-window setting** (section 3), switched on, changed nothing in what the first
  frame held.

**How far to trust it.**

- Everything is drawn by the processor. With a graphics card the times will differ, and so may what
  the first picture holds.
- A picture is made on the compositor's own loop, which slows it a little. No frame before a window's
  first was missed, in any start. A frame's time may be one frame off.
- "Cold" is a new process with a new profile. The programs' files were in the disk's cache after the
  first start.
- The editor's second window opened as an empty document, since its file was already open. It says
  nothing about content.
- The GTK, Qt and Electron windows marked "ours" are a few lines each, with their content ready. They
  show what the toolkit does, not what every app does with it.

### Hidden windows, a terminal and a video player

A second run the same day (three starts each; the pointer moved out of the pictures; the pixels
counted leave out the window's outer 12 points, which our frame rounds, and take colors within 3 of
255 as the same).

| App | Compositor first has a window | First frame | Not of the one color in it | Content after |
| --- | --- | --- | --- | --- |
| Electron, page takes 1 s, shown at once | 134 ms | 173 ms, blank | its menu bar | 1,019 ms |
| Electron, page takes 1 s, until `ready-to-show` | **1,174 ms** (`show()` was called at 1,173) | 1,192 ms, blank | **0 pixels** | 19 ms |
| The same with `frame: false` | 1,229 ms | 1,268 ms, **the page** | half of it | at once |
| Electron on X11, until `ready-to-show` | 159 ms | 176 ms, blank | 0 pixels | 18 ms |
| foot (a terminal), a list of files | 43 ms | 79 ms, its text | its text and title bar | at once |
| foot, an empty screen | 12 ms | 49 ms, empty on purpose | its title bar and cursor | at once |

- The times are medians, each column by itself. In each start the window came 1 to 3 ms after the
  app called `show()`.
- Chromium's web app opened one second window of three wholly in one color, for 21 ms.

**What failed in that run, and is not known:**

- **An app's own sign.** The page was to say when its content was in and two animation frames had
  passed. In a hidden window that sign never came (15 starts of 15), so the window never opened. An
  author must not wait for animation frames in a hidden window. A sign sent as soon as the content is
  in the page has not been tried.
- **The video player** (mpv) did not start: a library was missing from the way the packages were
  unpacked. What a player that starts black would suffer is therefore reasoned in section 4, not
  measured.
- Both are put right in the script, and the corrected cases have not been run.

## 3. What each toolkit offers its app's author

On Wayland a window is on the screen from the first picture its app hands over, so every toolkit
offers an author the same thing in the end: do not ask for the window until there is something to
draw in it. They differ in whether they tell the author when that is.

| Toolkit | The window waits by | Who says the content is ready | What is left blank |
| --- | --- | --- | --- |
| Electron | `show: false`, then `win.show()` on `ready-to-show` (D) | Electron, at the page's first layout | One frame with the system's frame, none with `frame: false` (M). And all the time a page's own script takes to fill it (M) |
| GTK 4, GTK 3 | not calling `present()` (`show_all()` in GTK 3) until the data is there (D) | the app | An app that presents first and loads after |
| Qt Widgets | not calling `show()` (D) | the app; `QSplashScreen` covers a long start (D) | the same |
| Qt Quick | `visible` is false by default (D): bind it to the data's state | the app | an app that sets `visible: true` and loads after |
| Firefox | nothing for a page's author | Firefox | the page, until it loads |
| Chromium, web apps (`--app`) | nothing for a page's author | Chromium | the page, until it loads |

- **Electron**: the documentation says `ready-to-show` comes when the page "has been rendered" and that
  there is then "no visual flash". In the source it is sent at the first layout that is not empty (D),
  and with the system's frame one blank frame follows (M).
- **An Electron app that loads its own data** needs a sign of its own, later than `ready-to-show`. That
  sign must not wait for animation frames (M, section 2).
- **Electron's documentation** gives two ways. `ready-to-show` is the first. For an app where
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

A new window whose picture is one color is kept off the screen until a picture comes that is not, or
until a longest wait has passed. How strict "one color" is decides everything:

| Rule | What it would have caught here (M) | Who waits for nothing |
| --- | --- | --- |
| Every pixel of the picture the same | Electron hidden until `ready-to-show`; Electron on X11; Chromium's web app once in three second windows | A window wholly of one color on purpose. None of the apps tried |
| 98% of the picture | also the web app from cold, and the text editor | An empty document in the text editor: 98.5%, the same as its blank window |
| 98% of what is below the title bar | nearly all of them | Every empty document, empty terminal and new tab |

**Only the first is worth building.** The blank frames it caught lasted 17 to 39 ms, so 100 ms is a
longest wait with room to spare. The other two cannot tell a blank window from an empty document.

**What an app of one color on purpose would suffer (E, not measured):** its window opens late by the
time until its picture has a second color, and by 100 ms at most.

- A video player that starts black waits until the first picture that is not all black. A film that
  fades in slowly waits the full 100 ms.
- A game that starts black, a drawing canvas or a full-screen slide of one color waits the full 100 ms.
- It is the same at every opening, a second window included.
- An app with a title bar or a menu of its own is not held. The empty terminal and the empty document
  were not (M).

**What it costs (E):** several days with its checks, in the path every window takes.

- *Reading the picture.* One in shared memory is read by the processor. It can stop at the first
  pixels that differ, so only a flat one is read whole. One on the graphics card has to be drawn small
  and read back without holding up a frame.
- *Drawing on while hidden.* An app draws its next frame when it is told the last one was shown. A
  hidden window must still be told, or it never gets past its first picture and every hold lasts the
  longest wait.
- *The keyboard* stays with the window that has it until the new one is shown, so that keys do not go
  to a window nobody can see.
- *A popup, a move, a close or full screen asked during the hold* each need an answer.

**What it leaves:** the blank page inside Firefox's, Chromium's and the editor's own bars, an Electron
window shown at once on Wayland (its menu bar is there), and an app whose content comes later.

### (c) Hold every window of another toolkit for a fixed time

No pixels are read, and it also covers windows with a title bar. But every app opens later by that
time, those that are right from their first frame included. That is against the rule that apps open
instantly.

### (d) Let a new window appear over a short time

A new window goes from clear to solid over about 100 to 150 ms. A blank that lasts a few frames is
then hardly seen, because it is there while the window is still nearly clear.

- No pixels are read, no app is judged and none is held: an app flat on purpose suffers nothing.
- The window is there, with the keyboard, from its first picture.
- Of the blanks measured here it would soften those of 19 to 56 ms well, Firefox's second window
  partly, and Firefox's cold start (191 ms) and late content (about 300 ms) not at all (E).
- It hides short blanks only, and it does not keep the rule to the letter.
- **It goes against the design's rule**, "No entrance animation by default; frame-perfect is the
  baseline" (owner, 2026-12-15,
  [D62](../../../../decisions/D062-design-language-first-choices.md)). It would need the owner to judge
  that this motion is needed. The cost is small (E):
  one opacity a window, for as long as it lasts. How our own apps' windows open would have to be the
  same.

### Not looked at further

A sign from the app that its content is ready (a protocol of our own): the first picture already is
that sign, and an app that would send ours can as well wait before it draws.

## 5. The choice

For the owner, through the coordinator. The options can be combined.

1. **(b), strict**: hold back a window while every pixel of it is the same color, 100 ms at most. The
   recommendation. It takes away the last blank frame of an Electron app that hides its window, and
   does not cure Firefox, Chromium or the text editor.
2. **(d)**: new windows of other toolkits fade in. Against the rule of no entrance animation by default.
3. **(a)**: leave it to the apps.
