# Where an app's logic lives

An app's screens are written in two parts: **components**, which hold everything about the
interface, and **controllers**, hooks that hold everything the screen does with the world outside
it. A canvas entry, or a test, can replace a screen's controllers with fakes and keep every
component as it is, so that a whole app can be shown with made-up data in any state.

The owner set the rule on 2026-12-21, answering T161: "In general, let's also keep the idea of
having the business logic in hooks that can be mocked, like in [the reference app]. This makes
it possible to easily show even complex apps on canvas with fake data by just mocking the
controller hooks but keeping 100% of the UI logic." The reference app is a private application
whose structure the owner likes, and from which the component rules came (D94,
[component-style.md](component-style.md)). What is written here is its idea restated for this
framework; where its way does not fit ours, the section [Where this differs from the reference
app](#where-this-differs-from-the-reference-app) says what we do instead and why.

This file is the rule for apps and for every screen-sized piece of `kit/` that reaches outside
itself. The mechanism (`controller()`, `<Fakes>`) and the conversion of the Tasks app were built
in T287. A reviewer walks [review-checklist.md](review-checklist.md), which points here.

## The rule

- **A controller is a hook declared with `controller()`** (from `@rouge-kit/react`), in a file of
  its own beside the component that calls it. It reads the app's data, runs its writes and
  commands, and keeps the state of an operation it started (sending, failed and why). It returns
  one object, typed `…Controller`: values, then handlers. It returns no JSX and no words.
- **The component calls its controller directly,** at the top of its body, with the arguments it
  has (an id, a query, a writer from the app's root). The controller is not a prop, and nothing
  above the component needs to know it has one.
- **The component keeps all the UI logic:** what is selected, typed, picked, open or focused; the
  filter and the search; which list is shown and what is selected first; layout; keys, presses
  and drags; every word the user reads. A fake replaces none of this.
- **A canvas entry fakes a controller with `<Fakes>`** for the states its data cannot reach. The
  components under it run as in the app, with their own state.

## What goes where

| In the controller | In the component |
| --- | --- |
| Live queries (`useLiveQuery`) and every other read of the app's data | What the data is turned into for the eye: formatting a time, parsing a body into parts, grouping, choosing an icon |
| Writes to the database, to files, to other processes, to the network | Which control sends them, and when (a press, Return, a command's handler) |
| The state of an operation it runs: in flight, done, failed and its reason; when it ends (for example when the data shows the change) | What the screen does when it ends: closing a dialog, selecting the new row |
| Watching anything outside the tree (a folder, a socket, the platform) | Watching the tree: focus, hover, scroll, size |
| A writer or service given by the app's root, passed in as an argument | Choosing a default from the data (the Tasks app opens on the inbox when something waits): that is UI logic over data |
| | State shared by the parts of one window (a hook of its own, used by more than one component, that calls the controllers; the Tasks window's `useTasks` in `tasks-state.ts`) |
| | Every word, written localized (`<Tr>`, `` t`…` ``; [component-style.md](component-style.md#text)) |

A controller that asks again after a failure takes its pauses from
[`@rouge-kit/system/retry`](../packages/system/src/retry.ts) (`retries`, `pause`), and one that runs
at most so many things at once takes places from
[`@rouge-kit/system/at-most`](../packages/system/src/atMost.ts) (`atMost`): no timer that doubles and
no count of its own. Both end by an `AbortSignal`, and `testClock` of `@rouge-kit/system/testing`
moves the pauses in a test.

A file is opened in another app through [`@rouge-kit/apps`](../packages/apps/README.md), in a
controller: never by starting a program or by a call on the bus of the app's own.

A rename of a person's file goes through `renameWithoutReplacing` of
[`@rouge-kit/fs`](../packages/fs/README.md), and a move to another folder through its
`moveWithoutReplacing`, never `node:fs`'s `rename`, which replaces what already has the new name
(D505). A copy of one goes through `copyWithoutReplacing`. One that is deleted goes to the Trash through its `moveToTrash`, and back through `putBack`.
An item of a listed folder that is opened to be shown (a thumbnail, a preview) is opened with
`openRegularFile` of the same package: by then it can be a link or a pipe.

Two lines that are easy to cross:

- **Words.** A controller returns states and data, never wording. A reason that comes from
  outside the app (the task tool's one-line error, which the tool writes for people) is data: the
  controller passes it on as it is and the component decides where it goes. Words the app
  writes, such as "Send Answer" or "The canvas does not write files", are the component's.
- **State that is about the outside.** The Choice form's picked option and written answer are
  the component's (they exist only on the screen). "Sending" is the controller's: only it knows
  when the send began and when the file showed the answer.

## The template

A list of notes, with the controller, the component, a fake and the canvas entries. Written for
this page; the worked example in the repository is the Tasks app (below).

The controller, `useNoteList.ts`:

```ts
// The notes of a folder, newest first, and removing one: the note list's controller
// (kit/docs/app-structure.md).
import { getDb, useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";

export interface Note {
  readonly id: number;
  readonly title: string;
  readonly editedAt: number;
}

export interface NoteListController {
  readonly notes: readonly Note[];
  readonly remove: (id: number) => void;
}

export const useNoteList = controller(function useNoteList(folder: string): NoteListController {
  const notes = useLiveQuery<Note>(
    "SELECT id, title, edited_at AS editedAt FROM notes WHERE folder = ? ORDER BY edited_at DESC", [folder], ["notes"]);
  const remove = (id: number) => getDb().run("DELETE FROM notes WHERE id = ?", [id], ["notes"]);
  return { notes, remove };
});
```

The component, `noteList.tsx`, written to [component-style.md](component-style.md):

```tsx
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row } from "@rouge-kit/components";
import { Tr } from "@rouge-kit/intl";
import { useNoteList } from "./useNoteList.ts";

//
// Props.
//

interface NoteListProps {
  readonly folder: string;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-1
  p-3
`;

const NoteRow = tiwi(Row)`
  items-center
  gap-2
  px-2
  py-1
  rounded-md

  ${{
    selected: `bg-fill-1`,
  }}
`;

const Title = tiwi.text`
  grow
  text-sm
  text-primary
`;

const Empty = tiwi.text`
  text-sm
  text-secondary
`;

//
// Component.
//

export const NoteList: FC<NoteListProps> = props => {
  const { folder, testID } = props;
  const { notes, remove } = useNoteList(folder);
  const [selectedId, setSelectedId] = useState<number | undefined>(undefined);

  return (
    <Layout role="list" testID={testID}>
      {notes.length === 0 ? <Empty><Tr>No Notes</Tr></Empty> : null}
      {notes.map((note) => (
        <NoteRow key={note.id} role="listitem" $selected={note.id === selectedId} testID={`${testID}-${note.id}`} onPress={() => setSelectedId(note.id)}>
          <Title>{note.title}</Title>
          <Button isDisabled={note.id !== selectedId} onPress={() => remove(note.id)}><Tr>Remove</Tr></Button>
        </NoteRow>
      ))}
    </Layout>
  );
};
```

The canvas entries, `noteList.canvas.tsx`: the first with the real controller over a fixture
database, the second with a fake.

```tsx
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { NoteList } from "./noteList.tsx";
import { useNoteList } from "./useNoteList.ts";

const FIXTURE = `
  CREATE TABLE notes (id INTEGER PRIMARY KEY, folder TEXT, title TEXT, edited_at INTEGER);
  INSERT INTO notes (folder, title, edited_at) VALUES ('notes', 'Groceries', 2), ('notes', 'Ideas for the trip', 1);`;

// A thousand notes, more than a fixture is worth writing by hand.
const MANY: readonly Fake[] = [
  fake(useNoteList, () => ({
    notes: Array.from({ length: 1000 }, (_, i) => ({ id: i + 1, title: `Note ${i + 1}`, editedAt: 1000 - i })),
    remove: () => {},
  })),
];

export const Notes = entry("Note list", () => <NoteList folder="notes" testID="notes" />,
  { group: "Prototypes/Notes", size: [320, 240], db: FIXTURE });

export const ManyNotes = entry("Note list: a thousand notes", () => (
  <Fakes fakes={MANY}>
    <NoteList folder="notes" testID="notes-many" />
  </Fakes>
), { group: "Prototypes/Notes", size: [320, 480] });
```

What the example shows: the controller is the only file that names the database; the component
holds the selection; the fake has the controller's own type, so TypeScript checks that it takes
the same arguments and returns a whole `NoteListController`.

## A window with pages

A window whose content leads to other pages (an area, then a network's details) has its header from
the library and its place from the app. `WindowHeader` goes in `WindowFrame`'s `header`, and
`NavigationButtons` is Back and Forward. The app keeps which page is shown, in a controller, and
says once what Back and Forward do: the buttons, the keys, the menu and a mouse's back and forward
buttons then all do the same. Kept in the app's database, one row a window, the place brings a
window back on the page it showed (D501).

The controller, `usePagePlace.ts`. It is the app's, not the library's: what a page is, and what a
place holds, differ from app to app. Its table is
`page_places (window TEXT PRIMARY KEY, stack TEXT NOT NULL, at INTEGER NOT NULL)`:

```ts
// Where the person is in a window with pages, and the way they came.
import { useMemo } from "react";
import { getDb, useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";

/** The page shown, after the pages that hold it. */
export type PagePath = readonly string[];

export interface PagePlaceController {
  readonly path: PagePath;
  readonly canGoBack: boolean;
  readonly canGoForward: boolean;
  readonly show: (path: PagePath) => void;
  readonly back: () => void;
  readonly forward: () => void;
}

/** The places a window keeps; older ones are dropped. */
const KEPT = 50;

export const usePagePlace = controller(function usePagePlace(windowId: string, start: readonly PagePath[]): PagePlaceController {
  const [row] = useLiveQuery<{ stack: string; at: number }>(
    "SELECT stack, at FROM page_places WHERE window = ?", [windowId], ["page_places"]);
  const kept = row?.stack;
  const stack = useMemo<readonly PagePath[]>(() => (kept === undefined ? start : JSON.parse(kept)), [kept]);
  const at = row?.at ?? stack.length - 1;
  const path = stack[at] ?? [];

  const write = (places: readonly PagePath[], to: number) => getDb().run(
    "INSERT OR REPLACE INTO page_places (window, stack, at) VALUES (?, ?, ?)", [windowId, JSON.stringify(places), to], ["page_places"]);
  const show = (to: PagePath) => {
    if (to.join("/") === path.join("/")) {
      return;
    }
    const places = [...stack.slice(0, at + 1), to].slice(-KEPT);
    write(places, places.length - 1);
  };
  const canGoBack = at > 0;
  const canGoForward = at < stack.length - 1;
  const back = () => {
    if (canGoBack) {
      write(stack, at - 1);
    }
  };
  const forward = () => {
    if (canGoForward) {
      write(stack, at + 1);
    }
  };

  return { path, canGoBack, canGoForward, show, back, forward };
});
```

In the window, under its `CommandWindow` (the keymap has `Back` and `Forward` of
`STANDARD_COMMANDS`, with `STANDARD_SHORTCUTS` and `STANDARD_ALTERNATES`):

```tsx
const place = usePagePlace("main", [["network"]]);
useCommandHandler(Back, place.back, { isEnabled: place.canGoBack });
useCommandHandler(Forward, place.forward, { isEnabled: place.canGoForward });

<WindowFrame title={t`Settings`} isAppWindow layout="unified" header={
  <WindowHeader title={page.title} startButtons={<NavigationButtons />}
    search={<SearchField variant="light" value={query} onChange={setQuery} />}>
    <IconButton icon={ellipsis} label={t`More`} />
  </WindowHeader>
}>
```

What is searched for, and whether Back leaves the results first, is the window's own. A new page's
content is there at once, from its top, with no entrance: give the scrolling element the page's
`key`. It fades at the content's ends with `scroll-fade`.

## How fakes are supplied

In two sentences: a controller looks for a fake for itself in the nearest `<Fakes>` above it and
runs the fake if there is one, its own code if not. An entry wraps the screen in `<Fakes>` with
the fakes it wants, and everything under it, the components and their state included, is the
app's own code.

The pieces, all in `@rouge-kit/react` (`packages/react/src/fakes.tsx`):

| | |
| --- | --- |
| `controller(function useName(…): NameController { … })` | Declares a controller. The function is named so that stacks and errors name it. |
| `fake(useName, (…) => value)` | A fake: a hook with the controller's arguments and result. It may call hooks of its own (state, a timer) like any hook. |
| `<Fakes fakes={[…]}>` | Its children call these fakes. An inner `<Fakes>` adds to an outer one and wins for a controller both name. A change of which controllers are faked mounts the children again, so a component never mixes a real controller's hooks and a fake's in one life; a change to a fake alone keeps their state (hot reload of an entry). |
| `realOf(useName)` | The real hook, for a fake that changes one part of what it returns (the Tasks app's long question: the real task with a longer body) and for tests that record it. |

- **What it costs a shipped app:** one context read per controller call, and nothing else. With
  no `<Fakes>` above, the real hook runs, with no other change to the tree.
- **Prefer real data when it reaches the state.** An entry over a fixture database (the canvas's
  `db` setting) runs the real controllers and so checks more of the app. A fake is for what the
  data cannot reach: an operation in flight, a failure and its reason, an extreme (a very long
  text, a thousand rows), a state that depends on time.
- **Where fakes are written:** as constants (`readonly Fake[]`) in the canvas file, beside the
  entries that use them, with a comment saying what state they make. A fake used by more than one
  entry file is not needed yet; when it is, it goes beside the controller it fakes.
- **Fake data is made up:** roles instead of names, as the Tasks fixture says of itself, and
  nothing from the repository's real tasks or people.
- **Writers stay at the root.** A controller that changes something outside takes its writer as
  an argument from the app's root (the Tasks app's `onAnswer` and `onCreate`, made in `main.tsx`
  from `tools/task`). The canvas gives writers that refuse, so an entry that fakes nothing still
  cannot write.
- **Tests use the same mechanism.** `tools/tasks/test/controllers.test.mjs` draws the Tasks window
  over the fixture with its real controllers, records what each returned, and draws it again
  over an empty database with fakes that return the recorded values: the two trees must be equal.
  A component that read the database around its controller draws something else the second time
  (seen: with Details reading its row itself, four of the five states fail).

## Naming and files

- **One controller a file,** named after the hook in lower camel case (`useTaskDetails.ts`), beside
  the component that calls it. Its result's interface (`TaskDetailsController`) and the types it
  hands out (`TaskFile`, `Answer`) are declared in the same file, above the hook.
- **Named after what it gives the screen** (`useTaskDetails`, `useNewTask`), not after where it
  reads (`useTaskQuery`), and after the component when it serves one (`NoteList` →
  `useNoteList`).
- **Arguments** are what the component has, from general to specific (the folder, then the
  file), with a writer last. **Results** follow the props' rules: `readonly` fields, values
  before handlers, every boolean a predicate (`isSending`, `canSend`), `undefined` for what is
  absent in our own types. Rows read from SQLite keep its `null` for now.
- **Each component calls its own.** A nested component that reaches outside (the Tasks details,
  the choice inside them) calls its own controller rather than receiving one from its parent; a
  parent that already holds what the child needs (the folder's files) passes that down instead
  of the child querying it again.
- **A file that is not a component is a `.ts` file.** Controllers have no JSX, so the component
  structure check does not read them.

## How it meets the other rules

- **One component a file, props, no spreads** ([component-style.md](component-style.md)): unchanged.
  A controller is not a component and not a prop.
- **No helper used once** ([Files and parts](component-style.md#files-and-parts)): a controller
  is called from one place in the app, but it is not a helper: it is the seam the canvas and the
  tests replace, which is the non-obvious thing that rule allows a name for.
- **Leaf components know nothing of the app** ([Files and parts](component-style.md#files-and-parts)):
  rows, cells and bubbles take data and handlers; they call no controller. Controllers are called
  by screens and by the components that own a piece of the outside (a details pane, a form that
  sends).
- **Live queries** (`@rouge-kit/live-query`): called in controllers. A component of new app code
  does not import that package. The demo, the prototypes and the canvas's code examples were
  written before this rule and still call `useLiveQuery` in components (`apps/demo`,
  `apps/prototypes/files`, `apps/prototypes/messages`, `apps/canvas/examples/tsx/notesApp.tsx`);
  they move when they are next changed.
- **Commands** ([commands.md](commands.md)): the declarations, the shortcut table, the menus and
  `useCommandHandler` stay in the component tree, where scopes are; a handler that changes data
  calls the controller's handler, as a button's `onPress` does.
- **Localization** ([proposals/localization.md](proposals/localization.md); D95, D217): because
  controllers return no words, the words are all in components, written as messages
  ([component-style.md](component-style.md#text)). The Tasks app was moved from its `strings.ts`
  to them without a change to a controller (T170).

## When the process ends

**An app that is correct only because it gets this event is not correct.** It writes as the
person works ([D501](../../specs/10-reactive-data.md#reopening-with-work-intact)): a crash, a
kill, a power cut or a failed start end the process with nothing of the app run. What the
framework gives is a short last moment to finish a write the app holds on purpose, such as a
draft saved a few hundred milliseconds after the last key, so that the last keys are not lost
when the person closes the window right after typing them.

`onClosing(handler)`, from `@rouge-kit/react`, runs the handler once as the app's process is
about to end, with why, and returns a function that removes it. It is called in a controller's
effect, so that a component that goes away takes its handler with it:

- **Several handlers may be registered.** All are called; the process ends when all have
  settled (a handler may return a promise) or **200 ms** after the event, whichever comes first,
  whatever the app is doing then, but a write of its database (below). A handler that throws or rejects is named in one line of the
  app's log and does not stop the others. A handler that is still running at the bound is not
  told: the process ends. The framework's log says so in one line. (With the app on the drawing
  thread, `KIT_THREAD=interface`, a handler that never returns holds the thread that would end
  the process; it is ended 300 ms after the bound instead.)
- **The reason is one of three:** `"closed"` (the person closed the app's last window: its close
  button, the window menu, a shortcut), `"quit"` (the app was asked to quit with its window open:
  its Quit command, the Dock, the menu bar, the app's own call) and `"ended"` (the system ended it: a
  termination, hang-up or interrupt signal, as at the end of a session, an update restarting it,
  a terminal closed or Ctrl-C). D501 tells the first from the other two: an explicit close
  retires the window from the open set, a quit or a restart keeps it.
- **A write of the app's database is waited for.** A transaction or a single write of
  `@rouge-kit/live-query` that is under way, or waits for another's lock, as the process is told to
  end is committed first, however it ends: **4 s** from the event at most, the app's window gone
  meanwhile (but with the app on the drawing thread, where the write holds the window too). It holds the app's thread, so `onClosing` runs after it, with its 200 ms from then.
  One that takes longer is cut off, whole, with one line in the log. Not waited for: files being
  copied, a database the app opened by other means, a Rust app's own writes, and a write the app
  has only planned (a timer): that one is `onClosing`'s.
- **What the app has asked of another goes out first.** A `startApp`, `openFile` or other request
  of `@rouge-kit/apps` that opens or starts an app, still under way, is waited for, with the window
  gone: **3 s** from the event at most, the handlers' time within it, and one line in the log if it
  was not enough. A quit with none under way takes no longer. `"ended"` waits for none.
- **The event is the process's, not a window's.** An app has one window per process today. When
  it has several, closing one of them while others stay open gives nothing from this: that is the
  window's own close, for the window's component to handle. An app that runs without a window
  (below) never gets `"closed"`: its window's close does not end its process.
- **The bound is one constant,** `CLOSING_BOUND` in `crates/core/src/backend.rs`, agreed with the
  apps' coordinator (T432). It stands until an app shows a write it must hold longer than 100 ms.
- **A close before the app's first render** (T569). The app's thread connects to the framework in
  its first `render()`, which an app may hold while it prepares its data. A close, a quit or a
  signal before then is held, and the event comes as the app renders, its window hidden
  meanwhile; the bound starts then. An app that has not rendered 2 s after the close
  (`CONNECT_BOUND`, `crates/backend-rune/src/closing.rs`) is not told: the process ends, said in
  one line of its log.

Which exits give the event:

| The process ends because | The event |
| --- | --- |
| the person closed the last window | `"closed"` |
| the app was asked to quit with its window open (Quit, the Dock, the menu bar, its own call) | `"quit"`; with work under way, only its own call ends it (below) |
| SIGTERM, SIGHUP or SIGINT (a session ending on Linux, an update, a closed terminal, Ctrl-C) | `"ended"`. The first signal of the three once the closing has begun is that closing, already under way (under the app's unit the manager's stop follows the release of its name, T579); one after it ends the process at once. |
| SIGHUP to an app started with it ignored (`nohup`) | `"ended"` all the same: the runtime (Node) sets an inherited ignored signal back to its default as it starts, before the framework's code runs, so a hang-up ends the app as it did before, now with the event |
| a crash, SIGKILL, a power cut | none |
| a failed start (T384's exit, `start-failure.mjs`): nothing of the app ran | none |
| the bound itself, or a second signal during the closing | none (it is the end of the event) |
| on macOS, logging out, restarting or shutting down | none today: the renderer skips its last step on a session end (T432; not verified on the test machine, and to be done as a task of its own) |

With the interface-thread model (`KIT_THREAD=interface`, [threads.md](threads.md)) the app's own
`process.on("SIGTERM")` (or SIGINT, SIGHUP) replaces the framework's catch of that signal: an app
that wants the event on a signal registers no listener of its own for it.

The template: a draft that is saved 300 ms after the last change, and at once as the process
ends, `useDraft.ts`. The text being typed is the composer's own state; it starts from `saved`
and calls `change` on each edit:

```ts
// A message's draft, saved as the person types: the composer's controller
// (kit/docs/app-structure.md, "When the process ends").
import { useEffect, useRef } from "react";
import { getDb, useLiveQuery } from "@rouge-kit/live-query";
import { controller, onClosing } from "@rouge-kit/react";

// How long after the last change the draft is written.
const SAVE_MS = 300;

export interface DraftController {
  readonly saved: string;
  readonly change: (text: string) => void;
}

export const useDraft = controller(function useDraft(threadId: number): DraftController {
  const [row] = useLiveQuery<{ draft: string }>("SELECT draft FROM threads WHERE id = ?", [threadId], ["threads"]);
  const held = useRef<string | undefined>(undefined);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const save = () => {
    clearTimeout(timer.current);
    if (held.current === undefined) return;
    getDb().run("UPDATE threads SET draft = ? WHERE id = ?", [held.current, threadId], ["threads"]);
    held.current = undefined;
  };
  // The held draft is written when the composer goes away, and as the process ends.
  useEffect(() => {
    const off = onClosing(save);
    return () => {
      off();
      save();
    };
  }, [threadId]);
  const change = (text: string) => {
    held.current = text;
    clearTimeout(timer.current);
    timer.current = setTimeout(save, SAVE_MS);
  };
  return { saved: row?.draft ?? "", change };
});
```

A fake of this controller (`fake(useDraft, …)`) registers nothing: a canvas entry has no
process of its own to end. The check that holds the event is `closing` in the behaviour suite
(`packages/components/test/closing.py`): a write held for 30 ms is on disk after a close and
after each of the three signals, a handler that never settles and one that never returns are
ended at the bound, and a third signal ends the process at once (the second is the closing under
way); `launches` holds the same under the app's unit's stop.

### Text that is held as it is typed

The template above is for a short draft in one composer. Where the text is long, or shown in more than
one place, hold it as Notes does (`apps/notes/src/heldEdits.ts`; why: specs/10, "Typed text is held for
a moment before it is saved"):

- **Write after a pause of 400 ms, and at the latest 2 s after the first key that waits,** by a clock
  that the computer's time does not move (`performance.now`).
- **Write at once before anything leaves the text or reads the saved row:** another item, a new one, a
  search, Retry, Save a Copy, the window losing the keyboard, the editor going, Close, Quit, the
  session's end. Quit asks the person only if that write fails.
- **One held edit for a row,** shared by every editor of it and drawn by every view that shows it.
- **A write that is refused stays on screen until it is drawn as a draft.** It never outlives that draft
  being saved, nor its editor: a held edit that stays too long hides what is saved and swallows the
  keys after it. In Notes that lost 555 of 1,501 keys in one window before it was repaired.
- **Test two things:** a key that comes before a refusal is drawn, and a process that is killed.

## After a crash

An app whose run crashed with windows open can offer them at the next start that a person asks for.
It learns of its own runs only, and of nothing but window `id`s.

```ts
import { crashedRun, forgetCrash, onLaunch } from "@rouge-kit/react";

onLaunch(launch => {
  if (launch.kind !== "activate" || !launch.isByPress) return;
  const crashed = crashedRun();
  if (!crashed) return;
  // Offer those of crashed.windows that the app's data still has and that are not open, once.
  forgetCrash(crashed.run);
});
```

- **`crashedRun()`** is `{ run, windows }`, or `undefined`. It stays, through later runs, until
  `forgetCrash(run)`. A later crash of a run with a window open takes its place. It is gone with the
  session.
- **`forgetCrashedWindow(run, id)`** takes one window out of the offer and leaves the others: call it before
  you show a window that the desktop asks you to bring back while the record still names it. `true` says that
  no crash offers it now. `false` says that one still does: a later crash had it open too, and is left as it
  is, or the record could not be read or changed. The record is in memory, so it can be changed when the
  disk is full and your database refuses every write.
- **Only a fault in the program is a crash:** SIGSEGV, SIGABRT, SIGBUS, SIGILL, SIGFPE, SIGTRAP or
  SIGSYS, as the app's unit saw it, of a run that had not begun to close. A kill (Force Quit, the
  memory guard), the memory limit, an exit with any status, a quit and a sign-out are not. A crash of
  the desktop ends an app with a status, so it is not one either.
- **`windows`** are the `id`s that were open. One the person pressed to close is not among them, even
  if the app had not dealt with that yet; a window without an `id` is never listed. More than 64, or an
  `id` over 128 bytes: no record.
- **`undefined` is no word that nothing crashed.** A run without its own unit (a start from a
  terminal, a sandbox, macOS) is never recorded, `currentRun()` is `undefined` there, and a record
  that could not be written whole is none. A crash between a press on a close button and the write of
  the list still names that window.
- **`isByPress`** of an `activate` says that the start came with an activation token, which is what a
  person's press gives. A start the system makes by itself (at sign-in, after a crash) has none. An
  app cannot tell whether the desktop will honour the token, and another program of the person's can
  make one up: use it to decide whether to ask, never to allow anything.
- **Any program of the person's that is not sandboxed** can end the app with one of these signals, or
  write the file. An offer to open the app's own windows is all that may rest on it.

The list is written by the framework as windows open and close, to the person's runtime folder, readable
by them alone, and the unit keeps it as it stops (`kit-react did-not-start`). Checked by
`packages/react/test/runs.test.mjs` and, in real user units, `test/crashed-run.units.mjs`.

## The app's database

`await LiveDb.open(path)` opens a database for this process alone, on any number of connections and
threads. The ordinary way keeps a second file beside the database in shared memory, and when the disk is
full the first write to it ends the whole app (T1694). Opened like this there is no such file, and the
write throws "database or disk is full", which the app shows as it shows any write that failed.

- **Another process is refused** with "database is locked". A new start of the app waits up to five
  seconds for the last one, which may still be ending. A database that another process has to open says so:
  `LiveDb.open(path, { isShared: true })`, which has the fault above, so only where it must be. For
  a few values that two processes write, use the small shared database below, which has not.
- **Nothing else in the app may open the file**, not even to read or copy it. As such a reader closes the
  file, the system takes away the lock that keeps other processes out, without a word, and two writers can
  then lose each other's rows. `VACUUM INTO 'path'` writes a copy through the connection that is open.
- A check that looks in from outside while the app runs copies the database and its log (`-wal`) and opens
  the copy, as `apps/files/test/reopen.py` does.

### A small database that two processes share

For a few values that a second process of the app writes while the app is open: the app's settings,
which the process of its page in Settings changes (specs/18-settings.md). Both open it the same way, and
follow it:

```ts
const path = `${appFolders().data}/settings.sqlite`;
const opened = await LiveDb.open(path, {
  isSmallShared: true,
  steps: [{ change: schema => schema.exec("CREATE TABLE IF NOT EXISTS setting (name TEXT PRIMARY KEY, value)") }],
});
if (opened instanceof LiveDb) {
  opened.watchExternal(path);
} // else the disk is full and there is no file yet: the defaults, and the next start tries again.
```

It keeps SQLite's rollback journal, which maps no file, so a full disk is an error of the one write and
the old value stays. Do not ask `isDiskFull` alone: where a quota is what is full, SQLite says "unable to
open database file". The price is that a reading and a commit shut each other out:

- **Only for something tiny that is written seldom.** Never the app's main database, and never window
  places or drafts: those are written often, by one process (`open`, `openState`). A database that keeps
  a write-ahead log is refused.
- **Every process opens it this way**, each time.
- **A write waits up to a second** for the other's, with the thread that writes standing still (the app
  goes on scrolling, and draws nothing new from its JavaScript). Past that it throws "database is
  locked": show it as any write that failed. Keep transactions short.
- **The steps only add** (a locking one is refused): an older and a newer version of the app may both
  have it open. A value that a version does not know is left alone, and one that is missing is the
  default.
- A change of the other's is seen within a few milliseconds; one that follows another within a quarter
  of a second may take as long.
- A power cut loses the last change at most. A damaged file is emptied.

## A database that a newer version made

After a rollback an app can find a database that a newer version of it wrote. With the highest
`user_version` the app knows, such a file is not opened, and is left as it was:

```ts
const db = await LiveDb.open(path, { newestVersion: 7 });
if ("reason" in db) return showNewer(db); // { reason: "newer", found: 8, newest: 7 }
```

- `openState(name, { newestVersion })` answers the same way. A newer database is never emptied, also
  where this version's SQLite cannot read its list of tables and would call it damaged.
- The version is read before anything is set, what stands in a log left behind included: the file, its
  log and their folder stay byte for byte. A missing file opens as new. A locked or damaged one is told
  as ever, and never as newer.
- A journal left by a write that was cut off (a database not in WAL) is rolled back by any reading.
- Under Bun, which has no switch for it, a log left behind is written into the file at the close.
- A database opened with `isShared` may gain the `-shm` file that any reader of it makes.
- The answer holds for what was read. Where two versions of an app can run at once, check again inside
  the write transaction that migrates.

## The database kept before a change of shape

A person can go back to the version before, which then meets the database this one wrote
([databases-going-back.md](proposals/databases-going-back.md)). So the app gives `open` its changes
as `steps` and migrates nothing itself:

```ts
const db = await LiveDb.open(path, {
  steps: [
    { isLocking: true, change: ({ exec }) => exec("CREATE TABLE IF NOT EXISTS notes (id INTEGER PRIMARY KEY, body TEXT)") },
    { change: ({ addColumn }) => addColumn("notes", "place", "TEXT") },
  ],
});
if (db.reason === "noRoom") return showNoRoom(db); // not opened, nothing changed
if (db.reason === "newer") return showNewer(db); // db.kept: { path, version, savedAt }, where there is one
```

- **A step's number is its place**, the first 1. None is removed, moved or reused. The ones a database
  has had are noted in its table `kit_steps`; without it, it has had those up to its `user_version`.
- **`isLocking`**: the version before cannot use the database after this step. Only such a step raises
  `user_version`. Whether a change locks is the question of the page's "What only adds means". The
  steps an app had before it moved to `steps` are all locking: their numbers are in files already.
- **A step looks at what is there** (`has`, `addColumn`, `IF NOT EXISTS`): a file may have the table
  or column already.
- **A locking step without `change`** is only understood: this version reads and writes a database that
  has had it, and makes none into it. A later version adds the `change`.
- **All pending steps or none**, in one transaction, with foreign keys checked at its end. `open`
  rejects where one fails.
- **One copy**, `<path>.before-change`, made where a locking step is pending, and put in the old one's
  place once the steps have committed. A step that fails, or an addition, leaves the old one. It
  shares its blocks where the file system can (btrfs).
- **No room** for it: the answer is `noRoom`, and the database is not opened.
- **`kept`** is named to a newer database's answer only if this version can read it, with the time
  noted in it (`savedAt`). What was written since is not in it. It is for reading.
- **The older form**, `{ newestVersion, shapeVersion }`, leaves the migration to the app. It keeps the
  copy before the app gets the database, so a migration that fails has already replaced it.
- `openState` keeps none.

## The app's small state

`await LiveDb.openState("windows.sqlite")` opens the database of what has to be saved even when the
disk is full: windows, open folders, panel sizes (T2063, D554). It answers, and does not throw for
either of these:

```ts
const state = await LiveDb.openState("windows.sqlite");
if (state.db !== undefined) createTables(state.db); // every table with CREATE TABLE IF NOT EXISTS
// Without one, state.reason is "noFolder", "noRoom" or "inUse": keep the state in memory.
```

- **What goes there** is what may be lost with the machine: the folder is in no history and no backup,
  and has no checksums. Settings, drafts and the record of work stay in `data/`.
- **The room** is about 1 MB: 512 KB for rows, and a log of 512 KB that stays when the database
  closes. The database grows no further, free disk or not: a write past the room fails as on a full
  disk and the rows stay as they were. A change that makes no row longer still works then.
- **One question** for every database of the framework's: `isDiskFull(error)`.
- **`isNew`** is true while it holds no table: the first start, or one that was damaged and has been
  emptied, or was gone. Two connections that open a new one at once may both be told so: make the tables in either,
  with `CREATE TABLE IF NOT EXISTS`, and take `isNew` for what to say or fill in, never for who makes
  them. On a slow disk a second connection may also be told `inUse` while the first makes the file: it
  asks again, as below. `noRoom` (the disk was full when the room was to be set aside) is tried again at the next start;
  until then the app keeps its state in memory and says nothing was remembered.
- **No file of it is removed**, by any of the framework's calls, so that two programs never end up with
  two files under one name. A damaged one is emptied in place, one program or connection at a time (a
  file `<name>.lock` beside it, made only then, holds them apart). While someone else has it open the
  answer is `inUse`. Where the disk is too full to empty it, `noRoom`. Under Bun a damaged one is not
  emptied: the call rejects.
- **The log stays in its room however many of the app's connections write** (a second window, a
  worker). Before a write, a log that is half used is started over, which takes a moment and no more
  than 100 ms. So a write is not told "full" while there is room for it. To ask how long the log is,
  `openState` holds a second connection: two more files open for each of your own.
- **Keep each write small, and leave no statement or transaction open.** One transaction may change up
  to 250 KB. An open read keeps the log from being started over: each write then stands for 100 ms and
  is still made, until the room is used and writes fail as on a full disk. Live queries read and let go.
  Write through `run` and `transaction`, not `raw`, which does none of this.
- **Two connections** (`openState` twice, one on a worker) see each other's rows. A write waits for
  the other's to end, one second at the most, where every other database says "locked" at once. What
  holds the lock is the other connection's write transaction, a few milliseconds as a rule. With two
  threads writing without a pause on a full disk, one has waited up to a second for its turn.
- **Another process** that has the file is answered "inUse" at once, within 100 ms: an app's last start
  that is still ending too. Nothing waits for it, so that a start never stands still. An app that was
  quit and opened again asks again, for as long as `LiveDb.open` would have waited:

  ```ts
  import { setTimeout as sleep } from "node:timers/promises";
  let state = await LiveDb.openState("windows.sqlite");
  for (let i = 0; state.reason === "inUse" && i < 20; i++) state = await sleep(250).then(() => LiveDb.openState("windows.sqlite"));
  ```

  Do not hold up with it what the start has to answer. State kept in memory meanwhile never replaces
  what the database turns out to hold.
- **A save that fails** ("locked" or full) is an ordinary one: keep the value in memory, write it with
  the next change, and say it once in the log, without what was in it.
- **A power cut** may lose the last writes, never the file.
- A Mac has no such folder: the database is in `data/`, with no promise about room.

## Work under way

An app says that it is doing something a quit would cut short, and the person is asked before the
quit does (T858; [proposals/work-under-way.md](proposals/work-under-way.md)). One value for the whole
app, set from what holds the work (a queue), not from a window:

```ts
const mayStart = setUnfinishedWork({ summary: t.string`Copying 214 photos`, onQuitRequest: () => showQuitQuestion() });
if (!mayStart) return; // the app is quitting: start nothing
// The person chose to finish first: when the queue is empty, quit().
// The person chose to stop: stop safely, then quit().
setUnfinishedWork(undefined); // all done, and nobody asked to quit
```

- **A quit does not end the app; it calls `onQuitRequest`.** Nothing has been taken down, and no
  answer is waited for. The app shows its question, or finishes, and calls `quit()` when it is ready.
  A second Quit calls it again: show the question that is open. With nothing set, a quit ends the app
  at once, as always.
- **Announce each piece of work before you start it, and start it only on `true`** (T1055). `false`
  says that the app is quitting, which `onClosing` has perhaps not told you yet: a quit was accepted
  while nothing was set, or `quit()` or SIGTERM came first.
  - The answer is there when the call returns. Call it for each new piece, the same `summary` too.
  - A `false` keeps what was set before. A Quit that the person cancels was never accepted, so the
    next call gives `true`.
- **What asks:** the Quit command (`role("quit")`), a Mac's Quit, its Dock and its log out, and the
  close of the one window of an app that ends with its window, which then stays. On a Mac, a log out
  that is held stops, and the Mac says so.
- **What does not ask:** `quit()` itself, and SIGTERM (the session's end, an update). There the app
  has `onClosing("ended")` and its 200 ms, and shows nothing.
- **An app that is stuck does not hold the person.** If it has not reached the question 3 s after a
  Quit, the next Quit ends it.
- **`summary` is the line the desktop reads before the session ends** (Linux). While it is set, the
  framework keeps it in the login service's list, for the question the desktop is to ask before a
  sign-out, a restart or a shutdown. The app does nothing for it.
  - The line is asked for once the work has lasted 100 ms without a break, so a save that takes a few
    ms costs the login service nothing. Work in its first 100 ms is therefore not on the list: a
    sign-out chosen in that moment does not ask. A Quit of the app is decided at once all the same, so
    set it around each save.
  - Work that stays set, such as a draft whose save failed or a long copy, is on the list from then on
    until it is cleared.
  - A new summary reaches the list within a second, so a count may change as often as it likes.
  - The line goes with the work, and with the app if it ends or crashes. It holds nothing up by itself.
  - A sandboxed app has no line yet; its quit is asked about all the same.
- **`summary` can be read by any program** of any account on the computer. It says what and how many,
  never the name of a file, a folder, a disk or a person.
- **In an app that runs without a window, Quit is no end** (T2754): the Quit command closes every
  window that the person could close, each as at its own close but told as a quit's (`onClose`'s
  `"quit"`, below), so `onQuitRequest` is not called and the process stays. A window with `isClosable={false}` stays, and so does a dialog of another
  program's window.
- **The last window's close, in an app that runs without a window,** is no quit: `onClose` is called.
  The window stays on screen until the app has answered, at most half a second, so an app that must
  keep the work visible renders another `<Window>` in the commit that takes the closed one away:

  ```tsx
  if (queue.isUnderWay && !isBrowserOpen) return <Window key="transfers" isRestorable={false} isClosable={false} onClose={onClose}>…</Window>;
  return isBrowserOpen ? <Window key="browser" onClose={closeBrowser}>…</Window> : null;
  ```

  - The window is the same one, with the new content: something is on screen the whole time. The
    `key` matters: without it React keeps the closed `<Window>`.
  - It stays at the size it had, as the same window does. For one of its own size give the two `<Window>`s
    an `id` each: the first closes as the other opens ("Several windows").
  - What the person sees when the app has no other window: the window goes as soon as the app's commit
    has none, a few milliseconds after the press. If the app does nothing in `onClose`, or is stuck, the
    window stands as it was for half a second and then goes.

## What the window is called

A window has the app's name until its `<Window>` says another:

```tsx
<Window title={folder.name} onClose={onClose}>
```

- `title` is what the desktop shows where it lists windows, what a platform's own title bar shows, and
  what a screen reader says as the person comes to the window. Give the name of what the window shows,
  the same as in its `<WindowFrame title>`, which only draws it. It may change while the window is open.
- `id` is the app's own name for the window, the same after a restart. An app with one window leaves it
  out; in an app of several each has its own ("Several windows"). By it the desktop puts a window that is
  opened again where it was ("A window that is opened again is where it was").
- A `<Window>` is at the top of the app's tree, under components and contexts only. Inside a `<Column>` or
  any other element it is refused: nothing of it is drawn, and a line in the log says why.

## A dialog that another app asked for

An app that shows Open and Save dialogs for others (`serveFileRequests`, `@rouge-kit/apps`) opens an
ordinary window for each, over the window that asked:

```tsx
<Window key={request.id} id={`dialog:${request.id}`} title={request.title ?? t`Open`} parent={request.parent} isModal={request.isModal} onClose={cancel}>
```

- `id` is one of its own for each request, so that two dialogs at once are two windows.
- `parent` is the window that asked, as the request gives it: the dialog opens over it and stays over it.
  It is handed on and nothing else, never shown or logged.
- `isModal` holds that window while the dialog is open: it takes no press and no key. It is let go when the
  dialog closes, when the app ends, and while the app has answered nothing for 3 seconds.
- The app does not ask whether it worked. Without a parent, with one that has gone, from an X11 app, or on
  a desktop that cannot do it, the window is an ordinary one and holds nothing, and a line in the log says
  which. On a Mac both are left alone.
- The app's other windows go on as they were, and none of them is held. A launch brings forward one of
  those, never a dialog, unless `onLaunch` answers with the dialog's `id`: with only dialogs open, the app
  is launched as if it had no window.
- The window has a size of its own and content like any other: it is not a `<Dialog>`, which is for a
  question. Give the focus to the list (`shouldAutoFocus`), and make Cancel a `<Button isCancel>`: Escape
  goes to what is open in the window first, a Quick Look panel or a menu, and to Cancel after that.

A whole one, with a list and Quick Look, is `packages/components/test/app/fileDialog.tsx`.

## A press that confirms

A person types a message and presses Return. In that moment a dialog opens over it, and the Return saves,
replaces or allows something that they never read. So what confirms asks first (T949):

```tsx
const save = () => {
  if (!mayConfirm()) return;
  dialog.save(name);
};
```

- **`mayConfirm()` is on the first line of the function that confirms**: a dialog's Save, Open, Replace,
  Delete or Allow, a double press on a row that opens a document, a field's Return. One line serves the
  default button, the keyboard, the pointer, a menu's choice and assistive technology.
- **Cancel does not ask.** It is taken at once, and so is Escape.
- **When it is false.** The press or the key began in the first half second of one of these:
  - the window's content is on the screen, also for a `<Window>` that took over an open one;
  - the window has the keyboard;
  - the pointer is in the window, for a press in one that does not have the keyboard. The first click on
    an inactive window acts (D213), but not when what covered that window has only just gone.
    A Linux desktop other than ours may give the keyboard before the click: there it takes a second one.
- And it is false for a held key that comes again.
- **The person presses again, and that press is judged by itself.** An early one moves nothing. The button
  is pressed on the screen as always, and nothing else is shown.
- **A press counts from the button's going down**, and a double press from its first. A Return that was
  pressed early and is held confirms nothing.
- **Ask before anything is awaited.** Outside of a press or a key there is nothing to judge, and the answer
  is false. So it is for what is in neither a `<Window>` nor a shell surface.
- **In development the log says why**: `mayConfirm() is false: of an input in the window "save": it began less
  than 500 ms after the window got the keyboard`.
- **A test that presses a dialog as it opens** waits half a second first, as a person does.
- **On the canvas nothing is in a `<Window>`**, so the answer is false there. Asked in the controller that
  saves, it is out of the way with the controller's fake.

**A shell surface is judged as a window is**, by the same line, when it takes the keyboard
(`keyboard="whileShown"` or `"onPress"`): read "surface" for "window" above. It is held from its first frame
on the screen, again when another element of its name takes it over, and again when it is shown anew after
its display went. In a surface that never takes the keyboard (`never`, the default) the answer is always
false.
One difference: the first click on an `onPress` surface that does not have the keyboard gives it that and
does not confirm, the next one does. Our compositor gives a surface the keyboard before it sends the click,
and a window after it (D213). A surface that asks something that counts is `whileShown`.

**A question that opens inside a window or a surface already in use** is a `<Dialog isUnasked>`. The rules
above say nothing of it, as the window has been there and has had the keyboard: a key that was on its way
would answer it. With `isUnasked` its buttons, Return and Escape (Cancel too) take a press only once it has
been in sight for half a second, assistive technology's as any other; the function they run still asks
`mayConfirm()`. It holds nothing of the app's own between the title and the buttons back: a field there whose
Return confirms is not covered.

```tsx
<Dialog title={t`Join this network?`} confirmLabel={t`Join`} isUnasked onConfirm={join} onCancel={close} />
```

**What it does not see.** On Linux a press is timed when the window reads it, and not when the person made it. A
window that is stuck as the dialog opens reads the press late, and one made too early can then count as made in
time. On a busy machine a key was read 7 ms after it was sent at the latest, of 60 (a hosted arm64 runner, two
busy loops a processor, the app drawing all the time). A slow script of the app's adds nothing to it, as it runs
in a thread of its own ([threads.md](threads.md)); a slow frame does.

A whole one is `packages/components/test/app/severalWindows.tsx` (`Question`).

## The first click in a window behind

The click that brings a window forward acts as any other (D213), with three exceptions that the framework
makes by itself:

- on text (a field, or text that can be selected) it moves no caret, drops no selection and moves no focus;
- on a control marked `isDestructive`, and on the main button of a `Dialog` that says `loss`, it does
  nothing;
- in a web view it does nothing at all: what a press does in a page is not the app's to say.

So an app marks each button that destroys something (`Button`, `IconButton`, `Pressable`, `CommandButton`;
a `Dialog`'s `loss` marks its main button). It writes no rule of its own. A right click opens its
menu at once, on these too.

How the framework knows which press it was: macOS says it of each press; on our Wayland desktop the
compositor's order does (the press is sent before the window gets the keyboard), also when the app was too busy
to read the two apart. Another Linux desktop may give the keyboard before the click, and X11 has no such order:
there such a press can count as an ordinary one, and act. A press's event says whether it was that click
(`isActivating`), for an element of the app's own that must treat it otherwise.

## The window's first size and its title bar

An app states them in its declaration, beside its minimum size (T561;
[shell-surfaces.md](shell-surfaces.md), "The app's id"):

```json
"kit": { "id": "com.rougeos.Files", "name": "Files", "minSize": [680, 360], "size": [980, 600], "titleBar": "hidden" }
```

- **`size` is the window's first size, not a fixed one.** The person resizes the window. An app
  that resumes the person's work keeps its window's last size in its database (D501), and that
  size is the one to restore over this one (below); `size` is what a window opens at when nothing
  was kept.
- **A window that shows a document may open at the document's size** instead (below).
- **Every way of starting reads them**: `kit-react start` and `dev`, the unit and the desktop entry
  the image ships, a start by the session's bus, and a window a kept app opens again. So they are
  never written on a command line; `--size` and `--title-bar` go over them, for development only.

### A window that opens at its document's size

An app that shows a picture or a page gives its size, and the window opens around it (T668; the
design is [proposals/window-content-size.md](proposals/window-content-size.md)):

```tsx
<Window initialContentSize={document.contentSize} isLoading={document.isLoading} onClose={onClose}>
```

`contentSize` is `{ width, height, isProportional? }`, from the app's controller.

- **It is the size of the content alone, in points**: the area of the window's `WindowContent`, or
  what is under the bar of a `WindowFrame` with none. The title bar, the insets and a sidebar are
  added by the framework, whatever their sizes are. Never add them up in an app.
- **The last size given before the window is shown counts.** A later one does nothing, and in
  development a line in the log says so. So read the size before the pixels: the window waits
  150 ms at most for an app that says it `isLoading`, then opens at `kit.size` and stays so.
- **The window stays within the screen and never goes under its smallest size** (below), which wins. A size too
  big is cut on each side on its own, as a page wants. With `isProportional: true` it keeps its
  shape, as a picture wants.
- **Fit the document inside all the same.** The window may be larger than it (the minimum) or
  smaller (the screen, a person's resize). Draw a picture in a box no larger than its own size.
- **An open window keeps its size** when its document is replaced, also by a `<Window>` with another
  `key` rendered in the same commit: that is the same window. One that closed and is rendered again
  is a new window, with its own first size.
- Which size a window opens at, the first that is given: `--size`, `size` (below), `initialSize`,
  `initialContentSize`, `size` in the declaration, the framework's default. Over all but `--size` and the
  window's `size` goes the size that the desktop kept for the window ("A window that is opened again is where
  it was").

### A window that changes size while it is open

Take `initialSize` for a window that only opens at a size the person chose before. Take `size` for one that
changes form while it is open, such as a save dialog that opens out to browse (T2309).

```tsx
// `kept` is the size of the Browse form, from `onResizeEnd`.
<Window parent={parent} isModal={isModal} isRestorable={false}
  size={isSimple ? { width: 440, height: isReplacing ? 288 : problem ? 197 : 175 } : kept ?? { width: 980, height: 600 }}
  minSize={isSimple ? { width: 440, height: 120 } : { width: 680, height: 360 }}
  onResizeEnd={isSimple ? undefined : keep} onClose={cancel}>
```

- **The value counts.** A new object with the same width and height is no change. When the value changes,
  the open window takes it: the same window, with the same content, parent and focus.
- **It is never told as `onResizeEnd`.** The person may resize the window all the same, and keeps their size
  until the app gives another value. What to keep, and for which form, is the app's: in the example the
  desktop keeps nothing, since the window is not restored.
- **The minimum changes in the same render**, where one form is smaller than another's.
- **It is held to the screen's room and the smallest size.** While the window is maximized, tiled or full
  screen nothing happens; the last value counts once it floats again.
- **The top edge and the horizontal middle stay.** On Wayland this is the desktop's to do: ours does it for a
  window with a `parent`, and leaves the top left of any other where it is.
- **To animate a change of size**, add `shouldAnimateResize`. The window follows the standard resize
  spring, turning from its current size and speed when the app changes the size again. The first size,
  sizes under Reduce Motion and changes without this prop take effect at once. If the person takes
  hold of an edge, the motion stops and their resize wins, within the window's new minimum.

#### A height that the content decides

Give numbers where the app knows the height. Give `height: "content"` where a text decides it, such as a
translated line that wraps, and put a `<WindowFit>` (the components') around what the window shows:

```tsx
<Window size={isSimple ? { width: 440, height: "content" } : kept ?? { width: 980, height: 600 }}>
  <WindowFrame title={title} isAppWindow onClose={cancel}>
    {isSimple ? <WindowFit>{options}{save}</WindowFit> : <Browser />}
  </WindowFrame>
</Window>
```

- **The window is as high as the `<WindowFit>`, with what is around the window's content** (its bar), and
  takes that again whenever it changes.
- **Nothing in a `<WindowFit>` fills.** A part that grows into the room it is given has no height of its
  own; a list there has one the app gives.
- **For a moment the new content shows in the window as it was** (two frames on Linux, one on macOS),
  since the height is known only once the content is laid out: a line that comes is cut off meanwhile. With
  numbers there is no such moment on Linux; macOS shows one frame of it for any new size.
- With no `<WindowFit>` in the window it keeps its size, and in development the log says so.

### A window that opens at the size it kept

A window the person resized opens at that size the next time (T565, D501). The app keeps the size in
its database, as it keeps the rest of its working state:

```tsx
const { size, keep } = useWindowSize();

<Window initialSize={size} onResizeEnd={keep} onClose={onClose}>
```

The template does it whole: `useWindowSize.ts` is the controller, with its table, and
`appWindow.tsx` the window.

- **`onResizeEnd` gives the size once, when the person lets go of the window's edge.** Only their own
  sizes are told: not the first one, nor one that the framework or the desktop chose, nor a
  maximized, tiled or full-screen window's. So keep what it gives, always.
- **`initialSize` is the whole window's, as `kit.size` is**, and goes over `initialContentSize`. Leave
  it out while nothing was kept: a picture nobody resized takes its size from the picture again.
- **Give it before the window is shown**: read the row before the first render, as the template does,
  or say `isLoading` meanwhile. A later value does nothing, so passing the row as it changes is fine.
- **The window stays within the screen and never goes under its smallest size.** A size kept on a
  larger display is cut for this opening only: the app is not told of the cut one.
- **Keep one for each window**, by the key the window is restored by, not one for the app: a new
  document does not open at the size another was dragged to.
- An app that runs without a window gives it on each `<Window>` it renders.
- Where the window goes on the screen is the desktop's to say, never the app's. Where the desktop has a place
  for the window (below), the size it had there goes over `initialSize`.
- To lay out by the size as it changes, follow an element with `useViewSize`.

### A window that is opened again is where it was

The desktop keeps where each window of an app was, its size, and whether it was maximized or full screen
(T423, T426; [proposals/restoring-apps.md](proposals/restoring-apps.md)). An app with one window has this with
nothing to write. In an app of several, the `id` says which window it is.

- **Give the `id` from the window's first render on, and the same one the next time.** The desktop is told once,
  before the window is there. A later one is not told, and in development a line in the log says so.
- **Make it a random one for each window that the app keeps**, its row's key for instance. Never a path or a
  title: the desktop keeps it in a file. 125 bytes at most.
- **A window that opens while the app has none takes the `id` of the one closed last.** A new one every time would
  be a new window to the desktop, though it still has the place of the closed one.
- **A window that belongs to a moment opens as a new one each time:** give a chooser, a Quick Look or a transfer
  `isRestorable={false}`. A window with a `parent` always does.
- **So does a window that opens at the size of what it shows** (`initialContentSize`, a picture's), unless it has an `id` of its
  own: it would open at the size that the last one had.
- The windows without an `id` have one place between them, that of the one used last.
- The desktop keeps 64 places for an app. An open window's stays; of the closed ones, those used last.
- On our desktop only so far. On another, and on a Mac, a window opens as before, at `initialSize`.
- After a restart, which of its windows to bring back is told to the app ([Launches](#launches), `restore`).
- An app started by hand has this too if the system gives it a data folder (`XDG_DATA_HOME`, as `kit-react
  dev` does). `--size` goes over the size it had, and that start's window is a new one.

### Windows that are forgotten

An app that keeps a row for each of its windows has rows left over: a window went without a word, and the desktop
offers it to the person for a week, or does not offer it any more. `forgottenWindows(ids)` tells the two apart
(T1771): it gives those of the `ids` that the desktop will never ask for in a `restore` again, whatever happens. No
row has to be old for that, and none may go because it is old.

```ts
// forgetWindows.ts
// The rows go whose windows the desktop has forgotten: once, after the app's start.
import type { LiveDb } from "@rouge-kit/live-query";
import { forgottenWindows } from "@rouge-kit/react";

interface Row {
  readonly key: string;
  /** What `<Window id>` was given: that of a window closed before, or the row's own key. */
  readonly id: string;
}

// `isInUse`: the app has a window for that row, or is about to open one.
export async function forgetWindows(db: LiveDb, isInUse: (key: string) => boolean): Promise<void> {
  const rows = db.raw.all<Row>("SELECT key, id FROM open_windows");
  const forgotten = new Set(await forgottenWindows(rows.map(row => row.id)));

  // Nothing is awaited from here on, so no window begins to open in between.
  db.transaction(() => {
    for (const { key, id } of rows) {
      if (!forgotten.has(id) || isInUse(key)) continue;
      db.run("DELETE FROM open_windows WHERE key = ? AND id = ?", [key, id], ["open_windows"]);
    }
  });
}
```

- **`undefined` is "nobody knows", and no row goes for it.** Ask again at the app's next start. It is so when the last
  session's record is not read within 5 s, or cannot be read; for that whole session, when it was put aside because
  the desktop did not understand it (at the next start its windows are forgotten, as nothing reads that file again);
  when nobody can say what is on the disk; at the app's very first start; in a sandbox; and on another desktop and a Mac.
- **Read the rows before you ask.** A row made meanwhile is then not among them. A window that opens before the
  answer comes is never forgotten, nor is one that a `restore` has named since the app started.
- **What the app is about to open only the app knows:** a row whose folder is still being read, before its
  `<Window>` is there. Look for it in the turn in which the row goes, as `isInUse` does.
- **Ask by the `id` that the window was given,** which is not always the row's key: a new row can have the `id` of the
  window closed last. So the row goes by both, and one that has taken the `id` meanwhile stays.
- **It says nothing of whether the app wants the window again.** After a quit, or a fault, while the session goes on the
  desktop forgets the app's windows. A row that the app itself reopens from is the app's to keep.
- **It is about windows, not about places.** The desktop can still have the place of a window that is forgotten, so
  keep the `id` of the one closed last for the next one.
- **One limit.** If the person puts back an older copy of the desktop's state folder than of the app's data, the
  desktop may ask for a window whose row is gone. Pass over the `id`, as over any that is not kept.

### The smallest a window may be

- **Most apps declare it once**: `kit.minSize`, `[width, height]` in points, for every window of the
  app. With none, it is 420 by 400, or `kit.size` on a side where that is smaller.
- **A window whose minimum depends on what it shows gives its own** (T439), which goes over it:

  ```tsx
  <Window minSize={isInspectorOpen ? WITH_INSPECTOR : ALONE} onClose={onClose}>
  ```

  `minSize` is `{ width, height }`, of the whole window, as `kit.minSize` is. Keep the values in
  constants.
- **It holds the person and the app**, on Linux and on macOS: a drag stops there, and no size the
  app gives its window goes under it.
- **It may change while the window is open.** A window smaller than its new minimum grows to it at
  once. When the minimum goes down again, the window keeps its size.
- **A window opens at its minimum** when that is larger than its first size.
- There is no maximum: a window may always be maximized or tiled, and an app draws at those sizes.

## When the window is first shown

A window is never shown blank (the owner's rule, 2026-12-22). It appears with the app's first
content already in it ([proposals/first-content.md](proposals/first-content.md), T590).

- **Every app has this, with nothing to write.** The window is shown at the app's first render that
  has something in it. Until then it is not on screen at all, however long that takes; after 1 s the
  app's log says `its window is still held: no first commit`.
- **An app that reads its data first says so**, with its controller's own state:

  ```tsx
  <Window isLoading={folder.isLoading} onClose={onClose}>
  ```

  The window then waits for `isLoading` to turn false, at most 150 ms from the first render. Past
  that it is shown with the app's loading state.
- **A loading state is not an empty window.** It draws the window's frame and what is known already:
  a title, a sidebar, a placeholder. An element that draws nothing counts as content, so an app
  that mounts an empty root first gets a blank window.
- `isLoading` is for the first showing only. A window that is on screen is never hidden by it.
- **`onShown` says when it is there** (T949): called once, as the first frame with this `<Window>`'s
  content is on the screen, its loading state included. For what counts from there: a request that now
  waits for the person. A `<Window>` that takes over an open one hears it for its own content, so give each
  request a `key` of its own. What may be pressed needs none of it ("A press that confirms").
- On X11 the window is on screen from its making, and on Windows nothing is held yet.

## A window that stays

A window that is the one place to see work under way can say that it may not be closed (T858;
[proposals/work-under-way.md](proposals/work-under-way.md)):

```tsx
<Window isClosable={!transfers.isUnderWay} isMinimizable={!transfers.isUnderWay} onClose={onClose}>
```

- **The close is refused, not announced.** A press on the close control, the window's menu or a key
  does nothing, and `onClose` is not called. Say true again, or remove the `<Window>`, as soon as the
  work is over: the next close is then as any other.
- **It holds from the commit that says it.** A close that came just before is a close.
- **It is about this window only.** A quit, a force quit and the session's end go past it, so an app
  still has to stop safely (`onClosing`).
- **It never holds the person.** An app that does not answer has no say. A refused close asks the app
  whether it is there; if it has not answered within the busy limit (1 s), the window is drawn busy
  and the next close closes it.
- **How it looks.** On a Mac the two buttons are grey and take no press. Our compositor does not draw
  this yet: the control looks live there and does nothing.
- **In a drawn frame** (the canvas, a prototype) `WindowFrame` takes the same two props. The app's own
  frame (`isAppWindow`) takes nothing: its `<Window>` says it.

## An app that runs without a window

An app may keep its process, and all it holds, when the person closes its window, so that its next
window opens at once (T486, D225; the design is
[proposals/app-lifetime.md](proposals/app-lifetime.md)). Files does, for its folder cache. An app
says so in its declaration, the `kit` section of its `package.json`:

```json
"kit": { "id": "com.rougeos.Files", "name": "Files", "runsWithoutWindow": true }
```

Who may: today, our own system apps. An app of anyone else will run without a window only while
it shows a status icon (D173, answer 5; T108), which is not built yet. An app without the field
sees no change at all.

What changes for an app that declares it:

- **Its window follows its `<Window>`.** The app renders its window's content inside a `<Window>`
  from `@rouge-kit/react`. Rendered, the window opens; removed, it closes. It may render several
  ("Several windows").
- **The person's close leaves the process.** The window goes, its content is taken down, and the
  `<Window>`'s `onClose` is called. The app removes the `<Window>` there. Until the `<Window>` is removed
  and rendered again, it draws nothing. With work under way the window waits for the app's answer
  first ("Work under way").
- **A quit closes the windows too.** Quit in such an app is no end of it, so its windows close and
  `onClose` is called for each, with `"quit"` ("A window is told why it closes", below).
- **A close before the app has drawn.** The window a start opens may be closed before the app has
  rendered its `<Window>` (a slow first render, a database read first). The close is held until
  the app's first render, and the first `<Window>` the app then mounts is that window: its
  `onClose` is called just after it mounts, once, as at any close. A launch that came before the
  close and still waits for the app's first `onLaunch` handler, and asked to show it (the start's
  own), is dropped: the close stands over it. A launch after the close, held with it (a second
  start, an action), waits until that `onClose` has run and its render committed (even for an
  `onLaunch` handler registered before the first render committed, as Files registers its own),
  then reaches
  the app's `onLaunch` in order: one that shows the app opens the window as after any close, one
  window however the two came, and an action that shows nothing leaves it closed (T569).
- **The start's window waits for the first `<Window>`.** At a visible start, the window the start
  opened waits, not on screen, until the app mounts its first `<Window>`: a render of nothing before it
  (while the app reads its data) neither hides it nor gives away a close the person makes
  meanwhile, which that `<Window>` is told. An app that wants no window for a start says so with a
  `<Window isShown={false}>`, which hides it once, and shows it when `isShown` turns true; a
  windowless start opens none and asks for none.
- **What the app keeps is its own.** A cache, a live query, a watch held above the `<Window>`
  stays. What is inside it is mounted again from the app's state when the window opens again.
- **`onClosing`** gets `"quit"` (its own `quit()`, with or without a window) and
  `"ended"` (a signal: the session's end, a stop of its unit), never `"closed"`.
- **A start with no window:** `kit-react start --windowless` starts it with none (at sign-in, or by
  the session's bus, which is the next step). `isWindowlessStart()` says so, so that the first
  render leaves the `<Window>` out.
- **Its JavaScript runs in a worker** (the default, [threads.md](threads.md)): the interface
  thread runs Node's loop through the window's state, which the app gives up while it has none.
  The launcher refuses the other models for it.
- **Its memory with no window.** The window's drawing parts are given back when it closes. As every
  installed app, it runs with two of the C library's memory pools
  ([environment.md](environment.md), "The memory pools"). And 50 ms after the window's tree is released, the
  framework asks the worker's JavaScript heap for one collection that gives its pages back (V8's
  last resort), unless a launch, a window or the process's end comes first (T541;
  `packages/react/src/release.ts`): Files held 40 to 43 MB at rest after 60 closes with it, flat,
  115 to 123 MB without. Its price: a pause of about 8 ms with no window open, and none measured
  on the next open: Files' command-line open was 2.3 to 3.9 ms faster at the median after a
  collection than with none, and one that comes soon after a close, and so holds it, was within
  2.5 ms of none at the median and 0.7 ms at the 95th percentile (ten interleaved rounds at 2 and
  4 CPUs). A full collection was tried: it keeps the young generation's high-water size
  (74 to 85 MB of heap pages at rest after hard use, against 8 MB). It gives back
  what is dead, not what the app holds: a cache kept in the worker across the close costs its size
  for as long as the app is kept, so keep there only what makes the next window fast.

- **What a program it starts inherits.** The `KIT_` variables
  (`KIT_APP_ID`, `KIT_RUNS_WITHOUT_WINDOW`, `KIT_WINDOWLESS`), as any app's child inherits
  `KIT_APP_ID`: an app that starts others' programs clears from their environment what it does
  not mean to pass.
- **Linux only, for now.** It is checked on Linux. On macOS the renderer's `keep_running` is
  untested: do not declare the field in an app meant for macOS yet.

Not yet: the session's files (the unit that starts it) and a status icon for apps that are not ours.
Those are the next steps of [proposals/app-lifetime.md](proposals/app-lifetime.md),
section 9. A launch that reaches the running app is in "Launches", below.

The template: the app's root holds its window's state and renders the window from it.

```tsx
// The app's root: its window, when it has one (kit/docs/app-structure.md, "An app that runs
// without a window").
import { useState, type FC } from "react";
import { isWindowlessStart, Window } from "@rouge-kit/react";
import { Browser } from "./browser.tsx";

export const App: FC = () => {
  const [isOpen, setOpen] = useState(!isWindowlessStart());

  if (!isOpen) return null;

  return (
    <Window onClose={() => setOpen(false)}>
      <Browser />
    </Window>
  );
};
```

The state of an app with windows to restore lives in the database, not in `useState` (D501): the
controller that holds the open windows retires one in `onClose`, when it is `"closed"`. The check is
`lifetime` in the behaviour suite (`packages/components/test/lifetime.py`).

## A window is told why it closes

`onClose` is given the reason, in the words `onClosing` uses (T3032):

| `onClose(reason)` | What happened |
| --- | --- |
| `"closed"` | The person closed **this** window: its close control, the window menu, a shortcut, Close Window. |
| `"quit"` | The person quit the app: its Quit command, Command-Q, its menu, the menu under its name, the dock, Task Manager, or the desktop's question before a disk is taken out or a link opens it anew. Or the session is ending and the desktop asked the window to close (an app that has named no window to the desktop). |

- **An app that keeps its windows** removes the `<Window>` either way, and forgets the window only when
  it is `"closed"`. One that is `"quit"` keeps its row, and is opened again at the next start:

  ```tsx
  <Window id={id} onClose={reason => close(id, reason === "quit")}>
  ```

  ```ts
  // In the controller that holds the open windows.
  function close(id: string, isKept: boolean) {
    setShown(shown => shown.filter(other => other !== id)); // taken away for now
    if (!isKept) forget(id); // the row, in the database
  }
  ```

- **An app that stays without a window** hears `"quit"` for each of its windows, and its process stays.
- **An app that ends with its windows** hears `"quit"` for each but the last one that the desktop closes;
  that one ends the app: `onClosing` with `"quit"`, and no `onClose`. Its own Quit command ends it at
  once: `onClosing` with `"quit"`, and no `onClose` at all.
- **A window that stays** (it may not be closed, or it asks about work first) is done with that quit:
  a later close of it by the person is `"closed"`.
- **At the session's end** an app that has named its windows (`<Window id>`) is not asked to close
  them: `onClose` is not called, and `onClosing` says `"ended"`.
- **Our desktop says so, just before it asks** (`rouge_window_shape_v1`, version 5). On another
  desktop, and on ours before that version, a close the desktop asks for is `"closed"`.

## Several windows

An app renders as many `<Window>`s as it wants to show, at the top of its tree (T820; the design is
[proposals/several-windows.md](proposals/several-windows.md)). Each opens as it is rendered and closes as
it is removed, whatever the others do:

```tsx
// Files' windows: a browser for each folder that is open, and the transfers while there are some.
export const App: FC = () => {
  const { browsers, transfers, closeBrowser, closeTransfers } = useWindows();

  return (
    <>
      {browsers.map((browser) => (
        <Window key={browser.id} id={browser.id} title={browser.title} initialSize={browser.size} onClose={() => closeBrowser(browser.id)}>
          <Browser id={browser.id} />
        </Window>
      ))}
      {transfers.length > 0 && (
        <Window key="transfers" id="transfers" title={t`Transfers`} isRestorable={false} onClose={closeTransfers}>
          <Transfers transfers={transfers} />
        </Window>
      )}
    </>
  );
};
```

- **Each has an `id`**, the app's own name for it, the same after a restart: the key of its row in the database.
  A second `<Window>` with the `id` of one that is open is not drawn, and a line in the
  log says so; so to show a folder that is open already, look for its window first. Two without an `id`
  count as the same.
- **The same `id` is the same window.** A `<Window>` that takes another's place in one commit, with its
  `id`, is drawn in the window that is there, which stays where the person put it. With another `id` it is
  another window.
- **Each has its own** title, sizes, `isClosable`, `onClose` and `onResizeEnd`, and its own focus, menus and
  dialogs. A key goes to the window that has the keyboard: a `<CommandWindow>` hears those of the
  `<Window>` it is in. `useDisplayScale` is that window's.
- **A `testID` is unique in its window**, not in the app: two windows that show the same screen may have the
  same ones. A check says which window it means (`surface`).
- **Closing one leaves the others**, the first one too: nothing of the app hangs from the window it started
  with. `onClose` is called for the one the person closed.
- **One that makes way for another.** When one commit takes a window away and brings another with an `id` of
  its own, the first stays on the screen, as it was, until the other has its first frame: half a second at
  most, whatever else is open. So the last browser can close into the transfers and nothing is missing in
  between. A press or a key in it meanwhile reaches nobody.
  A dialog over another app's window (`parent`) closes at once.
- **Work that is one window's.** With `windowId` in `setUnfinishedWork`, the close of that window waits for
  the app's answer, and so does the last one's; the others close at once. Without it every one waits.
- **The app's end.** An app that ends with its last window ends when the person closes the last one:
  `onClosing` with `closed`, and no `onClose` for that one (with `quit` where the desktop's Quit closed
  it). One that runs without a window goes on.
- **What is in no `<Window>`** is drawn in the first one of the tree. In development a line says so once
  there are two.
- **One tree.** The windows are parts of one tree in one process. State, contexts and controllers above them
  are shared: what one window changes, the others show, each drawing only what changed in it.

**A view that moves into a window of its own.** React keeps a component's state only where it stays in the
tree. A view that was in a panel and is now in a `<Window>` is a new one:

| It keeps | It loses |
| --- | --- |
| What is above both places: the database, a live query, a controller's state in the app's root, a context | Its own `useState` and refs, and those of what is in it |
| What a cache of the app's holds: decoded pictures, prepared lists | Where it was scrolled to, its selection, the text in a field that the app does not keep |
| | The focus: give the new window's first element `autoFocus` |

So what has to survive the move is held above both: a draft, the open item, how far the list was scrolled.

```tsx
// The draft is the app's, whichever window shows its editor.
export const App: FC = () => {
  const { draft, isDraftApart, editDraft, moveApart, moveBack, close } = useMail();

  return (
    <>
      <Window id="mail" title={t`Mail`} onClose={close}>
        <Inbox />
        {!isDraftApart && <DraftEditor draft={draft} onEdit={editDraft} onMoveApart={moveApart} />}
      </Window>
      {isDraftApart && (
        <Window id="draft" title={draft.subject} onClose={moveBack}>
          <DraftEditor draft={draft} onEdit={editDraft} />
        </Window>
      )}
    </>
  );
};
```

**Bringing one forward.** `bringForward(id)` puts an open window in front, with the keyboard, and shows it
again if it is minimized. It is false when none has that `id`, and the app then renders it, which opens it in
front:

```tsx
const showFolder = (path: string) => {
  const open = browsers.find((browser) => browser.path === path);
  if (open) bringForward(open.id);
  else addBrowser(path);
};
```

Call it for what the person just did. While they are in your app it works whether they pressed something or
not. While they are in another app it takes nothing from it: the window asks for attention. Which window comes forward for a launch is what `onLaunch` answers ("Launches", below).

Several windows asked for one after the other end in that order, the last one in front: the way to put a
whole stack back.

**Knowing that one has shown a change.** `presentedIn(id)` tells whether the person can see it (T1713):

```ts
setFolder(id, path);
const { isShown } = await presentedIn(id, { signal: AbortSignal.timeout(3000) });
```

- Only a frame of that window answers it, once the change is on the screen. `notifyOnNextCommit` is answered by
  whichever of the changed windows draws first, so in an app of several it says nothing about any one of them.
- Call it in the turn that makes the change, before or after it. What reaches the window later, by a live query
  or in a transition, is not in that turn: call it in an effect of the component that shows it.
- `isShown` is false when no window has the `id` once the change is made, when the window closes first, and once
  the signal is aborted. Another window that opens with the `id` later is another window, and answers nothing.
- A window that another covers whole, or that is minimized, shows nothing until it is seen again, and the wait
  goes on until then. Give a signal wherever somebody waits for the answer.

The check is `several-windows` in the behaviour suite (`packages/components/test/several_windows.py`).

## Launches

On Linux an app with an id is one process: its id is its name on the session bus, and a launch
while it runs reaches that process instead of starting another (T486, D225; the design is
[proposals/app-lifetime.md](proposals/app-lifetime.md), section 4). This holds with
`runsWithoutWindow` and without it: an app without the field that is launched while it is not
running starts, opens its window, and ends with its last window, as before. A piece of the desktop
(`hasWindow: false`) and an app without an id own nothing.

A launch is one of five things, and the app gets each as it comes with `onLaunch` from
`@rouge-kit/react`, in a controller's effect like `onClosing`:

```ts
type Launch =
  | { readonly kind: "activate"; readonly isByPress: boolean }     // show the app
  | { readonly kind: "restore"; readonly windows: readonly string[] } // bring back these windows
  | { readonly kind: "open"; readonly paths: readonly (string | Buffer)[]; readonly isInNewWindow?: boolean }  // show these files or folders
  | { readonly kind: "link"; readonly uri: string }                // follow this link (Settings only)
  | { readonly kind: "action"; readonly name: string; readonly input?: string };
```

- **Where they come from.** The app's own start is its first launch (`activate`, or `open` with
  `kit-react start --open PATH`, repeatable, made absolute); `--windowless` gives none. A later
  `kit-react start` of the running app hands its launch over and ends with 0. On a system whose
  image ships the app's unit, a start from outside it (a terminal) has the user manager start the
  unit and hands its launch to it, so that the installed app always runs in its unit; a build of
  your own of such an app runs under its `.Devel` id (`kit-react dev`). On our desktop, the window
  of an app that is open comes in front of the terminal the command was typed in, unless the person
  typed on or pressed something else meanwhile; it then stays where it is and asks for attention. Any program of the
  person's session may make the same calls on the bus (`org.freedesktop.Application`: `Activate`,
  `Open`, `ActivateAction`): the launcher and the dock will. Every visible start delivers exactly
  one first launch (after a restart `restore`, above; else `activate` or `open`), to a handler registered before the app's first commit
  (at the process's scope, or in a controller's effect of the first render): `isWindowlessStart()`
  false means that launch is coming, true means none is owed (a bus call that started the app
  windowless delivers its own), and there is no visible start without one.
- **After a restart** an app that had windows open gets `restore` as its first launch, on our desktop only
  and when the desktop knows the windows in time; else it comes later (T426; [proposals/restoring-apps.md](proposals/restoring-apps.md)). `windows` has the `id`s to bring back, from
  the front to the back. Show them in one commit, and no others: the app's other rows may still be on offer to the
  person. Pass over an `id` that is not kept any more. No window it names comes forward. Which rows can go is another
  question ([Windows that are forgotten](#windows-that-are-forgotten)).
  - **Answer `false` when the app cannot use what it keeps of them** (its database is of a newer version),
    also where all it does is say so. The framework then asks for the same windows again at a later start,
    for 30 days (T2919). Not for windows that are gone: pass over those.
  - **The start's `activate` is taken in** by `restore` when nobody pressed for the start. With a press, the
    `activate` comes after `restore`, and finds the windows there.
  - **The launches after it wait** until the handler has answered (return the promise of what is still to be
    read) and the windows are there, 3 seconds at most. So a file opened meanwhile finds its window.
  - **A running app** gets it too, when the person takes up the offer to open what they had. Keep the windows
    that are open.
  - **It can come while an earlier request is still being answered** (T1839). Someone asks for a folder in the
    first seconds after a sign-in, the folder is slow to look up, and `restore` arrives meanwhile. Both are given
    as they come, for only the app knows which of them counts now. An app with a window for each row adds the
    windows, as below. An app with one window keeps the offer until its requests are settled, and returns the
    promise of that. A request that opened something wins. When all have failed, look again whether the row is
    kept and still has the `id` that was named, then bring it back. Closing the app's temporary window, or a quit,
    while the offer waits ends the offer and keeps the row. Files does it so (`apps/files/src/startFiles.tsx`).

  An app with one window that it renders from its start has nothing to write: its list is empty. One that
  renders its window only for a launch renders it for `restore` too, as no `activate` may follow.

  An app that keeps a row for each window renders none before its first launch, as `restore` says which ones:

  ```ts
  const [open, setOpen] = useState<readonly string[]>([]);
  useEffect(() => onLaunch(launch => {
    if (launch.kind === "restore") {
      setOpen(now => [...new Set([...now, ...launch.windows.filter(id => rows.has(id))])]);
    } else if (launch.kind === "activate") {
      setOpen(now => (now.length ? now : [rows.create()]));
    }
  }), [rows]);
  return open.map(id => <Window key={id} id={id} onClose={() => close(id)}><Document id={id} /></Window>);
  ```

- **What is checked first**, by the framework before any of the app's code sees a call
  (`kit_core::launch`): a sandboxed caller, another user's and one whose process cannot be read are
  refused; at most 10 calls a second from one caller and 50 from all; an open carries at most 256
  local `file:` URIs, each naming an absolute path of at most 4,096 bytes once decoded (a bad
  escape, an escaped slash, a NUL or a raw blank refused); each path, in order, is in the place the
  app opens files and folders in, when it declares one (`kit.opensWithin`), and of a kind it opens
  (`kit.opens`), judged within 10 s (a disk or a network folder that does not answer is
  refused, `Stalled`); an action is one the app exports, with its input. A refusal is answered to the caller as an error with its name
  (`com.rougeos.Launch.TooMany` and so on) and named in the app's log, at most once a second for each
  kind.
- **A path is a string, or a `Buffer`** when its name is not UTF-8, which Linux allows (T663).
  `node:fs`, `@rouge-kit/fs` and `@rouge-kit/apps` take both, so an app that only opens the file passes it
  on. Never make text of the `Buffer` to open it: the text names another file. To show it, or to look at
  its ending, ask first: `typeof path === "string"`.
- **Paths come as given**, decoded but not resolved: `/a/b/../c` is passed on as it is, and `..`,
  `.` and repeated slashes are the file system's to resolve when the app opens the path (a link on
  the way makes `/a/link/../x` another file than `/a/x`). Compare paths the app has opened, never
  their text.
- **While the app ends** (from the start of `closing`), a call is answered
  `com.rougeos.Launch.Ending` and does not reach it; a `kit-react start` that gets that answer starts
  the app again.
- **When the app cannot start** (it ends before it has its name on the bus), a call that waited for
  it is answered `com.rougeos.Launch.DidNotStart`, with the app's id as the whole message, and a
  `kit-react start` ends with status 1 and says so (T714). A program that opens apps must handle
  that error, and say to the person which app could not start.
  - The same answer is given when the app's code fails while it loads: a launch that had the app
    started is answered once the code has loaded, not before. It waits 10 s at most, and an app
    that still loads then has the launch.
- **What the app does with one.** An app that runs without a window opens it in its handler (it
  renders its `<Window>`). An `open` names paths the person asked to see: the app shows them, and
  never runs or hands to another program what they name.
- **Which window comes forward** (T820). For an `activate`, the one the person used last, at once. For
  any other launch, the one that the handler answers with, or its promise when it has to look first:

  | The answer | What comes forward, with the keyboard |
  | --- | --- |
  | a window's `id` | that window, at once when it is open, else as the app opens it |
  | nothing | the window that the handler's own changes opened, or else the one used last |
  | `false` | none: the app refused what was asked |

  ```ts
  onLaunch(async launch => {
    if (launch.kind !== "open") return;
    const folder = await readFolder(launch.paths[0]);
    return folder ? showFolder(folder) : false; // the id of its window
  });
  ```

  - An app with one window has nothing to answer: it comes forward as the handler returns.
  - An app of several returns the `id`. Without it, a window that opens meanwhile for something else may
    be taken for the answer; one with a `parent` never is.
  - The `id` means the window that has it as the handler answers. If the person closes that one in the same
    moment, none comes forward, also when another window has its `id` by then. A handler that has waited for
    something, and whose window has gone meanwhile, returns `false` and not the old `id`: Kit cannot know that
    the `id` now stands for something else (T1715).
  - After half a second without an answer the window used last comes forward, so that a launch into a busy
    app never looks lost. A window that the app opens after that still opens in front.
- **The launches before the first handler** (the start's own, a call the bus held while the app
  started) wait for it and are given to it in order.
- **Actions** are declared, each with what it takes, none or one text:

  ```json
  "kit": { "id": "com.rougeos.Files", "actions": [{ "name": "new-window" }, { "name": "go-to", "input": "text" }] }
  ```

  No action may delete, send, write or change a setting: a launch is something any program of
  the session can ask.
- **What the app opens** is declared too, as MIME types (`inode/directory` for a folder, `type/*`
  the one wildcard; T558, [the design](proposals/opens.md)):

  ```json
  "kit": { "id": "com.rougeos.Files", "opens": ["inode/directory"] }
  ```

  An open of anything else is refused before any of the app's code runs, on the bus and by
  `kit-react start --open` alike, whole when one of its paths is refused, and a refused open
  brings no window forward; an app that declares none refuses every open. A file's kind is read
  from its name by the MIME database's globs, never from its content; a folder's by `stat`. The
  database here is the image's alone: a kind that an installed app defines for itself is read by the
  opener and the file dialogs (T3138), not by this check, so an app of ours that has a kind of its own
  cannot open it yet (T3141). The
  desktop entry the image ships gets the kinds as its `MimeType=`, and its Exec ends with
  `--files %F`, so that a launcher that runs it hands over the paths it opens, all of them in one
  launch; an app that opens nothing has neither.
- **Links** (T646, [the design](proposals/settings-links.md)). `"links": ["rouge-settings"]` says that the
  app is opened with links of that scheme. Settings declares it, for the links to its pages. No other app
  and no other scheme is taken today: a web page can hold a link of any scheme, and which apps one may
  open is not decided.
  - A link comes alone, as `{ kind: "link", uri }`, at most 512 bytes of visible ASCII. Anything else is
    refused with `com.rougeos.Launch.BadLink`, before any of the app's code runs. One that names no page an
    app may open is ignored: the app does not hear of it and does not come forward.
  - It is text that anybody may have written. Settings reads it with `readSettingsLink` of
    `@rouge-kit/apps`, never shows it, and only goes to the page. No link carries a secret.
  - The desktop entry lists the scheme as `x-scheme-handler/rouge-settings`, and its Exec ends with
    `--uris %U` in place of `--files %F`, so that a standard launcher hands the link over too
    (`kit-react start --uris URI-OR-PATH...`; T1315).
- **Where the app opens them** may be declared beside it, by a word (T630,
  [the rule](proposals/opens.md#the-place)): `"opensWithin": "home"` for an app that opens only what
  is in the person's Files (`$HOME/files`; `~/trash` itself is opened too). A path outside, or one that a link leads out of it, is
  refused before any of the app's code runs, and brings no window forward. The caller gets
  `com.rougeos.Launch.NotInHome`, "this app opens only what is in Files", which names no path. The app
  keeps its own checks: what a path leads to may change after this one.
- **An app that only shows files** says so (D239, T920): `"opensReadOnly": true`, for the whole app and
  every file a person gives it, from Files or in an Open dialog. It needs no `opens`. `kit-react package`
  and `kit-react service-files` write it where those who give an app a file read it (its desktop entry,
  and for a Flatpak a tag, `proposals/open-file.md`), so that an app in a sandbox gets the file for
  reading alone. Without it an app may read and save what it is given. Take it out when the app learns
  to save. Both commands refuse a misspelt field. The word says nothing of a Save dialog, and an app outside a sandbox is not held to it.
- **A second start that cannot hand its launch over** says why in one line and ends with 1,
  having sent nothing: the name held by a program that is not the app (a sandboxed app's, always;
  on the image, a process outside the app's own unit `app-<id>.service`; elsewhere, another
  user's). An app that does not answer within 2 s may have the launch: the start says so, and
  never sends it again.
- **An id's unit name** (`app-<id>.service`, the id escaped as systemd escapes it) must fit
  systemd's 255 bytes: `kit-react` refuses a longer one when the app is built or started.
- **The activation token** a launch carries says that the person asked for it (T511,
  `desktop/compositor/docs/activation.md`). The framework hands it to the compositor with the
  window it brings forward or opens within ten seconds; the app never sees it, in its environment
  either. A launch without a good one does not bring an open window forward: the window asks for
  attention instead.
- **A window or a piece of the shell that starts a program** passes `await launchEnvironment()` on
  in the program's environment, whole and as it is, asked first thing in the press's handler. It holds
  one token under two names, as toolkits differ in which they read (T1296). `startApp`, `openFile`,
  `openFileWith`, `openFiles` and `openSettings` (@rouge-kit/apps) do this themselves.
- **macOS: not yet.** Nothing of this runs there: an app is not single-instance on macOS yet, and a
  second start starts a second process, which cannot open the app's database while the first has it.
- **For tests:** `--new-instance` (or `KIT_NEW_INSTANCE=1`) starts a second process of the app
  that owns no name and serves nothing, for development and the test harness only (which sets
  `KIT_NEW_INSTANCE=test`). It needs a home of its own if the app has a database: the first process has
  that of the app's own home to itself ([above](#the-apps-database)). It is
  refused for an app that runs without a window, but in dev mode or under the harness.

The template: the root opens its window on a launch, and hands what to show to its controller.

```tsx
export const App: FC = () => {
  const [isOpen, setOpen] = useState(!isWindowlessStart());
  const { show } = useFolders();

  useEffect(
    () =>
      onLaunch(launch => {
        if (launch.kind === "open") show(launch.paths);
        setOpen(true);
      }),
    [show],
  );

  if (!isOpen) return null;

  return (
    <Window onClose={() => setOpen(false)}>
      <Browser />
    </Window>
  );
};
```

The check is `launches` in the behaviour suite (`packages/components/test/launches.py`), and the
rules' own are kit-core's `launch` unit tests.

## The worked example: the Tasks app

The whole app was converted in T287 (it is one window and a dialog):

| Controller | Called by | What it holds |
| --- | --- | --- |
| `useTaskFolder(folder)` | the window's state (`tasks-state.ts`) | the counts, the areas, every file and its task id |
| `useTaskList(folder, view, filter, search)` | the window's state | the list's rows for a view, a filter and a search |
| `useTaskDetails(folder, file)` | `Details` | the task's row, its parent, its area |
| `useTaskAnswer(tid, raw, onAnswer)` | `Choice` | sending an answer through the writer; sending until the file changes; the writer's reason when it fails |
| `useNewTask(files, onCreate)` | `NewTaskDialog` | creating a task through the writer; busy until the file is in; the reason when it fails |

The window's own state (the list shown, the selection, which follows a renamed file, New Task
being open) stayed in `useTasks`, used by both the app's window and the canvas's framed one. The
canvas file `tasks.canvas.tsx` keeps its entries over the fixture and adds five with fakes: a
folder with areas and no task, a very long question, an answer being sent, an answer that
failed, and New Task failed.

## In Rust

The Rust interface is designed (spec 13, section 5, D64) and not built: components are functions
that re-run, hold local state in small handles, and use the React interface's names. The same
split applies when it is built: a controller is a function a component calls (`use_task_details(
&folder, &file)`), returning a struct of values and handlers, declared through the runtime's
equivalent of `controller()`, and replaceable for a subtree the way `<Fakes>` replaces it, so
that the canvas can show a Rust screen over made-up data. Nothing of this exists in Rust yet;
when the runtime is built, this is built with it, under the same names.

## Where this differs from the reference app

- **The swap happens at run time.** The reference app's canvas builds each frame separately and
  swaps a controller's module for a fake's when it builds it. Ours puts every entry in one bundle
  and switches between them in place, keeping the stage's state across hot reloads, so a module
  cannot be swapped per entry. A context read in the controller does the same without changing the
  component.
- **Fakes live beside the entries.** The reference app keeps one file per fake in a folder of
  their own. Ours are a few lines each, so they are constants in the canvas file that uses them.
- **Services come from the root as arguments.** The reference app's controllers find their
  services in a context of the app's environment. Ours read data through live queries, which the
  framework provides, and receive the one kind of writer the Tasks app has from its root, as it
  did before this change. A context for an app's services may come when an app needs several.
- **A reason from outside is shown as it is.** The reference app never shows an error's own text.
  The Tasks app shows the task tool's one-line reason, written for people by our own tool; that
  is kept, and is the controller's data, not its wording.
