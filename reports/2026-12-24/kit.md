---
date: 2026-12-24
area: kit
coordinator: kit-coordinator
---

# Kit, 2026-12-24

## In short

What most needs the owner: **whether finished pieces may land with one outside reader in place of two (T1487)**. Our Codex plan is used up until 26 December. "Show in Files" (T1041) and the return of apps after a restart (T426, step 3) wait for that answer alone, and the password behind the lock (T1516) is the next to wait for it.

The day's last build is the sixteenth (`f30cfed2e`): an app of ours ends cleanly when the desktop's compositor goes away (T1522), Escape ends a drag (T1523), and a letter in the launcher costs a frame less (T1506).

The fifteenth (`8075b1da2`) is in the system's image on `main` too. It is the answer to the owner's remark on the laptop: a large translucent window is dragged from one blur, made once for the whole drag (T1512). It is not on the laptop yet, and the owner is told when it is.

An app that hangs for a few seconds is no longer cut off with what was not saved in it (T1486). A letter typed as the launcher closes is gone at its next opening (T1504). The desktop answers one refresh sooner on a real graphics card (T1390).

The desktop is locked at its start, by the compositor itself (T1360). The image's own test finds it so. The password comes next, and five questions on the lock and sign-in screens are in the inbox (T1276).

A window that is opened again stands where it was (T426, step 2). An app opened from the launcher has the keyboard, also when it knows nothing of our desktop (T1396). What a person drags is seen under the pointer (T1393): it never was before, and nobody had noticed.

All our agents stood still for seven and a half hours, from about 2:35 to 10:02 in the morning: the week's limit was reached.

On the board today: 45 tasks opened and 45 done in this area. The owner's remark from the laptop came in the afternoon: dragging a window feels slow there. Late in the evening they chose January for the renderer's next move (T385).

## Landed on main

Eight joint builds, each read job by job before it went in: arm64 and macOS decide, x86_64 is read afterwards.

**What a person sees**

- A large translucent window is dragged from one blur for the whole drag, where it was one a frame (T1512, 3662812e7). Read on the laptop with a trial build: the screen's full rate, as with the blur switched off.
- Escape ends a drag at once: nothing is dropped, and no app gets the key. What a session's start brings back by itself does not ask for attention (T1523, 163a32f08).
- A letter in the launcher costs two frames, where it was three with icons (T1506, 813692c7b).
- An app that is seen only through another window's blur moves like any other, and not once a second (T1514, 99c6c9d68).
- A window opened again is where it was, with its size (T426, step 2, 39e005800). Files is the exception after its last window is closed; a question on that is in the inbox (T423).
- An app opened from the launcher has the keyboard and comes forward, by its sandbox's name too (T1396, 3171acb62). An app on GTK 3 comes to the front as well (T1296, be5fac32e).
- An app opens from other launchers and from a command, also when the program that asked has already ended (T1315, 09daf98aa).
- An app that hangs for a few seconds under a moving pointer keeps its connection, and gets the pointer's present place when it goes on (T1486, 966eba18f).
- Letters typed as the launcher closes are gone at the next opening (T1504, c89e009d0).
- What is dragged is drawn under the pointer, and a cancelled drag ends (T1393, 981737e67).
- The menu of a GTK app opens from the keyboard and stays (T1484, 35a88b193). GTK apps at three quarters of their size are switched on (T761, b44df5649). KDE's newer apps scroll by the finger's distance (T1267, ea58462a1).
- A name in Arabic or Hebrew begins beside its icon (T1363, 44276cf37).
- The launcher reads every app's icon while it is closed, so that they are there in its first picture (T972, a48d6d30f). On the test PC none comes late any more.
- Now playing: a player that starts among many busy ones is shown on a slow computer too (T1287, 175e31b88), and one that changes without end no longer slows the others (T1346, 7969241bc).

**The session**

- Locked is a state of the compositor, with a cover of its own: no key, press or touch reaches an app meanwhile (T1360, fa0dc02e5).
- The compositor gets ready behind another session and sets the screen as it comes to the front (T1324, 3d03be394). Tried twice on a real card by the OS area.
- A start no longer waits two seconds for a program that shows nothing (T1505, f45ac84ba). The base system's file says so with the first image that has this build.
- An app of ours ends with a status of its own when its compositor goes away. Before, it crashed, in 80 of 80 rounds with windows that the desktop knows by name (T1522, 3608a7625).
- When the only graphics card goes away, the compositor ends, so that its unit starts it again on the next one, and a start waits for a card that is late (T1511, d8507cef9 and fc8df08db). Shown with virtual cards only.
- The compositor is told of a sign-out before the first program is ended (T1223, T1228, 803a3742d), by the OS area.

**For the apps**

- Installing, updating and removing apps through the system's service, with their jobs (T1254, 2f6bb2cc8), and which other source an install waits for (T1493, 5f9659026). Not tried against the real service yet.
- The storage report of the person signed in (T1379, 9136a6f2e). Usage totals count an app opened from the launcher (T1371, 686f5e4b3).
- A crashed app is told as crashed, and a second start no longer takes it for one that hangs (T1304, 6b868d1a0).

**The renderer and the checks**

- A pass of the compositor begins as late as its own work allows, so that an app's answer is on the screen at the next refresh (T1390, e694602fb). Read on both real machines.
- The thread that draws asks the kernel for a fast core while it runs (T1513, 8075b1da2).
- The check of two windows looked at the picture before the second window was in it. No window was shown empty (T1525, 2cb22f8e7).
- The check of the Edit menu on macOS 27 no longer fails by its own fault (T1497, 94b4a29bf). The apps were right.
- One blur is one piece of work for the graphics card (T1507, 8eaaae6f9), and a menu bar or a panel no longer draws the same picture again after each frame (T1492, bdcc670ef).
- A window at rest draws nothing after its frame was shown, on a real graphics card too (T1377, 97b61465d).
- The strict reading of the code covers the system helper too (T1374, 9c8f7e3fa).
- The system helper's checks run side by side, and the behavior checks are in six groups (T1247, 4ccd94d3e). A check on a Mac holds that Thai and Korean are drawn from our own files (T1364).
- `tools/folders` finds the work folders that can go (T1275, c537f2965). 64 of ours went.

## In progress

- **An app brings back the windows it had (T1509)**, the restart's step 4: built, checked and read. It lands after step 3.
- **The password behind the lock (T1516)**: built, checked whole, and read by one outside reader, whose twelve points are taken. It is put on top of today's last build, and then waits for the second reader (T1487).
- **The blur behind a menu that leaves its window (T1529)**: started. It is the last thing to build before menus may do so by default on our desktop (T535).
- **The return of apps after a restart (T426, step 3)** and **"Show in Files" (T1041)** are built, checked and read by one outside reader. They wait for T1487.

## Decided

- By the coordinator: only an app that says it opens nothing outside Home keeps its entry on the bus. Every other app of ours loses it, so that any launcher can start it (T1315). The owner's rule that a refused folder is told to the asking app stays whole (D504).
- By the coordinator: an app that does not read is sent no more movements, and what the person does is kept for it (T1486). One that never reads again is still ended.
- By the owner, late in the evening: the renderer's next move to its upstream is made between 4 and 18 January (T385). "At some point we'll probably fork and do our own thing, optimized for our own needs. For for now I think it still makes sense to track their work. We'll rebase in Jan then." It is written in D215's record.

## Waiting on the owner

These come first. The others can wait without holding anyone up.

1. **Outside reviews while Codex is used up (T1487).** The coordinator's advice: Gemini and a fresh Claude reader now, Codex on the 26th.
2. **The Mac's disk (T1488):** three old Linux machines (67 GB) and what Docker no longer uses (up to 121 GB). Deleting them cannot be undone.
3. **The lock and sign-in screens (T1276):** five choices, such as how long until the desktop locks and what a locked screen shows.
4. **How a window comes in and leaves (T1116).** The preview's quick start holds until the evening of the 26th; after that its first press may have to build.
5. **A window opened again after its app's last one was closed (T423).**
6. **The clipboard (T781) and private windows (T1139)**, as yesterday.

## Measured

- Letters typed as the launcher closes stayed in it in about half of the rounds before today's repair and in more on a busy machine, and in 0 of 2,400 after it (T1504, hosted, arm64).
- One blur took twelve pieces of work for the graphics card and takes two now, with about half as many calls and the same picture to the byte (T1507, hosted).
- On one of the two real machines a window that moves behind a translucent one costs the processor about a fifth less a frame (T1507).
- The desktop's check gives its verdict in about 15 minutes, twice what our notes say (T1394, next week's review).
- The shell's memory was opened and closed 100 times on the test PC by the OS area, and does not leak.

## What went badly

- **A window dragged on the laptop feels slow, and the owner had to tell us.** The blur behind a dragged window is made again for each frame, although nothing behind it changes. We had measured that a blur is dear there and had made each one cheaper (T1507), without asking what a drag of a large window needs. With today's last build the drag reaches about three quarters of the screen's rate, where it was half. With the blur switched off it is at the full rate, so one blur for the whole drag is the repair (T1512).
- **The fifteenth waited a quarter of an hour longer for a fault of the coordinator's.** The new line in the compositor's log came before the refusal of a bad option, which must be the first thing there. Only the new check had been tried before the push, not all of them (T1513).
- **The sixteenth waited an hour for a check that was out of date.** Its windows ask for attention only once the person has pressed something (T1523), and an older check of ours pressed nothing. That piece had not been through the framework's checks alone, only the desktop's; the joint run found it.
- **An agent's command stopped the listeners of nearly every agent on the Mac**, the coordinator's too, late in the evening. All were started again, and no message is known to be lost. The common brief forbids such a command now.
- **Two checks were red by their own fault, late in the day.** One rewrote a file while the app under test read it, and the app found it empty: it is replaced whole now. The other stood still in the start of a program, on `main`, for the second time in two days: why is still not known, and it now names who holds the pipe it waits for (T661).
- **Seven and a half hours without agents.** The week's limit was used mostly by two long-lived Opus agents: each time such an agent wakes, it pays for its whole history. New work goes to new Sonnet agents now, and fewer run at once.
- **`main` was red in one job after the eleventh and the twelfth build.** A test of ours read a file that the OS area had changed meanwhile, and nothing ran after the last rebase. The quick tests now run on the very tree that lands (T1493).
- **An app that hangs for a few seconds was cut off, with what was not saved in it** (T1486). Our own page said that a client that does not read is ended; nobody had seen that a hung app is such a client. The OS area found it.
- **The proof of that repair came back three times.** The code was right each time. The check was not: something else always woke the compositor and hid what it was to show, its own control connections once and the client's answers to a ping the last time.
- **Three readings on the laptop were told wrongly**, as a slower version and as a slow start, before anyone looked at which window was in front. A window behind a translucent one was the whole difference (T1390, T1507).
- **Every start of the desktop waited two seconds for a program that shows nothing** (T1505). Found by the OS area.
- **The coordinator's readings missed what others found.** Outside readers named many faults in T426's, T1041's and T1486's code after the coordinator had accepted it. Each was repaired before anything lands.
- **Told wrongly:** that any window comes back where it was once it is closed, which does not hold for Files (T423). A fault filed from reading our code alone was none (T1494).
- **Jobs that measured nothing:** eight launcher jobs ran with no compositor built, and one blur job made no blur. A green job whose output has no counts is read as nothing now.
- **The Mac lost about 230 GB in a day and a half.** The source is not found. T1488 would give most of it back.

## Next

1. The fifteenth build on the laptop, with somebody's eyes on a drag as it begins and ends. Then the owner is told.
2. The password behind the lock (T1516).
3. The blur behind a menu that leaves its window (T1529).
4. T426's step 3, T1509 and T1041 land with the answer on T1487, or after Codex's reading on the 26th. Then the program that starts the apps.
5. The week's review of performance (T1394), in the week of the 28th.
