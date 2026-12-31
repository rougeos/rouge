---
id: T1868
title: Data architecture of the core apps and services: who keeps what, and where
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-29T06:55Z
priority: high
---

## Goal

Owner, in chat, 2026-12-26: "Put a task in my inbox for general data architecture of the core apps/services." And: "I said to put a task in my inbox so that I can decide."

It began with the owner's question about the desktop: "Can we have a single db that drives the main DE UI, including notifications, and other states we'll need?" That is choice 1.

### Decided on 2026-12-27

- **The desktop** draws from one database. The compositor stays outside and sends its state in (D258).
- **An app's database is its own.** A new version may change it as it needs (D259).
- **Online accounts belong to the system.** What syncs with a provider gets only what it needs when it runs (D260).
- **Your settings** are one readable file with what you changed (D261).

### Left: the computer's own services

These are programs of the system that run without a window. The proposal is that each keeps a small file, as today, and is the only one to change it. A screen shows a copy, and a change is always a request to the service.

One for the whole computer:

- **Sign-in and accounts:** a record for each account, wrong-password counts, removed accounts.
- **Networks:** the saved networks and their passwords, 1 MB at most.
- **Bluetooth:** the paired devices, 2 MB at most.
- **Name, language, keyboard, time zone:** one small file each, with a last good copy.
- **Sleep:** the times after which the computer sleeps, and the last 100 times it slept.
- **Battery:** seven days of history, 4 MB at most, and the charge limit.
- **Power mode:** one word, forgotten at a restart.
- **App permissions:** each person's yes or no for each app, 1 MB at most in all.
- **System updates:** the last 20 changes, and what was tried when the computer started.
- **Crash records:** what the system wrote at the last 20 crashes, 4 MB at most.
- **First setup:** how far you got. Emptied once the account exists.

One for each person, while they are signed in:

- **Installing and updating apps:** jobs that are not finished, updates that wait, the update switch, 8 MB at most.
- **Screen and keyboard light:** your levels.
- **App secrets:** one secret for each app.
- **The sandbox's own list** of what you allowed, such as the camera.

Networks, Bluetooth, battery and the sandbox's list are kept by programs of other projects, in their own formats.

**Why no database:** each holds little and none searches. Only accounts has changes that must hold together, and one of those is a lock on a person's encrypted folder, which no database covers. It has a safeguard of its own for a power cut. We look again when a service needs a search or thousands of entries.

**Backups,** which are not built yet, take what is a person's and their account's card: name, picture, language. On a new computer you type the Wi-Fi password and pair Bluetooth devices again.

### Left: an older app meets a newer database

This happens when you go back to the system you had before, when a newer copy of an app is removed, or when you restore a backup. The older app does not open that database and says so (D259).

**Proposal:** before an app changes the shape of its database, it keeps the one it had until the next such change. The older app can then offer to go on with that one. What you did since is not in it, and stays in the newer one. The two share what is the same on disk, so it takes little room.

**The other way:** no copy. The older app says that it cannot open the data, and you update it again.

## Choice

Two things are left on how data is kept.

(1) The list of the computer's own services that you asked for is in the text above: what each one does, what it keeps and how much at most. Shall they go on keeping small files, and no database? I lean yes: each holds little, and none searches.

(2) Before an app changes the shape of its database, shall it keep the one it had until the next such change? You could then go back to an older version of the app without losing everything. I lean yes: it takes little room.

1. Yes to both
2. Yes to the small files, but no copy of the old database
3. The copy yes, but I want to change something in the list of services
4. Explain more

Lean: 1

## Answer

- 2026-12-29T06:50Z option 1: Yes to both; What format are these files in? Is it all files that we've designed? And yes, it's cheap to keep db backups on migration.

## Thread

- 2026-12-27T13:58Z agent: Your three questions, answered. What you decided is being recorded now.
  - **Why is the compositor separate? Is that the library?** No, the library does not ask for it. The compositor is a program of ours, built with that library, and keeping it apart is our choice. Every window on the screen goes through it: when it ends, all apps lose their windows. So it holds as little as possible that can crash or wait, and no database. The menu bar, the dock and the launcher are another program. That one can crash and be back a moment later while your windows stay. The compositor tells it which windows and desktops there are, and it keeps a copy in the one database, so all that these parts draw still comes from one place.
  - **Why must a database stay readable for an older version?** It does not have to, and my reason was wrong. I wrote that the computer may go back to an earlier version by itself. It does that only while nobody has signed in on the new one, and until then no app has run. So the rule goes: an app may change its database as it needs. What is left is a person who goes back by choice after using the new version. For that I will propose something small, with the list below.
  - **Which services are these?** The computer's own programs that run without a window: sign-in and accounts, network, power and sleep, permissions, updates, Bluetooth and a few more. The base system's coordinator is making the full list, with what each keeps, where and how much. It comes back to your inbox for your review, and nothing about it is decided until then.
- 2026-12-29T06:54Z agent: On your question: about half of them are our own design, most of those in JSON, and the rest belong to other projects. Both your choices are written down as decisions (D281 and D282).
  - **Ours, in JSON:** accounts and wrong-password counts, app permissions, system updates, apps being installed or updated, screen and keyboard light, and who saved a network or paired a device.
  - **Ours, simpler still:** sleep (lines of name=value), power mode (one word), app secrets (64 random bytes for each app), crash records (a folder of plain text for each crash).
  - **Other projects' own formats:** networks and their passwords (NetworkManager), paired devices (BlueZ), name, language, keyboard and time zone (systemd), battery history and charge limit (UPower), and the sandbox's list such as the camera (Flatpak).
  - **Not looked up to the end:** how the first setup notes how far you got. Its place is set, its format I did not find.
  - Where another project's program keeps the file, we leave its format alone, as that program reads it too.

## Done when

- [x] The owner has decided each of the five choices
- [x] Each choice that is decided has its decision record, and specs 04, 10 and 19 say the same
- [x] The coordinators of the base system and of the apps have read the five choices, and what they correct is in the thread

## Log

- 2026-12-27T00:22Z asked: How should the core apps and services keep their data? The task's text has what exists today, and each choice with the other way to do it. (1) The desktop: one database that everything on screen reads, with the compositor outside of it. (2) Apps: each app's database is its own, and nobody else opens it. (3) Mail, Notes, Photos and Messages keep their own library. Accounts, contacts and calendars, which several apps need, are kept by a system service. (4) System services keep small files of their own, as today, and use SQLite only for long lists. (5) Settings are one readable file with what the person changed, as you proposed on December 14. I lean yes to all five. The third is the least worked out. (1: Yes to all five; 2: Yes, except the ones I name; 3: I want to talk it through first)
- 2026-12-27T00:29Z reworded: How should the core apps and services keep their data? The task's text has what exists today, and each choice with the other way to do it. (1) The desktop: one database that everything on screen reads, with the compositor outside of it. (2) Apps: each app's database is its own, and nobody else opens it. An earlier version can always open what the next one wrote. (3) Mail, Notes, Photos and Messages keep their own library. Online accounts, contacts and calendars, which several apps need, are kept by one service that runs while you are signed in. (4) The computer's own services keep small files, as today, and no database. (5) Your settings are one readable file with what you changed, as you proposed on December 14. Sleep times, permissions and passwords cannot be in it; the text says why. I lean yes to all five. The third is the least worked out. (1: Yes to all five; 2: Yes, except the ones I name; 3: I want to talk it through first)
- 2026-12-27T00:29Z The coordinators of the base system and of the apps have read the five choices; both would lean yes. Their corrections are in the text: going back a version, what cannot be in the settings file, the two kinds of service, and contacts and calendars apart.
- 2026-12-27T00:29Z checked: The coordinators of the base system and of the apps have read the five choices, and what they correct is in the thread
- 2026-12-27T00:29Z reworded the goal; it was:
  - Owner, in chat, 2026-12-26: "Put a task in my inbox for general data architecture of the core apps/services." And: "I said to put a task in my inbox so that I can decide."
  - It began with the owner's question about the desktop: "Can we have a single db that drives the main DE UI, including notifications, and other states we'll need?" That is choice 1.
- 2026-12-27T13:51Z answered: 1. Desktop: Yes. But why is the compositor separate? Is that managed by the core lib we use? 2. Apps: Yes, but why the constraint that it needs to be back compatible. New versions of apps will apply migrations that will probably NOT be back compatible. 3. Yes. Online accounts will be owned by the system, which will provide only the necessary info to adapter when they run. Check [the reference app]'s plugin architecture for inspiration. 4. What services are these? Will need review. 5. Yes.
- 2026-12-27T13:58Z unchecked: The owner has decided each of the five choices
- 2026-12-27T13:58Z The owner decided choices 1, 2, 3 and 5, and wants to review the services of choice 4 first.
  - Choice 2 without the rule that an earlier version can open what the next one wrote: its reason in this task was wrong. The computer goes back by itself only while nobody has signed in, and until then no app has run.
  - Next: the records, the list of services from the base system, and a study of how the reference app gives its plugins only what they need.
- 2026-12-27T14:15Z reworded the goal; it was:
  - Owner, in chat, 2026-12-26: "Put a task in my inbox for general data architecture of the core apps/services." And: "I said to put a task in my inbox so that I can decide."
  - It began with the owner's question about the desktop: "Can we have a single db that drives the main DE UI, including notifications, and other states we'll need?" That is choice 1.
  - ### Already decided
  - An app's screen is drawn from live queries on SQLite, and a separate engine does the work (D41, T881). Files does this today.
  - Open windows, sidebar widths and unfinished work are kept in the database, so an app reopens where it was (D501).
  - Each app has three folders: data, cache and temporary files. History and backups skip the last two (D513).
  - ### Today
  - **Desktop:** only notifications and Do Not Disturb are in SQLite. Volume, battery, focused app and the list of apps are read live, each part for itself. The compositor keeps window places in a small file of its own.
  - **Apps:** Files has its own database. The Store's search index is to be one too (D538). Mail, Calendar, Notes, Photos and Messages are not built.
  - **Services:** each keeps a small file of its own and replaces it whole at a change. None of ours uses SQLite.
  - **Settings:** each service or part keeps its own. There is no one place.
  - ### Choice 1. The desktop's one database
  - **Proposal:** one database in memory that the menu bar, launcher, dock, Control Center and notifications all read. It has copies of the live values too.
  - Two files stand behind it: one that backups keep (pins, layout, launcher history), one that they do not (what notifications say).
  - The compositor stays outside and only sends its state in. It has to draw, lock and move windows even when the desktop's program has crashed.
  - **The other way:** each part goes on keeping its own. Nothing to build now, but every new part invents its own storage.
  - ### Choice 2. An app's database is its own
  - **Proposal:** no other app and no service opens it. Whoever needs something from it asks through an interface.
  - **Why:** an app can change its tables without breaking anyone, and the sandbox stays closed.
  - **With it goes a rule for going back:** a version of an app can always open what the next version wrote. The computer may return to an earlier version by itself after failed starts (D416), and nobody may be locked out of their notes by that. In practice a change adds first and removes one release later.
  - **The other way:** shared databases that several apps read directly. Quicker to build, but each change of a table has to be made in every app at once.
  - ### Choice 3. Mail, Calendar, Contacts, Notes, Photos, Messages
  - **Proposal:** what one app shows is in that app's database: mail, notes, photos, messages. What several apps need is kept by a small service of the person: online accounts, contacts, calendars. It runs only while the person is signed in, and its data is in their encrypted folder.
  - Two things follow. Nothing syncs while the person is signed out. An app that wants the contacts needs a permission of its own, for each account, and which apps get it by default is the owner's to rule later.
  - Syncing with Google or others is done by separate workers. They hand changes to the app and never open its database (spec 19).
  - **The other way:** one library service for everything. Only one sync engine to build, but one fault or one change touches every app.
  - **In between:** decide contacts now and leave calendars open. A calendar service would also own the changes made offline and the sync, and the Calendar app would ask it for each change.
  - This is the least worked out of the five. The accounts and the workers are in spec 19, the workers as a proposal. Contacts and calendars in a service is new here, and nobody has tested it.
  - ### Choice 4. The computer's services keep small files
  - **Proposal:** as today. Power, sign-in, permissions and updates each keep a small file, and are the only ones to change it. A screen shows a copy, and a change is always a request to the service.
  - These services run with high rights and have only a few MB in all for their files, so a long list cannot live there. SQLite is for services of the person, such as the one of choice 3.
  - **The other way:** SQLite in every service. The same tool everywhere, but more code in programs that run with high rights.
  - ### Choice 5. A person's settings are one readable file
  - **Proposal:** the owner's idea of 2026-12-14 (Q133). The image has the default values, and one file in the person's folder has only what they changed. It can be read, edited, synced and given to an agent. The databases have copies.
  - It holds each person's own preferences. Three kinds of settings cannot be in it:
  - What the computer needs before anyone signs in: sleep times, time zone, its name, the keyboard at sign-in. The file is in the person's encrypted folder and cannot be read then.
  - What gives a right: app permissions, dev mode, who is an administrator. Every program that runs as the person could write the file.
  - Passwords and Wi-Fi keys.
  - If the file cannot be read, the person is told, and the last good version is used.
  - **The other way:** settings in a database. Safer against a bad edit, but not something a person can open.
- 2026-12-27T14:15Z asked: Two things are left on how data is kept. (1) The list of the computer's own services that you asked for is in the text above: what each one does, what it keeps and how much at most. Shall they go on keeping small files, and no database? I lean yes: each holds little, and none searches. (2) Before an app changes the shape of its database, shall it keep the one it had until the next such change? You could then go back to an older version of the app without losing everything. I lean yes: it takes little room. (1: Yes to both; 2: Yes to the small files, but no copy of the old database; 3: The copy yes, but I want to change something in the list of services; 4: Explain more)
- 2026-12-29T05:42Z priority: high
- 2026-12-29T06:50Z answered: option 1 (Yes to both); What format are these files in? Is it all files that we've designed? And yes, it's cheap to keep db backups on migration.
- 2026-12-29T06:51Z The owner decided the last two choices: the computer's own services keep small files and no database, and an app keeps its last database before it changes its shape ("it's cheap to keep db backups on migration").
  - The owner asks which format these files have and whether they are all of our design. Each one is being looked up in the code; the answer goes in the thread.
- 2026-12-29T06:54Z checked: The owner has decided each of the five choices
- 2026-12-29T06:54Z checked: Each choice that is decided has its decision record, and specs 04, 10 and 19 say the same
- 2026-12-29T06:55Z done

## Result

The owner has decided all five choices: one database for the desktop (D258), an app's database is its own (D259) and is kept before a change of its shape (D282), online accounts belong to the system (D260), a person's settings are one readable file (D261), and the computer's services keep small files (D281).
The owner's question on the formats is answered in the thread. Building the copy of a database is a task of its own.
