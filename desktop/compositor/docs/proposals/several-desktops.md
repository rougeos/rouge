# Several desktops, and the gestures between them

Design for task T629. There are several desktops, changed by keys, by the bar's dots and by three or four
fingers, and the row is seen to move: pieces 1 to 10 of the building (section 9) are done. No hand has tried
the swipe on a touchpad of ours yet.
The owner, 2026-12-22: "To support at some point in the compositor: virtual desktops + trackpad
gestures."

How it looks and how the swipe feels were settled with the owner on a canvas prototype, on 2026-12-26
and 27: section 5. The questions of section 10 are still open.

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
window opened unasked does today. "Where the person pressed" is known for a token's press, for a press in
the app itself, and for the first window of a program that was started for a press.

**Going to a window elsewhere.** When the person picks an app in the dock or the launcher, or
follows a link into one, a window on the desktop in sight comes first. If there is none, the row
moves to the app's last used window. macOS does the second by default and has a setting (D, [1]).
An app that asks by itself only gets the mark (R: the rule of T511).

Which window it is, the app says, as it uses the token. Only when the token came from the shell and named
an app does one of that app's windows in sight come in its place: the person went to the app then, and not
to a document.

**They have gone on since.** If the window's desktop was in sight as the person pressed, and they have
gone to another, that is their later wish. The window is marked, and the row does not move back.

**Closing the last window** leaves the person on that desktop. The keyboard never goes to a window
that is out of sight.

**The row's length** (question 2). The pick:

- Swiping past the last desktop that has windows shows a new, empty one.
- Empty desktops at the end of the row go when they are left.
- An empty one in the middle stays, until it is removed in the overview.

An empty desktop that shows at the end is not passed: there is one at most. When the last window of the
last desktop closes out of sight, that desktop goes too, and so do the empty ones before it.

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
- **Two-finger pinches are the app's** (T1025), as the owner asked on 2026-12-15 (spec 02).

**Keys.** Control with the arrows, as on macOS, moves by a word in most Linux apps, so it cannot be
taken. The proposal is the Super key and Control with left or right, as on Windows (K). It goes in
the table of system keys when that is made. The keys move the row of the pointer's screen, one desktop a
press, however long it is held. No key sends a window to another desktop: that is D202. A press on a dot
in the bar goes to that desktop.
A mouse has the keys, the bar and the overview.

## 5. How it moves

**Settled on the prototype** (the owner, T629), for a first build: "Yeah that's much better. We can try
with the dock remaining on top for now. I'll see how it feels in real use." So the dock's place and the
swipe's numbers can both still change once the real desktop has them.

- **The whole desktop moves,** as a card with its round corners under the bar, wallpaper included: "Since
  we're doing rounded corners UNDER the menu bar, it should be the whole desktop "card" that moves."
- **The bar stays,** black and still, with small dots for the desktops: "I like the dot indicators in the
  menu bar." They are shown only when there is more than one.
- **The dock stays,** over the cards.
- **One swipe goes one desktop at most,** however hard it is, and a weak one comes back. The first
  version could go two and felt "very sensitive"; this one is "much better".

The gap between two cards is 24 points. That is our pick: the owner was asked and did not mention it.

**While the fingers are down,** the row follows them. Past the desktop next to the one where the swipe
began it resists, as it does past either end.

- On the prototype, 900 points of two-finger scrolling were one desktop. The Mac lengthens a fast stroke,
  so this does not say how many millimeters that is on our touchpads.
- 60 mm for one desktop, whatever the screen's size, is therefore still a starting value (E), to be tried
  by hand.
- The stock library gives a swipe's travel twice: with the pointer's acceleration, and without it. The
  second is what we take: 10.5 units are a millimeter, on every touchpad. Its header says "as a mouse of
  1000 dots an inch", which would be 39.4, but its touchpad filter then slows it by 0.9 times 0.2968 (R,
  `filter-touchpad.c`, 1.32.0; T2925). The first build took 39.4, so half a desktop was 11 cm of travel.
- The first 2 mm say whether it goes sideways. The row begins to move after them, so it does not jump.

**At the lift,** what the speed would add in the next 0.25 s is added to the way the fingers have gone.
More than half a desktop goes to the next one; less comes back.

- It counts from the desktop where the swipe began, not from where the fingers lifted.
- A swipe that catches the row on its way counts from the desktop it was going to, so two quick swipes go
  two desktops along.
- The spring is the standard one for this, Follow: 0.3 s with no bounce, from the speed of the fingers
  (D229).
- A swipe that the library cancels goes back to where it began.

The scroll area that moves by pages (T1605, `kit/docs/proposals/paged-scrolling.md`) has the same rule.
The speed's 0.25 s and the spring's 0.3 s are the same there, so they are kept in `kit/design/theme.css`
(`--stroke-ahead`, `--motion-follow`), and a test holds the compositor's copies equal to them.

**The keyboard and the pointer.**

- At the lift, or at the key, the desktop is chosen. The keyboard goes to its front window at once.
- A press or a scroll while the row still settles puts the row at rest first, then goes to what is
  under the pointer. So nothing is lost, and nothing goes to a window seen elsewhere.
- Until then the pointer is over no window. The bar and the dock are reached as ever.
- Three fingers that land while the row settles catch it where it is.
- A key pressed again goes on from the desktop chosen last. Pressing quickly three times goes three
  desktops along, in one motion.

**The motion's length is in seconds,** never in frames: the same at 60 and at 120 Hz.

**With reduced motion** the row still follows the fingers. At the lift it lands at once, and a key
changes the desktop with a short fade in place: D229's rule for anything that travels. The desktop that
was in sight fades over the one that is, in 0.18 s, as a window that closes does.

**What is under way:**

- A menu closes when the row begins to move, and the column beside the desktop goes back.
- A window being dragged by its frame stays under the pointer, over the row, and is on the desktop in sight
  when it is let go. Its dialogs come along, and the window that a dialog belongs to. It keeps the keyboard.
- Something dragged from an app comes along too. Let go before the row is at rest, it lands nowhere.
- While any other button is held (a resize, a selection in an app) the row does not move.
- A scroll's glide ends, as at any touch.

**A window taken to another desktop:** dragged to the screen's edge and held there for a moment, as
on macOS (D, [1]); dragged while a key or a swipe moves the row; or moved in the overview. Where
another screen touches that edge, the window crosses to it instead. The first change comes after 0.5 s at
the edge, and each one after that 1 s later: our picks, to be tried by hand. If snapping also wants a drag to
the edge (Q167), one of the two has to give way.

## 6. How it is built

**The windows out of sight.** Some functions of the compositor want every window there is, and others
only what is in sight. T985 gave the two questions two names. But 52 functions in 17 files still went
through the library's list directly (R, main of 2026-12-26), and each had to be read and given one of the
two: that is piece 1 of section 9.

The library's list, its `Space`, holds only what is in sight. The windows of each desktop out of sight are
in a list of its own, in their order, and each keeps its place. Our own wrapper around the library's list
(`placed.rs`) holds them all, so that whoever moves or stacks a window need not know on which desktop it
is. Taking a window out of the library's list tells its app that it has left the screen (R).

A window in sight has no desktop written on it: it is on the one that its screen shows, wherever it is
dragged. A dialog is on its window's desktop, also where it lies on another screen.

What is counted or listed for a person goes by every desktop: the apps in the dock, those that ask for
attention, what comes back at the next sign-in. The record for that keeps the position of a window's
desktop in its row, though nothing reads it yet. It is left out for the first desktop, so that the file is
as before for who has one, and an older version can still read it.

The other way was to keep all of them in one list and leave the hidden ones out wherever it matters. The
two fail differently: with ours, a forgotten place misses a change of scale; with the other, a window that
nobody sees takes a click.

**What a hidden window's app is told:**

- That it has left the screen, and that it is `suspended`, a state the standard protocol has for this
  (D, [14]). A covered window is not told so, as before.
- Its frame callbacks come once a second, as a covered window's do. They have a timer of their own
  (`answer_away`), set only while such a window waits for one: a screen's pass sends the others', and a
  hidden window is in none.
- It is not told why, nor that there are desktops.
- It does not keep the screen on: that counts only what is in sight.

**Before it is seen again.** A window's app is told that it is in sight as its desktop is chosen: at the
key, or as the fingers lift. While they are down, a desktop that comes shows its windows' last pictures,
and those of an app that goes on drawing. So an app that hangs delays nothing. Telling the neighbors'
apps as three fingers land, before they move (D, [13]), is possible later, if a stopped video shows.

**Drawing.** A desktop that moves is drawn once into a picture of its own, wallpaper included, and
the pass draws two such pictures side by side. We already have such a picture, for the way that
shrinks to a fractional scale (R, `render.rs`, `ShrinkCache`).

- It is drawn again only where one of its windows changes. A blur inside it stays right, since
  nothing behind it moves.
- Between two pictures, and past the ends of the row, there is black. A desktop's round corners under
  the bar are drawn with its picture.
- An app whose window is seen on the way has its callbacks at the screen's pace, also on the desktop that
  is not in sight yet.
- The spring is the one that the desktop's end edge moves by (`spring.rs`), with a step at each refresh.
  The first picture of a movement may miss its refresh, for much is drawn anew in it. The step after it is
  one refresh all the same: the row waits, and does not jump.
- The bar and the dock are drawn over the moving pictures, so their own blur is made at each refresh.
  By their area that is less than half the cost of one 560x380 pt window's (E), which `blur-behind.md`
  has at 9 to 15 ms on our software renderers at scale 2. If that does not hold 60 Hz there, their
  blur is frozen while the row moves, as in a window's drag. On a graphics card it is not measured.
- Memory: 33 MB for each picture on a 4K screen, 17 MB on a 2560x1664 one, let go as the row rests.
- **No window's place changes** while the row moves. Only the pictures are drawn elsewhere, so no app
  is told anything on the way.
- The agent mode (D89), where the whole desktop moves away, could use the same pictures.

The wallpaper goes with its desktop (section 5). Had it stood still, each blur would have to be made
again at each refresh.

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
| 1 | Desktops on one screen, with keys and the dots in the bar. They change at once, with no motion. | |
| 2 | The motion, and the swipe from the stock library. The measurements. | |
| 3 | A window taken to another desktop: by the edge, and by a drag while the row moves. | |
| 4 | The row in the overview. | T801 |
| 5 | A row for each screen, and section 8. | T985's step 5, question 1 |
| 6 | Full screen as a desktop. | question 3 |
| 7 | Swipes from our own reading of the pad: earlier, and with our own thresholds. | D222, stage 6 |

**Steps 1 to 3 in pieces,** each landing by itself. Pieces 1 to 10 are built. From piece 6 on a person can reach
a second desktop; before it nothing could be seen.
The lines are estimates, without the checks.

| | Piece | Where | Lines | Shown by |
| --- | --- | --- | --- | --- |
| 1 | **Two names.** Every function that reads the library's list asks for all windows or for those in sight. | 17 files, one line each time | 150 | all checks unchanged |
| 2 | **The scene in two halves:** what belongs to a desktop (windows, wallpaper, round corners) and what stays (bar, dock, overlay). | `render.rs` | 150 | the same pixels |
| 3 | **Desktops,** by the control socket alone: a number for each, going to one, the keyboard, new and closed windows, dialogs, a screen that goes. | new `desktops.rs`; `placed.rs`, `state.rs`, `dialogs.rs`, `render.rs`, `control.rs`, and single lines in others | 450 | the long random run |
| 4 | **What a hidden app hears:** it left the screen, `suspended`, one callback a second. | `desktops.rs`, `render.rs`, `state.rs` | 200 | an app that waits for a callback goes on; `awake` lets the screen sleep |
| 5 | **A window elsewhere:** where a new one opens, and going to it from the dock, the launcher or a link. | `activation.rs`, `opening.rs`, `apps.rs`, `restore.rs` | 200 | the rules of section 3, one by one |
| 6 | **Keys and dots.** The row's length (question 2's pick), the row on the feed, the bar's dots. | `state.rs`, `feed.rs`, `pieces.rs`; the bar in `kit/` | 300 | a key right after a key |
| 7 | **A desktop as a picture,** held at any offset by a test command. | `render.rs`, `backend.rs`, `udev.rs`, new `row.rs` | 450 | at rest the same pixels; half way, both halves; the time of a frame |
| 8 | **The motion,** by the keys. What ends as it begins, presses while it settles, reduced motion. | `row.rs`, `edge.rs` (its spring moves out), `state.rs` | 300 | nothing is lost or goes to the wrong window |
| 9 | **The swipe,** three or four fingers, with the rule and numbers of section 5. | `udev.rs`, `scroll.rs`, `row.rs`, `control.rs` | 250 | the prototype's strokes; our numbers against `theme.css` |
| 10 | **A window taken along** (step 3). | `grabs.rs`, `drag.rs`, `desktops.rs` | 250 | a drag through a change; none is lost |

- After piece 6 there are several desktops to use. After piece 9 the owner can say how the swipe feels in
  real use.
- **The end edge** (T1731): when the row begins to move, the column beside the desktop goes back first, as
  at a press on the desktop (E).
- **Away from a full screen window,** the bar has to come over it as the row leaves it. That is what T1639
  builds for the pointer at the top. The second to be built uses the first's.

**The same files elsewhere,** on 2026-12-26:

- **T1639** (the bar over full screen) has nothing in the compositor yet. I expect it to change the one
  branch for a full screen window in the scene (`render.rs`), the same branch in `surface_under`
  (`pointer.rs`), and the feed. Piece 2 has divided that branch.
- **T985** has nothing under way; it waits for a trial with two real screens. Its step 4 (a window over
  two scales) will be in `scale.rs`, `app_scale.rs`, `render.rs` and `screens.rs`, where only piece 1's
  single lines meet it. Its step 5 (windows return with their screen) will be in `backend.rs` and
  `scale.rs`, and needs piece 3: "a window goes back to its desktop". Its page says that a window keeps its
  desktop's number since its step 2. That is not in the code. Since piece 3 a window's desktop is known at
  any time (`desktop_of`), so step 5 can keep it with the screen's name as the screen goes.

Remembering desktops across a restart belongs to T423 and T426. Tiling belongs to T122.

**The prototype** is in the canvas, "Several desktops: to try", on the branch `kit/t629-desktops`. It
draws three desktops and moves them with two fingers, as the Mac keeps three for itself (K). What came of
it is in section 5. What it could not tell: the distance on our own touchpads, and how three or four
fingers feel.

## 10. Questions for the owner

None has been asked. There are two kinds: what only a hand on a touchpad can answer, and what waits for
other work.

### To ask after some real use

These want a few days of use, not a canvas. Each has a value today, so nothing waits for the answers. All of
them are easy to change.

| What to ask | Today | What would say it is wrong |
| --- | --- | --- |
| **Is the swipe too sensitive, or too heavy?** | 60 mm of finger travel is one desktop, on every touchpad and screen. Half of that, or a quick stroke, goes to the next. | It changes by accident, or a normal stroke falls back. |
| **Is one desktop a swipe right?** | However hard the stroke, it goes one along. A second stroke right after it goes one more. | It feels held back. |
| **Three and four fingers do the same. Is that right?** (question 5) | Both go sideways along the row. Upward is kept for the overview. | One of the two is wanted for something else. |
| **Does the row come to rest fast enough?** | The standard movement of 0.3 s from the lift, and the same for a key. | One waits for it, or it goes by too fast to see where one went. |
| **A window held at the screen's side: does the desktop change too soon, or too late?** | After half a second at the side, and again after each further second there. | It changes when the window was only to be put near the side, or one stands there waiting. |
| **The empty desktop at the end: is it in the way?** (question 2) | Going past the last desktop with windows shows a new, empty one. Empty ones at the end go once they are left; one in the middle stays. | One lands on it without wanting to, or misses a way to make a desktop by hand. |
| **Is the dock right on top, standing still?** | The desktops move under the bar and the dock. | It looks loose from the desktop it belongs to. |
| **Is the black gap between two desktops right?** | 24 points. | It reads as a flash, or two desktops look like one. |

Something dragged out of an app and let go while the row still moves lands nowhere, and the app is told that
it was not taken. That is our pick too: worth a question only if it turns up.

### Waiting for other work

The first goes together with T985's question on the menu bar.

1. **With several screens: does each have its own desktops, or do all screens change together?**
   My pick: each its own. On macOS one setting decides this and, by users' reports (U, [17]), whether
   each screen has a menu bar.
2. **Do desktops come and go by themselves, or by hand?** Asked after real use, above. My pick: a new one
   appears past the last, empty ones at the end go, and nothing else ever moves (section 3).
3. **Does a full screen window become a desktop of its own?** My pick: yes, as on macOS.
4. **Does floating or tiling belong to a desktop, a screen or the whole session** (Q167)? My pick: to a
   desktop, so that one can tile while the next one floats. If a scrolling layout is among the modes
   (Q167), it would want the sideways swipe too, and that has to be settled with it.
5. **Is it right that three and four fingers do the same,** sideways for desktops and up for the
   overview? Asked after real use, above. My pick: yes. Windows gives them different meanings.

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
