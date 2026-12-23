# The launcher, first step: the installed apps (T972)

**Status: a proposal, 2026-12-23, for the kit coordinator. Nothing is built.** The form is the
owner's choice ([D99](../../../decisions/D099-one-launcher-apps-and-search-in-one-panel.md)),
its details are in [app-grid.md](../../design/app-grid.md), section 9, and the rules for results in
[launcher.md](../../design/launcher.md). This page is about how it is built.

**(R)** was read in the code, **(M)** was measured, and the rest is proposed.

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
| **C. Drawn before, shown by the compositor** | the next refresh, by design. To be measured | go to the launcher | the panel opens |

I propose C. The owner asked for "speed speed speed" (D174), and A cannot give one frame: the key goes
to the shell, which draws, and the picture comes back. C also needs no queue for the first letters.

**What it costs:** the surface's buffers stay, 4.4 MB each at scale 2 (worked out, not measured), and
the compositor has a rule for one surface that is not like the others.

## The key

- **Command-Space, heard by the compositor** in `key_input`, beside the volume keys. No app gets it. Held
  down, it counts once. The key is one constant, as the owner has not chosen it yet.
- **Which surface it opens** is said in the program's piece file, which is root's:
  `launcher = launcher`, the surface's name. No app can claim it.
- **It is a press of the person's:** a token made before it opens nothing any more (T511).
- **On the feed, the shell is told** `{"launcher":"opened"}` and `{"launcher":"closed"}`. It is told after
  the fact, and is not asked.

### Closing

- **The key again, or a press outside:** the compositor takes the panel away at once. As with a menu, that
  press does nothing else.
- **Escape on an empty field, or an app started:** the shell asks. It sets the surface's `keyboard` to
  `never`, and the compositor takes it away.
- **Then it is made ready:** the shell empties the field, draws the grid, and sets `keyboard` to
  `whileShown` again. That says "ready to be shown".
- Both use what a surface has today (R). They go over the same connection as the request for a token, so
  the order holds: the token first, then the closing. The feed is another connection and could overtake it.

### When the shell does not answer

| The desktop's program | What the key does |
| --- | --- |
| is busy, or hangs | Opens the panel as it was last drawn. The key and a press outside close it. Letters wait, and what was typed before it closed starts nothing. |
| is between two runs | It is remembered. The panel opens when it is ready, within 5 s and if nothing else was pressed. The program is back in about half a second (456 ms, M, T809). |
| runs, but left the launcher out after five errors | The line on the feed makes `<Part>` try again. |
| still has no panel 2 s after the key | The compositor ends the program, which starts again. Once a minute at most. |

The last row is the one that keeps the key from doing nothing for good. It costs a bar that is gone for
half a second. A program that hangs for good is T809's step 4, which this makes more useful.

## The surface

- **`aboveAll`,** so also over a full-screen window, with the keyboard while it is shown.
- **In the middle of the display,** as D99 says for a key. There is no dock on `main`. When there is one,
  its button opens the same surface above it.
- **One addition to the framework:** `align="center"` with no edge, for a surface of its content's size in
  the middle. Today no edge means the whole display (R), which would be a large surface to keep drawn.
- **560 by 488 points,** the same for the grid and the results. No motion, and nothing changes under the
  pointer.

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
- **An app that cannot start** has to say so after the panel is gone. I propose that the panel comes back
  with one line under the field, only if nothing was pressed since. With notifications (T203), it is one.

## Kept warm

- The panel's picture, the list, and the names prepared for searching.
- The icons, decoded at one size: 37 KB each at scale 2, so 1.5 MB for 40 apps and 18 MB for 500. With many
  apps, only those of the first pages are kept.
- Not kept: files, and anything that needs a process of its own. They come with T143.
- The blur of what is behind the panel cannot be prepared. It is measured by itself.

## How it is measured

- **From the key to the picture, in the compositor alone:** from the key event's own time to the page flip
  of the first frame with the panel in it. The control socket gives the last ones. No capture is needed, and
  it can be read on any machine.
- **From a letter to its results:** from the same event time to the first frame on the screen that has
  both the letter and its results, with the framework's record of drawn frames (as `key_delay.py` does).
- **With 40 and 500 apps.** Without a graphics card on a hosted runner. With one on the test PC, by the
  base system's coordinator.
- **Targets,** from the design: one frame at the median, two at the 95th percentile, for both.

## The order

1. **The compositor:** the key, the surface kept back, the closing, the table above, and the times. Checked
   with a small test client. It takes a key, so both outside readers read it before it merges.
2. **The framework:** the middle of the display, `launcher` in the declaration and the piece file, and the
   reader of the feed in a small package of its own, since two parts now use it.
3. **The part,** `kit/apps/shell-launcher`: the prototype's field, grid and results, its logic in controller
   hooks, with canvas entries over fakes. **This is where T808's step 2 is needed,** as the program then has
   two surfaces. Steps 1 and 2 do not wait for it.
4. **T455's first landing.**

Before step 1, a trial on a hosted runner gives A and C side by side, from the key to the picture. If C is
not clearly better, A is simpler, and I say so.

## To be ruled on

1. C, a surface that the compositor keeps back.
2. Ending the program when the key has shown nothing for 2 s.
3. The panel coming back for an app that could not start.
