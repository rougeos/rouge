# An overview of every open window

Status: a study with two layouts to try in the canvas, for the owner to choose from (T801,
2026-12-28). Nothing here is decided, and nothing of it is built in the desktop.

The entries are in the canvas under Prototypes/Overview. "Overview: choose" is live: the overview opens
and closes (a button, or O), windows open and close, and it counts the windows that each change moved.
"Overview: A and B side by side" shows both over the same 14 windows.

## What was asked

The owner, 2026-12-23: "For future DE work: we'll need some sort of mission control equivalent. But
with maybe a better way to group apps and more stability to the location of things."

That is two measures:

- **Grouping:** an app's windows are seen as belonging together.
- **Stability:** a window is found where it was the last time, and one more window does not move the
  others.

## What binds already

- The behavior follows classic macOS (D63); the menu bar is at the top and the dock at the bottom (D80).
- Desktops are a row that only the person reorders. Three or four fingers up open the overview, down
  closes it ([several desktops](../../desktop/compositor/docs/proposals/several-desktops.md)).
- A window can be taken to another desktop or screen from the overview (D202).
- What moves uses the standard motion (D229, [motion.md](../docs/motion.md)): no bounce.
- What shows when the last window closes is open (D84, Q99), and is not answered here.

## How other systems do it

| System | Order and place | Grouping | What a new window does |
| --- | --- | --- | --- |
| macOS, Mission Control | Near where the windows are on the desktop | A setting; off since 10.11 | Others may move; people report shuffles |
| GNOME | Rows by the windows' height on the screen, then from start to end | None | All are laid out again |
| KDE Plasma, since 6.1 | From the number and sizes of the windows | None; asked for | All are laid out again |
| Windows, Task View | The last used first | None | Goes first; the others move on |
| ChromeOS | The last used first | None | Goes first; the others move on |
| niri | The desktops themselves, made smaller ([wiki](https://github.com/niri-wm/niri/wiki/Overview)) | None | Only its own desktop changes |

GNOME's, KDE's and ChromeOS's rows come from descriptions of their public source code and from their
bug trackers. No code and no constants were taken from them, and the layouts below use none of their
numbers.

## What people say of it

**Things that move are the common complaint.**

- macOS: with grouping on, windows are placed differently each time the view opens
  ([Apple Community, 2022](https://discussions.apple.com/thread/254441106)).
- GNOME: "It was annoying when windows were in different order every time in the overview", and
  "stability of positioning in the overview is important" (a maintainer, 2010,
  [bug 613453](https://bugzilla.gnome.org/show_bug.cgi?id=613453)).
- KDE: windows cross each other on the way and change places each time it opens, reported as an
  accessibility problem too ([bug 488828](https://bugs.kde.org/show_bug.cgi?id=488828)). Keeping the
  windows' places from the screen was given up in 6.1 as "a source of bugs"
  ([bug 493968](https://bugs.kde.org/show_bug.cgi?id=493968)).

**Grouping is wanted, but not when it hides windows.**

- KDE is asked to put an app's windows side by side, with none covering another
  ([bug 452447](https://bugs.kde.org/show_bug.cgi?id=452447)).
- macOS 10.7 always piled an app's windows. It was criticized for having no view of all windows
  uncovered; 10.8 made it a setting and 10.11 turned it off
  ([history](https://en.wikipedia.org/wiki/Mission_Control_(macOS))).
- A GNOME designer in 2010: "Grouping is worth breaking the stability" (the same bug 613453). The
  layouts below try to need no such trade.

**Size matters as well.** A GNOME designer in 2012: "make the window thumbnails as big as possible, and
keep their position stable" ([bug 637064](https://bugzilla.gnome.org/show_bug.cgi?id=637064)). The two
pull against each other: a place that is kept for later is room that no picture uses now.

**A tidy grid loses something too.** Of the grid in macOS 10.6: it "makes it look more tidy, but means
that some of the spatial information gets lost"
([a review, 2009](https://ignorethecode.net/blog/2009/09/02/obligatory-snow-leopard-post/)).

## What was measured by others

- **Layouts that stay are faster.** Spatially stable layouts were "significantly faster than the
  commonly-used recency layout", and gradual adjustments for new apps and windows "do not reduce
  performance" ([Tak and others, INTERACT 2009](https://ir.canterbury.ac.nz/handle/10092/3903)).
- **Grouped by app and in a fixed place** was built and tried by the same group: it had "performance
  and preference benefits over existing window switching tools"
  ([SCOTZ, INTERACT 2011](https://research-portal.uu.nl/en/publications/supporting-window-switching-with-spatially-consistent-thumbnail-z/)).
- **People remember places for months**, and a label helps more than the place alone; both together are
  best ([Data Mountain, UIST 1998](https://www.microsoft.com/en-us/research/publication/data-mountain-using-spatial-memory-for-document-management/)).
- **Few windows are the usual case:** about 4 open with one display, 12 with two, 18 with three, among
  16 people ([Scalable Fabric](https://microsoft.com/en-us/research/wp-content/uploads/2016/12/Fabric-submitted.pdf)).

Only the abstracts of the two INTERACT papers could be read, and the last figure is from a search's
excerpt. The figures inside the papers are not quoted for that reason.

## What follows

1. A place is given once and kept. It does not depend on the last use, on the window's size or on where
   the window lies on its desktop.
2. The place belongs to the app first, then to the window within it. That gives the grouping, with no
   window covering another.
3. A window that closes leaves its place empty. Nothing closes up under the person's hand.
4. Every window has its title and its app's icon in sight, without pointing at it.
5. When there is no room left, the view grows at its end, so that everything keeps its neighbors.

## The layouts

### A: Places

Each app has a plate at a place on the screen, with its icon and name; its windows are on it. The
desktops are a row of small pictures at the top, and the plates are those of the desktop in sight.

- There are six places from the start (three by two). With about four windows open, nothing has to give
  way before a seventh app opens. Then a column is added at the end, then a row at the bottom.
- A new app takes the first free place. An app that was closed gets its former place back, unless
  another has taken it.
- On the plate, windows have places by the same rule: one, two side by side, two by two, and on.
- From its fifth window on, an app also takes the place under its own, if that is free. Another app gets
  that place only when there is no other left, and then only the first app's windows move.
- An app is at the same place on every desktop.

### B: Columns

Each app is a column, with its icon and name at the foot, above the dock. Each desktop is a row across
the screen, so every window of every desktop is in sight at once.

- A window's place is its app and its desktop, and both can be said in words.
- A column fills from the foot up. A new app's column is added at the end.
- The pictures are the smallest of the three, and smaller again with each desktop.

### Laid out anew, to compare with

From the windows' sizes and places on the desktop, as large as they fit, as macOS and GNOME look from
outside. It is there to show the difference, not as a choice.

## What a change does in each

Counted over 500 random sets of windows for each line, on a screen of 1440 by 900 with one desktop
(`kit/apps/prototypes/test/overview.test.mjs`). "Moved" is the share of the windows already there
whose picture changed its place or size.

| Change | Windows | A: Places | B: Columns | Laid out anew |
| --- | --- | --- | --- | --- |
| A window opens | 4 | 15% | 0% | 85% |
| | 8 | 12% | 6% | 97% |
| | 14 | 19% | 12% | 87% |
| A window closed, at the next opening | 4 | 18% | 8% | 93% |
| | 8 | 15% | 9% | 96% |
| | 14 | 19% | 14% | 83% |
| A window moved on its desktop | 8 | 0% | 0% | 54% |

- What moves in A and B is almost only the same app's own windows, when its plate or column takes one
  more or one fewer.
- Another app's windows move in two cases. The grid of apps grows, and then every window becomes smaller:
  140 of 2,000 random sessions of up to 24 windows. Or, in A, an app gives back the second place it had
  taken: 12 of 2,000.
- While the overview stays open, closing windows moves nobody in A and B. The next time it opens, a grid
  with too much room is made smaller, and only what was outside the smaller grid moves into its free
  places.

**What it costs is size.** The share of the screen that the pictures cover:

| Windows | A: Places | B: Columns | Laid out anew |
| --- | --- | --- | --- |
| 4 | 17% | 7% | 34% |
| 8 | 25% | 14% | 37% |
| 14 | 28% | 16% | 38% |

The random sets lean towards two apps, which have half of all windows, as a browser and a file manager
do. Other mixes give other figures.

## Recommendation

A. It answers both measures, and its pictures are large enough to tell windows apart. B's one strength
is that it shows all desktops at once; that could become a second step of A if it is missed.

What it does not do well:

- With three apps or fewer, the lower half of the screen stays empty, kept for the apps to come.
- When a seventh app opens a column is added, and with a ninth a row. Every picture changes its place or
  size at that moment.

## Open, for the owner

- Which layout, or what is missing in both.
- Whether A starts with three places and not six. The pictures of the first three apps would be larger,
  and all would move when a fourth opens.
- Whether the seventh and the ninth app should make all pictures smaller, as in the prototype, or go
  beyond the screen's edge, a scroll away, with nothing moving.
- Whether an app's place is kept after a restart, and for how long after its last window closed.
- Whether a person can move an app's plate to another place. It fits the rule (only the person
  reorders), and it is not in the prototype.
- How a window is closed from the overview. The prototype proposes nothing: a window closes by its red
  button on the desktop.
- Whether windows in the dock (minimized) show in the overview.

## Not looked at

- Several screens, touch, and the keys that move through the overview.
- What the compositor must do for it: it comes after the choice.
