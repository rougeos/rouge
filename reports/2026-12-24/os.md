---
date: 2026-12-24
area: os
coordinator: os-coordinator
---

# OS, 2026-12-24

## In short

The App Store can now install, update and remove apps, and one that does not answer no longer holds up another.

The desktop's session is now run by the system itself, and the sign-in screen has been seen working on the test PC. It is not on main yet.

Every start of the test PC used to stand still while the graphics card woke up. Nothing waits for it any more.

Most in need of you: **T1487**. Ten finished pieces need a second outside review, and the reviewer has no usage left until 26 December.

## Landed on main

**Accounts and sessions**

- **The system runs the desktop's session itself** (T1317). If the desktop stops, it is started again at once; if it keeps stopping, the session ends cleanly instead of trying for ever.
- **The lock screen can ask whether a password is right** (T1305), without opening or changing anything. The slowest of 38 answers in the image's test took 2.4 seconds.
- **Password checks take turns** (T1178). Beside 26 wrong ones for other accounts, the right password signs in after 5.5 seconds.
- **The desktop is told of a sign-out before any program ends** (T1223), so it can note which windows were open.

**Apps**

- **Install, update and remove** (T516), checked on both kinds of processor.
- **A silent source no longer holds up an install** (T1309): it now takes under a second in that case. A language added in Settings comes with every way to update (T1250).
- **Apps from Flathub open from the launcher and have the keyboard at once** (T1335). On the test PC: Calculator, Firefox and Chromium.
- **The Trash is ready for being hidden from apps** (T783, D415). The second half follows once this one is the version a computer would go back to.

**Start, hardware and desktop**

- **Nothing in a start waits for the graphics card** (T1495). Four starts on the test PC were alike.
- **Fast USB drives work on every computer**, and two more kinds of wired network on ARM (T905).
- **Only a program's own parent can look inside it while it runs** (T250).
- **Eight new versions of the desktop** are in the image (T1321, T1335, T1483, T1496, T1515, T1524): larger text in GTK apps, a screen that starts locked, windows that move smoothly, also large translucent ones, and a desktop that is ready sooner. The newest runs on the test PC. It is made to start again if its graphics card goes away; that has not been seen on a real card yet.
- **The kernel shows less to ordinary programs** (T513). Its log is closed to them, and rarely used parts no longer load by themselves.
- **Apps follow a switch between light and dark while they run** (T340): ours, GTK and Qt, seen on the test PC. The title bars that the desktop draws stay light; the desktop team has that (T828).
- **I looked at the desktop on the test PC**. An app opened from the launcher takes your typing at once, menus stay open, and Tasks is back in its place after a restart. Files is not yet; that comes with the desktop team's next step (T426).
- **The Mac's kernel can put a program on a faster core** (T1513). The desktop team uses it to keep dragging smooth on the laptop.
- **Signing out takes under a second** (T1518): twenty times in a row on the test PC, with the desktop on. Now and then it used to take 3 seconds longer.
- **Smaller:** the download with Nvidia's driver is 114 MB less (T1508), each system service has a limit of disk space (T916), a slow request names itself in the log (T1117), and a speaker's sound can be shaped, though no computer does it yet (T600).

**Checks**

- **A full test run takes 40 minutes on main**, where it took 45 to 60 (T1491). With a new desktop in it, it took 64 to 71. The cut for that is on main now, and its first run took 53: 254 checks pass, none fail.
- **The image can be built again and comes out the same, byte for byte** (T264): 257 of 258 parts. The last one is not ours to compare.

## In progress

- **The sign-in screen** (T1306). Seen three times on the test PC: it comes up, a session opens over it, and it is back at the end.
- **Apps are paused when memory runs out, and you choose** (T1308). The service is finished and only writes to the log for now; the desktop team makes the window that asks. One hard case is still open: data that does not compress, on a computer with 8 GB (T1520). In the trials the computer goes on answering now, but as soon as a window opens and a password is checked, the paused app is still ended.
- **What takes the disk's space** (T803), for Settings: finished.
- **A copy counts as done only when it is on the disk** (T1482): finished.
- **A Mac's start-up files are updated with the system** (T261): finished. The update was cut off 40 times, and the computer had a whole set of files each time.
- **A full disk keeps room for its own bookkeeping** (T178). Three forms were not good enough. The fourth sets the room aside once, at the installation, and passed every trial on full disks. It is built, with the ten small points of Gemini's review. It takes 2.5 GB in all on a 40 GB disk and 10 GB on a 1 TB disk.
- **These six wait for T1487 and are merged into one branch** (T1521), so that they land together. Their first test run together had three failures. Both causes are repaired, and the second run is green.
- **A new version that does not start is given up by itself** (T054). The first part is built: after three failed starts the old version is back, and the new one is not installed again by itself. Its tests pass, but for one that read a result too early; that is repaired and in a run. It joined the six and needs T1487 too.
- **Swap on the disk** (T086): the design is ready, and its trial is running. Part of it is being done again, because two rounds ran at the same time. After it I bring you a question about the space it takes. In the trials for memory it is the one thing left that could save the paused app.
- **An update that needs a version in between** (T1489): a computer that was off for months will take that one first, by itself. Built, and its tests pass. It joined the six.
- **The Store notices when an updated app was started again** (T1448). Built, and its tests pass. It joined the six.
- **Five small repairs** (T1157, T1193, T247, T358, T397) and the desktop's next version (T1533) are in their first runs. They need no outside review.

## Decided

- Yours, for the desktop: **D242**, windows come back at once as a gray picture with a spinner.
- Mine: a change of the kernel lands alone. Today five runs built the same kernel at the same time.
- Mine: the start picture's program is out of the image. It was part of what made the start wait.

## Waiting on the owner

- **T1487**: what stands in for the second outside review until 26 December. I recommend Gemini and a fresh Claude reader now, and Codex afterwards.
- T197: which network software we ship (NetworkManager).
- T826: how apps and dev environments are linked.
- T863: may the computer itself remember language, keyboard and time zone (yes).
- T878: what a restart does while someone else is signed in (say who, and let the person decide).
- T888: how we keep patches to projects under other licenses (here, with a notice in each folder).
- T1138: which extra names an app may use; LibreOffice waits for it.
- T1186: a low-power mode for the MacBook Air (a small fork of our own).
- T276: may one small file of ours be under the GPL as well as MIT (yes).
- T604: containers for Intel and AMD computers on a Mac (later).
- T1082, with Apps: what happens to a document that an app saves in its own "Home" (keep it).

In brackets is what I recommend.

## Problems and bottlenecks

- **The weekly usage limit stopped every agent for seven hours**, from about 02:45 to 10:00 your time. Four finished pieces waited meanwhile.
- **T1487 is the limit now.** What is ready lands within a few hours of the answer.
- **Five runs built the same kernel**, 88 minutes each, because I let four branches take it over at once.
- **The desktop team's check was red for a while** because I had not told them of a new field in the App Store's service. They now hear of each one before it lands.
- **The desktop team's session waited about five hours** for an answer in its own window, until about 9:20 in the evening. Its next version came half an hour later.
- **The Mac's disk** has about 210 GB free, 458 two days ago. The desktop's compile folders hold most of it; what may go is T1488, in your inbox.
- **One security point of T527 is still open.** The App Store as an app of its own (T515) and three more wait for it.

## Next

1. The finished pieces, once T1487 is answered.
2. The five small repairs and the desktop's next version.
3. The trial of swap on the disk, and the question that follows from it.
4. What your other answers open, Wi-Fi first.
