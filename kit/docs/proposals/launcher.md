# The launcher, first step: the installed apps (T972)

**Status: read and ruled on by the kit coordinator, 2026-12-23, and being built.** The trial decided the
way it is shown: C, below. The form is the owner's choice ([D99](../../../decisions/D099-one-launcher-apps-and-search-in-one-panel.md)),
its details are in [app-grid.md](../../design/app-grid.md), section 9, and the rules for results in
[launcher.md](../../design/launcher.md). This page is about how it is built.

**(R)** was read in the code and **(M)** was measured.

## In short

- The launcher is a `<Part>` of the desktop's program, with one surface that is **always mounted and
  always drawn**: the grid's first page under an empty field.
- **The compositor keeps that surface off the screen, and shows it itself when the key is pressed.** It
  waits for nobody: the panel is there at the next refresh, with the keyboard.
- So the first letters typed go to the launcher, and the key works when the shell is busy or stuck.
- The same key, Escape and a press outside close it.

## Who shows it

| | From the key to the picture | Letters typed at once | The shell is stuck |
| --- | --- | --- | --- |
| **A. The shell mounts it at the key** | 37 ms for a small panel, without a graphics card. The first painting of a launcher took 641 ms there (M, T808) | go to the window behind, unless the compositor holds them | nothing happens |
| **B. Mounted, hidden by the renderer** | 40 ms for the same small panel (M, T808) | the same | the same |
| **C. Drawn before, shown by the compositor** | the next refresh | go to the launcher | the panel opens |

The trial had A and C side by side: a stand-in panel, no graphics card, a hosted runner, 30 openings a
round (M):

| | A | C |
| --- | --- | --- |
| From the key to the refresh that shows it, at the median | 63 to 64 ms | 17 ms |
| The worst | 69 ms | 17 ms |
| The first opening | 158 to 726 ms | 17 ms |
| Two letters typed at once, 24 times | lost each time | kept each time |
| The shell is busy for 1.5 s | 1,463 ms | 17 ms |

The real panel, built (M, gh-51730903785: a hosted arm64 runner, no graphics card, the bar and the
launcher in one program, with icons that a stand-in helper takes 10 ms each to read; two turns, the
middle of the two medians and the worse of the two worsts):

| | 40 apps | 500 apps |
| --- | --- | --- |
| From the key to the refresh that shows it: the median, and the worst of 30 | 17 ms, 18 ms | 17 ms, 18 ms |
| From the first letter to its results: the median, and the worst of 8 | 48 ms, 64 ms | 51 ms, 63 ms |
| From a later letter to its results: the median, and the worst of 26 | 26 ms, 49 ms | 26 ms, 70 ms |
| Ready, after the compositor's start | 2,467 ms | 2,506 ms |
| The program's memory at rest | 324 MB | 347 MB |

Before T1506 the same job read, for the first letter, 67 to 68 ms at the median with 40 apps and 72 with
500, and for a later letter 65 to 69 ms at the 95th percentile, where it now reads 47 to 51.

A key that comes in the very frame of the closing waits for the next one: 33 ms.

On a laptop with a screen of 60 Hz, one frame 16.7 ms (M, 2026-12-24, with
`kit/tests/bench/launcher_lab.py`, before the icons were read ahead, "Kept warm"). The median, the 95th
percentile and the most, in ms:

| | 40 apps | 500 apps |
| --- | --- | --- |
| From the key to the refresh that shows it, 30 times | 26, 32, 32 | 25, 33, 35 |
| From the first letter to its last change, 16 times | 73, 154, 154 | 139, 157, 157 |
| From a later letter to its last change, 53 times | 33, 67, 132 | 32, 149, 149 |
| The program's memory at rest | 124 MB | 134 MB |

- **The last change after a letter is an icon,** not a result. On a hosted runner the names came once, at 37 to
  47 ms, and the icons one by one until 155 to 203 (gh-51530335653). The laptop's times fit that.
- **A single late time here can be the bar's clock,** which changes at each minute's start: a letter typed 50 ms
  before that has its last change after 104 to 108 ms instead of 57 (M, gh-51538178710: hosted). The script took
  that frame for the letter's. It now types none so near to a minute's start.

- **A letter is two frames, the field's and then the list's** (T1506: hosted runners, painted by the
  processor and by the graphics code without a card). There was a third, with the same pixels: each
  row's icon asked to be told its box, and the renderer draws a frame to deliver that. An icon given as
  pixels and fitted into its box no longer asks.

Not measured yet on the laptop: the same with the icons read ahead, and with two frames a letter.

So it is C. The owner asked for "speed speed speed" (D174), and A cannot give one frame: the key goes
to the shell, which draws, and the picture comes back. C also needs no queue for the first letters.

**What it costs:** the surface's buffers stay, 4.4 MB each at scale 2 (worked out, not measured), and
the compositor has a rule for one surface that is not like the others.

## The key

- **Command-Space, heard by the compositor** in `key_input`, beside the volume keys. No app gets it. Held
  down, it counts once. The key is one constant, as the owner has not chosen it yet.
- **Which surface it opens** is said in the program's piece file, which is root's:
  `launcher = com.rougeos.Shell.launcher`, the surface's namespace. Only a surface of that program's
  own process is taken for it, so no app can claim it.
- **It is a press of the person's:** a token made before it opens nothing any more (T511).
- **On the feed, the shell is told** whether the panel is `opened` or `closed`, and how often it was opened,
  in the state line, which is never dropped. It is told after the fact, and is not asked. A line of its
  own, `{"launcher":"wanted"}`, says that the key found no panel ready.
- **`closed` comes once at the start too.** It says that this compositor keeps the panel off the screen.
  Under one that does not, the shell makes no panel, which would be on the screen at once.

### Closing

- **The key again, or a press outside:** the compositor takes the panel away at once. As with a menu, that
  press does nothing else.
- **Escape on an empty field, or an app started:** the shell asks. It sets the surface's `keyboard` to
  `never`, and the compositor takes it away.
- **Then it is made ready:** the shell empties the field, draws the grid, and sets `keyboard` to
  `whileShown` again. That says "ready to be shown".
- **Another surface that takes the keyboard,** a system prompt say, closes it too.
- Both use what a surface has today (R). They go over the same connection as the request for a token, so
  the order holds: the token first, then the closing. The feed is another connection and could overtake it.

### When the shell does not answer

| The desktop's program | What the key does |
| --- | --- |
| is busy, or hangs | Opens the panel as it was last drawn. The key and a press outside close it. Letters wait, and what was typed before it closed starts nothing. |
| is starting, at sign-in or after it ended | It is remembered for 10 s. The panel opens when it is ready, if nothing else was pressed since. The key again takes it back. After a crash the bar is back in about half a second (456 ms, M, T809). |
| runs, but its launcher failed and is away or left out | `wanted` on the feed makes `<Part>` try again at once. |
| still has no panel, 2 s after the key and after its first picture of anything | The key is dropped, and the compositor ends the program, which starts again. **Once, and not again until a panel has been shown since.** After that the key writes a line in the log. |

The last row is the one that keeps the key from doing nothing for good. It costs a bar that is gone for
half a second. A launcher that is broken for good must not take the bar away at every press, which is why
it happens once (ruled). A program that hangs for good is T809's step 4, which this makes more useful.

**The key does nothing** while the screen is locked, or while a system prompt has the keyboard (ruled).
The program is never ended then either.

### While it is kept back

- **It is still drawn.** It gets its frame callbacks when it has something new, and never more often than
  it commits. Otherwise its picture would be stale.
- **What changes meanwhile is drawn before the next opening:** the display's scale and size, light and
  dark, the text's size, the list of apps. If the key comes first, the old picture may be there for one
  frame. A wrong size never stays longer.
- **After a sign-in** the first painting takes its time. The bar was on the screen and the panel ready at
  the same look, 2.6 and 3.0 s after the compositor's start, without a graphics card (M, two starts, looked
  at every 5 ms). The key is remembered until then.
- **The bar comes first.** One thread draws both, and with nothing kept by the graphics driver, as for a new
  account, a first picture can take most of a second (T1046). So the panel is made only once the bar's first
  frame is on the screen. If the key is pressed before that, it is made at once.

## The surface

- **`aboveAll`,** so also over a full-screen window, with the keyboard while it is shown.
- **In the middle of the display,** as D99 says for a key. There is no dock on `main`. When there is one,
  its button opens the same surface above it.
- **The compositor puts it there,** whatever edge the surface asks for. So the framework needs nothing
  new: no edge means the whole display today (R), which would be a large surface to keep drawn.
- **560 by 488 points,** the same for the grid and the results. No motion, and nothing changes under the
  pointer. Around it is room for the shadow, which takes no press.
- **Its background is the material** (T1068; [shell-surfaces.md](../shell-surfaces.md), "The material"),
  and opaque where nothing is blurred.

**The keyboard, by T511's rules.** While the launcher is open:

- A window that opens goes under the one in front, and does not take the keyboard.
- An open menu closes first, as for any such surface today (R).
- Closed with no app started, the window that had the keyboard has it again.
- Return asks for the token before the panel goes, so the app comes in front. The first landing of T455
  (nobody has the keyboard until the window is there) is this work's second commit. The queue comes after
  both outside readers.

## What it shows

- **The apps are `apps.names`,** less those that ask not to be listed. The system's own come first, then by
  name in the person's language. The prototype's Utilities group is left out: nothing in the list says what
  would be in it.
- **Typing searches the names** with the prototype's ranking. Finding Web by "browser" needs words that the
  list does not have yet. That is a later step.
- **D175:** the keys act on the list that is on the screen. Once the person has moved the selection, an app
  that is installed waits, and one that is removed stays until the text changes or the panel closes.
- **Return or a click** calls `startApp`, and the panel closes without waiting for the app.
- **A double click** starts the app once. The panel has gone at the second press, which would fall on the
  window behind. The compositor lets it reach nothing, by the rule of a bar's double press: within half a
  second and less than 4 points away.
- **An app that cannot start** has to say so after the panel is gone (ruled):
  - The panel comes back with one line under the field, while T455's hold stands: 5 s at most, and nothing
    pressed since. Nobody has the keyboard then, so it is taken from nobody.
  - A failure that comes later opens nothing. Its line is under the field at the next opening, once.
  - With notifications (T203), it is one of them.

## Kept warm

- The panel's picture, the list, and the names prepared for searching.
- The icons, decoded at one size, the grid's 48 points, which the results draw smaller: no difference to
  see beside one decoded for them, at scale 1 and 2. 37 KB each at scale 2, so 1.5 MB for 40 apps, and
  16 MB at the most: with more than some 450 apps at scale 2, the last by name are read as they are shown.
  With 500, 44 were not read ahead, and the first letter that found eight of them had its last icon after
  454 ms, once, against 133 at the median (M, gh-51540827245: hosted, with a stand-in for the picture helper
  that is slower than it).
  - They are read while nobody sees the panel, from a second after it is made, and only while no icon that is
    shown is left to read. Each once: then nothing runs, until an app comes or changes. At another scale all
    of them are read anew, and the pictures of the scale before go.
  - What it costs once, of one processor, with the base's own helper at 96 pixels, two at a time (M,
    2026-12-24, one run on a desktop machine of 24 processors): 0.28 s for 40 PNGs, 0.45 s for 40 SVGs, 4.4 s
    for 500 of both. By the clock 0.1, 0.2 and 2.0 s, at the helper's lower priority. Not measured on a laptop.
  - Before that, each app's icon was decoded the first time it was found, two at a time and at a size of its
    own: with 500 apps the first letter's last icon came after 177 ms at the median, and after 48 ms, with its
    results, once they are read ahead (M, gh-51530335653: hosted, with a stand-in for the picture helper).
- Not kept: files, and anything that needs a process of its own. They come with T143.
- The blur of what is behind the panel cannot be prepared. The compositor makes it for the first frame with
  the panel in it. Without a graphics card, on hosted runners with a display of 1200 by 800 at scale 1 and
  the blur by rows (T1061), it does not cost a refresh (T1068). Thirty openings each:

  | From the key to the screen | with the blur | with the blur off |
  | --- | --- | --- |
  | arm64, 40 apps | 17.2 ms at the median, 17.7 at the most | 17.3 and 17.7 |
  | arm64, 500 apps | 17.3 and 17.6 | 17.2 and 17.6 |
  | x86_64, 40 apps | 17.2 and 17.7 | 17.1 and 17.7 |
  | x86_64, 500 apps | 17.2 and 17.8 | 17.3 and 17.8 |

  The compositor draws a frame, at the 95th percentile of those that open and close the panel, in 4.5 ms
  on arm64 and 7.2 ms on x86_64, against 1.4 and 1.3 ms with the blur off. Not measured: at scale 2, and
  with a graphics card.

## How it is measured

- **From the key to the picture, in the compositor alone:** from the key event's own time to the page flip
  of the first frame with the panel in it. The control socket gives the last ones. No capture is needed, and
  it can be read on any machine.
- **From a letter to its results:** from the key to the last frame that it changed, by the compositor's count of frames.
- **With 40 and 500 apps.** Without a graphics card on a hosted runner. With one on the test PC, by the
  base system's coordinator, with one command: `kit/tests/bench/launcher_lab.py`.
- **Targets,** from the design: one frame at the median, two at the 95th percentile, for both. The key meets
  them. A letter does not yet, without a graphics card: the first one's results are there at the third
  refresh, a later one's at the second at the median and the third at the 95th percentile.
- **The letter and its list could be one frame,** and are not (ruled, T1506). The renderer would have to
  hold the frame after a key until the app has answered, a few ms at the most, as a patch of ours; the
  letter would then come with the list, later than it does now.

## The order

1. **The compositor:** the key, the surface kept back, the closing, the table above, and the times. Checked
   with a small test client. It takes a key, so both outside readers read it before it merges.
2. **The framework:** `launcherSurface` in the declaration and `launcher` in the piece file, and the reader
   of the feed in a small package of its own, `desktop/apps/shell-feed`, since two parts now use it.
3. **The part,** `desktop/apps/shell-launcher`: the prototype's field, grid and results, its logic in controller
   hooks, with canvas entries over fakes. The program then has two surfaces, so it stands on T808's step 2.
4. **T455's first landing,** and with it the panel that comes back for such an app, which needs its hold.
   The shell asks with `{"launcher":"open","opening":3}` on the feed, the one thing it can say there: for an
   app that was started at that opening, and once it has read that the panel is closed. The panel comes
   with its next picture, so that the line is in it.

## The checks

Under our compositor, each seen to fail first:

- **Opening and closing:** the key, Escape, the key again, a press outside, which reaches no window. The
  window that had the keyboard has it again. The key held down opens it once.
- **The first letters,** typed right after the key, are in the field and in no window.
- **Each row of the table above,** the last with a part that leaves the launcher out for good: the program
  is ended once, and at the next presses only a line is written.
- **Kept back:** no frame while nothing changes. A change of scale, size, look, text size or apps is in the
  first picture of the next opening. With the key before the change is drawn, one old frame at the most.
- **Locked, or a system prompt has the keyboard:** the key opens nothing and ends nothing.
- **Starting an app:** it is in front with the keyboard. One that cannot start brings the line back within
  the hold, and not after it.
- **D175:** an app installed or removed under a selection that was moved.
- **The times** of the section above, printed by every run.
