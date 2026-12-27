---
id: T1868
title: Data architecture of the core apps and services: who keeps what, and where
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T00:29Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Owner, in chat, 2026-12-26: "Put a task in my inbox for general data architecture of the core apps/services." And: "I said to put a task in my inbox so that I can decide."

It began with the owner's question about the desktop: "Can we have a single db that drives the main DE UI, including notifications, and other states we'll need?" That is choice 1.

### Already decided

- An app's screen is drawn from live queries on SQLite, and a separate engine does the work (D41, T881). Files does this today.
- Open windows, sidebar widths and unfinished work are kept in the database, so an app reopens where it was (D501).
- Each app has three folders: data, cache and temporary files. History and backups skip the last two (D513).

### Today

- **Desktop:** only notifications and Do Not Disturb are in SQLite. Volume, battery, focused app and the list of apps are read live, each part for itself. The compositor keeps window places in a small file of its own.
- **Apps:** Files has its own database. The Store's search index is to be one too (D538). Mail, Calendar, Notes, Photos and Messages are not built.
- **Services:** each keeps a small file of its own and replaces it whole at a change. None of ours uses SQLite.
- **Settings:** each service or part keeps its own. There is no one place.

### Choice 1. The desktop's one database

**Proposal:** one database in memory that the menu bar, launcher, dock, Control Center and notifications all read. It has copies of the live values too.

Two files stand behind it: one that backups keep (pins, layout, launcher history), one that they do not (what notifications say).

The compositor stays outside and only sends its state in. It has to draw, lock and move windows even when the desktop's program has crashed.

**The other way:** each part goes on keeping its own. Nothing to build now, but every new part invents its own storage.

### Choice 2. An app's database is its own

**Proposal:** no other app and no service opens it. Whoever needs something from it asks through an interface.

**Why:** an app can change its tables without breaking anyone, and the sandbox stays closed.

**With it goes a rule for going back:** a version of an app can always open what the next version wrote. The computer may return to an earlier version by itself after failed starts (D416), and nobody may be locked out of their notes by that. In practice a change adds first and removes one release later.

**The other way:** shared databases that several apps read directly. Quicker to build, but each change of a table has to be made in every app at once.

### Choice 3. Mail, Calendar, Contacts, Notes, Photos, Messages

**Proposal:** what one app shows is in that app's database: mail, notes, photos, messages. What several apps need is kept by a small service of the person: online accounts, contacts, calendars. It runs only while the person is signed in, and its data is in their encrypted folder.

Two things follow. Nothing syncs while the person is signed out. An app that wants the contacts needs a permission of its own, for each account, and which apps get it by default is the owner's to rule later.

Syncing with Google or others is done by separate workers. They hand changes to the app and never open its database (spec 19).

**The other way:** one library service for everything. Only one sync engine to build, but one fault or one change touches every app.

**In between:** decide contacts now and leave calendars open. A calendar service would also own the changes made offline and the sync, and the Calendar app would ask it for each change.

This is the least worked out of the five. The accounts and the workers are in spec 19, the workers as a proposal. Contacts and calendars in a service is new here, and nobody has tested it.

### Choice 4. The computer's services keep small files

**Proposal:** as today. Power, sign-in, permissions and updates each keep a small file, and are the only ones to change it. A screen shows a copy, and a change is always a request to the service.

These services run with high rights and have only a few MB in all for their files, so a long list cannot live there. SQLite is for services of the person, such as the one of choice 3.

**The other way:** SQLite in every service. The same tool everywhere, but more code in programs that run with high rights.

### Choice 5. A person's settings are one readable file

**Proposal:** the owner's idea of 2026-12-14 (Q133). The image has the default values, and one file in the person's folder has only what they changed. It can be read, edited, synced and given to an agent. The databases have copies.

It holds each person's own preferences. Three kinds of settings cannot be in it:

- What the computer needs before anyone signs in: sleep times, time zone, its name, the keyboard at sign-in. The file is in the person's encrypted folder and cannot be read then.
- What gives a right: app permissions, dev mode, who is an administrator. Every program that runs as the person could write the file.
- Passwords and Wi-Fi keys.

If the file cannot be read, the person is told, and the last good version is used.

**The other way:** settings in a database. Safer against a bad edit, but not something a person can open.

## Choice

How should the core apps and services keep their data? The task's text has what exists today, and each choice with the other way to do it.

(1) The desktop: one database that everything on screen reads, with the compositor outside of it.

(2) Apps: each app's database is its own, and nobody else opens it. An earlier version can always open what the next one wrote.

(3) Mail, Notes, Photos and Messages keep their own library. Online accounts, contacts and calendars, which several apps need, are kept by one service that runs while you are signed in.

(4) The computer's own services keep small files, as today, and no database.

(5) Your settings are one readable file with what you changed, as you proposed on December 14. Sleep times, permissions and passwords cannot be in it; the text says why.

I lean yes to all five. The third is the least worked out.

1. Yes to all five
2. Yes, except the ones I name
3. I want to talk it through first

Lean: 1

## Done when

- [ ] The owner has decided each of the five choices
- [ ] Each choice that is decided has its decision record, and specs 04, 10 and 19 say the same
- [x] The coordinators of the base system and of the apps have read the five choices, and what they correct is in the thread

## Log

- 2026-12-27T00:22Z asked: How should the core apps and services keep their data? The task's text has what exists today, and each choice with the other way to do it. (1) The desktop: one database that everything on screen reads, with the compositor outside of it. (2) Apps: each app's database is its own, and nobody else opens it. (3) Mail, Notes, Photos and Messages keep their own library. Accounts, contacts and calendars, which several apps need, are kept by a system service. (4) System services keep small files of their own, as today, and use SQLite only for long lists. (5) Settings are one readable file with what the person changed, as you proposed on December 14. I lean yes to all five. The third is the least worked out. (1: Yes to all five; 2: Yes, except the ones I name; 3: I want to talk it through first)
- 2026-12-27T00:29Z reworded: How should the core apps and services keep their data? The task's text has what exists today, and each choice with the other way to do it. (1) The desktop: one database that everything on screen reads, with the compositor outside of it. (2) Apps: each app's database is its own, and nobody else opens it. An earlier version can always open what the next one wrote. (3) Mail, Notes, Photos and Messages keep their own library. Online accounts, contacts and calendars, which several apps need, are kept by one service that runs while you are signed in. (4) The computer's own services keep small files, as today, and no database. (5) Your settings are one readable file with what you changed, as you proposed on December 14. Sleep times, permissions and passwords cannot be in it; the text says why. I lean yes to all five. The third is the least worked out. (1: Yes to all five; 2: Yes, except the ones I name; 3: I want to talk it through first)
- 2026-12-27T00:29Z The coordinators of the base system and of the apps have read the five choices; both would lean yes. Their corrections are in the text: going back a version, what cannot be in the settings file, the two kinds of service, and contacts and calendars apart.
- 2026-12-27T00:29Z checked: The coordinators of the base system and of the apps have read the five choices, and what they correct is in the thread
- 2026-12-27T00:29Z reworded the goal; it was:
  - Owner, in chat, 2026-12-26: "Put a task in my inbox for general data architecture of the core apps/services." And: "I said to put a task in my inbox so that I can decide."
  - It began with the owner's question about the desktop: "Can we have a single db that drives the main DE UI, including notifications, and other states we'll need?" That is choice 1.
