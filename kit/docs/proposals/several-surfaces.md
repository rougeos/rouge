# Several surfaces, or windows, in one program (T808, T820)

**State: built** but for its memory on the test PC (T808; section 7). How it works now is in
[shell-surfaces.md](../shell-surfaces.md), "Several surfaces". Several windows are
[several-windows.md](several-windows.md).

Approved by the kit coordinator on 2026-12-23.
Where it was built another way than proposed, "Built" says so. The parts of the desktop run as one
program (D236), so one program must show several surfaces at once: the bar, the dock, the
notifications, the overlays, the launcher. Files wants several windows in one program (T820). Both
stand on the same ground, so the core and the protocol are designed once, here.

**(R)** marks what was read in the code on 2026-12-23, **(M)** what was measured, **(P)** what is
proposed. "Ruled" marks what the kit coordinator has ruled. What a part is, and what happens when
one fails, is in [desktop-program.md](desktop-program.md) (T809).

## In short

- An app mounts as many `<ShellSurface>` as it wants, anywhere under its root. Nothing else changes
  in what it writes.
- There is still one React tree and one tree in the core. It gets several **roots**: today a
  surface, later a window. Each root is drawn, focused and measured on its own.
- A batch from the app is applied once. Only the roots it touches are drawn again.
- Five parts in one program take 295 MB, against 828 MB as five programs (section 1).
- Most of the backend already works with several roots, because it keeps its tables by node, and a
  node has one number in the whole program. About ten places keep one value for the program.
- A window needs more than a surface does. Section 5 lists it, so that T820 adds and rewrites
  nothing.

## 1. What it costs in memory

**One program with five surfaces takes 295 MB. Five programs with one each take 828 MB (M).** A
further surface costs about 6 MB in the same program, and about 139 MB as a program of its own.

Five surfaces in the shape of the desktop's own: a bar, a dock, a notification, a sound overlay and
a launcher with a field and nine rows. As built (a2cc33a06), in MB, the median of three runs:

| Surfaces | One program: shared out | its own | Programs of one surface each: shared out | their own |
| --- | --- | --- | --- | --- |
| 1 | 273 | 270 | 273 | 270 |
| 2 | 271 | 268 | 407 | 278 |
| 3 | 280 | 277 | 549 | 417 |
| 5 | 295 | 291 | 828 | 694 |

- "Shared out" is the proportional set size: a page that several programs use is divided among them.
  "Its own" is what no other program uses at that moment. For a program that runs alone it holds the
  libraries too, about 130 MB, which the others share as soon as there are two.
- **Threads**: 27 for one program with one surface, 28 with five; 136 for five programs.
- **The compositor** pays by the surface, not by the program: 5 MB more of shared memory for five
  surfaces, either way.
- **Taking four of the five away again** gives 2 MB back to the system, of the 23 they had added. The
  program keeps the rest for the next surface. The compositor's share comes back whole.

How it was measured: a hosted runner (aarch64), 4 processors, sway at 1920 × 1080 and scale 1, the
renderer drawing through software Vulkan. Each reading was taken only once a capture of the display
showed every surface in its place and none of the others.

The trial before the design, where each surface kept a copy of the whole tree, gave 276 MB against
826 on another machine, and 8 MB for a further surface.

What it does not say:

- **The graphics card.** On a real one, the driver's memory and the card's are other numbers. That
  measurement is the base system's coordinator's, on the test PC (step 5).
- **Large surfaces.** These are small. A surface's buffers grow with its size and the display's scale.

## 2. What an app writes

As today, more than once:

```tsx
render(
  <>
    <Part name="menu-bar"><MenuBar /></Part>
    <Part name="dock"><Dock /></Part>
  </>,
);
```

- **A surface is known by its `name`** (agreed with T809). One removed and mounted again in the same
  update stays on the screen and keeps its space. Of two with one name, the second is not shown,
  with a line.
- **Order.** Surfaces of one level are stacked in the order they were first shown, as the display
  server does it. An app that needs one above another gives it a higher level.
- **`display`** takes a display's name. A name that is there is used. One that is not gives the main
  display and one line. A surface whose display goes away is told `onClose`. Built: that was in the
  documents and never happened, as the renderer hides such a surface and says nothing; now it is
  told, once. One that waits on the main display for the one it names goes to it when that one comes.
- **What goes away:** the line that only the first surface is shown, and two limits of today: a new
  `name`, and a `keyboard` changed to or from `onPress`, take effect at the next start (R). Ruled:
  each replaces the surface right away. It is closed and made again in one commit, and its content
  stays in the tree, so nothing in it loses its state.

## 3. The core and the protocol

**One tree, several roots.** `Tree::root` is a list already, and `shell_surfaces()` gives the
surfaces in it (R). A root is a `shell_surface` node at the top; for T820, a `window` node too.
Nothing new is sent to make one: creating the node is enough.

**Events.** An event about a node needs no change: the node says which root it is in. Four events
have no node, and get an optional `root`, the root's node number:

| Event | Today | With several roots |
| --- | --- | --- |
| `key` (a key no element used) | the window's | the root that has the keyboard |
| `displayscale` | one value for the program | one for each root |
| `presented` | the batch is on the screen | when every root it changed has shown it |
| `windowclosed`, and a surface the display server closed | the window | which one |

An event with no `root` is about the app's only one, so an app with one window sees no difference.

**In the client**, a component learns which root it is in from a React context that `<ShellSurface>`
gives, and later `<Window>`. `useDisplayScale` is the first to need it: it holds one scale for the
program (R), and a bar at 1.5 beside a dock at 1 would each be told the other's.

**One commit that changes two surfaces** may reach the screen one refresh apart. Each has its own
frames, and nothing on the display server ties them. An app that needs two things to move together
keeps them in one surface.

## 4. The backend

**The renderer has what is needed (R).** An overlay each, all drawn on one thread, each with its own
state, frames, focus, layout and input. They share the graphics device. The renderer needs no patch
for this, as far as reading shows.

**The tree is shared, not copied (P).** Three ways were weighed:

| | For | Against |
| --- | --- | --- |
| Each root keeps a copy of the whole tree, and every batch is applied to each | what the trial does: 40 lines | the work and the memory of every batch, times the roots; a text field's editor and its caret would exist several times |
| Each root has a tree of its own, and the operations are sorted to them | nothing is shared | a node moved between roots, or a batch that touches two, needs an order between trees; the core's tables would be per root too |
| **One tree on the drawing thread, which every root reads** | applied once; one editor for a field; the app's order holds | each place that reads the state's tree changes to read the shared one |

The third. All roots are drawn on one thread, so sharing needs no lock.

**A batch**, then:

1. It is applied once to the shared tree. The core says which roots it changed.
2. Each of those is woken with its own share: what takes the focus, what scrolls, its motion. These
   must run in the root that holds the element, since the renderer's focus is per root.
3. The others are not touched: no layout, no frame.

**What is kept once for the program and must be kept for each root (R):**

- the surface itself: the overlay, its name, what was last asked of it, whether it was ever shown,
  the batches that wait for its first frame, the line about content that is too thick (`shell.rs`)
- the display's scale (`display_scale.rs`)
- a frame asked for by a check, and the wait for it (`present.rs`)
- the numbering of the pointer's inputs, for the drags' delay (`drags.rs`)
- which root an inspect request means (`inspect.rs`, which knows surfaces by name already)

Built: the material's parts, size and ground (`material.rs`) are a window's only, as its shape is.
They are for T820 (section 5).

What is kept by node (rectangles, offsets, pictures, lists, templates, drags) stays as it is.

**Busy** stays one for the program, since the thread is one. What a surface of the desktop draws
while it is busy is to be proposed apart (agreed with T809).

**A surface that is not shown** must cost next to nothing (T808's goal). (P) An unmounted one is
hidden and kept under its name, as today. In the trial, closing gave back 3 MB more for four of them
(M), which alone is no reason to change what happens now. Step 2 measures how long each takes to be
on the screen again; if a closed one is as quick, it is closed.

Built: a closed one is as quick, so an unmounted surface is closed. From the change in the app to the
first frame on the screen, in ms, the median of 20 (hosted runners, arm64, sway, no graphics card)
(M). The columns are two runs, and the second's machine was about 15% faster (a panel's very first
show took 51 and 44):

| | Hidden, shown again | Closed, made again |
| --- | --- | --- |
| A panel, 320 points wide | 40 | 37 |
| The same with 600 boxes in it | 70.5 | 46.5 |
| A dock | 40 | 36 |

So a name may be made up at run time. 40 surfaces that came and went, each under a name of its own,
added 2 MB to the program, and 40 more after them added nothing (M; 248.3, 250.6 and 249.4 MB;
`several.memory.come-and-go`, gh-51415877020).

## 5. What a window will need that a surface does not (T820)

None of it is in T808. All of it hangs from the root, so T808 leaves the place for it.

- **Its life.** The person closes it. The last one's close ends the process, or not
  (`runsWithoutWindow`); the others' never do. `onClose` for each.
- **A key** that survives a restart (D501), where a surface has a fixed name.
- **Its size**: the first one from its document (T668), the one the person gave it, the minimum.
- **Its first frame** waits for content (T590). That state is one for the program today (R).
- **Its frame**: the title bar, the drag region and the corners told to the compositor (`shape.rs`),
  and their release before the window goes (T668, T766), all for one window today (R).
- **Activation**: which window has the keyboard, the menu bar's commands for that one (D220), and a
  launch that brings a certain one forward.
- **Its material**: the parts, the size and the ground, one set for the program today (R).
- **Its overlays**: menus in surfaces of their own hang from one window today (`popups.rs`, R). Built:
  each shell surface has popups of its own, and a press on any surface of the program closes a menu
  open out of another. The state is kept by surface, so a window needs only a name in it.
- **Another way in the renderer**: `open_shared_window` gives a second window on the same state (R),
  where a surface is an overlay with its own. With the tree shared as above, both read one tree.

## 6. The checks (P)

Under our compositor, in one process, each seen to fail on today's code first:

- two and five surfaces, each on its level, at its size, with its own pointer and keyboard rules;
- one opened and one closed while the others stay: their pictures do not change, and they draw no
  frame for it;
- a key goes to the surface that has the keyboard, and to no other;
- one removed and mounted again under the same name in one update: it never leaves the screen, and
  the space it keeps never moves a window;
- two of one name: one is shown, with a line;
- a new `name`, and a `keyboard` changed to and from `onPress`: the surface is replaced in one commit,
  what was typed in it is still there, and the new rule holds at once;
- two displays of different scales, each component told its own. Our compositor drives one display
  today (R), so this runs on sway;
- the memory of section 1, with a bound on what a further surface may cost;
- **a part that takes long to draw holds up all of them**, since the thread is one. One part
  animates without end (the bar's) while another is updated, and the longest time between two of
  the animation's frames on the screen is read. The heavy ones are the lock screen as it comes up
  and the launcher as it opens and as each key changes its rows. Each is read twice: in one
  program, and as two programs, which is what the desktop has today. The aim is that no update of
  one part makes another miss a frame; the bound is set from the first readings, in step 2, before
  any part moves in.

Built, and what the first readings said (hosted runner, arm64, sway, the painter on the processor):

- **What JavaScript and the view take of one part's update is small**: 1.0 ms at the most for the
  launcher as it opens, 1.4 for a key in it, 6.1 for the lock screen. The check holds each under one
  frame, 16 ms.
- **The painting is not.** Without a graphics card, the launcher's first frame takes 641 ms to paint
  and the lock screen's 153, and the bar waits as long: 655 and 162 ms between two of its frames,
  where two programs give 18 and 25. So on a machine that paints with its processor the aim is not
  met. With a graphics card it is to be read on the test PC, before a heavy part moves in (step 5).
- **The longest of those waits are for drawing programs that the driver compiles the first time and keeps on
  the disk** (gh-51434920010; the kept ones removed, then left in place, twice each). The launcher's first
  frame takes 674 ms without them and 100 with them. The bar's longest wait at the first key in the launcher
  is 438 and 425 ms without, 57 and 51 with; as the lock screen comes up, 227 and 170 without, 90 and 92 with.
  They are in two folders under `XDG_CACHE_HOME`: `mesa_shader_cache`, the driver's, and
  `rune/pipeline-cache`, the renderer's. With this software driver the first holds them all: 88 files and
  2.4 MB after 37 parts of the checks, against 2 files and 224 bytes (gh-51439464478). On the image that is `~/config/cache`, and for an
  installed app its own `cache/` (R, not looked at on a machine). So a person meets the long wait in a new
  account's first session, and after an update that brings another driver or renderer. Compiling them ahead
  is T1046.
- **A surface that comes, goes or changes its size** makes sway ask every other one to draw again: one
  frame each, with no view run and nothing changed in it. That is sway's: it sends each a new
  configuration, though its size is the same. Under our compositor they draw no frame at all.

An error in one part, and its return, are T809's checks.

## 7. The order (P)

1. The tree shared, with one surface as today. Nothing to see; every check stays green. A `window`
   node is a root of that tree from the start, though no app sends one yet, so that T820 finds a
   window drawn the way a surface is.
2. Several surfaces: `shell.rs` by name, the per-root places above, the events' `root`. Measured here:
   the memory again, and how fast a hidden and a closed surface come back.
3. `useDisplayScale` (ruled: part of this task) and keys by root; `display` by name.
4. The checks, `shell-surfaces.md`, `changes.md`.
5. The memory on the test PC's graphics card, by the base system's coordinator.

T820 starts after step 3.

## Open

- **What the heavy parts do to the bar with a graphics card** (section 6), and the memory there: step 5.

Answered: waking a root through the renderer's queue costs no frame. A batch reaches a surface 0.1 ms
after it is sent, and is drawn 1.5 ms later with another surface in motion, 1.6 with none (M).
