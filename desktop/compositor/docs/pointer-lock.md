# A window holds the pointer (T1672, D487)

A game played with the mouse hides the pointer, keeps it still and reads how far the mouse moved. The compositor offers
every app `zwp_pointer_constraints_v1` (lock and confine) and `zwp_relative_pointer_v1`. The code is
`src/pointer_hold.rs`, the check `test/steps/pointer_hold.py`.

The owner decided that every app may, sandboxed ones too (D487). What follows is how the rules are held.

## The rules

**Who may.** All of these, or the request waits:

- The surface's window has the keyboard. Menus, the desktop's pieces and the locked screen's program are no windows.
- The person has pressed a button in that window since it came to the front. The press that brings it forward counts.
- The pointer is over that surface, in the region the app gave.
- Nothing of the desktop's has the input: the lock, a question for an administrator or about paused apps, the choice
  of an app, the launcher, the column of notifications, a menu, a drag, a move or a resize, a swipe between desktops.
- No dialog holds the window, and its app answers.

**The mouse's own movement** goes to the same window only: the one that has the keyboard and was pressed in, while
the pointer is over it or is held by it, never over a menu of it. It does
not need a lock. It is told accelerated, in the app's own points, and raw as the device sent it.

**While locked** no `wl_pointer.motion` is sent and the pointer stays. Buttons and scrolling go to the window.

**While confined** a motion stops at the edge of the surface or of the region, and slides along it.

**While held, either way,** the screen's edges do nothing: the dock that hides does not come, and two fingers from
the touchpad's edge are the app's scroll. Three fingers still swipe between desktops.

**A hard end** takes the press with it: the app is held again only after a new one. It forgets the press also when
nothing is held at that moment (a menu, a dialog, a hang). Where something was held, the pointer is seen at once, as
the arrow, over that window whatever its app asks for, until that press. What ends it so:

- The window loses the keyboard, for whatever reason: another window or a piece of the desktop takes it, the window
  closes, is minimized or hidden, goes to another desktop, or its app ends.
- A key that the desktop keeps for itself: the switch of apps and of windows, desktops left and right, the launcher,
  the lock, the keys of the other terminals, closing with Alt-F4, Command-M and Command-H, the key to what waits, the
  screen reader's switch. The menu bar's key (Control-Escape) and the dock's key give those the keyboard, which ends
  it too. There is no key for a screenshot.
- The press with Control and Command that takes a window out, and three fingers that swipe.
- A menu, a dialog, a question, the lock, a pause of the session, an app that has stopped answering.
- Another window, or a piece of the desktop's other than a banner, over the place where a locked pointer stands.

The volume, light and media keys leave it, and so do the keys that are the app's (Escape among them).

**A visit to the menu** is the one hard end that gives the press back. The menu bar's key gives the bar the keyboard,
and the pointer is free and seen while the menu is open. If the keyboard then comes straight back to the window it was
taken from, with no button pressed meanwhile, the press counts again: a persistent lock or confinement is active again
with no click, and the app's own cursor is back. A one-shot constraint is over, as the protocol has it: the app asks
anew. A press anywhere, another window in front, a key that leads out, the lock, a question, the launcher, the switcher,
a dialog of the window's, or the window's end drops it.

**A notification's banner ends nothing.** It comes by itself, and the person did nothing. While the pointer is held,
it goes through a banner that comes, changes or goes over it, locked or confined: presses, scrolling and movement
reach the window, and the banner gets none of them. Before the pointer is held, a banner is as any piece of the
desktop: under one, a lock waits. A banner is what the banners' piece shows on the surface its file names
(`banners = …`), by that piece's own process; no app can pass for one. The column of notifications, a question, a
menu and the lock are other things, and end it. So does the key that gives a banner the keyboard.

**A soft end** keeps the press: only the pointer's place no longer fits, because a confinement's region changed, the
window moved or shrank from under the pointer, or something lies over a confined pointer's place.

**A lock's region** says where the pointer must be for the lock to begin, as the protocol has it. A change of it does
not end a lock that is active. A confinement follows its region, and stops at the region's first edge on the way.

**The app lets go** (destroys the constraint): the press stays, so a game may let go for its menu and lock again.

**The lock's hint** of where the app draws its own pointer is followed at every end, held within the window, and
told once.

## What an app could do with it against the person

| What it could try | The answer |
| --- | --- |
| Hide the pointer and draw a false one, to lead the person's clicks | While locked, every click goes to its own window. A key that leads out shows the true arrow, which it cannot hide again without a new press. It could draw a false pointer before this, with positions |
| Ask for a lock in a tiny or transparent window | It takes a press in that very window, and the keyboard |
| Ask on a surface of its own that reaches past its window | The same press and keyboard; where such a surface takes clicks, it took them before this |
| Ask again the moment it is ended | The end forgets the press |
| Ask for many surfaces | Only the one under the pointer counts, and only its own window's |
| Ask as another window opens | It is looked at again after every change: the window that takes the keyboard ends it |
| Change the region over and over | It can only move where a lock may begin, or end a confinement and let it begin again in the same window. No key waits for it |
| Set a hint to move the pointer | Only within its own window, and only while it holds it |
| Stop answering | A key is taken by the desktop before any app is asked. Marked as not answering, it loses the pointer |
| Read the mouse while the person works elsewhere | Nothing is sent to a window that has not the keyboard and a press |

## What it does not do

- With a mouse and no keyboard there is no way out of a lock that the app does not offer, but a swipe on a touchpad.
- A device that names a place and no movement (a tablet, a virtual machine's pointer) gives no movement of the
  mouse, so a view does not turn with it.
- A press in a menu of the window is not a press in the window.

## X11 programs

Each X11 app has its own Xwayland and `xwayland-satellite` (`docs/proposals/x11-apps.md`). Read in the satellite's
source at the base's pin: it passes both interfaces on, with the region and the hint, scaled as its surfaces are.
Xwayland uses them to make X11's pointer grab with a confinement and its warp of a hidden pointer, and tells raw
motion from the relative pointer. To the compositor the satellite's window is an app's window, so the rules above
hold.

What is not known, as no X11 game was tried:

- A game whose full screen window the satellite maps as a popup would not be held.
- A game through Xwayland that moves the pointer by locking it, giving a hint and destroying the lock at once. A lock
  becomes active only at the compositor's next look, so this may move nothing. It is to be tried first on the test PC.
