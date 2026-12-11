# 10: Reactive data model for apps

Status: **Requirement recorded; design not started.** This spec captures what decision D41 asks for, so the UI framework candidates can be judged against it. The framework itself is still open (Q4 in [open-questions.md](open-questions.md)).

## The requirement

The owner wants first-party apps built the way their existing desktop app is built: a SQLite database drives the UI directly and reactively, with no separate state-management layer. The UI is a function of query results. Developer experience should be as close to React as possible, with UI written in code.

## The pattern to reproduce

This is the pattern in the owner's existing app, described generically. It is the reference for what "the database drives the UI" means here.

**One database, in process, synchronous.**

- The app opens one SQLite connection in the same process as the UI, in write-ahead-log mode.
- Reads are synchronous, so a component can read during render.
- There is no message passing between the UI and the database.

**Every write goes through one wrapper.**

- The wrapper offers insert, update, upsert, delete and transaction.
- It knows which tables each write touched. After a successful write it marks those tables as changed.
- A transaction collects the changed tables and publishes them once, after commit. A rollback publishes nothing.
- A write that changes no rows publishes nothing. A delete also marks the tables it cascades into.

**Live queries declare their tables.**

- A component reads with a hook that takes a query built from a typed table definition, with filters and ordering.
- The query's dependencies are that table plus any it names explicitly. They are declared, not parsed out of SQL.
- A query is identified by its compiled SQL, its parameters and its table names. Equal queries in different components share one result and one subscription.
- Returning no query from the hook creates no subscription.

**Refresh is per table; re-render is per row.**

- When tables change, every mounted query that depends on any of them re-runs, all in one read transaction.
- Each row is kept in a shared map keyed by table and primary key. A re-read row that is deeply equal to the stored one keeps its identity.
- A result list whose rows all kept their identity keeps its identity too, and the UI skips the update.
- So a write re-runs queries by table, but only the components whose rows actually changed re-render.

**UI state lives in tables too.**

- Selection, open panels, window geometry, tab order and drafts are rows, read live like any other data.
- The rule is "derive, don't store": state that lives in the database is never copied into component state and synced back.
- The exception is fast-changing input. Text being typed and values being dragged are held in component state, seeded from the row once, and saved back with a short delay.
- Purely transient state stays in component state.

**Writes need no optimistic layer.**

- Domain writes are plain functions that call the wrapper. Event handlers call those functions.
- Because the write is local and synchronous, the UI updates at once.
- Server sync is an ordinary background task that writes through the same wrapper, so synced data reaches the UI the same way.

**Schema is code.**

- Tables are defined in code, row types are inferred from them, and migrations are generated from schema changes and applied at start.
- Columns can carry validated structured values and typed timestamps.

## What this asks of the UI framework

- Components that re-run when an external store changes, with cheap skipping when a value keeps its identity.
- Synchronous reads during render, or an equivalent that never shows a stale frame.
- Hooks or an equivalent for subscribing to a query from inside a component.
- Stable handlers for writes, and cancellation of in-flight work when a component goes away.
- List rendering keyed by row identity, including long virtualised lists.

## Open points for Rouge

- **Other writers.** The reference app has a single writer and does not detect changes made by another process. On Rouge, an agent or another app may write to the same database, so we may need change detection across processes. Each spike is testing one approach.
- **Language.** The reference is TypeScript with a typed query builder. The Rust equivalent (query builder, row types, migrations) is undecided.
- **Whether this is part of the kit.** It could be a library every first-party app uses, or a recommended pattern.
