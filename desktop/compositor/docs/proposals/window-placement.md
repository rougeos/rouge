# Where windows go

A draft of principles for task T122, for the owner to change or agree to; nothing new is built until then. The
owner asked for that order on 2026-12-18 (D172): "we should have very robust systems to remember window
layouts per monitor and avoid user frustration. We will write core principles and then build software based
on that. We should also make sure that a window can never fully be off screen, and also offer some snapping
to make it easy to position windows. We will also offer a tiling mode."

*(today)* is built, *(new)* is proposed. Three questions are for the owner.

## 1. What a person can count on

1. **A window can always be reached.** On some screen, 40 points of its title bar (of its top, if it draws
   its own) are free to press, not behind the menu bar or the dock. This holds after every event, also when
   an app changes its own size. A window that has to move for it moves by the least. *(today)*
2. **Nothing moves that you did not move,** but for promise 1 and for a window whose monitor is gone. An app
   can ask for a size, never for a place. *(today)*
3. **Unplug a monitor and plug it back, and every window is where it was:** place, size, desktop, order, and
   whether it was zoomed or in full screen. *(new: today they stay where they fled to)*
4. **The monitor counts, not the port.** *(today for an app opened again, new for the rest)*
5. **What the system moves is never remembered as your choice.** *(new)*
6. **The other monitors take no part.** Nothing on them moves, and they do not flash (D171, T121).

## 2. What is remembered, and for how long

**A place belongs to a window and a set of monitors.** The laptop alone is one set, the laptop at the desk
another. An open window has a place in each set it was used in, and takes it up when that set is connected. So
a window made small for the train is not small at the desk. A minimized window keeps its places like any other,
and comes back to the one for the monitors that are connected then.

| What | Kept |
| --- | --- |
| An open window's places, one for each set | as long as it is open *(new)* |
| A closed window's last place, by its app and the app's name for it | across restarts, the last 500 *(today)* |
| Scale, arrangement and main monitor, for each set | until changed, the last 50 sets *(new)* |

**A monitor is known by its maker, model and serial number.** Two that say the same, or one that says
nothing, are told apart by the port: the one case where swapping cables swaps windows.

**A place is kept as what it means.** The left half is the left half on a monitor of another size. Any other
place keeps its share of the room around it.

## 3. What happens to a window when

| Event | What it does |
| --- | --- |
| its monitor is unplugged | goes to the main one at once, at the same place in proportion, zoomed if it was. Desktops out of sight go along whole *(today)* |
| that monitor is back | returns at once *(new)*. Of several, each brings its own |
| monitors turn off to save power | nothing. One slow to wake has 10 seconds before it counts as unplugged *(today)* |
| the scale or resolution changes | keeps its share of the room, and has its exact old place once the old value is back *(today)* |
| the laptop's lid closes | with a monitor connected, as if the laptop's screen were unplugged *(new)*. With none the computer sleeps, and no window moves |
| the last monitor goes | nothing. The next one takes over *(today)* |

**Question 1. You moved a window while its monitor was away. Does it return with the others?** Recommended:
yes. Where you put it on the laptop is kept for the laptop alone. The other answer, "it stays where you last
put it", is right for a cable pulled for a minute, and wrong each morning at the desk. (The earlier design
in `several-screens.md`, section 6, had that other answer.)

## 4. Snapping

Today a dragged window meets a little resistance where it lines up with another window or the screen's edge,
as on macOS (T451). It never jumps. That stays.

**Question 2. What else?** Recommended: **halves, quarters and the whole, offered at the screen's edges.**

- With the pointer at the left or right edge, an outline shows the half. Let go, and the window takes it. A
  corner gives a quarter, the top the whole room. Dragged away again, the window has its old size.
- The outline stays for as long as the pointer holds still. To take the window to the next desktop, push on
  against the side. Today half a second's wait there does that, and a wait is also how one looks at an outline.
- The edge between two monitors offers nothing: windows pass there.
- The same places are in the zoom button's menu and on keys. Nobody has to drag.
- Only the window in hand changes. Its neighbors are not resized: that is what tiling is for.

macOS and Windows do this at the edges, so most people know it [1, 2]. A pull toward other windows is what
the owner turned down in T451, and zones that one draws first are a tool for few.

## 5. The tiling mode

The owner on 2026-12-23 (T607): "We already planned on having tilling mode. So yes to quick switching between
modes." All of this is new.

- **It begins** with one key, or a line in a menu, for the desktop in sight. The windows share the room with
  no overlap. A new one takes its share, and one that closes gives its share back.
- **It ends** with the same key, and every window goes back to the place it had while floating. Tiling never
  writes over a place of section 2.
- **Some windows float above it:** dialogs, the system's questions, and those that cannot take the size.
- **A tiled desktop whose monitor goes** stays tiled, and is laid out for its new room.

**Question 3. Does it belong to a desktop, a monitor or the whole session?** Recommended: a desktop. One can
tile while the next one floats, and every desktop begins floating.

**Left open:** which key, to be chosen with the system's other keys; and whether windows in a row that
scrolls sideways are a second layout. That would want the swipe that changes the desktop today.

## 6. How it is kept true

`test/steps/placement.py` goes through random sequences of these events and asks after each one whether
promise 1 holds. Promises 2 to 5 get the same in the change that builds them.

**Not promised:** the place of a window whose app was started again and gives its windows no names. Nobody
can tell which is which.

## Sources

Read in December 2026. `window-alignment.md` compares more systems.

1. Apple, Mac User Guide, [Tile windows](https://support.apple.com/guide/mac-help/mchlef287e5d/mac).
2. Microsoft, [Snap your windows](https://support.microsoft.com/windows/snap-your-windows-885a9b1e-a983-a3b1-16cd-c531795e6241).
