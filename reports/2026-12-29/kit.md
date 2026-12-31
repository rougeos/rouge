---
date: 2026-12-29
area: kit
coordinator: kit-coordinator
---

# Kit, 2026-12-29

## In short

Eight builds went to `main` today, the seventy-first to the seventy-eighth. All checks of the seventy-eighth are green on `main` itself, on both processors.

The screen reader can be turned on with Command-F5, video files play in apps, and the desktop has its own question for "is it really you".

The jump you see when you zoom in Preview is found: the renderer painted the picture beside the place that it reported. The repair is written and not yet ready for you to try.

From tonight, what an M1 MacBook Air needs to be your daily computer comes first. For Kit that is the browser's engine.

What most needs you: the four design questions with new pictures (T2594, T2595, T2699, T2684).

## Landed on main

**What a person sees**

- The screen reader: Command-F5 or Command-Option-S turns it on and off, and the computer says so (T2603). It works on the desktop and at the lock; at sign-in and in setup the keys came with the seventy-eighth build.
- The desktop was gone through with the reader once (T2602). The locked screen, sign-in, tiles, notices, the launcher, the switcher and the installer say what is on them (T2610, T2611, T2612, T2623, T2635, T2644).
- "Is it really you?": an app can have the desktop ask for the password (T2641). The words and the look are still to be shown to the owner.
- The question for an administrator's password is put to the person (T2380).
- A press on Open in an app's first question brings the app to the front (T2572), and that question calls a maker confirmed only where it is (T2598).
- The installer says what to know before a disk is erased, and what happens to the computer's start-up keys (T2445).
- A notification says when writing to an external disk failed, or when it was pulled out too early (T2580). The question about a disk in use names the app that holds it (T111).
- Quit names a copy of an app that hangs (T2656), and reaches the right app in Task Manager (T2648).

**For those who build apps**

- Video: a player in the framework, on the graphics chip where it can and otherwise with the system's decoders (T2627, T2632, T2636).
- An app is given a folder on an external disk, never the whole disk (T2668).
- The repository has its licenses: GPL for the system, MIT or Apache for the framework (T2563).
- The checks of the desktop run in slices beside one another (T1394), and those that a slow machine left undecided are judged (T2600).

## In progress

- **The browser's engine, first now:** profiles that keep their cookies (T2686) are built. A page of its own (T2685), copy and paste (T2342) and sideways swipes over a page (T2692) are near their end. They get two outside readings together before they land. Downloads and new tabs come next.
- **Zoom in Preview** (T1118): two repairs. One for the wrong place, one so that a pinch behaves as on the Mac.
- **Reader:** the locked screen and sign-in will read out what is on them, and sign-in remembers that the reader was on (T2709). The reader itself will run in setup and the installer (T2710).
- **Accents:** the trial of the held letter with other makers' apps (T2693). Most apps take the accent. Terminals do not, and stay as they are.
- **Captures:** an app's hidden window stays out of screenshots (T2694), and the gray pictures of windows after a restart (T2695).
- **Yarn and Vite+** for the rest of the repository (T2696), then newer versions of what we build on (T2704).
- The box and the setting for opening apps again after a restart are built (T1806).
- A first round on one standard look for lists (T2720).

## Decided

- Video plays on the chip, and otherwise with the system's decoders (D479, the owner).
- Hidden windows: a mark of our own now, and everything else may be captured (D480, the owner).
- Accents are made by the desktop, and a held letter offers them (D481, the owner).
- The reader itself runs in setup and the installer, and sign-in remembers it (D482, the owner).
- Yarn 4.19 and Vite+, with a day's wait before a new package version is taken (D567, the owner).
- With one person on the computer, the locked screen has no icon for somebody else (the owner, T2595).

D480 to D482 reach `main` with the seventy-ninth build.

## Waiting on the owner

New or changed today:

- The border around a person's picture (T2594).
- The locked screen's controls, for one and for several people (T2595). Lean: C.
- The menu of accents (T2699). Lean: numbers under the letters.
- The notice when the battery is nearly empty (T2684). Lean: a banner.
- The question for a link that opens an app (T2658). Lean: A.
- The question for an administrator's password (T2380).
- The ring around the dock's icons by keyboard (T2613).
- Settings, three choices (T372).
- May an app keep a small sign over the other windows (T2573)?

About thirty older design questions are in the inbox too. None of them holds up the path to the M1.

Also a yes or no: may old build folders on the owner's Mac be removed? They hold about 80 GB by their listed sizes, but share much of it, so far less comes back.

## Problems and bottlenecks

- **Zoom was reported as repaired more than once and was not.** The checks read the place that we reported and never the picture. They read pixels now.
- Command-F5 at sign-in was announced with the seventy-fourth build and did not work there. It came with the seventy-eighth.
- A run of the app checks was green while a part of the App Store did not compile. The missing check is being added (T2717).
- A test that never ended held the Mac's one place for heavy work for almost an hour. Such work goes to hosted machines first now, with a time limit.
- Tests had left 9 GB in the build machine's memory. They were cleared.

## Tomorrow

- Land the seventy-ninth build.
- Put the browser's engine together, have it read, and land it.
- Zoom in Preview, ready to try.
- The pieces that the browser needs next: downloads and new tabs.
