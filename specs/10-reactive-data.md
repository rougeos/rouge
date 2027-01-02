# 10. Reactive app data

**Decided.** Most first-party apps should drive the UI directly from SQLite ([D41](../decisions/D041-react-like-ui-framework.md), T391). A controller reads live query results and exposes actions to the view ([D209](../decisions/D209-an-apps-logic-lives-in-controller-hooks.md)). The app does not maintain a second writable copy of saved state.

JavaScript and TSX are available for quick iteration. Apps written in other languages need typed schema and migration tooling comparable to Drizzle (T392). A future Rust version of Files or the store could help keep Node inside Flatpak. The language, timing and packaging of each app are separate choices ([D203](../decisions/D203-how-our-apps-are-built-and-delivered.md)).

**Decided by the owner, 2026-12-27 (T1868).** The desktop's own parts read one database in the same way, with the compositor outside it ([D258](../decisions/D258-the-desktop-draws-from-one-database.md), T1864). An app's database is its own: no other app and no service opens it, and a new version may change it in a way the version before cannot read ([D259](../decisions/D259-an-apps-database-is-its-own.md)). Before such a change the app keeps the database it had, until the next one, so that an older version can go on with it ([D282](../decisions/D282-an-app-keeps-its-last-database-before-a-change.md), 2026-12-29; not built).

## What one click must do

**Decided by the owner, 2026-12-21 ([D70](../decisions/D070-consistency-before-responsiveness.md), T396).** A successful local database write is visible synchronously in the **next render**. A click that commits several changes should update the whole screen in one cycle. A second frame that repairs a stale label or count is too late.

Equal live requests automatically share their read and result. The key includes SQL, bound values and the set of table dependencies. Two subscribers should cause one initial read and one refresh per affected commit. Sharing a prepared statement alone would still execute the query twice.

The database layer refreshes affected snapshots before notifying any subscriber. The next render reads the completed batch directly. It should never have to wait for a timer, a file event or a background sync to discover a local edit. Detecting a change from another process is a separate problem.

**Acceptance check (T396).** Mount two readers of the same list and a separate count. Starting empty, insert two items in a single transaction from a click. Inspect the first render after commit and the first frame it produces. Both lists must contain both items and the count must be two. Count SQL executions separately from React calls. Also check rollback, a reader subscribing across a write and a write to an unrelated table. A test that waits for eventual agreement cannot establish this guarantee.

## Following one edit

Suppose a window shows a list of notes and an editor for the selected note.

1. The list and editor controllers read the titles and the selected note through live queries. The window can store a selection ID. It derives the selected row from the query.
2. While the user types a title, the editor saves the draft separately from the published title. Confirming validates and promotes the edit. Cancelling removes the draft and leaves the published title alone.
3. The writer changes the note, consumes the corresponding draft and updates related rows in one transaction. After commit the database layer publishes the affected tables once. A rollback causes no refresh. One exception, since 2026-12-22 (T509): a query first run inside a write transaction that fails, or inside a savepoint that is undone, is run again at once, so its next read is what SQLite holds and not the undone write; the caller of the failed transaction always gets that transaction's own error.
4. Both queries refresh before the UI is notified. The new title reaches the list and editor together. An unchanged result keeps its identity, so its subscribers can skip rendering.
5. An incoming sync operation uses the same write path. The controller never needs a second command to update a list in memory.

The UI can cache **derived results**. A cache entry can be discarded and recreated from the database. A draft is different. It contains unsaved work. Each editor needs an explicit rule for saving, cancelling and handling a remote change while the draft is open.

For a file browser, the filesystem still owns file contents and directory entries. A SQLite index can be rebuilt from it. Likewise, a setting controlled by an OS service comes from that service. A live query over a local cache does not give the cache authority to change the underlying resource.

## Requests that change files

**Decided in [D529](../decisions/D529-files-transfer-requests.md) (T881).** In Files the UI writes a transfer request into SQLite. Commit the request before the engine starts it. A separate engine within Files takes responsibility for executing the request and recording progress, conflicts and the outcome. The collapsed view, the window for one transfer and the combined window all observe the same records.

A request is different from a directory listing. The listing can be rebuilt from disk. An interrupted request records what the person wanted to do and where to look. If the destination appeared just before the engine stopped, the record can lag behind the filesystem. Report the uncertainty on reopening. Do not infer failure from a missing result.

## Reopening with work intact

[Reserve space for window state](../decisions/D554-window-state-reserve.md) (T1207). Set aside about 1 MB per app for window placement, open folders and panel sizes, outside history and backups. Keep durable work such as drafts and pending transfers in backed-up data. The call is `LiveDb.openState` (T2063): its room is taken when the file is first made, so a full disk does not stop the state from being saved.

[Room for a small write in every app database](../decisions/D486-room-for-a-small-write.md) (T2781, decided by the owner on 2026-12-30). `LiveDb.open` keeps 1 MiB for each app in `reserved`, outside history, for a database in `data`, which stays backed up. A write that is told the disk is full gives it up and is made once more, so the function given to `transaction` may run twice. The limits: it is no promise against a program that goes on filling the disk, it lasts a few snapshots at most, and it is no backup of a draft.

**Decided by the owner, 2026-12-21 ([D501](../decisions/D501-restoring-work-in-apps.md), T412).** Reopening should restore almost exactly what the person was doing. Drive meaningful working state from the database wherever possible. Derive a screen from the saved facts that explain why the user is there. Leave momentary interactions in memory.

The test for a new screen is simple. If the app restarted between this action and the next, what would the person have to retype, find or arrange again?

| Kind | Examples | On reopening |
| --- | --- | --- |
| Work in progress | An unsent reply, recipients, quoted message, attachment references, a partially answered form | Recover the work in the same context. Keep it separate from submitted content. |
| A choice about the workspace | Open windows and tabs, selected folder or conversation, preferred panel sizes, position in a long thread | Restore the choice. Resolve references against current data. |
| A result that can be computed | Next onboarding question, unread count, whether a narrow window can show two panels | Compute it from current facts in the first render. |
| An interaction in progress | Open dropdown, hover, pressed button, divider under the pointer, input method candidate list | Start neutral. A restart must never activate the control. |

The following is an **implementation proposal**. The examples describe checks for real apps. They do not mean that the framework or the prototypes already restore this state.

### Onboarding without a step counter

Consider an account setup flow that offers Calendar and, if enabled, lets the person choose calendars. The same controller query runs after a click, on a cold start and after an upgrade.

| Facts saved for this account | Screen to show |
| --- | --- |
| No account has been configured for this flow | Account setup |
| Account exists, Calendar choice unanswered | Ask whether to use Calendar |
| Calendar explicitly skipped | Next applicable question |
| Calendar requested, selection not confirmed | Show the picker with the unfinished selection restored |
| Selection confirmed | Next applicable question, even if sync is temporarily offline |
| All applicable questions answered | The app's normal workspace |

Save each answer once. The next screen follows from the first applicable unanswered question. A skip is an answer. A missing record is not. An upgrade can reorder the questions without changing the meaning of saved answers. A return to edit a previous answer is a distinct user action. If the flow supports it, preserve the open edit against that answer, even before the first keystroke. Cancelling drops the edit. Confirming replaces the answer and revisits only choices it invalidates.

Check the real authorization with its owner. A saved choice cannot grant permission. Reopening never repeats a sign-in, sends a request twice or turns a pending choice into consent. Do not store credentials in form drafts.

### A draft belongs to a conversation

For a reply, identify the account, source and conversation. A new composition needs its own ID even before a recipient is chosen. Save text, reply target and durable attachment references together with a revision. A window refers to a draft. Closing that window alone cannot discard the draft.

- Save accepted text changes as the user works, including paste, undo and clearing. Keep uncommitted input-method composition transient. Defer a planned restart while input or a save is unresolved. If saving fails, keep the edit visible, show the failure and withhold readiness.
- When sending, put the outgoing payload and stable operation ID into the outbox and consume the matching draft revision in one transaction. Clear the editor only after success. An old callback must never overwrite a newer edit or recreate a sent or explicitly discarded draft. Two editors need revision checks.
- Restoring a selected thread is a read. It must not send a message or mark it read merely because the app restarted out of sight. If the account or thread is unavailable, preserve unfinished work under the correct identity and show a recovery path consistent with current access.

### Typed text is held for a moment before it is saved

Writing long text to the database on each key can take longer than the key itself. In Notes, with 1,000 notes and one of 200 KB open, a key took up to 148 ms to be seen, and 12 ms once its text was held in memory and written after a pause (T3099). So typed text may wait, within these bounds:

- It is written 400 ms after the last key, and at the latest 2 s after the first key that waits. A crash can lose those last 2 s, and the app's README says so.
- It is written at once before anything leaves the text or reads what is saved.
- Every view that shows the text draws what is held, and not what is saved.

How an app does it: [app-structure](../kit/docs/app-structure.md#text-that-is-held-as-it-is-typed).

### A small database that two processes share

An app's database belongs to one process. The exception is a tiny store, written seldom, that a second process of the app must write too: its settings ([spec 18](18-settings.md#settings-of-our-own-apps), T3106). Both open it with `isSmallShared`. It keeps SQLite's rollback journal, so no file is mapped, and a full disk refuses one write and ends nobody. Each process follows the other's commits through the database's own file. A read and a commit shut each other out, so a write waits up to a second and then fails. Its schema only gains, so an older and a newer version of the app may both have it open. It is never the app's main database.

### What belongs to the app and the desktop

Keep a stable opaque key for each open window, including two views of the same document. Save each window's tabs, selection, content size, panel preferences and scroll anchor with an offset. Clamp the visible layout to the space available. Keep the preferred split so a temporary narrow layout does not replace it. An explicit close retires the window from the open set. Quitting or restarting the process preserves that set.

After a machine restart the user's folder remains locked until sign-in. The proposed handoff is as follows.

1. The [session](34-session.md) remembers the running apps and relaunches eligible ones for the signed-in user. A failed app must not hold up the desktop or cause a restart loop.
2. Each app opens and migrates its private database before showing its workspace. It supplies a window key before each window appears. Render the restored state directly, without briefly showing the default screen.
3. The compositor matches the trusted app identity and key within this user's session. It remembers display, workspace, position and window mode. The app never needs global screen coordinates. If a display is absent, fit the window where it is reachable and retain the preferred placement. A deliberate move can establish a new preference.

[Window layout](../decisions/D172-window-layout-principles.md) remains under Q167 and T122. Kit tracks the key in T423 and relaunching the session's apps in T426. Policies for starting clean, app eligibility, memory pressure, sign-out and compositor failure remain open.

### A planned update and an abrupt stop

For a planned update, confirm pending writes and the restartability of active work before declaring readiness. Defer if the app is recording, transferring something it cannot resume or unable to save. A picture of a window cannot recover work. The [seamless update protocol](../decisions/D170-seamless-app-updates.md), including the busy signal and picture swap, is still to be designed (Q165, T112).

Keep work safe during ordinary use. [Sign-out](26-account-service.md) gives processes only five seconds to exit after the termination signal. A crash may give no warning. The current [SQLite setup](../kit/packages/react/src/platform.ts) uses WAL and `synchronous=NORMAL`. [SQLite's durability rules](https://www.sqlite.org/pragma.html#pragma_synchronous) distinguish process failure from sudden power loss. Test those separately before promising recovery across power loss.

### Checks before claiming restoration

- Start a new process with the same data after every onboarding answer, including Back, explicit skip, partial selection and cancellation. Repeat across a schema change and an interrupted upgrade. Refuse incompatible data intact.
- Switch between accounts and conversations with overlapping IDs. Interrupt the process on either side of save, send and discard. Verify exactly which draft and outbox entry return. Repeat with a locked or full database. No replay of side effects.
- Reopen two windows in reverse order on two displays. Check the first live frame, selection, scroll anchor and panel split. Repeat with a missing display, a scale change and a window deliberately closed.
- Measure input and commit latency during a sample burst of ten edits per second, paste and undo. Compare writes and recovered text after interruption. During a divider drag, keep intermediate motion local and commit the preferred split on release. A write per animation frame is unnecessary.

## Reference pattern

The source reviews in T391 and T413 followed a saved preference, a transaction, a schema upgrade and restoring a workspace. These are observations about the reference and the behavior to consider for Rouge. The implementation status in Kit is below. The owner confirmed that we may reuse the reference code directly.

- **Opening.** The app opens SQLite in process, in write-ahead log mode. It applies ordered migrations before exposing the database to live readers. Typed declarations describe columns, structured values and timestamps and supply row types.
- **Reading.** Synchronous reads provide the initial snapshot. A query declares the tables it reads, including dependencies beyond its primary table. SQL, bound parameters and the declared dependencies identify shared work. An absent query subscribes to nothing.
- **Writing.** Domain functions use a common writer for inserts, updates, upserts and deletes. It collects affected tables across a transaction, including known cascade targets. An update affecting no rows need not invalidate subscribers. Writing an equal value can still affect a row.
- **Refreshing.** Table changes select the queries to run again. The refresh reads a consistent snapshot, prepares related results, then notifies subscribers. A write triggered during notification gets another pass. A change between the first read and subscription must also be observed.
- **Rendering.** Unchanged entities can reuse objects by primary key, including composite keys. An ordered result can reuse its array if the same rows appear in the same order. A changed result wakes its subscribers. Which components then render also depends on their props and memoization.
- **UI work.** Stable handlers invoke writes. A controller can stop in-flight requests when its screen closes. A virtualized list can key rows by identity and skip unchanged items.
- **State lifetime.** The reference stores window records, preferred panel layouts and draft contents. A narrow window can temporarily fit a different layout. Its composer delays some writes, which leaves an interval where the latest text is still in memory. A planned restart needs positive confirmation that work is saved. The reference's submit-or-blur behavior for a preference is insufficient for an unsent message.

## What Kit provides today

T414 and T415 reviewed the current limits. The [compositor](../desktop/compositor/src/udev.rs) drives one output. Its [placement adjustment](../desktop/compositor/src/scale.rs) helps live windows fit but does not restore them across processes. The [Messages prototype](../kit/apps/prototypes/messages/messages.tsx) uses simulated data and one in-memory draft shared across conversations. Use separate durable drafts in the real app.

The [platform adapter](../kit/packages/react/src/platform.ts) opens SQLite, for one process unless the app says that the database is shared: a full disk is then an error of the write and not the end of the app (T1694, [app structure](../kit/docs/app-structure.md#the-apps-database)). `LiveDb.openState` opens the small database for window state, with its room set aside, and says why when it cannot (T2063). With `newestVersion`, a database that a newer version of the app made is refused and left as it was (T2102). Such an open also keeps the database beside it before the app migrates it to a new shape (D282, T2554, [app structure](../kit/docs/app-structure.md#the-database-kept-before-a-change-of-shape)). [LiveDb and useLiveQuery](../kit/packages/live-query/src/index.ts) run on the app's JavaScript thread ([spec 13](13-app-framework.md)). [Controller hooks](../kit/docs/app-structure.md) own application reads and writes. The canvas can substitute a controller without changing the screen.

- Queries currently take SQL, parameters and an explicit list of tables. Writers supply affected tables, including any cascades they depend on. The wrapper batches changes through the outer transaction.
- Since 2026-12-22 (T393, T394, T396) an entry is shared by its SQL, its parameters and its tables together (sorted, without duplicates): two readers of one statement that name different tables no longer share work, and a query must name every table it reads, the tables under a view included. A transaction whose start fails counts nothing; one that throws is rolled back, and a rollback that itself fails does not hide the first error. A refresh that fails after a successful commit does not undo or repeat the write: the caller gets its value, the failing query keeps its last result and gives its error to its own readers (the hook throws it to its component's error boundary, as a query that fails at mount does), and every other reader draws the write. A write between a reader's first read and its subscription is observed (a revision per table; a commit by another connection counts as a write to every table).
- Rows with an `id` are reused by table, column set and ID, with a shallow comparison, so two queries that select different columns of one table no longer replace each other's rows. Composite keys remain open. The queries a write touches are run again in one read transaction before anyone is notified, and one write is one frame: the check `live-query` holds that the first frame after a write shows the whole new state. A transaction inside another is a savepoint (T435): one that throws leaves nothing of its own writes and publishes none of the tables only it wrote, and the outer one may catch the error and commit the rest. Query parameters may be strings, numbers, bigints, blobs (`Uint8Array`) or null, all part of the query's key. A known limit, shared with the reference app: the row cache is never trimmed.
- The optional `watchExternal` watches the database's log and checks `PRAGMA data_version` a few times after each write to it. When it detects a commit from another connection, in another process or in this one, it refreshes all live queries. It runs while a query has a reader, and nothing runs while nothing is written (T806). The [demo check](../kit/tests/conformance/demo_checks.py) exercises an external write. A commit from another connection that a local write overtakes is published with that write, since its refresh sees that the version moved by more than its own (T1699).
- The [template](../kit/apps/template/src/main.tsx) starts in memory. Its [controller](../kit/apps/template/src/useNotes.ts) declares a table and a result type by hand. This exercises live reads. It leaves upgrades of an existing user's data untested.

## Proposal for schema changes across languages

**Open for design (T392, Q209).** Start with the first app that saves real data. Keep the on-disk history usable by a later implementation in a different language. The test is whether a Rust build can open and upgrade a database made by the JavaScript build without running Node.

| Responsibility | Proposed home |
| --- | --- |
| Tables, constraints, domain types, queries and their intended results | The app |
| Reviewed migration SQL, rename intent, data conversions and representative old databases built from test data | The app |
| Schema comparison, binding generation, migration history checks and upgrade runner | Candidates for Kit when multiple apps need them |
| Provider adapters, account access, sync conflict handling and draft policy | App controllers and services, with common needs tracked in Q209 |

A typed schema can generate a deterministic snapshot and proposed SQL. Starting from SQL and generating language bindings is also possible. In either case, pick one authoritative schema and keep one ordered migration history per database. Give each migration a stable ID and record a checksum of its SQL on application. A rename, data conversion or table rebuild needs a reviewed plan. A generator cannot tell whether a removed column and a new one represent a rename.

### How to check a runner

- Before opening live queries, serialize upgrades and recheck the applied history inside the write transaction. Refuse an unknown newer schema or a changed migration without overwriting data. A restored database can be newer than the installed app ([backup, section 7.5](20-backup.md)).
- Apply a migration and its history entry atomically. Check foreign keys and app invariants before commit. Exercise a failed backfill, an interrupted upgrade, two simultaneous launches and a second open with nothing pending.
- Compare a fresh database with one upgraded from each supported prior version. Check data as well as schema, including related rows, nulls and indexes. Test that an older app refuses incompatible data cleanly after an OS rollback.
- Test a cross-language handoff using the same fixtures. The receiving app should read existing records, upgrade once, perform a write and reopen without losing state.

## Still open

- Which schema authoring tool and language bindings to use, and which pieces are justified in Kit by real callers.
- Which old versions each app supports, how to recover from destructive changes, and how older writers on the same database are handled.
- How to derive table dependencies for joins and views, bound cache memory and keep refreshes consistent under concurrent writers.
- How the [first-party apps](17-first-party-apps.md) share library, account and sync behavior (Q209). Live queries solve local observation. They do not by themselves settle conflicts between devices.
