---
date: 2026-12-25
area: os
coordinator: os-coordinator
---

# OS, 2026-12-25

## In short

The battery's history survives a restart, so the battery page in Settings has seven days to show. The computer keeps a record of each sleep, and a network card or a touchpad no longer wakes it.

The check that an update carries our signature works in the update tests. It lands after the joint branch.

The installer that people will use has a design (T1558), and its first two parts are built: a USB stick starts, installs, and the installed disk starts by itself (T1559, T1561).

In the desktop's new version, the threads that draw the screen ask for short turns, so that it stays smooth while the processors are busy (T1579). The App Store has something to show of our apps (T669).

A fault found on the test PC: after a sleep its fans stand still, so it overheats under load (T1574). The repair landed the same evening, together with an image that is about 200 MB smaller (T322).

Twelve finished pieces wait for a second outside review, or land behind one that does. Most in need of you: **T1487**.

## Landed on main

**Power**

- **The fans run on after a sleep** (T1574). On the test PC they stood still after every sleep, until a restart; under load the processor then overheated, and in the end the computer switched itself off. The kernel now leaves out what it tells the firmware before a sleep, on this model only. The computer sleeps as deeply and takes about 5 W more while asleep. Seen on the test PC with the new image, after an ordinary sleep.
- **Battery history survives a restart** (T1537), and so does the choice of a charge limit. They are kept in the computer's encrypted area.
- **Each sleep leaves a record** (T090): how long, whether it came back, the battery before and after, and what woke it.
- **Network cards, touchpads and touchscreens no longer wake the computer** (T090). A network card still does where someone asked for it, which is seen on the test PC's own card. Keyboards, the power button and the lid are as before.

**Safety**

- **A power cut no longer counts as a failed try on the security chip** (T1548). The count stays at 0 after three cuts in a test, and after a real one on the test PC.
- **A message far larger than any program needs is refused** on the session's bus (T1538): 16 MB at most. In ordinary use the largest was 18 KB.
- **Every fetch of a Rust program's sources checks them** against what we pinned (T585).
- **What the desktop offers an app in a sandbox is a list in the repository** (T611), and every build is held to it.
- **An app's file access cannot be widened** by a person's own settings file: covered since the permission limit, and now closed (T256).

**Size and sound**

- **A smaller image** (T322), with nothing lost: 1,113 MB compressed for PCs instead of 1,307, and 1,206 instead of 1,358 with an Nvidia card. A check in the build keeps what went out. A newer way to compress what is downloaded would save another 17 % (T1571); it waits for the joint branch.
- **Sound's priority** (T1570): on the test image the sound services never got the priority they ask for, because they started before the session. They start with it now, seen on the test PC. An ordinary account was not affected.

**Desktop and start**

- **The desktop's sixteenth to twentieth versions** (T1533, T1549, T1554, T1564, T1572) its twenty-second (T1579) and its twenty-third (T1580), with five small repairs (T1157, T1193, T247, T358, T397).
- **Short turns for the threads that draw** (T1579, T274): with every processor busy, the thread that draws the screen waited longer than it should for its turn. Now a woken thread runs at once, and the desktop and our apps ask for short turns. A slow app no longer holds up the desktop. Every build checks that exactly those threads have it. The twenty-first version was left out, for a fault at the screen's edges.
- **Seen on the test PC, with the eighteenth:** it starts, and the open apps come back in place, also after a power cut. A menu that a browser opens on a held press stays until the button is let go. With the nineteenth, that press also brings the window forward, and a bookmark can be dragged out of its menu.
- **A program may ask for a fast core on every computer** (T1519), as it already could on the Mac. The desktop asks for the thread that draws. On a PC this picks the core; how fast the core runs is T1575.
- **The Mac's kernel** repairs the first start of a newly installed computer (T1544). Seen on the laptop the same evening, by the Mac area: the first start sets up the encrypted area, and Touch ID answers in that same start.

**Apps**

- **What the App Store shows of our apps** (T669): publishing an app writes its name, description, version and icons into our source's catalogue, and refuses an app that lacks them.
- **Our sandboxed apps run on the real platform from Flathub** (T1017), not only on our stand-in, on the test PC and on arm64. Each picture is read in a sandbox of its own that reaches nothing of the person's. An account's first app takes 1.4 GB, or 2.4 GB with an Nvidia card.

**Versions**

- **One version everywhere** (T568, T325). The boot menu and the crash records said 0.1, while updates showed the real number. Now all name the same one.
- **Two builds of the same source are the same, file for file** (T1157): the generic image, the test one and the one for Nvidia cards, built again by the daily check.

**Specs**

- The pages on what the computer keeps and on how it starts now say what is built (T230). Two were days behind.

**Closed after a look back**

- How other toolkits' apps look has every piece in place (T381).
- People who are not us can follow this system from a published image (T214), a machine family's own kernel and firmware have a pattern (T243), and heavy parts are compiled once across runs of `main` (T319).

## In progress

- **The joint branch** (T1521): nine finished pieces merged and tested together. The third full run is green: 284 checks pass and none fails. It waits only for the second outside review (T1487).
- **The installer** (T1558): designed in one piece, from the USB stick to the first sign-in. One question for you. The first stage, the part that writes the disk (T1559), is built, and its tests pass. A power cut now leaves a disk that says the installation did not finish, and running it again works. It lands after the joined pieces.
- **Updates are checked for our signature** (T1546): works in the update tests with throwaway keys. The first outside review is done and its points are repaired. One question for you.
- **The installer's second stage** (T1561): finished, and tested whole in a virtual machine. The USB stick starts in a mode of its own under Secure Boot, with no network, no shell and nothing running but what the installer needs. It refuses every caller but its own screens. Killed halfway, it leaves nothing running, and a new installation takes the unfinished disk. A stick that cannot start says so and switches the computer off. The first outside review of both stages is done, its points are repaired, and their run is green. The second review follows. The screens a person sees are a later stage.
- **The graphics card in a container** (T1562): works on the test PC's Nvidia card. A container that asks computes, draws, and encodes and decodes video on it; one that does not ask has none. It makes the image for Nvidia computers 59 MB larger to download. It has a small program that runs as root, so it waits for the second outside review too. The first review's points are repaired, among them a lock and a node that could set the screen: both are gone.
- **A picture of ours early in start-up** (T217): tried on the test PC, with a placeholder. It is there before the kernel starts, at the screen's full resolution, and stays until the desktop appears. The study had said that the Nvidia driver would blank it; it does not. Nothing is built: one question for you, not urgent.
- **A steady 120 Hz, the base's part** (T274): both halves are on `main` for PCs, the woken thread that runs at once and the short turns. Read together on the test PC the same evening: with every processor busy, the thread that draws now runs within half a millisecond of its turn in 99 of 100 frames, which it missed before under each such load. No frame is missed. The laptop follows, where the Mac area tries the same.
- **The processor's speed while something is drawn** (T1575): between two frames the processor slows down, so the next frame takes longer. Leaning a little more to speed while plugged in makes an app's slowest frames much shorter, and at rest the computer draws what it draws today. Five settings were read on the test PC to find the right one. It was built as a program of ours first; the outside review showed that it belongs inside the program behind the power modes, in a few lines. That waits for your answer to T1186.
- **A secret for each app** (T1536), so that an app can keep its sign-in safe: finished and green, waits for T1487.
- **Which signers a computer accepts at start** (T246): designed and tried in virtual machines. One question for you.
- **When a computer cannot start** (T1540): the screens are designed. One question for you.
- **Swap on the disk** (T086): tried. One question for you, about the room it takes.
- **Going to sleep by itself** (T090): designed with the desktop's side. One question for you, about the times.
- **The camera for apps that cannot ask** (T1545): one question for you.
- **Memory** (T1520, T1542): when it is full, the session keeps answering, but a password check waits up to 18 seconds. The guard has to pause apps in time before it is switched on.

## Decided

- No new decision of yours today.
- The coordinator's own:
  - An update's signature is asked for by the system's own rule file, so a typed command is held to it too (T1546).
  - A thread that wakes runs at once, so the desktop needs no real-time priority (D419). Starting very many tiny programs gets 4 to 7 % slower; nothing else that was measured does.

## Waiting on the owner

- **T1487**: what stands in for the second outside review until 26 December.
- New today: T246, T1540, T086, T1545, T090, T1546, T1558, T1569 (a laptop with its lid closed and a monitor connected), T217 (the early picture).
- **T1186**, asked anew: a small fork of the program behind the power modes. It would now carry two changes, the MacBook Air's low-power mode and the smoother scrolling on PCs.
- As before: T826, T863, T878, T888, T197, T1138, T276.

## Problems and bottlenecks

- **The second outside review** holds twelve finished pieces, since 24 December.
- **Pieces that were green alone were red together in three full runs.** Five times a test was too strict, out of date or had a slip in it. Once the test was right, and a lock file of the system is root's own now.
- **One slow answer of the system's own** (T1556): a question about the disk's space took 2.7 seconds, over its limit of 2, while a folder was being resized on a full disk. The answer now waits 1 second at most (on the joint branch). A sign-in could wait in the same way; that is measured next (T1557).
- **Two services had no fixed user number** (the sign-in screen's and the installer screens'), so an update could have given their number to another service. Both have one now, and a check refuses a service without. The coordinator had missed the first when reading that piece.
- **A new branch's first build compiled our services one at a time** (T592). Two at once takes 1001 seconds instead of 1157 on x86_64, and 955 instead of 1132 on arm64. On `main`.
- **The coordinator chose too early once more** (T1575): on one short reading, the strongest setting looked free at rest. A longer one showed that it is not. Nothing had been pushed.
- **An evening of measurements was worth nothing.** The speed of the desktop and of apps was read on a test PC that was overheated, at about a tenth of its speed (T1574). The coordinator had passed the first figures on before checking the processor's clock. They are taken back. Everything was measured again the same evening, with a guard that stops at the first sign of heat, and those readings count.
- **A rare crash** (T1583) turned one run of `main` red: Files, started again just as its desktop was killed by the test. 91 starts with no desktop at all ended cleanly. It is with the Kit area.
- T1548's first run stopped after 8 minutes: its build did not have the files it needs.
- A full test run took 35 to 58 minutes. The aim is under 40 (T1491, closed). The images take 18 to 36 of them.

## Next

- The joint branch lands once T1487 is answered and its reviews are read.
- The desktop's twenty-third version is seen on the test PC (T1580).
- The Mac's kernel gets the same change, after the laptop's reading (T274).
- Apps ask for a fast core while they are in front, if the desktop's side takes the advice: at rest it costs almost nothing, but many programs that draw at once cost clearly more power (T1519).
- The processor's lean to speed, after T1186's answer (T1575).
- A sign-in beside another person's resize is measured on a nearly full disk (T1557), after the joint branch.
