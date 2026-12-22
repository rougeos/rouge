# 10. Reactive app data

**Decided.** Most first-party apps should drive the UI directly from SQLite ([D41](../decisions/D041-react-like-ui-framework.md), T391). A controller reads live query results and exposes actions to the view ([D209](../decisions/D209-an-apps-logic-lives-in-controller-hooks.md)). The app does not maintain a second writable copy of saved state.

JavaScript and TSX are available for quick iteration. Apps written in other languages need typed schema and migration tooling comparable to Drizzle (T392). A future Rust version of Files or the store could help keep Node inside Flatpak. The language, timing and packaging of each app are separate choices ([D203](../decisions/D203-how-our-apps-are-built-and-delivered.md)).

## What one click must do

**Decided by the owner, 2026-12-21 ([D70](../decisions/D070-consistency-before-responsiveness.md), T396).** A successful local database write is visible synchronously in the **next render**. A click that commits several changes should update the whole screen in one cycle. A second frame that repairs a stale label or count is too late.

Equal live requests automatically share their read and result. The key includes SQL, bound values and the set of table dependencies. Two subscribers should cause one initial read and one refresh per affected commit. Sharing a prepared statement alone would still execute the query twice.

The database layer refreshes affected snapshots before notifying any subscriber. The next render reads the completed batch directly. It should never have to wait for a timer, a file event or a background sync to discover a local edit. Detecting a change from another process is a separate problem.

**Acceptance check (T396).** Mount two readers of the same list and a separate count. Starting empty, insert two items in a single transaction from a click. Inspect the first render after commit and the first frame it produces. Both lists must contain both items and the count must be two. Count SQL executions separately from React calls. Also check rollback, a reader subscribing across a write and a write to an unrelated table. A test that waits for eventual agreement cannot establish this guarantee.

## Following one edit

Suppose a window shows a list of notes and an editor for the selected note.

1. The list and editor controllers read the titles and the selected note through live queries. The window can store a selection ID. It derives the selected row from the query.
2. While the user types a title, the editor holds a draft. On submission it validates the text and calls a write function. It can discard a cancelled draft without undoing a database change.
3. The writer changes the note and any related rows in a transaction. After commit the database layer publishes the affected tables once. A rollback causes no refresh.
4. Both queries refresh before the UI is notified. The new title reaches the list and editor together. An unchanged result keeps its identity, so its subscribers can skip rendering.
5. An incoming sync operation uses the same write path. The controller never needs a second command to update a list in memory.

The UI can cache **derived results**. A cache entry can be discarded and recreated from the database. A draft is different. It contains unsaved work. Each editor needs an explicit rule for saving, cancelling and handling a remote change while the draft is open.

For a file browser, the filesystem still owns file contents and directory entries. A SQLite index can be rebuilt from it. Likewise, a setting controlled by an OS service comes from that service. A live query over a local cache does not give the cache authority to change the underlying resource.

## Reference pattern

The source review in T391 followed a saved preference, a transaction and a schema upgrade. These are observations about the reference and the behavior to consider for Rouge. The implementation status in Kit is below. The owner confirmed that we may reuse the reference code directly.

- **Opening.** The app opens SQLite in process, in write-ahead log mode. It applies ordered migrations before exposing the database to live readers. Typed declarations describe columns, structured values and timestamps and supply row types.
- **Reading.** Synchronous reads provide the initial snapshot. A query declares the tables it reads, including dependencies beyond its primary table. SQL, bound parameters and the declared dependencies identify shared work. An absent query subscribes to nothing.
- **Writing.** Domain functions use a common writer for inserts, updates, upserts and deletes. It collects affected tables across a transaction, including known cascade targets. An update affecting no rows need not invalidate subscribers. Writing an equal value can still affect a row.
- **Refreshing.** Table changes select the queries to run again. The refresh reads a consistent snapshot, prepares related results, then notifies subscribers. A write triggered during notification gets another pass. A change between the first read and subscription must also be observed.
- **Rendering.** Unchanged entities can reuse objects by primary key, including composite keys. An ordered result can reuse its array if the same rows appear in the same order. A changed result wakes its subscribers. Which components then render also depends on their props and memoization.
- **UI work.** Stable handlers invoke writes. A controller can stop in-flight requests when its screen closes. A virtualized list can key rows by identity and skip unchanged items.
- **State lifetime.** A selection, panel, tab order, window geometry or draft that must survive reopening can itself be a row. Focus, drag positions and intermediate text can stay local. The observed text edit saved on submit or loss of focus. Other controls may need a short delay.

## What Kit provides today

The [platform adapter](../kit/packages/react/src/platform.ts) opens SQLite. [LiveDb and useLiveQuery](../kit/packages/live-query/src/index.ts) run on the app's JavaScript thread ([spec 13](13-app-framework.md)). [Controller hooks](../kit/docs/app-structure.md) own application reads and writes. The canvas can substitute a controller without changing the screen.

- Queries currently take SQL, parameters and an explicit list of tables. Writers supply affected tables, including any cascades they depend on. The wrapper batches changes through the outer transaction.
- At the revision reviewed in T392 (6d496490), Kit shares entries by SQL and parameters alone. T393 tracks missing dependencies in that key. T394 tracks failures at the start of a transaction and after commit. A failed refresh after a successful save must not invite the app to repeat the write.
- Rows with an `id` are reused by first table and ID with a shallow comparison. A general solution for composite keys and different projections remains open. Multiple queries are evaluated before notification, without a common read transaction.
- The optional `watchExternal` watches the database directory and checks `PRAGMA data_version`. When it detects a commit from another connection it refreshes all live queries. The [demo check](../kit/tests/conformance/demo_checks.py) exercises an external write. Overlapping local and external commits still need coverage.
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
