# Several screens

Design for task T985, accepted by the coordinator on 2026-12-23. Step 1 of section 10 is built;
nothing else here is. It is the base that T121 (screens do not flash) and T122 (layouts remembered for
each monitor) stand on.

The owner, 2026-12-18 (D171): "For multi-monitor support, it should be as much as possible like
macOS, where the connected monitors don't flash when plugging in a new one."

Claims are marked **(R)** read in our source or in the compositor library's at our pin, **(D)** read
in public documentation in December 2026, **(M)** measured in the trial of section 5, **(K)** known
from use and not read or measured, **(E)** a judgement or an estimate.

## 1. In short

- **A new screen goes to the right of the others.** Nothing on the screens already there moves.
- **One screen is the main one.** It has the menu bar and the dock. A laptop's own panel is it.
- **A window belongs to the screen that shows most of it.** It draws at that screen's scale, and is
  shown on both while it lies over two.
- **A screen that goes gives its windows to the main one.** They return with it.
- **Each screen has its own frames,** at its own refresh rate.
- **The one real danger to the first screen is in switching the second one on.** With the library
  used as today, that call can hold our whole program, and can show black on a running screen
  (section 5). Both have a way around, to be tried first.
- Six steps. The first changes nothing that can be seen.

## 2. What of today's code says "the output"

Counted on 2026-12-25 in `src/` of main at `1111db40b`, before step 1. Counted: `self.`, `state.`,
`comp.`, `c.` and the scene macro's `$c.`, each followed by `output`, `scale()`, `draw_scale()`,
`scale_way()`, `scale_way_note()` or `frame_duration()`; and every call of `output_rect()` or
`usable_rect()`. Left out: comments, the definitions, and each file's test module.

| File | Reads | Functions | What they need |
| --- | --- | --- | --- |
| `scale.rs` | 28 | 15 | one screen's scale, and its windows only |
| `state.rs` | 24 | 19 | a window's or a layer surface's screen; the pointer's |
| `control.rs` | 23 | 2 | a list of screens, and a name in each command |
| `render.rs` | 16 | 11 | the screen being drawn |
| `mode.rs` | 13 | 10 | the window's screen |
| `backend.rs` | 4 | 4 | the screen being drawn |
| `udev.rs` | 3 | 2 | the screen a page flip is for; the pointer's bounds |
| fifteen others | 39 | 27 | mostly the window's screen |
| **all: 22 files** | **150** | **90** | |

(The count of 2026-12-23 said 167 reads in 95 functions of 19 files. It was made another way, so the
two do not compare.)

Besides these, state that belongs to one screen was kept once (R). Since part 1 of step 1 these 18
fields of `Comp` are in `screens::ScreenState`: whether a frame is wanted and queued, failed frames, the
last empty pass, the start of the pass, the overdue callbacks' timer, when a pass draws and its timer,
the blur's timer, the last refresh, the frame log, the space kept for the shell (two), the last usable
area, the rounded corners, the arrow's picture, the apps' share of the damage and the grips' tints.

- **The backend's own** stay in the backend, together in one struct, each backend's `Head`: in
  `Udev` the output of the card, the connector, the mode's size, the flip in flight, its watchdog, and
  the blur's and the shrunk picture's cache. The headless backend has the same kind of thing. There is
  one `head` today.
- **Three hold what the last frame showed,** and a second screen drawn in turn must not overwrite
  them. Since part A of step 2 how each window's corners were cut (`round_shown`) and the pieces
  wanted of the painter are kept for each screen. The popups shown (leaving.rs) each kept their screen
  already.
- **The rounded corners' setting** moved with their pictures. It is the desktop's, so step 2 gives it
  to every screen.
- **`schedule_redraw()`** asks every screen for a frame. A caller that knows its screen is to say so
  in step 2: at 120 frames a second a pass on a second screen that finds nothing to draw still takes
  time from the first one's, on the same thread.

What already takes several (R): the library's `Space` holds any number of outputs at places in one
plane of points, and sends each surface its enter and leave. Layer surfaces are kept by output.

## 3. Where things are

**The plane.** Screens lie in one plane of points, each touching another, with no overlap. A new one
goes right of the rightmost, tops level. A person's own arrangement comes with Settings (step 6).
When a screen changes its scale its size in points changes: those to its right move with their
windows, so that nothing changes on them.

**The pointer** crosses where two screens touch, and stops at every other edge.

**The main screen** is, in this order:

1. the laptop's own panel, while it is lit;
2. the screen that was the main one before;
3. the first one connected.

So plugging a monitor into a laptop moves nothing. On macOS too one display has the menu bar's place,
and the person can move it (D, [1]).

**The menu bar and the dock.** A layer surface that names no output is given one by the compositor.
Ours gives the main one, and moves it when the main one changes. That is all the first steps need:
the shell's program asks for no particular screen today (R). A bar on every screen is question 1.

**Rounded corners** stay per screen, as [screen-corners.md](../../../../kit/docs/screen-corners.md)
asks. The wallpaper fills each screen by itself.

**A new window** opens, in this order:

1. on its parent's screen, if it is a dialog;
2. on the screen of its app's window that last had the keyboard;
3. on the screen of the press that started it (its activation token, T511);
4. on the main one.

**Full screen and zoom** use the window's own screen; full screen uses the one the app names, if it
names one. The way out of full screen and its quiet time count for the screen where it happened.

## 4. A window over two screens at two scales

- **It belongs to the screen that shows most of it.** macOS defines a window's screen the same way
  (D, [2]). It changes only once another screen shows clearly more (a tenth of the window, E), so
  that a window left on the line does not go back and forth.
- **It draws once, at that screen's scale.** The other screen shows the same picture resized. It is
  the same size in points on both, so a little soft on the smaller part, until it is moved across.
- **When it changes screen** it is told, in this order: the new scale, the new room, then one
  configure. Its last picture stays until the new one comes, as at a change of scale today.
- **A screenshot of the window** is at its own screen's scale: the picture it drew, not the resized
  one. A screenshot of an area over both screens is at the larger of the two scales, so that no part
  loses detail. One of everything is a picture for each screen, at its own.
- **Its frame's pieces** follow the window's scale. Two sets while it spans can come later.
- **Menus and popups** open and are kept whole on the screen where the press was.
- **The room and the fitting** (T299, T956) are those of its own screen. A drag asks for no new size:
  a window larger than the new screen is fitted when it is let go.
- **Alignment** (T451) takes the edges of every screen as lines, as its design says.

A window that jumps from one screen to the other at the line would never be soft. It would also
never lie across two monitors side by side, which some people do on purpose (E).

## 5. A screen that comes, without disturbing the others

Each screen has its own state (section 2), its own timer and its own flip. A pass draws one screen.
If two are due, the one whose refresh is nearest goes first.

**A window's pace.** Its frame callbacks come from one screen. The library's rule prefers the faster
of the screens that show it, or one that shows twice as much of it (R). We keep it: a window over a
60 Hz and a 120 Hz screen then draws for the faster one. So pace and scale may come from two
different screens.

**Switching a screen on.** Three findings in the library (R):

1. **The call waits.** The commit that sets a mode is made without the "do not wait" flag, on
   purpose, since one driver fails with it. All our drawing and input is on that thread. So every
   screen stands still, and the pointer with it, for as long as the new monitor takes to light.
   How long that is, is not measured.
2. **It can show black elsewhere.** If the card has too little bandwidth, the library draws the
   running screens again in a cheaper form, and those whose scene it was not handed are drawn
   black. Our call hands none. That is right with one screen and wrong with two.
3. **Switching off waits the same way.**

What we do about each (E, to be tried before anything is built on it):

1. A thread of its own lights the new screen with a black picture. Only when it is lit does the
   compositor take it up. The mode is then the same. One waiting call is left, and it lasts one
   refresh of the new screen (M, below). Off is done the same way.
2. Every running screen's scene is handed over, and only while none of them has a flip in flight.
   That costs a running screen one refresh at most, and only on a card short of bandwidth.

**Tried on a virtual card** (M, 2026-12-23; the program is on the branch `kit/t985-virtual-card`, not
for landing). The kernel's virtual card on a hosted runner, two connectors, 1024x768 at 60 Hz. The
first screen draws at every refresh while the second comes and goes, five times each way.

| | Switching on: our thread is held | Switching off | Refreshes the first screen missed |
| --- | --- | --- | --- |
| all on one thread, as the library is used today | 1.2 to 1.3 ms | 0.1 to 0.2 ms | 0 of 5 |
| lit by a thread, then taken up | **17.9 to 18 ms** (the thread: 0.6 to 0.8 ms) | under 0.1 ms | 0 of 5 |

- **The way with a thread works** with the library as it is: it takes a lit screen up and draws on it.
- **It leaves a hold of one refresh,** because the library's last call waits for the new screen's next
  one. At 60 Hz beside 60 Hz none was missed in five tries, but one can be, if the call begins late in
  a refresh. A first screen at 120 Hz would miss one or two (E). So that call must not wait either: a
  small change to the library, carried as a patch, or found another way. That is part of step 3.
- **It says nothing of a real monitor.** The virtual card has no cable and lights at once, so the first
  row looks harmless here. How long a real one holds the thread is still the question, for the test
  machine. The same program can ask it there.
- **Not tried:** the black picture (the virtual card has no limit of bandwidth), the kernel's notices,
  a call that hangs, and whether the mode is really not set a second time.

**If the call never comes back** (a driver that hangs):

- The compositor never waits for that thread: no lock is shared with it, and nobody joins it. The
  running screens go on. The connectors are read on that thread too, since reading them can wait for
  the same lock in the kernel (K).
- After 10 seconds (E) the new screen is given up: a line in the log with its connector and the time.
  Apps never heard of it, as it is announced only once lit. No other screen is lit or switched off
  while the call hangs.
- If the call does come back later, the connectors are read again, and a screen still there is taken
  as a new one.
- **What this cannot cure:** a thread stuck in the kernel cannot be ended. Coming back from another
  session, or from sleep, sets the running screen's mode too, and may then hang as well. So may the
  compositor's own end.

The kernel may still hold another screen's flip during a mode change, on some drivers. That is
Q166's measurement, and what cannot be avoided goes on T121's list.

**The bound proposed for step 2:** a window that animates on the first screen misses no more than
one refresh when a second screen comes or goes, and never shows black.

**Held by the check** (T121, D171; `test/screens-check.py`, about 55 s of its step). On a virtual
card a second monitor comes and goes three times while the first shows a picture that changes at
every refresh. By the kernel's record the first screen's CRTC is never switched off or on, so no mode
is set there, and it misses at most one refresh each time. With the switch off, as in the image
today, the second monitor is not lit and the card is not touched.

**What the virtual card cannot show**, to be measured on real hardware:

- a link that retrains, or a probe of a monitor that takes long and holds the card meanwhile;
- clocks or memory bandwidth that screens share, where lighting one may force a mode set on another,
  or be refused (the refusals are only planted);
- what a real driver does of its own on a hotplug, or in the check of our commit that names the new
  screen alone; Nvidia's driver among them;
- a dock or a DisplayPort hub (several monitors on one link), and a monitor whose modes or EDID
  change while it stays connected;
- a black frame or a flicker that the monitor shows while the kernel's record is whole.

**Events.** The kernel's notice only says "something changed". We read the connectors again, compare,
and act on the difference. While one change is under way the next waits, and only the latest state
counts, so a loose cable cannot pile up work.

**What a further screen costs.** 33 MB for each full picture of a 4K screen (two or three are kept),
plus the blur's cache. Not measured: the time of two passes on the slowest card we support.

**Not covered:** a monitor wired to a second graphics card, as on some laptops. It stays dark and the
log says why, until a task of its own.

## 6. A screen that goes and comes back

**It goes.** Its windows move to the main screen at once, each at the same place in proportion,
fitted whole into the usable area: the rule of a change of scale (T361, T956). Their order stays. A
zoomed window is zoomed there, and one in full screen stays so. A move, a resize or a menu under way
on that screen ends. If it was the main one, the bar and the dock move too.

**It comes back.** Each window that was on it returns to its place and size, unless the person has
moved, resized or closed it meanwhile. This is today's "home" of a window (`scale.rs`), with its
desktop added to it (section 9), and its place counted from the screen's own corner, not in the
plane: the screen may come back elsewhere. It lasts as long as the session. Across a restart is T122's and D501's.

**Which screen is it?** The maker, model and serial number from the monitor's own data (its EDID).
Two that say the same, or one that says nothing, are told apart by their connector. That data comes
from outside: it is read with bounds, and its text is cut to plain printable letters.

**The last screen goes** (a desktop's only monitor is switched off). Apps are not told, because some
do badly with no screen at all (K). The compositor keeps its place and size, draws nothing, and gives
them to the next screen that comes.

**The lid.** With a monitor connected, a closed lid takes the laptop's panel away like any screen,
and the monitor becomes the main one. The machine then stays awake while the charger is connected
too, as on a Mac (D427).

The owner's D172 asks for the principles of window placement to be agreed before they are built. So
the return in this section waits for question 2 (section 11). The first half does not: without it a
window would be lost.

## 7. The lock screen on all of them

The compositor has no session lock yet (R). These are the rules for the task that builds it:

- **Locked is a state of the compositor,** not a window on top. While it holds, every screen is drawn
  from the lock's scene alone: no window, no bar, no menu, no dragged picture, no fading popup.
- **A screen that comes while locked** never shows the desktop. Its first frame is already locked: a
  plain color, then the lock's own background.
- **"Locked" is said only once every lit screen has shown a locked frame.** The standard protocol
  asks for it (D, [3]). A screen that comes in between is counted too. Sleep waits for the same
  (spec 22).
- **If the lock's program dies the screens stay locked,** in the plain color, until it is back (D, [3]).
- The clock and the people are on the main screen, the background alone on the others (E: the lock's
  own design may say otherwise). If the main one goes, they move.

## 8. What an app is told

- **A screen comes:** a new `wl_output`, before any window is on it.
- **A window moves:** enter and leave for each screen, then its scale and its room (section 4).
- **A screen goes:** the leave first, then the output is withdrawn. It answers for a few seconds more,
  since an app may still be asking about it.
- **Who made it and which model,** which are "Unknown" today (R). Never the serial number: it would
  tell one machine from all others. The connector's name is given, and the protocol already warns
  apps not to keep it (D, [4]).
- **Our own apps** need nothing new: `useDisplayScale` follows the scale. The shell needs a list of
  screens and a surface on a named one, which `shell.rs` refuses today (R). That is step 6.

## 9. Room for several desktops

Several desktops on a screen are T629's, and nothing of them is built or seen here: each screen has
exactly one. These are kept so that T629 has nothing to undo (from its own reading of our source,
2026-12-23):

- **A window is on a desktop, and a desktop is on a screen.** From step 2, a window keeps the number
  of its desktop, never used twice, and not a screen. One function answers which screen that is.
- **A desktop outlives its screen.** When a screen goes, its desktop stays, with no screen. The return
  of section 6 is then one rule: a window goes back to its desktop.
- **Two questions with two names, from step 1:** every window there is, and the windows in sight on a
  screen. Drawing, the pointer and the keyboard ask the second; a change of scale, the room and
  finding a window by its number ask the first. Today both give the same answer. T629 counts 41
  functions that ask one or the other.
- **A screen's own things are drawn apart from its windows,** from step 1: the wallpaper, the bar, the
  dock and the corners on one side, the windows on the other.
- **When a window closes,** the keyboard goes to the next one on the same screen, if there is one
  (step 2).

Left to T629, because nothing here would use them: an offset for a desktop that slides, the edge at
which a sliding window is cut, an order of windows kept for each desktop, and one function for the
place of a window that is out of sight.

## 10. The steps

Each lands alone. Steps 1 to 3 give a person nothing to choose.

| | What | Shown by |
| --- | --- | --- |
| 1 | The state of a screen in one struct, `self.output` gone, every function told which screen. One screen, as today. | All of today's checks, unchanged. The same frames and times in `bench_frames`. |
| 2 | Two or more headless screens that come and go, by a test command: sections 3, 5 and the first half of 6. | A window that animates on the first screen misses no refresh while others come, go and draw slowly. The pointer crosses. No window is lost in a random run of events. |
| 3 | The real ones: the kernel's notices, the thread that lights a screen, monitors' names. | First, how long the call waits with a real monitor, and the library's last call made not to wait. A call made to hang: the first screen goes on, the new one is given up. Then the kernel's virtual card, whose screens can be plugged and unplugged by a file (D, [6]) and which a hosted runner has (M). Then the test machine. |
| 4 | Windows over two scales: section 4. | Pictures of both screens at 1 and 2, and at 1.25 and 2. The count of scales told during a slow drag. A screenshot's size. |
| 5 | The return, the lid. After the answers of section 11. | Goes and comes back twice, on another connector, with windows moved meanwhile. |
| 6 | The person's part: arrangement and main screen in Settings, a scale kept for each monitor, the bar on every screen. | With the Settings and shell tasks. |

**Part 2** told every reader of the screen, its scale, its room and its refresh which screen it is
asked of. Where a function knows what it means, it asks by that name: `main_screen`, `window_screen`,
`surface_screen`, `pointer_screen`, all of them the one screen today.

**Measured after part 1** (2026-12-25, one hosted runner, five runs of each build by turns): frame
times are those of before it, but for one. Rounded windows on the card's painter took 5.76 ms where
they took 5.72, slower in all five runs, so a real difference on that runner.

**Looked at in part 3** (2026-12-25): the code before part 1 and four of part 1's builds, the last with
all of its code, ten runs of each by turns on one runner, that picture alone. The median was 5.89 ms
before part 1 and 5.84 to 5.85 ms with its commits. So no commit of part 1 makes it slower there, and
nothing was changed for it.

**Measured after part 3** (2026-12-25, five runs of each by turns, the code before it and after):
every picture's median is within 0.04 ms of what it was on both painters, and rounded windows on the
card's painter took 5.74 ms both times.

**Part 3** finished step 1. `Comp::output` is gone, and a screen's frames are told which screen from
the event that starts them to the last callback. `ScreenId::ONLY` is left where a screen is made or
asked for by name (screens.rs), and where the card's backend makes its one head.

**Step 2 is built in four parts:** (A) what was right only with one screen; (B) screens come; (C)
screens go; (D) the pacing of two screens and what the second one costs.

**Part A** is built. Each surface and client is told its own screen's scale, a change of scale closes
the popups and moves the windows of that screen alone, and a popup whose screen is gone leaves no
picture. A client has one factor for its points (app_scale.rs): one with windows on two screens takes
that of one of them, which is step 4's question.

**Part B** is built: headless screens are added by the control socket, each right of the last
(`test_screen_add`), and their size, rate and scale are changed with windows open (`test_screen_set`,
`set_scale`): those to the right move with their windows. Each screen keeps its own of the lock's
cover, and locked is said once every screen has it. A commit asks for a frame of the screens that show
its surface, and of no other. The check's `screens` and `screens_own` steps hold it.

**Part C** is built: screens go (`test_screen_remove`). The windows of one that goes are on the main
screen, at the same place in proportion and in the same order, and the pointer is on the nearest point
left. A layer surface that named the screen is closed; one that named none moves with its room to the
next main screen. A move, a resize or a menu there ends, a drag of something goes on, and nothing is
left counted as the gone screen's: the lock's bits, what a surface was shown through, and the output
it was told of frames by. Apps are told the output is withdrawn and can still ask about it for 5 s.
The last screen is not withdrawn: it stays dark, windows hear at the slow pace that they may draw, a
locked session counts as covered, and the next screen takes over its name with its own size and
scale. Each window that moved keeps the name of its screen and its place on it, for step 5. The
check's `screens_go` step holds it.

**Part D** is built: a pass goes through the windows that reach its screen, by their surfaces,
popups, bar, shadow and leaving pictures; of two passes that are due, the one whose refresh is nearest
is drawn first; and what happens on one screen asks no frame of another. The check's `screens_pace`
step holds it.

**Measured after part D** (2026-12-25, a hosted arm64 runner with no graphics card, medians of five):
our processor time for a pass of a first screen with 3 windows, with more windows on a second screen.

| Windows on the second screen | CPU painter, before | after | card's painter (in software), before | after |
| --- | --- | --- | --- | --- |
| no second screen | 79 us | 81 us | 245 us | 253 us |
| 0 | 80 us | 89 us | 254 us | 256 us |
| 5 | 105 us | 93 us | 274 us | 257 us |
| 20 | 176 us | 135 us | 348 us | 329 us |
| 60 | 390 us | 261 us | 634 us | 463 us |

The time **still grows** with the other screen's windows, by about 3 us a window where it grew by
about 5. What is left, and what could be cut of it, is in [frame-cost.md](frame-cost.md), cuts 8
and 9.

**One thread for both.** A 120 Hz screen beside a busy 60 Hz one missed none of its 481 refreshes in
4 s when the second's pass took 0, 1 or 3 ms. At 6 ms it missed none or half of them, by how the two
screens' refreshes happen to fall: a pass of 6 ms that begins just before the first's refresh takes
most of its 8.3 ms. What would cure it, none of them built:

- **Both passes in one go,** the two screens composed before either is waited on. It saves a turn of
  the loop, not the second pass's time, so it asks little and cures little.
- **A split pass:** the second screen's drawing stops when the first is due and goes on after it. It
  asks for a scene that stays as it was in between, and for drawing that can be stopped.
- **A thread for each screen,** each with its own painter. It asks for the windows' state to be read
  by two threads, or copied for each pass, and for the card's buffers to be shared between them. It is
  the only one that also helps when both screens are slow.

**Not yet, with several screens:**

- A window that changes screen is told the new scale at its next commit; the order of section 4 is
  step 4's.
- A client has one scale factor for its points (app_scale.rs): step 4.
- Full screen does not use the screen an app names, and a new window does not look for the screen of
  the press that started it (section 3).
- The launcher and the shell's layer surfaces that name no output are on the main screen, until
  step 6.

**Step 3, part A** is built, behind `ROUGE_COMPOSITOR_SCREENS=all`, off: every connector with a
monitor at the start is a screen, the built-in panel first, then the others after its first frame.
With the switch on, every screen has a `DrmCompositor` of its own in place of the output
manager's output, whose making ends with a commit that waits for the screen's next refresh. On a
virtual card, taking up a screen that a thread had lit held our thread 1.3 to 1.5 ms that way and
19.7 ms with the manager. Apps are told the monitor's maker and model. No app's own picture is
shown on a plane with two screens.

**Part B** is built behind the same switch: at each of the kernel's notices the connectors are read
again and the screens made to match, so only the latest state counts, however many notices there
were. A screen whose monitor is gone lets its planes and CRTC go; a CRTC with a frame still in
flight is given to no other until that frame's end has been heard, or given up. The last screen
stays for apps, dark, until a monitor comes. A new screen is set up on our own thread, which holds
it for as long as that takes.

**Part C1:** after a notice a thread of its own asks the monitors, and our loop only reads what the
kernel then holds. Whether that is enough turns on the kernel's locks (read in its source, the
`drivers/gpu/drm` folder of its main line, 2026-12-26):

- A probe holds the card's `mode_config.mutex` (`drm_mode_getconnector`, `drm_connector.c`) and,
  for as long as it asks the monitor, `connection_mutex`
  (`drm_helper_probe_single_connector_modes`, `drm_probe_helper.c`).
- Our ordinary page flip names planes and the CRTC's `ACTIVE` and `VRR_ENABLED` (the library's
  `page_flip`, `src/backend/drm/surface/atomic.rs`), no connector and no mode. The kernel takes
  `connection_mutex` for a commit that adds a connector (`drm_atomic_get_connector_state`,
  `drm_atomic_add_affected_connectors`, `drm_atomic.c`), and adds them on its own only where a
  CRTC needs a mode set (`drm_atomic_helper_check_modeset`, `drm_atomic_helper.c`). So a flip
  does not wait for a probe in the kernel's common code. A driver's own check may take that lock;
  none was read.
- Reading any object's properties takes every modeset lock (`drm_mode_obj_get_properties_ioctl`,
  `drm_mode_object.c`), and reading a connector without asking it takes `mode_config.mutex`. So
  while the thread lives, our loop reads neither.
- A virtual card answers a probe at once: that our flips run on beside a slow one is to be seen
  on real monitors.

**Part C2:** the same thread lights each new screen, one at a time. Our thread makes the screen's
compositor first (test commits only) and a black picture in the format and layout its frames will
have; the worker sets the mode with it (an atomic commit that names that screen's connector, CRTC
and primary plane alone); our thread then takes it up, and its first frame is a page flip. A screen
that is then not as it was set up stays dark with a warning until the next notice: a mode is never
set on the drawing thread. A page flip refused while a mode is being set counts as no failure and is
asked for again. A screen lit while the session went behind is dropped, and set up anew at the
return.

**Part C3:** a screen the card refuses, at the library's test commits or at the thread's commit, is
tried again once every screen has shown a frame with no plane but its first, then in each smaller
size of its own, the largest first; the other screens keep their planes off until it is in. If
nothing is taken it stays dark, with one line, until the next notice. A thread that has not ended in
ten seconds is given up: what it was lighting stays dark, it is never joined, and no other starts
while it lives; one that died with no word is found so then, and the screens are followed again.

**Part D:** another session in front, and sleep, are one way back: the card is activated, then the
connectors are read again before a frame is handed to any screen. The main monitor gone meanwhile
leaves its screen dark until a monitor is there, where the manager's one screen is tried again and at
last ends us. The new screen's black picture is made by the renderer, not zeroed by the processor,
and the thread switches off a cursor or an overlay left on the CRTC it lights (nothing else does:
the card is opened, and taken back, without a reset). A screen that goes is switched off by the
thread too, before another is lit; its surface ends once that is done. (On a virtual card the
drawing thread was held a whole refresh when it did this itself.)

Not built: a check of sleep and other sessions, which the harness cannot do (its seat daemon opens no
card to a session that is behind): the rules are unit tests. Seen on virtual cards only, which set a
mode at once and never refuse a flip or a screen (the refusals are planted). To be seen on real
monitors:

- a return from another session, and from sleep, with two screens;
- a monitor pulled, and one plugged in, while behind or asleep, the main one included;
- a monitor unplugged and plugged in again within a second (its old screen still being switched
  off while the new one waits);
- a monitor unplugged while the lid's screen is asleep;
- how long the drawing thread is held when a screen is set up and when it is let go (both are
  logged).

Step 1 is large and dull, and it touches files that others work in. It lands in three parts: the
screen's state moved into its struct; then the readers in the files nobody else is changing; then the
rest.

**On real hardware** the test machine has one screen (D171's record). A second needs a monitor or a
dummy plug. The kernel can also be told that a connector is in use, which may be enough to measure
the wait of section 5 on HDMI (E).

## 11. Questions for the owner

**Questions 1 and 2 are held** (the coordinator, 2026-12-23): they are asked when there is something to
see. Neither blocks steps 1 to 4. Question 3 is answered.

1. **Is the menu bar on every screen, or only on the main one?** My pick: on every screen, in step 6.
   On macOS it is, unless changed (K). Until then only on the main one. The dock stays on one screen.
   It is asked together with T629's first question, whether each screen has desktops of its own. On
   macOS one setting decides both, by T629's reading: for the dock Apple's guide says so ([1]), for
   the bar people who use it do.
2. **When a monitor is unplugged, its windows move to the screen that is left. When it is back, do
   they return by themselves?** My pick: yes, each to its old place, but not one that you have moved
   meanwhile. This is a first principle of D172.
3. **A laptop with a monitor connected: does closing the lid put it to sleep?** Answered on 2026-12-26
   (D427): "As on a Mac: it stays on while both the monitor and the charger are connected."

Left to later tasks: several desktops, and whether each screen has its own (T629); the same picture on
two screens; a variable refresh rate; color for each screen.

## Sources

1. Apple, Mac User Guide, [Displays settings](https://support.apple.com/guide/mac-help/mh40768/mac):
   "Arrange" also moves the menu bar, and "Use as" sets the main display. In
   [Desktop & Dock settings](https://support.apple.com/guide/mac-help/change-desktop-dock-settings-mchlp1119/mac),
   the Dock is on all displays when they have separate Spaces.
2. Apple, [NSWindow.screen](https://developer.apple.com/documentation/appkit/nswindow/screen): "the
   screen where most of the window is on".
3. [ext-session-lock-v1](https://wayland.app/protocols/ext-session-lock-v1).
4. The core Wayland protocol, `wl_output.name`: "not guaranteed to be persistent across sessions".
5. The library at our pin: `src/backend/drm/output.rs` (`initialize_output`,
   `DrmOutputRenderElements`), `src/backend/drm/surface/atomic.rs` (`commit`, `clear_state`),
   `src/backend/renderer/element/mod.rs` (`default_primary_scanout_output_compare`).
6. The kernel's documentation, [vkms](https://docs.kernel.org/gpu/vkms.html): a connector's `status`
   can be set to connected or disconnected.
