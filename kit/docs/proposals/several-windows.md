# Several windows in one app (T820)

**State: built on Linux and macOS** (T820): steps 1 and 2 of section 8, and the macOS part of step 3. The
test PC has not been read. How an app uses several windows is in
[app-structure.md](../app-structure.md), "Several windows"; this page is the design and its reasons.

Accepted by the kit coordinator on 2026-12-23. Before it an app drew one window; a second `<Window>`
was not drawn, and the app's log said so. Files needs several: New Window, transfers in a window of
their own, and one dialog for each app that asks for a file (T935).

It stands on [several-surfaces.md](several-surfaces.md) (T808), which made the tree, the protocol and
the state of the drawing side ready for several roots.

**(R)** marks what was read in the code, ours or the renderer's at an earlier pin, and **(M)** what was
measured. Everything else is proposed.

## In short

- An app renders as many `<Window>` as it wants, each with an `id`, a title, a size and its own
  `onClose`. An app with one window changes nothing.
- There is one React tree and one tree in the core. Each window draws its own part of it, with its own
  focus, layout, menus and frames. A change in one draws no other.
- The app's memory and what it holds are shared, and state that lives above the windows serves them all.
- One more window of 600 × 440 costs about 10 MB, and is on the screen 22 ms after it is asked for (M,
  drawn by the processor). On a graphics card it is not measured yet (section 4).
- One rule changes for every app: a launch brings a window forward only after the app has said which
  (section 3).

## 1. What an app writes

```tsx
export const App: FC = () => {
  const { windows, close, keepSize } = useWindows(); // one row of the database for each open window

  return windows.map(w => (
    <Window
      key={w.id}
      id={w.id}
      title={w.title}
      initialSize={w.size}
      onResizeEnd={size => keepSize(w.id, size)}
      onClose={() => close(w.id)}
    >
      <Browser windowId={w.id} />
    </Window>
  ));
};
```

New Window adds a row. Closing one takes its row away. After a restart the rows are there, and so are
the windows (D501).

| New | What it is |
| --- | --- |
| `id` | Names the window in the app: one text, the same after a restart. It is what `bringForward` and the checks call it by, and what the desktop will keep its place under (T423). An app with one window leaves it out |
| `title` | A `Text`: what the window is called where the desktop lists windows, in the platform's title bar, and to a screen reader (T376). Left out: the app's name. It may change while the window is open |
| `bringForward(id)` | Brings an open window to the front, with the keyboard. False when none has that id: the app then renders it |

Everything `<Window>` has today is each window's own: `isShown`, `isLoading`, `initialSize`,
`initialContentSize`, `minSize`, `isClosable`, `isMinimizable`, `onResizeEnd`.

**A document that is open already** is asked for by its id instead of being opened twice:

```tsx
const open = (path: string) => {
  const w = windows.find(w => w.path === path);
  if (w) bringForward(w.id);
  else add(path);
};
```

- **Two windows with one id**: the second is not drawn, with a line in the log, as for surfaces. Two
  without an id count as one id, so an app of today that renders a second sees what it sees now.
- **What is outside every `<Window>`** is drawn in the first one, as today. In development a line says so
  once there are two.
- **`bringForward` shows a minimized window again.**
- **Which window was used last** the app keeps itself, from each window's own focus event. That event, with
  what caused it, and the one for a window's first frame on the screen were T949's to give a public form. It
  is `<Window onShown>` and `mayConfirm()` ([app-structure.md](../app-structure.md), "A press that
  confirms"); the focus event itself stays inside the framework.
- **Where a window goes on the screen** stays the desktop's to say.

## 2. Moving a view into a window of its own

A view that moves to another window is made again there. React cannot move a mounted component from
one parent to another.

| Kept | Lost |
| --- | --- |
| What lives above the windows: the database, controllers, queries, a transfer under way | What the view's components held in `useState` |
| What the app gives the new view: a selection, a draft, a place in a list | The caret, the undo steps and the scroll place of its fields and lists, unless the app gives them back |

So state that must survive goes above the windows. Files' transfers are the example:

```tsx
export const App: FC = () => {
  const transfers = useTransfers(); // the queue: it belongs to no window
  const { windows, close } = useWindows();
  const { poppedOut, rejoin } = usePoppedOut();

  return (
    <>
      {windows.map(w => (
        <Window key={w.id} id={w.id} title={w.title} onClose={() => close(w.id)}>
          <Browser windowId={w.id} transfers={transfers.filter(t => !poppedOut.has(t.id))} />
        </Window>
      ))}
      {transfers.filter(t => poppedOut.has(t.id)).map(t => (
        <Window key={t.id} id={`transfer:${t.id}`} title={t.name} onClose={() => rejoin(t.id)}>
          <TransferView transfer={t} />
        </Window>
      ))}
    </>
  );
};
```

Popped out, a transfer goes on: only its view is made again.

## 3. The rules

**Closing.** The person's close is that window's `onClose`, and the others stay.

- **The last open one** ends the app as today: `onClosing("closed")`, or `onClose` in an app that runs
  without a window. "Last" counts the windows that are open, not those with `isShown={false}`.
- **An app that ends with its window has not been told `onClose` until now.** With two open, it is told
  for each but the last. The last one's stays `onClosing`, so an app with one window sees no change.
- **`isClosable` and `isMinimizable`** hold for their own window, whatever others are open.
- **While work is under way** (T858) the person's close of any window waits for the app's answer, half a
  second at most, as the one window's does today. Files' last browser is not its last window when a
  transfer or a chooser is open beside it, and its collapsed transfers must still go somewhere (D524).
  An app that says which window the work belongs to is asked for that one and for the last one only.

**The `id` says which window it is.** One that a commit removes closes, and one that it adds opens, at a
size of its own.

- **The same `id` is the same window**, also when another `<Window>` takes it over in one commit: it
  keeps its size and its place, and never leaves the screen. Without an `id` that is today's rule
  (T858), unchanged.
- **Nothing is missing in between.** When one commit removes a window and adds another, the old one goes
  once the new one has its first frame, at most half a second later. So Files' last browser can close
  into its transfers, as the owner asked (T799), whatever else is open. Should the new one be replaced
  before its first frame, the old one waits for the one in its place, within the same half second.
  Another window's frame never ends that wait.
- **What happens to a window reaches that window.** Every event names it by its element, which is never
  used twice. A close, a resize or a late answer for one that is gone is dropped, and never reaches the
  one in its place.
- **A window counts as open from the commit that adds it**, not from its first frame. So an app that ends
  with its last window does not end in the gap, however late that frame is.

**A launch** brings a window forward after the app has answered it, not before. Today the one window
comes forward first, and the launch's right to take the keyboard is spent on it. With several, opening
a folder in a new window would raise another window and leave the new one without the keyboard.

- `activate` brings forward the window used last, at once, as today.
- `open`, `link` and `action` wait for the app's answer, which is what its `onLaunch` handler returns, or
  what the promise it returns ends with:

  | The answer | What comes forward, with the keyboard |
  | --- | --- |
  | a window's `id` | that window: at once when it is open, else at the commit that opens it |
  | nothing | the window that the handler's own changes opened, or else the window used last |
  | `false` | none: the app refused what was asked |

- **No commit is waited for in vain.** What the handler changed is drawn as it returns, or as its promise
  ends, so an app that had nothing to change (the folder is open already) is answered at once.
- **Each launch has an answer of its own.** Two that overlap, or a transfer that changes meanwhile, do not
  answer for one another. An app that does other work while it opens a folder returns the `id`, so that no
  other commit is taken for its answer.
- **The wait is 500 ms at most.** Then the window used last comes forward, so that a launch into a busy
  app never looks lost.
- **A window that the app opens after that** still opens in front with the keyboard: the app has it by
  then, and a new window of the app that has the keyboard takes it (R,
  `desktop/compositor/docs/activation.md`).
- **One that is open already, and is named only after that**, comes forward too, though the launch's one
  press is spent: an app that has the keyboard may bring another of its own windows forward
  (`desktop/compositor/docs/activation.md`, "Who takes the keyboard without a token"). It could have the
  same by closing that window and opening it again, and nothing is taken from another app. When the person
  has gone to another app meanwhile, it asks for attention.
- An app with one window sees it come forward a few milliseconds later than today.

**Commands** go to the window that has the keyboard. Each window has its own `CommandWindow` and
registry, as today. The menu bar shows those of the window used last while the app is in front.

**A quit** is the app's: one `onClosing("quit")`, whatever the number of windows.

**An app that is stuck** has all its windows drawn busy, since they share its thread. The person may
close each of them.

## 4. What it costs

Measured with the renderer alone, before any of this is built: a small program whose windows show a
list, 600 × 440 each, all in view (M; arm64, no graphics card, the middle of three runs,
gh-51427645867).

| Windows, each with a state of its own | Memory | Threads |
| --- | --- | --- |
| 1 | 78 MB | 9 |
| 2 | 88 MB | 12 |
| 3 | 99 MB | 15 |
| 5 | 119 MB | 21 |

- **Each window more is about 10 MB and three threads.** A larger one costs more, as its
  picture is kept in memory (R).
- **A second is on the screen 22 ms after it is asked for**, and so are the third and the fifth.
- **A closed window gives back less than a fifth of its memory.** The next one uses the rest: after 20
  windows had come and gone the program had 89.5 MB, and after 60 it had 89.7.
- **A second app instead** would cost a whole process with its JavaScript, about 135 MB for a part of
  the desktop ([several-surfaces.md](several-surfaces.md)).

**Read again in an app, once it was built (M)**, on a hosted machine with no graphics card:

- In an app that starts as an installed one does, with two memory pools, a second and a third window take
  1 and 3 MB more, with the tree, React and the menus of each. They are on the screen 23 ms after they are
  asked for (gh-51480080273, the part `several-windows`). Larger ones that also move take 9 and 2 MB
  (gh-51489597998, `tests/bench/several_windows.sh`).
- The first window keeps its frames: 62 a second and 16.3 ms at worst, alone, beside a second at rest, and
  with a second and a third in which a large square turns. The program's use of a processor goes from 9 to
  16 and 22 percent (the same run).
- Windows that come and go leave 1 kB each in the allocator (gh-51499891744), and no thread and no open file
  (300 of them, gh-51487179841). Before that some 3 to 5 MB fill once, nearly all between the 10th window and
  the 50th. What they are is not known; JavaScript's garbage they are not.

What this does not say:

- **What a window costs on a graphics card.** The renderer makes a graphics device for each window
  unless one was made ahead (R), and the machine of the trial has no card to read that on. It is read
  on the test PC as soon as an app can show two windows, with what a second window does to the frames of
  the first. If it is much, the windows of an app are made
  to share one device, which is a change to the renderer.

## 5. How it is built

**The renderer has two ways to open another window (R).**

| | Windows that share the app's state | Windows with a state each |
| --- | --- | --- |
| The renderer's name | `open_shared_window` | `open_window` |
| A change | draws every window again (R, M: ten changes, ten times in each) | draws the one it is for (M: ten changes, none in the others) |
| Like | nothing of ours | our surfaces: a state each, over one tree |

The second. [app-lifetime.md](app-lifetime.md), section 3, named the first, before the tree was shared.

**The app's own window keeps the app's own state; every further window has one of its own.** The page
first had the app's own state draw nothing, as in a program of shell surfaces. Written out, step 1 was
smaller and safer the other way (2026-12-23):

- The renderer makes one window with the app. How an app starts, the menu bar and the Dock on a Mac, the
  pictures the checks take and the inspect interface all hang from that one (R). Kept, none of it changes.
- Nothing is lost by it. A batch goes to each window by its root, the app's own like the others. The app's
  own state never ends before the program, also when its window is closed first, so JavaScript that runs
  on the interface thread hangs from nothing that goes.
- To an app all windows are alike. The two kinds differ in two places of the backend: who opens the window,
  and what its close does. The app's own is hidden, and the next window the app opens takes it.
- **So nothing of the app may lean on the app's own window.** It may be the first to close while others stay.
  Section 7 has a check for each thing that could: menus and commands, launches, a sign-out, unfinished work,
  the app's end, a new window and a screen reader.

What it costs did not decide it. In the renderer alone (arm64, software drawing, 15 starts each), an app
whose own state draws nothing has its first frame after 32.6 ms and holds 80.5 MB, and one drawn by its
own state 32.9 ms and 81.0 MB. A change is on the screen after 1.1 ms in both.

**The core** needs little: a `window` node is a root already (T808, step 1). What a `<Window>` says today
beside the operations of a batch (`loading`, `first_size`, `content_size`, `min_size`, `controls`), and
the request that opens and closes the one window, become the node's own props. The events
`windowclosed`, `windowresized` and `navigate` get a `root`, as `key` and `displayscale` have, and so
does the request `closeWindow`. The published commands are kept by window.

Two more events name their window, for T949, which gives them their public form: `presented`, once for each
window whose frame is on the screen, where today it names a batch; and one for the keyboard that comes to
a window or leaves it, with room for the cause.

A batch that changed several windows is on the screen (`presented`) as the first of them shows it. For
shell surfaces it waits for all (T808); a window that another covers whole is given no frame until it is
seen again, so waiting for all of an app's might never end (M, on sway: a start with one window over the
other had no first frame).

**The backend** keeps these once for the program today, and must keep them for each window (R):

| What | Where |
| --- | --- |
| Whether it is open, its held close | `closing.rs` |
| The hold until it has content, its loading time, its first size | `first_content.rs` |
| Its smallest size, its content's size, the person's resize | `min_size.rs`, `content_size.rs`, `resized.rs` |
| Closable, minimizable, the controls' place, what draws it | `window.rs` |
| Its corners, drag region and light or dark, told to the compositor | `shape.rs` |
| Its material | `material.rs` |
| The launch's token, and the first frame's trace | `launches.rs` |
| Its menus: kept by surface already, a window needs a number there | `popups.rs` |

Surfaces have a table that says which state draws a root and how to reach it (`shell.rs`). It becomes a
module of its own that windows use too, so that an update, a redraw and a request find either the same
way.

**The first window** is made before the app's code has run, as now, and the first `<Window>` takes it.

**macOS.** The code for the window's buttons takes the first window that AppKit lists (R, `window.rs`).
The renderer hands out each window's own, and it uses that. And the renderer keeps the app's own window,
hidden, when it closes and the app goes on (R). Shown again it would not wait for its content or take its
first size, so the app lets go of it as it closes, as an app that runs without a window does.

**The compositor** needs nothing new: it keeps a window's shape by its surface (R).

## 6. What is not in it

- **A window kept where it was on the screen** (T423). It needs the `id` of section 1 and nothing else
  from here.
- **A dialog that belongs to another app's window** (T664, T935): two more props on what is built here
  (section 9).
- **Dragging a file from one window to another.** The framework has no drag of files yet; when it comes,
  a window of the same app is a place to drop like any other.

## 7. The checks

Under our compositor and on macOS, each seen to fail on today's code first:

- two and three windows, opened and closed at run time in any order, the first one first; the last one
  ends the app, or not, by its declaration;
- each at its first size, its smallest size and the size the person gave it;
- **the app's own window closed first, others open**: menus and commands act on the window in front; a launch, a
  sign-out and the question about unfinished work find the open ones; a screen reader still reads them and is
  told of what changes; a new window opens; the app ends with its last window and not before;
- a change in one draws no frame in the others, and an animation in one goes on while another opens;
- a key, a shortcut, a menu and the mouse's back button reach the window they are for;
- a close, a resize and a launch's answer that come late, for a window that is gone, change nothing in the
  one in its place;
- the last browser closed with a transfer and a chooser open beside it, while work is under way: `onClose`
  is told, and the window that takes the work over refuses its own close and minimize;
- two launches at once, the first one answered last, and one refused;
- a menu open in one closes at a press on another;
- text typed in one stays, with its caret, while others come and go;
- a word marked or corrected, and an element dragged, are of their own window where both have a field and an
  element of the same name; the correcting and the drag go on when the other window closes (on Linux);
- `bringForward`, and each kind of launch, with the right window in front and the keyboard in it; one that
  the app answers late, and one it never answers;
- the last window replaced by another in one commit: something is on the screen at every moment, and the
  app goes on however late the new one's first frame is;
- that new one replaced in its turn before its first frame, by a window with the same `id` or another, while
  a third window draws: the old one stays until the one now in its place has its first frame, or until half
  a second after its own removal;
- an app that is stuck, with two windows;
- what 120 windows leave in memory that come and go;
- one window: every check of today, unchanged.

## 8. The order

1. **Windows on the shared ground.** An app's one window becomes a root of the tree, and what a batch
   asks reaches it by that root. Nothing to see. Its time to the first frame and its memory are held to
   today's. `<Window>` takes `id` and `title` from here on, so an app with one window can already be
   written to section 1.
2. **Several**, in four parts that land one by one:
   - 2a. A second window and any number: the table of section 5, the settings and the close of each, the
     app's own window closed before the others, and the page for authors with its example. A launch brings
     forward the window used last. This is what the file dialogs wait for.
   - 2b. `presented` for each window and the keyboard's coming and going, for T949.
   - 2c. The rest of closing: one window handing over to another in one commit while others are open
     (section 3), and unfinished work that names its window.
   - 2d. Launches by the app's answer, `bringForward`, commands by window.
3. **macOS** (the window's buttons differ), then the reading on the test PC (section 4), and one graphics
   device for an app's windows, if it asks for that.

## 9. A dialog over another program's window (T1070)

**Status: accepted by the kit coordinator, 2026-12-23, and built.** Files shows the Open and Save dialogs
of other apps (T935). Each is a window of Files that belongs to the window of the app that asked: it stands
over that window and, when it is modal, holds it.

```tsx
<Window
  key={request.id}
  id={`dialog:${request.id}`}
  title={request.title ?? t`Open`}
  parent={request.parent}
  isModal={request.isModal}
  onClose={cancel}
>
  <Chooser request={request} />
</Window>
```

| New | What it is |
| --- | --- |
| `parent` | The window that this one belongs to, as the request names it. Left out: none |
| `isModal` | Whether it holds its parent while it is open. Default false; without a parent it holds nothing |

Everything else of a `<Window>` is as in section 1, its size too: nothing here is a `Dialog`, which is drawn
inside a window.

- **An app does not ask whether it worked.** With a parent that is gone or refused, one of an X11 program, or a
  desktop that cannot do this, it is an ordinary window. One line in the log says which, never the parent's
  handle. On a Mac both props are left alone, without a line.
- **A parent that goes later** leaves the dialog open, as an ordinary window. Whether the request is over, the
  request itself says (its `signal`).
- **Where it stands and who has the keyboard** is the desktop's
  ([foreign-dialogs.md](../../../desktop/compositor/docs/proposals/foreign-dialogs.md)).
- **An app that is stuck lets go.** Once its code has not answered for 3 seconds, its modal windows hold nothing,
  until it answers. The portal's question whether the app is there counts as something to answer. The compositor
  cannot see this by itself: the thread that draws still answers it. What the keyboard does as the window is held again
  is its rule 4.
- **A launch never takes a dialog for the app's window.** "The window used last" (section 3) is never one that has
  a parent. With only such ones open, a launch finds the app as if it had no window.
- **Escape is the content's**, as in any window: a panel open in it takes the first, and the dialog's own Cancel the
  next.

**How it is built.**

- **The renderer** can open a window over a handle and as modal, says both before the first picture and reports how
  it went (R). It cannot change them on a window that exists. Two things need that: the app's own window, made before
  the app has said anything (section 5), and letting go while the app is stuck. That is one small patch.
- **The core**: two more fields of the element's `window` prop. The backend passes them on in the batch that brings
  them, ahead of the window's first picture. So every window goes the same way, whoever made it.
- Each window has a parent and a mark of its own, the app's own window like any other. An app that is stuck
  lets go with all of them, and holds again what each held.

**Not in it.** A dialog over another window of the same app would be another form of `parent`. A handle of a window of
ours, for our apps when they are the ones that ask, is a task of its own.

**The checks**, under our compositor, each seen to fail without its line: the dialog as the app's only window, made
before its code runs and opened later; every way that it lets go, and the hold again once a stuck app answers; every case
of an ordinary window with its log line, and the next window without a parent; a list with a Quick Look panel, the focus
in the list, Escape twice; two dialogs for two apps beside a window of the app's own, where one changes or
closes alone and a launch passes over both.

## Ruled

By the kit coordinator, 2026-12-23:

1. The prop is `id`. React keeps `key` for itself, and a component cannot read it.
2. Another `id` in place of one is another window (section 3). Windows without an `id` keep T858's rule.
3. A launch brings a window forward after the app's answer, for `open`, `link` and `action`, within 500 ms.
4. `onClose` is told in an app that ends with its window, for every window but the last. Until now it was
   not told there at all.
5. `parent` stays with T664 and T935, on top of this.
6. The test PC is read after step 2 (section 4).
7. The app's own window keeps the app's own state (section 5), if nothing of the app leans on it when it closes
   first. The checks for that come with step 2.
