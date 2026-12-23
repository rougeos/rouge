# Several desktops, and the gestures between them

Design for task T629. Nothing here is built or decided. The owner, 2026-12-22: "To support at some
point in the compositor: virtual desktops + trackpad gestures."

It goes with the overview of every window (T801), the window layouts and the tiling mode (T122), and
several screens (T985), whose design is in `several-screens.md` beside this one.

Written from public documentation and from behavior seen from outside. No other compositor's source
was read. Claims are marked **(R)** read in our source or in the libraries' at our pins, **(D)** in
public documentation, **(U)** reported by users, **(K)** known from use and not checked, **(E)** our
own judgement or estimate.

## 1. In short

- **Desktops are a row,** left to right. Each has its own windows. Nothing reorders them but the
  person.
- **Three or four fingers sideways move along the row,** and the picture follows the fingers. Upward
  is kept for the overview.
- **No app sees these gestures or can hold them up.** We draw the movement from pictures we already
  have.
- **What the person types goes to the new desktop as soon as the fingers lift,** not when the motion
  ends.
- **The first version needs no new touchpad code.** The stock input library already reports swipes
  of three and four fingers as they move (R, D). Our own reading of the pad (D222, stage 6) replaces
  it later.
- **Each screen has its own row,** if the owner agrees (question 1).
- Seven steps. Steps 1 and 2 give desktops with keys and gestures on one screen.

## 2. What others do

| | Row | Several screens | Fingers sideways | Made and removed |
| --- | --- | --- | --- | --- |
| macOS | a row, up to 16 (D, [1]). A setting reorders them by last use (D, [2]) | a setting gives each display its own (D, [2]) | three or four, by version and setting (D, [1], [3]) | by hand, in Mission Control (D, [1]) |
| GNOME | a row | not read | three (D, [4]) | an empty one always waits. One goes when its windows do (D, [5]) |
| KDE Plasma | a grid or a row (K) | together, or each screen by itself since 6.7, 2026-06 (D, [6]) | not read | by hand (K) |
| Windows 11 | a row (K) | together (K) | four. Three change the app (D, [7]) | by hand (D, [8]) |
| niri | a column for each screen | each its own. They go to another screen when theirs is unplugged, and return with it (D, [9]) | three move along the windows, three up or down change desktop (D, [10]) | an empty one always waits (D, [9]) |

What people complain of on macOS (U): keys and scrolling are lost, or go to the old desktop, until
the motion has ended [11]. The motion takes longer on a 120 Hz screen [12]. Sections 5 and 6 are
written so that neither can happen here.

## 3. What a desktop is

- **A window is on one desktop. A desktop is on one screen.** The menu bar, the dock and the
  wallpaper's choice belong to the screen, not to a desktop.
- **A desktop has a number that is never used twice.** Its position in the row is something else and
  may change.
- **A desktop keeps** its windows, their order from front to back, and whether it floats or tiles
  (question 4).
- **A window can be held by the screen instead,** drawn over the row and not moving with it. That is
  what a window is while it is dragged. A small video window that stays in sight could use the same
  later.

**Which desktop a window opens on,** in this order:

1. its parent's, if it is a dialog;
2. the one where the person pressed to open it (its activation token, T511), even if they have moved
   on since;
3. the one in sight on the screen that T985's rules pick.

If that desktop is not in sight, the window opens there, takes nothing and asks for attention, as a
window opened unasked does today.

**Going to a window elsewhere.** When the person picks an app in the dock or the launcher, or
follows a link into one, a window on the desktop in sight comes first. If there is none, the row
moves to the app's last used window. macOS does the second by default and has a setting (D, [1]).
An app that asks by itself only gets the mark (R: the rule of T511).

**Closing the last window** leaves the person on that desktop. The keyboard never goes to a window
that is out of sight.

**The row's length** (question 2). The pick:

- Swiping past the last desktop that has windows shows a new, empty one.
- Empty desktops at the end of the row go when they are left.
- An empty one in the middle stays, until it is removed in the overview.

So a desktop's position never changes by itself. This follows what the owner asked of the overview:
"more stability to the location of things" (T801). The cost is an empty desktop to cross sometimes.

## 4. The gestures

| Fingers on the touchpad | What it does | From |
| --- | --- | --- |
| Three or four, sideways | the next or the previous desktop | step 2 |
| Three or four, up | the overview. On a touchpad it can also be the way back that always works (D84, Q99) | T801 |
| Three or four, down | closes the overview, else nothing yet | T801 |
| Three or more, pinched or spread | nothing yet | |
| Two | the app's: scrolling, back and forward (T973), pinch | |

- **Three and four do the same.** The stock library cancels a swipe of three when a fourth finger
  lands and starts another (D, [13]). With one meaning for both, a finger that lands late does no
  harm: the second swipe takes the row where the first left it.
- **With three-finger drag switched on** (off by default, D222), only four are left for these.
- **The first movement decides** between sideways and up, and holds until the lift. Sideways needs at
  least twice as much travel across as up (the rule of T973).
- **Swipes of three or more never reach an app,** whatever holds the pointer: a full screen game, a
  virtual machine, a remote desktop, an open menu. Today they reach nobody (R).
- **Two-finger pinches do not reach apps either today** (R). The owner asked for that on 2026-12-15
  (spec 02). It needs nothing from this page and should be a small task of its own.

**Keys.** Control with the arrows, as on macOS, moves by a word in most Linux apps, so it cannot be
taken. The proposal is the Super key and Control with left or right, as on Windows (K). It goes in
the table of system keys when that is made. No key sends a window to another desktop: that is D202.
A mouse has the keys, the bar and the overview.

## 5. How it moves

Every number here is a starting value (E), to be tried by hand.

**While the fingers are down,** the row follows them. 60 mm on the touchpad is one desktop, whatever
the screen's size. In what unit the stock library gives a swipe's travel on our touchpads has to be
measured first. Past either end the row resists, to an eighth of the screen's width at most.

**At the lift,** the place it would reach in the next 0.15 s at its speed is taken, and the row goes
to the nearest desktop from there, at most one further than the fingers had brought it. The spring is
the standard one for this, Follow: 0.3 s with no bounce, from the speed of the fingers (D229). A
swipe that the library cancels goes back to where it began.

**The keyboard and the pointer.**

- At the lift, or at the key, the desktop is chosen. The keyboard goes to its front window at once.
- A press or a scroll while the row still settles puts the row at rest first, then goes to what is
  under the pointer. So nothing is lost, and nothing goes to a window seen elsewhere.
- Three fingers that land while the row settles catch it where it is.
- A key pressed again goes on from the desktop chosen last. Pressing quickly three times goes three
  desktops along, in one motion.

**The motion's length is in seconds,** never in frames: the same at 60 and at 120 Hz.

**With reduced motion** the row still follows the fingers. At the lift it lands at once, and a key
changes the desktop with a short fade in place: D229's rule for anything that travels.

**What is under way:**

- A menu closes when the row begins to move.
- A window being dragged by its frame stays under the pointer, and is on the desktop in sight when it
  is let go. So is something dragged from an app, until it is dropped.
- A resize ends.
- A scroll's glide ends, as at any touch.

**A window taken to another desktop:** dragged to the screen's edge and held there for a moment, as
on macOS (D, [1]); dragged while a key or a swipe moves the row; or moved in the overview. Where
another screen touches that edge, the window crosses to it instead. If snapping also wants a drag to
the edge (Q167), one of the two has to give way.

## 6. How it is built

**The windows out of sight.** 41 functions of the compositor go through the list of windows (R, main
of 2026-12-23). Read one by one, 17 want every window there is, and 24 only what is in sight. T985
gives the two questions two names from its first step.

The library's `Space` then holds only what is in sight, and the other desktops' windows wait beside
it with their place, as windows that have shown nothing yet do today. The other way was to keep all
of them in it and leave the hidden ones out in 24 places. The two fail differently: with ours, a
forgotten place misses a change of scale; with the other, a window that nobody sees takes a click.

**What a hidden window's app is told:**

- That it has left the screen, and that it is `suspended`, a state the standard protocol has for this
  (D, [14]) and that we do not send yet (R).
- Its frame callbacks come once a second, as a covered window's do today. **A trap (R):** the library
  remembers on which screen each surface was last seen, and we leave those on the screen out of the
  slow callbacks. A window taken away keeps the old answer, so it would get no callback at all, and
  an app that waits for one would stop. The memory must be cleared when a desktop goes out of sight.
- It does not keep the screen on: that already counts only what is in sight (R).

**Before it is seen again.** Three fingers that rest a moment are reported before they move
(D, [13]); a quick swipe is reported only once it moves. At the first of the two, the neighbors'
windows are told that they are in sight again, and their pictures are made. Until an app answers,
its last picture is shown. So an app that hangs delays nothing.

**Drawing.** A desktop that moves is drawn once into a picture of its own, wallpaper included, and
the pass draws two such pictures side by side. We already have such a picture, for the way that
shrinks to a fractional scale (R, `render.rs`, `ShrinkCache`).

- It is drawn again only where one of its windows changes. A blur inside it stays right, since
  nothing behind it moves.
- The bar and the dock are drawn over the moving pictures, so their own blur is made at each refresh.
  By their area that is less than half the cost of one 560x380 pt window's (E), which `blur-behind.md`
  has at 9 to 15 ms on our software renderers at scale 2. If that does not hold 60 Hz there, their
  blur is frozen while the row moves, as in a window's drag. On a graphics card it is not measured.
- Memory: 33 MB for each picture on a 4K screen, 17 MB on a 2560x1664 one, let go shortly after the
  row rests.
- **No window's place changes** while the row moves. Only the pictures are drawn elsewhere, so no app
  is told anything on the way.
- The agent mode (D89), where the whole desktop moves away, could use the same pictures.

**If the wallpaper stands still** instead and only the windows move, each blur has to be made again
at each refresh, or be frozen. It is possible. It is a choice of look (section 9).

**The shell** learns of the row on the feed it already has: the desktops of each screen, which one is
in sight, which ones ask for attention. A piece that declares it may ask to go to one. Apps are told
nothing: there is a public protocol for this (D, [15]), and we would not offer it to them.

**Checks:** a long random run of opening, closing, moving, switching and unplugging, after which

- each window is on exactly one desktop, and none is lost;
- no hidden window has had a press, a key or the keyboard;
- every app has had its callback within a second;
- a key pressed right after the lift has reached the new desktop's window.

And frame times while the row moves over busy windows, on the test machine and the laptop.

## 7. Full screen

Today a full screen window covers its desktop in place (R). On macOS it becomes a desktop of its own
in the row (D, [1]), so that the same swipe goes from a film to the other windows and back. The pick
is to do the same (question 3):

- its desktop is made to the right of the one it came from, and goes when it leaves full screen or
  closes;
- its dialogs open over it;
- the way out of full screen and its quiet time stay as they are (T263);
- an app that goes in and out quickly does not make the row jump: the first frame is in place as
  today, and the row changes under it.

It comes late (step 6). Until then the swipe simply leaves the desktop that a full screen window
covers.

## 8. Several screens

T985 already keeps the room for this. With a row for each screen:

- **A swipe or a key moves the row of the screen where the pointer is.** The others do not move.
- **A window dragged to another screen** joins the desktop in sight there.
- **A window that lies over two screens** is on one of them, and a guest on the other. When its own
  row moves, it is cut at its screen's edge, and the guest part fades with the travel.
- **A screen that goes:** the windows of its desktop in sight join the one in sight on the main
  screen, so that they stay in sight. Its other desktops join the end of the main screen's row, whole.
  macOS does this, by one report (U, [16]). All of it goes back when the screen returns, but what the
  person moved meanwhile.
- **All together** (question 1, the other answer) is a rule on top of the same model: every row goes
  to the same position at once. So the answer does not hold up steps 1 to 3.

## 9. The steps

| | What | Waits for |
| --- | --- | --- |
| 1 | Desktops with no motion, on one screen, by the control socket: made, gone to, left. What apps and the keyboard get. The random run. | T985's steps 1 and 2 |
| 2 | The motion, the swipe from the stock library, the keys. The measurements. | the owner's trial of the prototype, below |
| 3 | Moving a window: the edge, and a drag while the row moves. The dock and the launcher go to a window elsewhere. | |
| 4 | The row in the overview, and what the bar shows. | T801 |
| 5 | A row for each screen, and section 8. | T985's step 5, question 1 |
| 6 | Full screen as a desktop. | question 3 |
| 7 | Swipes from our own reading of the pad: earlier, and with our own thresholds. | D222, stage 6 |

Remembering desktops across a restart belongs to T423 and T426. Tiling belongs to T122.

**A prototype first,** in the canvas, with drawn desktops. The two-finger swipe made for T973 can move
them, as the Mac keeps three fingers for itself (K). The owner can then judge by hand what words
settle badly:

- whether the wallpaper moves with its desktop or stands still, and the gap between two;
- how far the fingers go for one desktop;
- what the bar shows. The pick: small dots, only when there is more than one desktop.

## 10. Questions for the owner

Held for now: none has been asked. The first goes together with T985's question on the menu bar.

1. **With several screens: does each have its own desktops, or do all screens change together?**
   My pick: each its own. On macOS one setting decides this and, by users' reports (U, [17]), whether
   each screen has a menu bar.
2. **Do desktops come and go by themselves, or by hand?** My pick: a new one appears past the last,
   empty ones at the end go, and nothing else ever moves (section 3).
3. **Does a full screen window become a desktop of its own?** My pick: yes, as on macOS.
4. **Does floating or tiling belong to a desktop, a screen or the whole session** (Q167)? My pick: to a
   desktop, so that one can tile while the next one floats. If a scrolling layout is among the modes
   (Q167), it would want the sideways swipe too, and that has to be settled with it.
5. **Is it right that three and four fingers do the same,** sideways for desktops and up for the
   overview? My pick: yes. Windows gives them different meanings.

## Sources

Read in December 2026.

1. Apple, Mac User Guide, [Work in multiple spaces](https://support.apple.com/guide/mac-help/work-in-multiple-spaces-mh14112/mac).
2. Apple, [Desktop & Dock settings](https://support.apple.com/guide/mac-help/change-desktop-dock-settings-mchlp1119/mac),
   the options under Mission Control.
3. Apple, [Multi-Touch gestures](https://support.apple.com/en-us/102482): four fingers, three in some
   versions.
4. GNOME Help, [Gestures on touchpads and touchscreens](https://help.gnome.org/gnome-help/touchscreen-gestures.html).
5. GNOME Help, [Workspaces](https://help.gnome.org/users/gnome-help/stable/shell-workspaces.html).
6. KDE, [Plasma 6.7](https://kde.org/announcements/plasma/6/6.7.0/).
7. Microsoft, [Touch gestures for Windows](https://support.microsoft.com/en-us/windows/touch-gestures-for-windows-a9d28305-4818-a5df-4e2b-e5590f850741).
8. Microsoft, [Multiple desktops](https://support.microsoft.com/en-us/windows/configure-multiple-desktops-in-windows-36f52e38-5b4a-557b-2ff9-e1a60c976434).
9. niri, [Workspaces](https://github.com/YaLTeR/niri/wiki/Workspaces).
10. niri, [Gestures](https://github.com/YaLTeR/niri/wiki/Gestures).
11. Apple Developer Forums, [a thread on input lost at the end of the motion](https://developer.apple.com/forums/thread/857044)
    (its summary in a search; the page itself was not reached).
12. Apple Community, [a thread on 120 Hz screens](https://discussions.apple.com/thread/256054548) (the
    same).
13. libinput, [Gestures](https://wayland.freedesktop.org/libinput/doc/latest/gestures.html).
14. [xdg-shell](https://wayland.app/protocols/xdg-shell), `xdg_toplevel`'s state `suspended`, since
    version 6.
15. [ext-workspace-v1](https://wayland.app/protocols/ext-workspace-v1).
16. Apple Community, [a thread on unplugging a display](https://discussions.apple.com/thread/255345698)
    (its summary in a search; the page itself was not reached).
17. Apple Community, threads on "Displays have separate Spaces", such as
    [this one](https://discussions.apple.com/thread/254053072) (the same).
