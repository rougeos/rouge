# The compositor's check

How the compositor is checked. Building and running it are in [its README](../README.md). Moved from
there (T2268).

## Check

Without a screen, on any Linux build machine with Mesa (for llvmpipe):

```sh
cargo build --profile checked --features test-hooks --bins --examples
python3 -I test/headless-check.py --target target/checked   # both renderers; --renderer pixman|gles for one
```

A new step is a file of its own in `test/steps/`, with its time in it; the head of
`test/headless-check.py` says what the file holds. The steps written in the check itself stay there.

`--only STEP,...` runs some steps; `--shard K/N` runs the K-th of N parts of the (renderer, step)
pairs, shared out by each step's measured time (`STEP_SECONDS` in the script, or `SECONDS` in a
step's file; every pair is in exactly one part). `--slices S` runs the part in S slices at once, each a
process of its own with its own folder, compositors and sockets (T1394): a step waits far more than it
works, and four slices kept a runner's four processors 15 to 45 % busy. The steps in `QUIET`, which hold one
time of a frame against another or look in the middle of a short fade, run by themselves after the slices, for company makes them red. So a step that
judges a small difference of times goes into `QUIET`. A slice that ends before its end is red as a whole
(`FAIL slice 3/8.2 ended early, in gles stuck`), whatever it had passed until then. Each step prints its time, with its fixed sleeps, its polling pauses and the
pictures it decoded, and the check ends with the steps sorted by time and the steps a failure came
from. A traceback that Python prints without raising (from a finalizer or a thread) is printed
whole and fails the step it came in, so a real one cannot pass unseen beside every check passing
(T578); a test client's pipes are closed before it ends, so the clean-up prints none.

What the compositor works around in its libraries (Smithay's popup grabs, so far) is listed in
[docs/upstream.md](upstream.md), each row with the checks that say whether the workaround
still holds: read it again at each move of a pin. Reporting any of it upstream is the owner's
call each time.

`checked` is the release profile with overflow checks on, so that arithmetic that would wrap in
the product panics in the check instead.

It starts the headless backend in a runtime folder of its own for each renderer. Then, through the
control socket only, it checks:

1. An idle compositor draws its first frame and then none for a second.
2. A small client's window is listed with its title, app id and size, and has the keyboard.
3. The picture holds the window's color where the window is listed, the background around it, and
   black in the screen's four corners, which the desktop rounds with nothing asked (T431).
4. With the window open and idle, no frame is drawn.
5. The window goes with its client.
6. A control client that asks for pictures and reads nothing does not stop the desktop: another
   control client gets `frames` answered within half a second, an animated window keeps getting
   its frame callbacks, and the stalled client is dropped.
7. SIGTERM exits 0 and removes both sockets.

Then, with a scripted client (`examples/probe-client.rs`, one command a line on its stdin), the
findings of the review before the compositor entered an image (task T239), each step named after
its finding: windows unmapped and mapped again, configures answered, popups and their grabs
(a client with no input of its own cannot take a grab, and the focused client keeps the
keyboard), presentation feedback on a window's first frame, the pointer's focus on a window
opened under it, frame callbacks through injected render failures
(`ROUGE_COMPOSITOR_TEST_FAIL_RENDERS=N`, honored by the headless backend only), a grab refused
for a serial from before the user moved to another client (clicks and keys sent through the
control socket's `test_click` and `test_key`, which answer only when the headless backend is
started with `ROUGE_COMPOSITOR_TEST_INPUT=1`), the control
socket's limits, and options out of range refused.

Then the shell's processes (task T241): the probe started by the compositor as a shell process
(`--shell '<probe> --connect <socket>'`, which takes its commands on a socket of the check's,
since its standard streams are the compositor's). An ordinary client is not offered layer-shell
and the shell process is; a background under a window and an overlay over it, in the picture;
a top bar's exclusive zone keeps a maximized and a new window below it, and the maximized window
grows back when the bar goes; an exclusive-keyboard overlay takes the keys, keeps them through a
click on a window, and gives them back when it goes; a shell process killed five times in a row
is started again each time, after a longer wait, while the compositor answers and a window keeps
its frames; a menu bar's space is held through the restarts (a window maximized in the gap goes
below it, and nothing moves when the bar is back) and released when the process is left stopped;
a shell process that exits 69 is not started again and its last line is in the log; and on the
compositor's clean exit its shell process ends.

Then the connections (task T609, step `connections`), with limits of 150 and 256 on the compositor's
descriptors: the compositor raises its own limit and its shell piece has the first one; of 188
connections of one process 128 are held and 60 closed, and another process's window opens beside
them; with 300 connections asked by three processes the compositor stops at 192 descriptors, a window
keeps its frames, a shell piece that ended is started again, and a client that connected meanwhile
has its window once there is room; and the same with no descriptor to be had at all. And what
clients' buffers hold (step `buffers_held`), with a limit of 4,096: a client that keeps 1,500 pools
is let be, and one with 2,500 buffers of one pool, which is one descriptor; one that goes on past the
ceiling, with pools, with buffers whose pool it destroyed, or with buffers that only its surfaces
still hold, is disconnected and told so, while the other windows stay and a new one opens; and one that is quiet just
under the ceiling is disconnected when a connection finds no room; an app in a sandbox counts as one
with all its processes. Buffers from the graphics card are
not offered headless, so their count is not checked.

Then the apps in a sandbox (task T609, step `sandboxed`), with a stand-in for the sandbox written on the
wire: an app is known by what its sandbox said while its window claims another id, also after the
program that told of the sandbox has gone; the shell's piece, a program of the person's and an app
are each offered what the table says, which the check writes down a second time; an app that binds
the manager by its number is refused; once the sandbox closes its end (a pipe's writing end, its
reading end, a socket) nobody new is taken and the app goes on, and waiting for it takes no time; a
sandbox's socket that is made to block again, and one that is shut down; an id that is none in seven
ways; two instances of an app, each known as itself; 512 connections and 256 sandboxes for one app,
while another app and one with no id open their windows; 256 together for those with no id; the ends
that are refused, each with its line in the log; and the protocol's errors. `zwp_linux_dmabuf_v1` is not
offered headless and not compared. A program of the person's and an app that bind one of the shell's
globals by its number are refused.

Then an unused machine (task T764, step `nobody_there`), with two pieces of the shell, one that asks
and one that shows a film:

- each kind of request is told once after its time, not before, and at the first input again: the
  pointer, a key, a click, a scroll, fingers on the touchpad (the check's stand-ins for devices);
- a window that opens, takes the keyboard and goes is no input;
- the timer's wake-ups are counted while keys come every 50 ms, and after everyone was told;
- a key that waits while the loop is held past the time asked for: the person who is back is not told
  gone;
- the film holds back the ordinary request and not the one for input alone; covered, hidden, asking
  no longer or ended with its program, it holds nothing; one that starts with nobody there tells
  nobody that someone is back; one that was never shown holds nothing.

The rule itself, on a clock moved by hand, is in the unit tests. Not checked: a real device's events
(`of_the_person`, src/udev.rs, lists them), a real lid, and a real sleep.

Then the session's `READY=1` (task T351, step `session_ready`), with `NOTIFY_SOCKET` a socket of
the check's and `systemctl` a stand-in on `PATH` that writes down what it is asked: a shell process
that gives its bottom zone at 0.4 s holds `READY=1` until then, and a tall window opened at
`READY=1` lies above the zone; one that never makes a surface holds it to the bound (2 s), not
less and not much more, with a warning naming it; with no shell process, with only a painter, and
with one left stopped (it exits 69), `READY=1` comes at once. A piece from a folder with
`shows = no` beside one that shows something does not hold it: `READY=1` waits for the other,
comes with it and not at the bound, and at the bound only the other is named; alone, `READY=1`
comes at once. A piece whose file names two surfaces in `zones` (T780), a bar and a dock, holds it
until both have their zone, whatever a third surface of it reserves, and a tall window opened then lies
between the two; with one of them without a zone it comes at the bound, and the warning names that
surface alone. And a strip whose zone comes after
`READY=1` was sent at the bound (T361, case h): of four windows opened at `READY=1`, the one too tall
for the room left is fitted with one configure, the one that only overhangs the zone is moved in at
its size with none, the one the person moved over the zone's place stays, and the one inside gets
nothing. And with that socket full as the compositor starts (T1739), it answers all the while, and
`READY=1` comes once it is read, one time.

Then a window handled without its app (task T120, stage 1), with a ping delay of 0.6 s
(`ROUGE_COMPOSITOR_TEST_PING_MS`, test input only): a press pings the client, which answers; ten
presses in half a second send one ping; a client that stops reading is marked not answering
within the delay, in the log too, and unmarked by its pong; the interim Control-Command drag moves a window
whose client reads nothing; that press and its release do not reach the app, while a plain press
and a Command press without Control do; a modifier drag at the right edge and at the bottom-left
corner resizes from them; `close ID` sends the polite close. The control socket's `test_drag`,
`test_key` with `state` and `close` are test input only. A modifier move of a maximized window
un-maximizes and moves it (`windows` reports `maximized`).

And apps that are paused as memory runs out (T1485, `test/steps/paused.py`). An app is really stopped, and a
stand-in for the base's guard tells the compositor of it. The messages that the app was sent are counted once it
goes on.

- What waits while it is stopped: movements, keys, scrolls, scales, a close, the lock, a button that is down, its
  open menu, what it copied, a ping it owes, its wish to keep the screen on.
- The guard's line: no socket at the start, one that ends, one that says what is not known.
- The question of the shell's program: what it is told, also behind the lock; which presses count and which do not;
  a refusal of the guard's; what is dimmed; and its program ended while it stands.
- Its program when it does not draw the question: ended after a press, the next one asked with a later number and
  given longer as it starts, and nobody waited for behind the lock. The time between two looks is 0.15 s here
  (`ROUGE_COMPOSITOR_TEST_MEMORY_LOOK_MS`), 5 s otherwise.
- An app that stands still with no word of the guard's is cut off, and its window goes in the same turn.

And no app takes the desktop from the others (T109; README, "What an app may have"). Each is tried with a
program that does it without end, whose requests are written by hand, as no library of a real app would send them.

- `test/steps/turns.py`: 1, 4 and 40 programs that write without a pause. A key is taken, another app is answered,
  and beside 1 and 4 it draws on as before; each program has its turn. And a log that nobody takes: nothing waits
  for it, and what is missing is said.
- `test/steps/shares.py`: as many surfaces, windows, objects, commits that wait and pictures as there may be, which
  goes on, and without end, which ends that app alone, tells it why, and leaves nothing of it. The compositor's own
  memory is read at its highest. The limit for pictures is 64 MB here (`ROUGE_COMPOSITOR_TEST_PICTURES_MB`), and the
  mark for all apps together 2 MB (`ROUGE_COMPOSITOR_TEST_HEAVY_MB`), which it is past from the start.

Then the painter (task T120, stage 2 (i)), with the test painter (`examples/test-painter.rs`, a
shell process that hands over plain colored pieces made in code and can be told to misbehave),
each check naming its point: an ordinary client is not offered the painter's global; a hello with
nothing shown switches at once; the pieces shown with `test_piece` (test input only) are placed
where asked; the painter killed and started again leaves every picture unchanged (three pictures
compared byte for byte); each violation (a piece of the wrong size, over its bound, for a serial
never asked, with bad numbers; a bad set name; a flood of hellos; a second bind) is a protocol
error with its code, one log line a time, and the painter is started again; a pool made empty
under its piece, 96 times by 24 painters, is a protocol error each time and the compositor's
memory does not grow; before any piece the fallback is drawn; a new painter replaces the old one,
whose late answers are ignored, and its set comes all at once (pictures every 100 ms show no mix);
a set of which every piece is refused, and one whose painter then names the set shown, leave the
one shown; one refused picture, one late picture and one the store has no room for (T867, over a
set shown and as the first set) each leave the set to come in whole but for that one, and a piece
shown afterwards is painted; a late picture is used when it comes, a refused one is asked for once,
also when it leaves the screen and comes back; with 120 titles asked and none answered a button is
painted at once; with 42 titled windows (51 pieces, over the 48 asked for) the front window and the
pointer are painted (`painter_front`); a painter that destroys its link
and binds again, and a replaced painter that binds again, are each `already_bound` (the new
painter's set comes in untouched); with 40 pieces shown and the first 32 answers failed, the last
8 are asked and placed on a still screen; a second answer to a question is dropped, and a piece
for a serial asked of an earlier painter is `unasked`; and once nothing is shown a new set asks
for nothing.

Then shadows and corners (task T120, stage 2 (ii)), by picture, with the test painter's pieces
(a band reaching 24 points when active, 12 when inactive; a 12-point corner): a window with no
radius has square corners and no shadow; with one, the pixels outside each of its four corners
are the background's and those inside its own; the active window's shadow reaches 24 points and
no further on all four sides; an inactive window's is the inactive piece, reaching 12; a maximized
window gets nothing (its corners are its own). Then the frame time with six framed windows,
drawn in full (`bench`, test input only), against a p95 bound per renderer
(`FRAME_P95_BOUND_MS`).

When a frame time is judged (T586; `judge_frames`, the same for every scene that has the bound):

- **Inside the bound it is a PASS, whatever the load.** Load can only add time to a frame.
- **Over the bound it is a FAIL, unless the load can be the reason.** Then it is UNJUDGED, which is
  not a pass. That takes both: a loaded machine (less than one free core, or the compositor's main
  thread waiting for a core more than a tenth of the time), and other programs that ran for at
  least as long as what must come off the slowest frames for the p95 to be inside.
- **The line shows what it was judged on:** the p95, the bound, the free cores, the wait, how long
  other programs ran, and, over the bound, what must come off.
- **The wait alone does not mean load.** With OpenGL ES in software the compositor draws on every
  core, and its main thread waits mostly behind its own drawing threads. The scene with one window
  fullscreen waits the most (2 to 20% of the time on hosted runners, the others 1 to 3%); why is
  not known.
- **What it can get wrong:** a machine more than five times slower than usual, for a reason that is
  not processor time, is a FAIL.
- **On a hosted runner** (run 51314101186), the scene that waits most, six windows with one fullscreen
  on OpenGL ES, is judged and passes: p95 3.09 ms, the main thread waiting 11% of the time (about
  29 ms) while other programs ran 0 ms of 260.

Then the corners against the curve itself (T377, T563, `corners_any`), on both renderers at 1, 1.25,
1.5, 1.75 and 2: every pixel of a corner's square is the window's color times the design's curve at
the output's own pixels, over what is behind, within 4 of 255. For a window shown through a viewport
(as our own apps' are), the same half off the output, one with a plain buffer, one that is all
material, an opaque one with its corner over that material, and one shown while the scale goes from
2 to 1.5. On OpenGL ES again without its rounding program (`ROUGE_COMPOSITOR_TEST_NO_ROUND_PROGRAM`).
Seen to fail before T563: on pixman every window through a viewport was square, and a plain one was
soft at the fractional scales. `corners_review` has the subsurfaces, the window that stopped
answering, the changes of geometry, their damage, and a window with no painter, on both.

Then a window whose next buffer, the same size and through shared memory, has transparency where the
last had none, or the reverse (task T796, step `buffer_format`), on both renderers, plain and rounded:
a point in its body and one inside its corner's square are as its new buffer says. What a see-through
window looks like is read from one that is see-through from its first buffer.

Then server frames (task T120, stage 3), by picture and by `windows`, with the test painter's
styled pieces (each kind and state its own color, `--styled`): a probe that asks server side gets
a frame with its bar above its content, and one that asks client side gets none; the bar's
ground, three buttons on the left and the title where expected; the shadow around the bar and the
content (24 points and no further) and the frame's four corners rounded; the inactive pieces when
the focus is elsewhere, the inactive shadow reaching 12 points, and the active ones again; a drag on the bar moves the window and the app sees no
press; a drag just outside the right edge, and on the bar's top edge, resize; a double press on
the bar zooms with the bar inside the output and the frame square with no shadow, and a second one gives back the place and the size;
the zoom button zooms and back; with no dock the minimize button is drawn disabled and a press on it shows
nothing and does nothing; a held button shows its
pressed piece and a release outside it does nothing; the close button sends close; a window whose
app does not answer is moved and zoomed by its frame, and its close is only logged; the painter
killed changes nothing on screen; at scale 2 the pieces are where expected; with no painter the
frame is the fallback (gray buttons, no title), its buttons visibly paler when another window
has the focus; a window asking through KDE's protocol gets the same frame, and none when it asks
for client side; a window that is hidden and shown again has the frame that its app asked for
last, by either protocol, also while it was hidden or maximized meanwhile; and the frame time with six
server-framed windows, with the same bounds and judged the same way.
What the bar is behind them has a step of its own (T828, `bar_grounds`), over plain colors: our
windows' fill over the blur, light, dark and tinted, with neither the window's content nor its
shadow in it; the opaque color with the blur off, and the wallpaper's even color under the fill
when the blur fails and past its caps, where 32 apps' own materials keep theirs; what is under the window showing through; the corners; and no blur at rest.
Whether that bar is dark for an app that says nothing has one too (T1534, `bar_tone`), by pictures and by the
`windows` report's `top`: a light and a dark app, each known after one read of its first rows; a change while it runs,
and two a second apart; nothing read while it draws below those rows, nor while it draws there without a pause, when
the bar stays; one that opens white and turns dark; one that is dark below its first rows only; an app that stays
light though the setting is dark; an app that says what it is and one with its own header, never read; one hidden and
shown again; and, with the card's renderer, no answer at all: the bar has the setting's tone, frames go on, and it
is asked again.
Then a window's shape (task T120, stage 4, `shapes`), by picture and by `windows` (its `shape`
field): set without a commit changes nothing, and at the commit the radius, drag region and
controls are current; the buttons at the place asked; the corners cut and the shadow around; a
press in the drag region moves the window with no press to the client, and one outside it is the
client's; the resize band outside the geometry; a double press in the region zooms, the maximized
window square with its buttons still drawn, and a drag there leaves the zoom; zoom and close at the
place asked while the client does not read (close only logged), and close sent when it does;
a server-framed window ignoring its
shape; the shape destroyed, unshaped at the next commit; a region and a place outside the window
clipped and clamped; 10,000 sets before one commit costing one recompute; a radius of 33, a
region of 65 rectangles and a second shape object each a protocol error; and the frame time with
six shaped windows, with the same bounds and judged the same way.

Then the material (task T530, `materials`), on three compositors (scale 1, 2 and 1.5) over a
background of one colour, so that each picture is known in advance: light, dark and off, each the
client's tint over the colour with its saturation raised, or not, within 4. The set is pending
until a commit. A rectangle's own corners are cut; the window's corner band shows no blur past the
tint. A popup's material, and six
protocol errors (not whole rectangles, 17 of them, a radius of 33 and of -1, a second object, a
request after the surface is gone). One window whose blur fails every frame turns the blur off
after three failing frames, the clients told; a blur tried again that fails, and then,
made to fail no more, one drawn, and the clients told once: back by itself. A client gone leaves
no picture kept, and a second at rest
draws no frame and no blur. Of eight materials of about an output each, two are admitted and
blurred at most twice a frame, the others drawn without, within four outputs held, and then rest. Two parts side by side show no seam (scale 1 and
1.5), a material over another settles to the blur of the other's tint, a part one point from the
window's corner is cut by its outline, sixteen copies of a rectangle cost about one of them (the
least of a bench's frames; judged on pixman, printed on OpenGL ES), and what binding this global
20,000 times adds over binding wl_compositor as often is at most eight times what 5,000 add, and
50 ms. On pixman, a client
moving its own rectangle is never frozen; a move let go and taken again within a frame, the rule
then freezing, is frozen from its first frame; and a frozen drag held still draws no frame. A
buffer made unreadable under a material leaves the compositor alive and the blur drawn. pixman's
one blur at scale 2 is printed, not judged. On both painters, a window dragged across a
material's edge and inside it for a hundred frames blurs nothing again; a material wholly
covered takes no part and is not counted as turned away; while the blur is off, a minute before it
is tried again, each change on the screen is drawn at once; geometry at i32's ends (an opaque
region, a part, a window geometry) is drawn under the checked profile; and the pixels read by 32
thin full-width materials blurred every frame are printed (reads). Admission, the decision and
the blur's health are unit cases (`cargo test`, `schedule.rs`), with the rectangle helpers at
i32's ends, the try's prepass, the unfit pictures dropped first and a picture of another region
stale (`blur.rs`).

Then a material that moves (task T1512, `material_move`), on three compositors (scale 1, 1.5 and
2): a nearly clear window is dragged over another as large as the screen with a material and a
shadow of its own, over colors as far apart as colors are, so that a shift of one pixel shows. On
both painters: a place of the screen looks the same blurred for a window here and for one 7 by 5
points on, and three places reached by a drag look as with a window put there, each within 3
levels of 255; by each side of the output the blur has that side's own color; half a second after the drag the whole output is the same to the byte as with no
drag, with the same memory held and no frame more; a window behind that changes in mid-drag is
seen blurred in the one frame that shows it. On OpenGL ES: a drag of over 40 frames makes one or
two blurs; a small window's wide picture is made again as the drag nears its end; a window behind
that changes at every step of a drag never costs a wide picture; what changes past the reach of the
window's blur costs nothing until the window comes near; and under a lock that is there at once,
before the wide picture goes, nothing asks for a frame.

Then the material's fill (task T816, `fills`), on three compositors (scale 1, 2 and 1.5), over the
same kind of background. The client paints nothing and tells a color; light and dark, with no tint
and with two, the picture is the tone the design's own code gives, over the blur, within 3. A fill
is the same picture as a client painting that color itself, within 2 of 255, and within 24 in the
corners (printed, not judged, on pixman, and so are the outermost pixels at 1.5, where pixman fades
a client's stretched buffer). The fill's own outermost pixels are the whole color. With its corners
in steps it is whole where it was whole, and nowhere outside the curve. No hole: the blur off,
every blur failing, 34 windows where 32 blurs are admitted (the two left out seen), maximized,
fullscreen, a popup, a layer surface. Maximized and fullscreen with a buffer past the screen, the
fill, and the blur alone, reach the screen's corner and are round only at the part's own. A stopped
client's window takes a new tint. The fill is pending until the commit, and can be taken back; at
rest, no frame. Eight windows of the largest corners under a new tint, the blur off, are all smooth
in the end; under an opaque window none keeps a picture on pixman. A new color is one new look, with
a tint and without. Eleven round parts one over the other fill each of their pixels once, and none
beside them, nor outside a window's curve. Sixteen round parts with a new color at each frame, then
20,000 colors, leave the compositor answering (its times printed). A killed client leaves no fill.

And what a see-through color has behind it with no blur (task T1608, `even_color`), at scale 1 and
1.5 over the desktop's gradient, with 32 small surfaces of the shell holding every blur there is. A
window's fill, light and dark, a client that paints its own color and its menu are each one even
color, within 2 of the wallpaper's mean there with its saturation raised, over a window of blocks of
color that would show sharp. It is within 2 of the mean of the window's own blur over the wallpaper
alone. Moved across the screen the color is that of each place, by at most 3 levels between two places
55 points apart, its corners with it. Full screen has it too, a window that closes keeps it in its
last picture, at rest there is no frame, the client is told nothing, and with room again the blur is
back.

And the fill with the wallpaper the compositor draws (`fill_wallpaper`): the tint is the gradient's
own mean, an opaque fill is the tone the design's code gives for it, light and dark, at scale 1 and
2, and with no wallpaper there is none. `--pictures DIR` keeps the display with one window that is
all chrome, tinted and not, to look at; the workflow keeps them beside its log.

And a popup's exit (task T769, `popup_exit`), each part on a compositor of its own. With the fade
held at its start the picture is the one with the popup open, within 2, for an opaque popup and for
one with a material and its fill, at scale 1 and 1.5. Held at 53 and 100 ms it has the curve's
share of the popup and its size, on each of the four edges; with reduced motion, its full size.
Left to run, it draws frames for about a quarter of a second and then none, and the screen is byte
for byte what it was before the popup. A submenu and its menu gone one after the other, and in one
batch, are both still seen in their places; meanwhile a press and a key there are the window's. The
picture moves with the window, and is gone with its client. A menu that a press on another app
dismisses is seen leaving before its client destroys it, and has one picture, not two. A popup that
is asked for again on the same surface and never shown has none. A popup that never asked, or took it
back, is gone in the next frame. Twenty in one batch leave twelve pictures, and four from a window
behind; three of 700x500 leave one. A popup made small as it goes counts for its material as it
was shown. A window unmapped under its fade leaves no picture held, with no frame to come. One over
the edge of two screens has one picture. An app drawn smaller has none. A client killed with its menu open leaves none, and one that cut the menu's pool before it
destroyed the menu is ended alone (T588's case, met as the picture is made). An exit the protocol
has not is a protocol error.

With the log at its loudest, what is typed is not in it, open or locked (`typed_log`, T1516).

And the lock's password (T1516), in two steps, with a stand-in for the account service (`Accounts`) that does what
`os/accounts/src/check.rs` does with a connection and a request, its silences and its closings too:

- `lock_password`, on both renderers: the key locks, the dots, Backspace, Escape, a wrong one and the right one. While
  it is typed the whole memory of the compositor is searched for it, as text, as the keys' symbols and as their codes:
  it is in the block alone, and once it is sent, nowhere. The menu, the window and the log have nothing of it; the
  menu is told of Caps Lock once the screen opens. Then dead keys, by the machine's own table
  (`/usr/share/X11/locale`, which it must have), beside a file and a folder of the person's that say something else,
  and in a language that has no table. A key that gives two characters at once gives both.
- `lock_check`: a "right" that comes after the event of a sleep, another session in front, Escape or the limit opens
  nothing, and one that takes two thirds of the limit opens. The menu's piece orders the lock all that time and after
  it, which does nothing without a press on it; one press gives one order, also a refused one. A "right" that comes
  with `ready` is no answer, and what was typed is not sent past the limit. Each other answer has its sign, and so has
  a service that closes, says something else or says nothing. That of a lost check stays when the service is back.
  With no service, one that refuses us, and one that has not said `ready`, neither the key nor the menu locks. A
  service that goes while the screen is locked is found again. A piece that orders the lock and closes its feed, with a
  system key in the compositor's hand, locks after that key. With no place for a password in memory the cover says that
  none can be checked. With its memory shut, another process of the same user is refused it, and its map.

A session that is behind another one has a step of its own, `session_behind` (T2314): ten apps, the bar and the
stand-in that draws the locked screen, with `test_lock` in the place of a second session. No picture is made and none begun;
every app that draws all the time goes on at one word a second, all in one wake-up of ours; once nobody asks there is none; each
app is told that nobody sees it, one that opens behind too; the login service is told at once; and back in front the first
picture is timed. On a virtual card, with two real sessions, `test/shown-check.py` counts how often the kernel wakes it.

The sign-in screen has a step of its own, `greeter` (T2326; `test/steps/greeter.py`, whose head lists the faults that
were seen), with the same stand-in as the service's other socket: the list and its changes, who is chosen, each end of
a sign-in, one that is given up, also while its connection is still being made, and the limit that begins anew at each
step, but not once it is over, and at no step twice. The longest list that the service can say is heard.

Not checked there: the limits themselves (each is 1.5 s), a sleep in the middle of a check (the limit counts it by
the clock that goes on), and what the image's own file rights add.

And the lock (task T1360), in four steps, each started as on a screen, with a permission:

- `lock_table`: each cell of the page's table that has no password, sleep or lock program in it. What an
  event makes of a stage, at once, and whether the window has the keyboard then. The two moves end by the clock alone.
- `lock_input`: one of each thing a person can do reaches a window while it is open, and none of them from the
  order on, while the cover comes and under it. What was held, a menu, a drag and a window's move end. A key pressed
  before the lock or during it is in no keyboard enter after it. A window and a layer surface that come under the
  lock wait. A token from before it opens nothing, nor does a press on the bar. An order while an app opens.
- `lock_line`, on both renderers for the first part: the check itself is the program that draws the locked screen. What
  it is told and offered, the first locked frame, a password, the presses, a menu, the cover in its place; then it dies,
  stands still, falls behind, is put aside, says what it may not, leaves a client behind, has a second screen, a sleep
  with it, without its answer, and with a key between the two, and a main screen that leaves while dark.
- `lock_cover`, on both renderers: over a red window that draws all the time, then over one that has stopped
  answering, the cover is whole within its time, and from then on no pixel is anything but the cover's. No frame
  is drawn under it, and no material is blurred. The pointer goes with the order. The desktop is the same after
  it, to the pixel. Then at scales 2 and 1.5, and the shrink way.
- `lock_starts`: with no permission, `none`, a good one, one that has passed, one too far ahead, and something else.
  Killed while open and while locked. What it starts has no `CREDENTIALS_DIRECTORY`. `--start open`.

A permission that lapses before the session is in front is a unit test: without a screen a session is in front
from its start. The lock over a real change of terminals was tried by hand on a virtual card (T1360's log).

And a window's exit (task T1116, `window_exit`), the same way. With the fade held at its start the
picture is the one with the window open, within 2: a plain window, one with a server's frame, and one
with round corners, a shadow, a material, its fill and a popup, each both destroyed and with its
picture taken away, at scale 1, and the last way at 1.5. A popup destroyed after its window, in the
same batch or a frame later, has no picture of its own.
Held at 53 and 100 ms it has the curve's share and size, and its full size with reduced motion. Left
to run, it draws frames for about a quarter of a second and then none. Of three windows two go and are
seen where they were; meanwhile a press and a key there are the window's behind, and a new window is
in front. Shown again, a window has no picture over it. One that the screen's edge cuts is drawn up
to that edge as it shrinks. At once, each with its reason: a client
killed, a window wholly covered, a full-screen one. Ten in one batch leave four pictures, three of
500x400 on 800x600 leave two, and a hundred in a row never pass the bound. On a second screen it leaves
there and not on the first, and an order to lock ends it. With `--pictures`, a window leaving at five
moments.

And its entrance (`window_enter`), with `ROUGE_COMPOSITOR_TEST_ENTERING=1`. Held at 40 and 100 ms it has
the curve's share and size, and its full size with reduced motion. Held past its end it is the window at
rest, within 2, in the same three forms, at scales 1 and 1.5. Left to run, it draws frames for about a
third of a second and then none, with one blur of its material. Held at its start, where nothing of it is
seen, a press and a key are its own. What it draws anew on the way is seen. Closed on the way, it leaves
from there. A full-screen window comes at once, and so do two of six that open together. With
`--pictures`, a window entering at five moments, and at rest.

And of a large window at scale 2, on pixman (`large_window`; T2439): on its way to the dock and back, held at
53 and 100 ms, a column and a row of the screen's pixels are those of a small window at that moment, its
picture holds a quarter of its pixels, and each pass draws no more than the window's place again. Of two such
windows the second goes at once.

And the two with a screen's desktops that move (`row_windows`; T629). The same is done with and without
the animation, and once the row moves the pictures are the same, within 2, half way and at rest again: a
window opened and one closed, then the row, by the check's order and by the key; and the row, then a
window opened and one closed, on both desktops and under the fingers, whose swipe is then cancelled; and a
window grabbed on its way in that the row takes along. Each comes or goes at once and says why. So does one
closed before a frame has the row at rest. The windows of a screen beside enter and leave meanwhile, and
one of them that reaches over is seen there as at rest.

Then the outside reviews' round on the shape (`shape_review`, each check naming its point), each
part on a compositor of its own: `set_controls` and a window geometry at the limits of an int, the
compositor answering and the buttons inside the window; a region of negative, huge and empty
rectangles with subtracts, reported as effective; a 1x1 window with no buttons; a subsurface's
own commit shrinking the window and the buttons following; a geometry starting at (12, 8) and the
buttons and the drag region placed from its origin; the right button, a press with another button
held, a popup over the buttons and a popup's grab each left to the client; no radius while
maximized, the radius bounded by half the smaller side, an explicit 0 square; a commit that changes
nothing recomputing nothing; `gone` after the toplevel is destroyed and a new toplevel on the same
surface starting clean; subsurfaces at the limits of an int; a 1x1 surface with an empty input
region and a geometry of 4000x4000 getting no buttons, a press there reaching the window beneath,
and our bar as wide as the surface; a geometry starting at (70000, 0) still hit at its surface;
and a client asking to switch between our frame and its own without committing keeping what it
had.
Then a layer surface's first frame (`layer_first`): a background's first buffer gets its frame
callback and `presented` within three frames; a commit without damage still gets its frame
callback; a background under a fullscreen window gets its frame callback within a second, the
screen idle, at its own deadline (a second after its last), not a fresh second later.
Then what a frame's times tell (task T609, `callback_times`), with every frame made to take 40 ms:
a new surface's callback comes before the frame's end, a window's within 15 ms of its commit with a
presentation time of the pass's start, and a covered window's soon after it is uncovered.
Then the window's mode (task T263, `modes`), each check naming its row of the design's table: every
request in every mode, with what is sent; the zoom button; every order of maximize and fullscreen
and back to the saved place; two requests before one commit; the person's drag out of maximized and
of fullscreen on a client that does not read; the guarantee (output-sized buffers cropped, fullscreen
refused again, after unmap and map, for a new window of the client, lifted by a press); unmap in
each mode; a client acknowledging and committing in each mode, which changes nothing; the toplevel
destroyed and the client gone in each mode, nothing left behind, a new window of the connection
mapping normal within the quiet time; a subsurface at the limits; a fullscreen window over a top layer and under an overlay
one, the overlay keeping the pointer; the backdrop (no client's press, the default pointer, the drag
from it); a popup above a fullscreen window; and the frame time with six windows, one fullscreen.
Then the second outside reading's corrections, each check tagged with its class and the findings it
holds: a geometry or a subsurface after the take-out lifts nothing, and nothing beyond the saved
rectangle is drawn or hit; a 20-point shadow around a fitting geometry lifts the crop; maximize and
back, or fullscreen twice, before a commit save the effective rectangle; a server frame and a resize
follow the saved rectangle; a popup past the crop is drawn and hit; a second window granted
fullscreen and waiting to map, and a mapped fullscreen sibling, are demoted at the take-out; the
client leaving fullscreen after the press, and entering it during the person's move (the move ends
there, the next modifier press takes it out); a modifier key, a press on the bar, a press kept by the
drag, a key delivered and a press on its popup leave the window's flag, a press on its content lifts
it; three refused requests, one reply each and one log line; a fullscreen window at the output's origin, its smaller buffer centered
by an offset that hits agree with; a decoration change on it; a take-out from a far corner of the
backdrop staying on the output; the default pointer over a frame; the usable area shrinking under a
maximized window waiting to map, moving without changing size, and shrinking under a saved place;
and an empty usable area. Then configures outstanding: a client that reads and never acknowledges,
resized by 200 motions or sending 201 maximize and unmaximize requests, has 64 outstanding and,
after one acknowledgement, gets exactly one configure with the latest state; a take-out during
such a storm moves the window at once. Then the third round (the take-out rule): on a client that
answers and on one that has stopped reading, the modifier press takes a fullscreen window out at the
press, before any motion, and it stays out through an unmap and a map before the release; a popup
grab on the fullscreen window does not stop it, and the popup is dismissed; within the quiet time
another app's fullscreen window behind is brought out, a new connection's window that asked to
start fullscreen maps normal and is refused once mapped, a window pressed in since may go
fullscreen, and after ten seconds the other app is granted while the window taken out is still
refused; a layer surface mapped under a still pointer gets the press, and the window's flag stays.
Then the narrow reading of the take-out: a client that leaves fullscreen, plain or back to
maximized, when the modifier keys arrive is flagged all the same and a new window maps normal; a
screen-sized popup grabbed on a fullscreen window (with the Control key's serial) or on a normal
one, answering or stopped, is dismissed by the press, the pointer reaches another window, and a grab
asked again with a serial from before is refused; a normal window of the screen's size above a
fullscreen one does not shield it, and both are flagged.
Then rulings 3 to 5: a client's move or resize request on a maximized window is refused; the client
maximizing during the person's resize ends it, the maximized size standing; a left-edge resize's
last commit after the window went fullscreen moves nothing; an unmap during a resize sends nothing
more and the next map starts afresh; a resize's last configure held back by the bound keeps the
opposite edge through both commits; maximize after a take-out leaves no crop and a press anywhere
counts; a commit before the restore is acknowledged lifts no crop, one after does; an outward resize
lifts the crop; a desynchronized subsurface's own commit lifts it; 200 popup repositions never
acknowledged get 64 configures, then one; a take-out from the far corner keeps the point pressed on
the window; a drag to each edge keeps 40 points of the window on the output.
`--only STEP,...` runs some steps by name, for a quick local run.

Then a window whose app is not answering (D202 point 2, `stuck`), with the styled test painter: a
probe that stops reading, acted on, is darkened, and a spinner at its center turns (two pictures
200 ms apart differ round it); a drag from anywhere in it moves it, the app sees no button but the
press that pinged it, and the three keys typed meanwhile reach it; the layer and the spinner go
within a second of its reading again. A server-framed one: its content darkened, its bar not, and
the bar still moves it. A rounded one: its corners darkened as the rest. Maximized: a drag in it
takes it out; fullscreen: nothing moves. With no painter, a still ring drawn in code; with
`ROUGE_REDUCED_MOTION=1`, one phase held. Then the outside reading's points on it (S1 to S8, in
[docs/window-frames.md](window-frames.md)), and two hundred stuck windows of one client: one
copy of the spinner's cell a frame, and the frame time. That time's bound is the frame's, or, on a runner that drew the same two hundred
windows slowly while they answered, three times what they took then (p95, both), so that a slow machine
slows both and the marks' own cost still shows (T2600). Then the second pass's: the first press
after the timeout is the frame's (a popup grab, a drag and drop), the keyboard back on the popup's
toplevel, a popup made while stuck dismissed, a move asked while stuck refused, a ping whose bind
is destroyed, a client gone before its timeout, a stuck shaped window's close under its popup. Then a
window that shows by itself that its app does not answer (T662): one that says it always and answers
is as any other; once it does not answer, no layer and no spinner of ours, its close sent, and the
rest as before; with the word taken back, from that commit on, our layer and a close that is not sent;
one that stops altogether after it said so; and the same in our frame. Then a new window's first place (T299,
`first_place`), under a bottom strip with an exclusive zone: windows that fit are not resized, and
each one's whole frame, bar included, is inside the usable area as the cascade goes on; one too
tall or too wide is shown at once at the area's top left, 8 points in, asked for the fitted size
(a side that fits kept, the bar counted), and inside the area when it obeys; one that does not stays
as placed; a configure sent, or held back, before the client acknowledges the fitted size carries
it, and one after does not; a client that keeps within its
bounds opens fitted at its first frame; a geometry near `i32::MAX` with a server bar is placed
without overflow; and with a usable area shorter than the bar, a window is placed on the output.

Then our cursors (T312, `cursors`), at 1x, 1.5x and 2x against the test painter's stand-ins (a box in
the name's own color, its hot spot a quarter of the way in, marked by one white pixel): the arrow
over nothing with its hot spot at the pointer; a shape a client names, a near name, and a name with
none (the arrow); the arrow again off the client's window; a resize grab's edge and a move's arrow;
the resize shapes over our frame's left edge and bottom-left corner; the wait cursor centred on the pointer
and turning, progress with its spinner over its disc, and nothing turning once it is another;
and with no painter, still a pointer.

Then the pictures of our cursor theme (T106, D218, `cursor_pictures`), at 1x, 1.5x and 2x, with
the theme in `desktop/cursor-theme` and the probe sending its frames as they are: text, pointer
and progress from a GTK 3 style commit (24 pixels at buffer scale 1), a Qt or SDL style one (48 at
buffer scale 2) and an SDL style one through a viewport, each drawn as our stand-in; an older
name's link the same; a frame of the wait cursor's turn drawn as our spinner, turning at the
display's rate; and drawn as sent: the text frame with one byte changed, the same with its hot
spot two points off (one point off is ours, at our hot spot), a custom cursor; a hidden pointer
stays hidden; a turned buffer is drawn as sent. Recognized or drawn as sent, its frame callbacks
come at the display's rate and the buffer it replaces is released (the outside reading's finding
6). A miss is said once when it changes, not each frame. With the cursor debug mark on, a green
square on a recognized picture, a magenta one on a changed one, and the miss said at info once;
off, no mark. A cursor whose pool is cut before it is read: the read faults, and the compositor
lives on. With `ROUGE_CURSOR_RECOGNITION=off` (and the mark switched on at start: magenta), and
with a theme folder that does not exist, the picture is drawn as sent and the log says so in one
line. A cursor's hot spot moved by a buffer offset (T382): a custom cursor drawn where it asked, a
theme picture recognized at its new hot spot, and offsets at the integer's ends overflow nothing.

Then the window shadow's reach (T329, `shadow_reach`), at scale 1 and 2, with the test painter's
band: the design's reach (59 points) accepted and drawn all the way; a reach over the limit
refused by the painter, and the window has the shadow made in code all the same; and with no
painter, that shadow, reaching no further than its own 16 points. The control socket's
`test_shadow` (test input only) shows a window's shadow piece asked exactly as a frame asks it
(`frames::shadow_key`), and says whether it is painted and how far in from its sides the window's
edge is, in pixels (`reach`): kit's painter check
(`kit/packages/components/test/painter.py`) asks the real painter for every window shadow of the
design's tokens that way.

Then scrolling (T369, `scrolling`), with the probe summing the `wl_pointer.axis` it receives and
the control socket's `test_scroll` (test input only; each event may carry its own time,
`time_us`, so a stroke's speed is exact): the feel read back, T404's curve by default, where a
finger's 60 units at 750 a second arrive as 52.82 points and then its stop, 20 at 250 a second
as 13.21 and 400 at 5000 a second as 682.26, and a wheel's click untouched; set linear, the 60
units arrive as 60 points; at gain 0.5 and `v_half` 750, a stroke at 750
units a second gets a quarter and one at 250 an eighth; a wheel's click (15 points, one step) and
a continuous source arrive as they came; with `top` 2 and `v_grow` 750 (T404), a stroke at 750
units a second gets one and a half times its units and one at 250 1.1 times; values out of bounds
refused, changing nothing; `v_half` set alone keeps the gain; and `"default"` puts the defaults
back. Then a touchpad's hold (T449) with `test_hold` (`{"phase":"begin","fingers":2}`, then
`{"phase":"end","cancelled":false}`; `"device"` names one of the check's touchpads, 0 by
default), the probe holding a pointer-gestures hold object: the global is offered at version 3;
a two-finger hold's begin and end, and a one-finger one's begin and cancel, reach the surface
under the pointer as they came; none reaches it with the pointer elsewhere; a malformed hold is
refused. The touchpad step checks that `test_hold` is refused without the test input.

Then a pinch (T1025, `pinches`) with `test_pinch` (`{"phase":"begin","fingers":2}`, then
`{"phase":"change","scale":1.25,"turn":2.5,"dx":1,"dy":0}` and `{"phase":"end"}`), the probe holding
a pinch object: its scale, turns, travel and end reach the surface under the pointer as they came;
one of three or four fingers reaches none; one whose pointer goes to another window, that a window
mapped on top or a grab takes, or whose surface or client goes away ends there, and no other window
gets anything of it; of two touchpads the latest wins. `glides` has a pinch ending a glide.

Then one scroll distance in every app (T755, `toolkits`), with probes that map a file named as a
toolkit's (`PROBE_MAPS`), each in a folder no system has: each is known as that toolkit, 60 points
of a finger move its content by 60 once multiplied by its factor, as do 20 made of steps of a tenth
of a point, down and across; a wheel's click and a continuous source are untouched; widgets beside
Quick's library are Qt Widgets, but not with its controls or the web engine; the mixed and the
unmarked ones are unknown, and sent what they were before. Then with each read held for a second
(`ROUGE_COMPOSITOR_TEST_TOOLKIT_MS`, test input only): the window waits its 100 ms and no longer,
the control socket answers meanwhile, the client stays unknown once the answer is in, and 40 such
clients at once all get their window.

Then the glide in other toolkits' apps (T755, `glides`), with the same stand-ins and what each gets
read from the probe's log, by the events' own times: after a flick at 3,000 points a second, the
content of a GTK 4, a GTK 3, a Firefox and a Chromium window goes 681.5 points, as in our apps, never
more than 5 off our curve; one stop, at once or 300 ms after the last movement as the README's table
says; each thing that ends a glide, a window that opens over it too, with what is sent and in which
order, and for GTK 3 the pointer that leaves, after which it is sent nothing; a mouse, one finger that
rests and then moves the pointer over the window, and three fingers end nothing; a second flick in
the first's glide is one scroll with one stop; a lift at 50 points a second does not glide; the
screen is not drawn any more once a glide is over; and a window closed in its glide leaves none of it
to the one behind.

Then holds in progress (T449, `holds`), with probes that count what they get and say when a begin
is still open or an event came out of order: two begins in a row (the first cancelled at the
second) and an end with none in progress; the pointer leaving mid-hold and coming back before the
end; a hold begun over no surface with a window mapped under the pointer before its end; a window
mapped on top mid-hold; the surface destroyed mid-hold and a move grab and a menu's grab starting
mid-hold, each read before the touchpad's end (the cancel has come, and the end adds nothing); a
menu opened from the keyboard while the pointer rests on another client's window (neither gets
the hold; that window gets them again once the menu is gone and the pointer has moved); two
touchpads' holds overlapping (the latest begin wins); three and four fingers; a time of 2^64 - 1
microseconds. In each, no client is left with a begin open and none gets an end with no begin or
another surface's hold. Seen to fail: without the menu's `cancel_hold` its check had a begin left
open, and without the menu rule the other window got the hold. A pause of the session cannot be
made headless: the unit tests of `Holds` cover what it does.

Then the touchpads' settings (T370, `touchpad`): read back, all on by default and no device
headless; one or two set keep the others; wrong values refused, changing nothing; `default` puts
them back. What each setting does on a device is in the unit tests (`src/touchpad.rs`, against a
stand-in for libinput's calls).

Then the desktop's rounded corners (T431, `desktop_corners`), under a bar that reserves the top
edge, over a background and a strip at the bottom, on both renderers at 1, 1.75 and 2 and at 1.75
the shrink way:
- with nothing set, all four are round at the windows' 18 points, in the first frame already, and on a
  screen added later; `"default"` is those 18 points again; set back to 0, the picture is the one
  without them, byte for byte;
- on, every pixel of each corner's square is the picture with them off times the curve's coverage
  (a copy of `corners.rs`'s in the check), within 3 of 255 (64 in the shrink way, which smooths;
  there, on pixman, only the top-left corner is judged and the others measured, see the known
  limits). Every other pixel is the picture with them off. The bar is whole; the strip is cut;
- `"top"` rounds the top two only; bad values are refused and change nothing;
- at 1: a maximized window is cut, and a press in the black reaches it; with them on, the pointer
  moved is not a whole frame (`damaged_px`); the scene drawn in full (`bench`) costs at most
  1.2 ms more with them on (MEASURE); a full-screen window has them over it too (T1639), and `drawn`
  says true; the lock's cover is whole, and the desktop it opens onto has them.

The other steps have the corners too, as the desktop does. The ones that judge what a window, a layer or
the wallpaper itself has in the screen's corners start without them (`start`'s `corners=False`, and
`no_corners`, which says why): the corners' black lies over just those pixels.

The menu bar over a full screen app (T1639, `test/steps/full_screen_bar.py`), on both renderers: the wait and
a press before it, the crop with the app unmoved, presses on the bar and on a strip it takes none on, going,
a press in the app, a drag to the top, a menu, an app that holds a grab or leaves full screen and comes back,
the lock, the menu's key, two screens and Reduce Motion. That game mode has no corners over the game, and
that the key brings the bar there, is `game_mode`'s (pixman); that the app's picture is the screen's again
once the bar has gone is `scanout-check.py`'s.

Then the wallpaper (T810, `wallpaper`), on both renderers at 1, at 1.75 and at 1.75 the shrink
way. The other steps run with `--wallpaper none`, so that one known color is behind their windows.
- With nothing asked, the display shows the gradient, within a level of the formula (1.6 in the
  shrink way, which smooths), and its three colors are the ones in kit's background program. The
  reported color is the picture's mean in light. One picture was made; at rest nothing is drawn.
- A window that comes, moves, goes full screen and back, and closes leaves the gradient whole each
  time, with no other picture made. So does a layer over the whole display, as an older image's
  background program has.
- Another scale the exact way keeps the picture; the shrink way makes one of its own size, and
  going back makes one of the display's.
- `--wallpaper none` is the plain color, with no picture and no color. Another word is refused.

And a chosen picture (T1528, `test/steps/chosen_wallpaper.py`), on both renderers, with a program in
the picture helper's place whose pictures say in each pixel where in the original it is from:
- At 1, 1.25, 2 and 1.25 the shrink way the screen shows the picture's middle, unstretched, in the
  right order of colors; it was asked for once, at the pass's pixels. The tint is its mean.
- A second screen of the same size shares it. One of another size shows the middle of the picture
  there is, then its own, which goes with the screen, also while a picture for another size is made. A
  size whose picture fails keeps the one it had. A material's blur is of the picture, also after a
  change.
- A change is a fade (T2930): with the parts 60 ms apart, the old picture is untouched until the new
  one is all there, then each look has one blue all the way down, from the old to the new. With no
  pause made, no frame of a window that draws waits for it.
- Held in its middle, each screen is a mix of both pictures, and so are the tint and a material's
  blur; two more chosen then move nothing, and the last alone fades in after. Its last step is what is
  there after it, the blur too, within one level. From the gradient and back to it the same.
- With reduced motion, locked, under a window over the whole screen and for the session's first
  choice there is no fade. After one nothing is drawn, and no picture but the renderer's is held.
- Nine answers and copies that are not to be shown change nothing, one line in the log each, and are
  asked for once. A file that names no copy changes nothing. A helper that hangs
  is ended by the next choice. A choice that fails while the file names another, of which nobody hears,
  is made when the file is back at it.
- Locked, the picture is made and changes no pixel, and it is there in the opening's first frame. The opening
  does not wait for a slow one. The sign-in screen reads no choice.

The picture helper itself is not in it: its own test is G11 (os/docs/picture-helper.md).

Then the focused window's feed (T431, `focus_feed`): a piece whose file says `feed = yes` has a
feed that starts with `{"feed":1}` and `{"focus":null}`; a piece without the key, a `--shell`
piece and an ordinary client have none, and the piece cannot write to its own. A window that takes
the focus as it opens, its title changed (escaped as JSON), another window, its close are each a
line, and the same state is never two lines in a row; a popup or a layer surface taking the
keyboard is none. A window unmapped while a layer surface has the keyboard is no longer the focus,
and mapped again it is; the keyboard on a window that is not mapped (the check's `test_focus`) is no
focus. Control characters, separators and bidirectional controls are taken out,
and a title of 600 characters is cut to 512. 10,000 titles set by a window without the focus build
no line (the control socket's `feed` counts them), and by the focused one a line a turn of the loop
at most; 5,000 each followed by a roundtrip build a line every 16 ms at most (MEASURE). With 2.5 s
of titles of 2 KB set while the piece reads nothing, the control socket answers at once, and the
piece then reads fewer lines than were built, the last the latest; a feed that cannot wait for its
piece (the check's fault) is closed, in one line of the log. A piece
started again gets a new feed from its version line.

Then the system keys (T555, `system_keys`): a piece whose file says `keys = system` has the version
and a state with `capsLock`, and a piece with the feed only has none. Each of the eleven system
keys pressed with a window focused is one line to the first piece, in order and not repeated, and
none reaches the window or the second piece. Volume up held for a second is its press and 6 to 12
repeats, and nothing after its release; mute held is one line. Caps Lock on, then off, is a state
line each (the focus kept) for the first piece only, and reaches the window as two keys. A third
piece that asks, later in the order, is refused the keys in one line of the log and has its feed
without them. Started
again with no piece that asks, the system keys reach the window and no piece is told them. Then the outside readings' cases, each a check that fails without its fix: Shift+Play is
the bar's, and only Shift reaches the window; no serial from the window's last key to a kept key's
release lets the window grab; a held volume key is in no keyboard enter, of a new window or of a
window pressed; a bar started again under a held key is told no repeat, and the key stays kept;
a key held 2.5 s repeats until the bound (1.5 s in the check, `ROUGE_COMPOSITOR_TEST_REPEAT_LIMIT_MS`
with test input only), in one line; a bar that closes its feed and lives on gives the keys back to
the window, in one line, and so does a bar left stopped (it exits 69). A volume key pressed and
kept, never released, then tapped once the bar's feed is closed: the seat still holds it and
absorbs the press, its release stays kept (the window never had the press), and the next tap
reaches the window, press and release (the second reading: a release goes where its press went). The releases sent when the
session pauses and a keyboard unplugged are the screen backend's and not in the headless check;
the record they share with the ordinary release is unit-tested (`state.rs`, `release_decision`).

Then the launcher's panel (T972, `launcher`), with a test client as the piece that has it. The key
before there is a panel is remembered, and a process that has drawn nothing is not ended. The panel
is on the screen in the first picture after the key, with the letters typed at once, and the key held
counts once. The key again, a press outside (which reaches no window; the next one does) and the
shell close it, and the window has the keyboard. Kept off the screen, it gets one callback for one
commit, at most 62 in a second when it commits at each, and no frame is drawn for it; a new size and
scale reach it, and the next opening shows what it drew meanwhile. The key does nothing while another
surface has the keyboard, closes an open menu, and ends an earlier token. A process that draws and
has no panel is ended once, not at the next presses, and again once a panel was shown; the key that
ended it opens nothing after, nor one pressed twice. The times from
the key to the screen are printed (MEASURE).

Its edges (`launcher_edges`): with a button held on a window the key waits, for longer than a panel is
waited for, and the panel opens at the release, over the window that the release brought forward, whose
press and release are its own; a button held on the panel as it closes stays the panel's. On a layer
under the windows it is not ready, and open it closes as it goes there. A key given up is none. The
feed's state line says whether it is open and how often it was. Kept, its feedback is `discarded`, a
popup is dismissed, and it is told of no output as its size changes; closing takes a popup with no grab
along. A picture taken away is
answered with nothing, and it can come back. With no size of its own it has the display's. A process
that ends while a child of it holds its connection: the panel is let go, and what that draws is no
picture of the process that runs next, nor a panel that it makes the launcher's.

Then the desktop's end edge (T1731, `edge`), with a test client as the desktop's program. The movement is
read from the frames drawn, 20 a second so that none is missed: in each, the edge is where the standard
Move has it as that frame began, in, back and turned round on the way, and every row is the desktop up to
there and what lies beside it from there. At 60 a second the pixels drawn again are counted: the strip once
and the corners. Presses beside it, on the bar, a window, the desktop and the dock; who has the keyboard;
menus of the column's, the bar's and an app's; reduced motion; a second piece that asks; other scales. Its ends
(`edge_ends`): the launcher's key, a prompt, a window over the whole screen, the lock, the surface, a
program that hangs, says nonsense or ends, a press on another screen and the main screen that goes, each
with the reason the program is told; and that it can tell an ask refused from one that came and went.

Then the time an app takes to open (T455, `opening`), 1.5 s at most there, from the bar, from its menu
and from the launcher: nobody has the keyboard and no window is active; what is typed reaches no window
and leaves the token good; the token's window has the keyboard, and is told nothing of a key still down.
Escape, the end of the time, a press, the launcher and a prompt each give the keyboard where the rule
says. Another window that opens stays behind. The panel comes back for an app that did not open, with a
mouse button held at its release, and not once something was typed or the time is over.

A press that may open nothing (T2301, `row_token`) starts none of that: what is typed next reaches the window in
front, and the token is as good as another.

And its rules where something goes meanwhile (`opening_edges`): the window that had the keyboard closes, before
the app is started or after, or is unmapped, and another opens; a letter with the panel still there; a menu of
the panel's, of a surface that has the keyboard at a press, and a second one; a prompt before the token; a
second token for one press, and a late one; a dialog of the window's, which stays over it; a modal one, its
app's or another's (T664), which gets the keyboard in its window's place and not before; a press on another
window, on the dialog and on the bar, and the launcher's key, with nobody else told of the keyboard in between;
the panel asked for by the number of its opening, at a button's release, twice within its time, and by a
process that ended. After a press on the desktop, the launcher and a prompt give the keyboard to nobody (T1059).

Then the lesser findings of the outside readings (T303, `lesser` and `control_file`): a frame
asked before a maximized window's first commit leaves the bar's room; a maximized window is placed
by the frame it has committed; one configure for a decoration request; a configure held back is not
sent after an unmap or a destroyed toplevel; a press that reached no client keeps its release from
clients; a window back from fullscreen keeps its bar on the output; a fullscreen window has no
frame; a covered window's callback asks no further wake-up; the pointer's focus after a popup under
it goes and at the end of a move; a client's move on a maximized window takes it out; and the
control socket's file taken over when stale, removed at a clean stop and at a death by SIGSEGV,
SIGABRT and SIGBUS, and a connection to it let go of as soon as it has ended. In `speed` (T1513) the
thread that draws has its request for a fast core where the kernel takes one, and no other thread of the
compositor and no program it starts has it; a kernel that refuses is named once in the log. The same for
its short turns (T1577), on a kernel that has them. And a dragged window and a row of pictures never stand
still for more than 100 ms by the compositor's own doing (T2411): what the kernel counts as waiting for a
core, no more of it than other programs ran, and what the host took, is taken away first, and only a time
that this brings under the limit is UNJUDGED. On a busy machine that is the most that can be the machine's:
a stop by computing is red there too, a stop by sleeping can be UNJUDGED. In `stuck`, a
translucent rounded window's corners and a rounded window smaller than the spinner.

Then the first click (T275's C1, D213, `first_click`): a press on an inactive window reaches its
app before the window's keyboard enter and activation, and nothing is raised while it is held; at
the release the window is raised and activated; a press on the active window brings nothing else;
a popup grab and a move with the first press's serial raise and activate at once; a drag with it
leaves the window behind and inactive through the drop.

Then the first click on an app of GTK 3 with another app's copy (T1683, `first_click_paste`), a stand-in
that logs all it is sent (`log FILE all`): the keyboard, the copy, and the release after them, for a tap,
a click and a long press. With the wait made 1.5 s (`ROUGE_COMPOSITOR_TEST_FIRST_CLICK_MS`, test input
only): the hand's times, also of a double click; the pointer's movement told after; each thing that
sends the release first, in order and once; a menu, a drag and a move asked for meanwhile; a drag
begun in the press; the lock, another session, a window that closes and an app that ends; and the apps
that wait for nothing.

Then activation tokens (task T511, `activation`), with a token's life cut to 3 s
(`ROUGE_COMPOSITOR_TEST_PRESS_MS`, test input only): a good one from a press, its release, a key
and the launcher's press brings an open window forward, waits for a menu's end, for the launcher
to give the keyboard back and for a held button; each that must open nothing (no serial, a made-up
one, another client's, an enter's, a second use, a later press or key anywhere, too old, from a
client that is not answering) leaves the keyboard and the order as they were and marks the window;
a token whose window goes, or is shown, before it is used; the mark's end; the limits, and what a
client that goes leaves behind; and a log at its most detailed that holds none of the tokens given.
A new window with no token opens under the one with the keyboard, marked, and the feed names its
app, but for the exceptions, each a case. In every other step the check's windows open as ones the
person asked for: with `PROBE_CONTROL`, the client gets a press's token from the control socket
(`test_token`, headless only).

Then dialogs of another app's window (task T664, `dialogs`): the handles and their limits, the hold
and each way it ends, what was begun before it, the keyboard, the place (with both painters; the rest
with one), and orders that nobody means. [The page](proposals/foreign-dialogs.md) lists them.
`--only dialogs_cost` measures them with 1,000 windows; it is not in the usual run. What real toolkits'
dialogs do is `test/toolkits/dialogs.py` ([docs/toolkits.md](toolkits.md)).

Then windows that are opened again (task T423, `windows_return`): where each is after it was closed, hidden or
killed, after the compositor's end and after its kill; on a smaller screen and then on the first one; before the
bar has come; its modes, its own sizes and its bounds; dialogs; whose a session is, and one that another
connection takes over; each error of the protocol; the shares; and the file: what is in it, that an idle window
writes nothing, one that cannot be read, and one that is read late, with the apps that ask before that. The time
between two writes is cut to 0.1 s (`ROUGE_COMPOSITOR_TEST_PLACES_MS`), and `ROUGE_COMPOSITOR_TEST_GUARD_MS` is a
disk that takes that long for the first write of the guard (both with test input only).

Then the windows of the last session (task T426, `windows_come_back`): what is written of them; in which order
their apps are to be started, and what a program that starts anew is told; where each window goes and who has
the keyboard; a fault while they come back, one right after it, three in a row, and the offer after them;
Shift; a disk that is slow, and one that takes neither the record nor the guard; an app that hangs, one that
shows nothing, and nobody who starts any; what an app says that it brings, and one that asks before that is
decided; which windows an app may still be asked for, while a write is not done and after a kill, and each case
in which that is not known (T1771); the setting; and each end: told by the account service, by the login
service (a bus of the check's own, `LoginBus`), a second time, taken back, with no new line to be had and with
the bus gone, by a login service that started again, by one that did so as the machine stops, told by nobody,
and one that does not come; and an app that calls its window by another name again and again. Time runs up to
60 times as fast where it is waited for (`ROUGE_COMPOSITOR_TEST_RESTORE_SPEED`).
`ROUGE_COMPOSITOR_TEST_RECORD_MS` is a disk that takes that long to be read,
`ROUGE_COMPOSITOR_TEST_RECORD_WRITE_MS` one that takes it for each write, `ROUGE_COMPOSITOR_TEST_SHIFT=1` is
Shift held, and `ROUGE_COMPOSITOR_TEST_BEHIND=1` a start behind another session, until `test_front` (all with
test input only). Not shown here: that the kernel says so of a real keyboard, which was tried on the test PC,
and a real session that comes to the front with Shift held.

Then the machine that sleeps by itself (task T1552, `machine_sleeps`): when the login service (`LoginBus`) is told
that nobody is there and that somebody is, by the time in the file, by a new one, by `never`, by another word and by
no file; the wake that nobody follows, a sleep that was called off, an input before the word that the machine woke,
and a word that is not the login service's; a login service that is there after the compositor, and one that gives
no answer; and a film. `test_idle` with `slept_ms` is a sleep of that length (with test input only). Not shown here: a
real sleep.

In the same step, that the unit is watched (T2425): from `READY=1` on, for 30 s with somebody there and for 5 minutes
with nobody; that a sign of life goes with a turn that the loop makes anyway, and a timer gives it at rest; and that a
compositor that is stopped gives none. The signs come more often there (`ROUGE_COMPOSITOR_TEST_ALIVE_MS`, with test
input only). Not shown here: that a real service manager ends it and starts it anew, locked. That is the base's test of
the session.

Then the keyboard's layout (task T1774, `keyboard_layout`), with a locale service of the check's own (`LocaleBus`):
at the start; a change while a window has the keyboard, while Shift and a key are held, with Caps Lock on, and while
the lock's password field is there; a window opened after it; what cannot be used; a service that goes and comes; a
flood of signals; a bus that goes; a service that never answers, and none; and the person's own file, over the
computer's while it is there, in a folder made after the start. What a client types is what the probe makes
of the keys by the keymap it was given (`typed`).

Then what is under the pointer (task T1039, `pointer_lookup`; [the page](proposals/pointer-lookup.md)): a motion
passes over the windows that are not near it, and each window's place is kept on it (`src/placed.rs`). Over
the whole output, the answer is compared with that of every window asked, and each kept place with the
library's list, after each way a window's place, size or parts change. It draws nothing, so one renderer does.

Then the shell's pieces from folders (task T253), in two folders of the check's own
(`--shell-folders`): the pieces start in their order; the later folder's file replaces the
earlier's of the same name; an empty file removes a piece; a file with no command, an unknown
key or a missing program is logged in one line and skipped while the others start; a file not
ending in `.shell` is not read; and with the default folders, a piece in the user's config
folder is not started. Every other step runs with `--no-shell-folders`. Then the outside
reviews' points, each a check named after its point: a bad file in the later folder leaves the
earlier good one (A1); a symbolic link, a pipe, a file over 4 KiB and a folder given as a link
are bad (A2); a program this user cannot execute is bad (A3, judged when not run as root); a
non-breaking space does not split, `order = +10` and a file of comments only are bad (A4); a name
not UTF-8 is logged, and "removed" only when there was a piece (A5); a piece from a folder does
not see `NODE_OPTIONS` or `LD_PRELOAD` planted in the compositor's environment and sees
`XDG_RUNTIME_DIR`, `PATH=/usr/bin` and the four base folders but not `XDG_DATA_DIRS`, while a
`--shell` line keeps them, and that it is given `KIT_LANG` and `PANGO_LANGUAGE` (B6); standard input is
`/dev/null` (B7); with test-only faults (`ROUGE_COMPOSITOR_TEST_FAULT`, headless and
`ROUGE_COMPOSITOR_TEST_INPUT=1` only), a child whose watch fails is killed, reaped and counted, a
restart that cannot be scheduled leaves the piece stopped, and a child whose error output is not
read is not blocked on it (B8); an over-long error line is logged cut, and a failed start does
not report the previous run's line (B10). The unit tests hold the owner rule, the program's
verdict (A3), the parsing (A4) and the move of a descriptor above 2 (B9, in a forked child).

Then the display scale (task T292, `scales`), each check naming its point. The default from the
panel's density: none given, 1; a 13-inch 2560x1600 laptop panel, 2; an aspect ratio given as a
size, 1; a 27-inch 2560x1440 screen, 1; `--scale 3` over the default; `--scale auto`. At 2 from the
start: the output 800x600 pixels and 400x300 points; a client is told its preferred buffer scale,
2, and its buffer, a pattern whose every pixel differs from its neighbours, is shown one for one;
a fractional-scale client is told 240 and its buffer through a viewport is shown one for one; a
client that draws at 1 is enlarged to twice its size, each of its pixels an exact 2x2 block; a
frame's pieces are asked at 2 (the test painter's `--line` draws a 1 pt line as the nearest whole
number of pixels: 2); the pointer lands in the window where its arrow is drawn; what a client
may send about scale (a buffer its scale does not divide, a buffer scale of 0 or below, a viewport
of 2,000,000,000 points, empty or negative) leaves the compositor up, drawing and listing, through
changes to 0.25, 8 and back; a background layer is configured in points. A change at run time from 1 to 2 and back: the answer, each client
told, and the picture equal pixel for pixel to a fresh start's at each scale (a framed window, a
plain one and a background); the output drawn again; a maximized window configured to the output
in points at each scale; the background laid out again; scales out of bounds, values that are not
numbers and another output refused, changing nothing; `"default"`. The unit tests hold the
default's rule and the nudging.
Then the scales between 1 and 2 (`scale_ways`), on a 1200x900 output: at 1.25, 1.5 and 1.75
nudged (to 5/3) the exact way, a fractional-scale client is told the exact scale and its buffer is
shown one for one, a whole-scale client is told 2, and a frame's 1 pt line is the nearest whole
number of pixels, unbroken across the bar, the content on the next row; at 1.5, two windows side by
side at odd points meet with no gap, no column shared and none blended; in the shrink way at each scale every
client is told 2, the picture is the screen's size and a window is where it is; fresh starts at 1.5
each way give different pictures, and switching the way at run time gives each fresh start's
picture pixel for pixel; an unknown way is refused. Then what the outside reading of the scale
found (`scale_review`, each check naming the finding): in both ways at 1.5, a client paced by frame
callbacks gets them at the output's rate with its presentation feedback, and commits that change
nothing draw no frame; a cursor surface not shown at a change, and a drag's icon during one, are
told the new scale; a window is told its scale before its configure, and a maximized one is
configured once; a move held through a change ends; six windows cascaded on a small output at 8
(fresh and changed) stay on it; a moved window stays where it was moved through 2, 1, 2; a window
decorated after its placement is placed again with its bar, as a fresh start places it; a window
on the edge changed from 2 to 1 is not flung away; the shrink way refused over the renderer's
limit, and exact for real when its picture cannot be made when drawing, the client told; a start
in the shrink way over the bound is drawn exact and says why; popups dismissed at a change; the
pointer at the far corner keeps its pixel; a framed popup at 1.375 starts at the pixel of its
place; at 361/120 a fullscreen window reaches the right and bottom edges in the shrink way (a
background layer's strip is printed as NOTE). Then what that reading left (`scale_follow`, T352):
in the shrink way at 1.5 a window opened after the switch is told 2; a framed window moved a point
at a time at 1.25, 1.5 and 1.75 (and at 1 and 2, the control) is the same picture shifted by whole
pixels, its bar's line exactly over its content's columns and the content's first row and column
shown; a buffer at 2 on a screen at 3 is enlarged smoothed, and one at 1 alone at 3 sharp, each
pixel a 3x3 block. Then the two outside readings of that work (`scale_follow_review`, T352):
a still window keeps the right filter when the filter changes on frames running, and behind an
opaque fullscreen window; a viewport's sampled part decides its enlargement (60x60 shown at
100x100, and 100 at 101, smoothed); a popup at 2 on a screen at 3 makes the frame smoothed; a
client's cursor decides only where it is drawn; in the shrink way a cursor surface is told the
screen's scale; a fullscreen window's backdrop reaches the last row and column (1366x768 at
1.25, 1440x900 at 1.75); a popup on its window's edge meets the content at 1.25 and 1.5. Then
windows after a change (`scale_after`, T361), on 1280x800: a window nobody moved, larger than the
room at 1.5, of a client that keeps within its bounds and of one that does not, fitted at 1.5 and
back at its place and size at 1; a moved window the same; one moved, resized by the person or
resized by its client while fitted keeps that size and is not put back; 900x700 at 1.25 keeps its
width and fits its height, fits at 1.5, is as it was at 1.25 again, and is home at 1; a maximized
or fullscreen window taken out at 1.5 is fitted and is home at 1, and one taken out at 1 is home;
a reserving piece added at 1.5 and gone leaves the home, and one that stays gives the window its
size back in the room left. Two windows side by side have a step of their own (`side_by_side`, T361;
`test/steps/side_by_side.py`), on 840x630 at 1.25, 1.5 and 1.75: a window with four others dragged to its sides, 0
points from it and 1, from four places each, one of them with a bar of ours, has as many pixels to each; the pointer
on the first pixel of one and on the last but one of the other is told so; the same again after another scale and back, and
while an edge is dragged; one that goes is seen going from where it was. Then where a window lies at 2 under a bar of the shell (T956), after the
change, once its client has chosen its size again (a configure that asks for none) and back at 1:
one whose smallest height is more than the room, not moved and moved, and one whose smallest width
is; one as wide as the room, and one a little narrower; one the person hung over a corner; one taken out of maximized, with a size of
its own and without; one opened at 2. Then
`scale_cost` prints, without judging it,
the time of a whole frame at 2560x1600 and 3840x2160, 1.5 nudged, each way (MEASURE lines).

`.github/workflows/desktop.yml` runs the `checked` build with `test-hooks`, the unit tests (`cargo test --profile
checked --bins`: today the rule on owners and modes of the pieces' folders), `cargo clippy -D
warnings` and this check on
arm64. Two jobs have a virtual card (T1394): `scanout`, and `starts`, which also builds the program without a
feature, runs `test/plain-check.py` and clippy on it, and `test/shown-check.py` with it, and
`test/early-check.py` (from the start-up picture to the first frame, T1631); all of it on
arm64 on pushes to `main` and `kit/` branches that touch this folder, and on x86_64 too on `main`
and in a run that `kit/tests/tools/ci desktop` starts (T990); on a branch, a first job of
a few seconds ends the run when the branch changes nothing of the workflow's paths against `main`
(a merge of `main` brings other parts' files into a push; T375). The toolchain is
`rust-toolchain.toml`'s, the same as `kit/`'s. For each processor type one job builds the programs and
hands them on as an artifact, and eight jobs side by side take them and each run one part of the check
(`--shard K/N`, the job's place in the matrix; T2128) in four slices at once (`--slices 4`, T1394). The unit
tests, clippy and the cursor theme's check are a job of their own, which no part waits for. The verdict comes
after about 8 minutes when runners are free: 7 min 54 s, 9 min 26 s and 7 min 54 s on arm64 (runs 52502960718,
52511038181 and 52512661260 on 2026-12-29), and a minute more with x86_64. It waits for the build (2 to 4
minutes) and then the slowest part (about 5 minutes); `portal` and `starts`, which run from the start, take 7 to 8.
Without the slices it took 20 minutes on the same day (run 52498444481), and with four parts that each built for
themselves 23 (run 52132740676). Both architectures pass the same 12,388 lines.

**A wait for the clients** (`caught_up`): where a step has nothing of its own to wait for, it asks each
probe to `sync` (it has then taken all the compositor told it, and the compositor has its answers) and
waits until the compositor has no frame `due`, because a headless `picture` is the last frame drawn and
not one drawn for the asking. A pause stays where something happens by the compositor's clock, or where
nothing may happen for a stretch.

A new step's time is
printed by the check: add it to `STEP_SECONDS` so that the parts stay even. Before a part's first step on a renderer, the check starts the compositor once on it, draws
a window and then a background over the whole output, and takes a picture of each (it checks
nothing): llvmpipe's first start takes seconds, and the first frame of a buffer that covers the
whole output compiles a variant of its own (about 68 ms on a runner, against the 50 ms that
`layer_first` allows; T380), so a step that came first would otherwise pay them in its own
timings. On llvmpipe it first drags a window with our title bar (T2411): that driver compiles a
program again for a picture of another size, 115 to 300 ms in the middle of a drag, and the product
does not draw with it. The line of the warm-up says how long it was. So a stop of that kind on a real
chip is not seen here. Each step then starts from a copy of Mesa's shader cache as that warm-up left it, and
from nothing an earlier step compiled: the order of the steps, which the parts change whenever a
step is added or weighed again, cannot change a step's timings.

### Two X11 apps on two X servers

`test/x11/apart.py` runs two X11 apps, each on an X server of its own (D196,
[docs/proposals/x11-apps.md](proposals/x11-apps.md), section 8). Neither can list, picture or
read the other's windows or send them keys, and copy and paste between them works both ways.

- **Where**: a step of the workflow's `touchpad` job, on arm64 (T1784). It adds 55 s: 10 s for the
  packages, 25 s for the bridge, 20 s for the two runs side by side (run 52008898703, 2026-12-26).
- **The bridge** (xwayland-satellite) is the one the image ships: `test/x11/run.sh` reads its pin,
  its patches and its options from `os/` and builds it. A change of those under `os/` alone does not
  start this workflow.
- **The X server** is the runner's, not the image's.
- **A second run has both apps on one server**, where each of the 18 lines that say "cannot" must
  fail. They print `RED`, not `FAIL`.
- **`UNJUDGED`**: a package, the bridge's source or its crates could not be fetched, or the X server
  lacks what the check uses. The step is then green and nothing was checked: read its line in the
  job's summary.
- **By hand**, on a machine with Xwayland: `bash test/x11/run.sh target/checked/rouge-compositor`.

### Other toolkits: a check run by hand

`test/toolkits/` runs real GTK 4, GTK 3, Qt 6 (Widgets and Quick), Firefox and Chromium windows, and
Electron's where its release is unpacked (`--electron`), under the headless backend and reads each
one's own scroll position. It tells how far each toolkit's content moves for a finger's movement,
and whether it adds a glide of its own to the compositor's. The findings and how to run it are in
`docs/toolkits.md` (T479).

- **What it takes**: Fedora's prebuilt packages, unpacked without root by `fetch.sh`: 456 MB
  downloaded in about 50 s, 1.4 GB unpacked. A window starts in 1.6 to 3 s. One toolkit with
  three cases takes 13 to 15 s, so all five take about 75 s plus the download.
- **Where**: by hand, on the remote build machine (`kit/tests/tools/remote`), in the kit
  container. Not in the desktop workflow: that is too much download for every run while nothing
  is built on it yet.
- **When**: at a release of one of these toolkits, and with any change to how the compositor
  scrolls other toolkits' windows.
- It drives the windows with `test_axis`, test input only.
