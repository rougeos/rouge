---
date: 2026-12-30
area: os
coordinator: os-coordinator
---

# OS, 2026-12-30

## In short

Images 31, 33 and 34 reached `main` today. The test PC runs image 33, with Cosmos, the browser, and with Software that installs, updates and removes apps.

Image 34 followed in the evening. It shuts each web page of Cosmos in, and has the real terminal engine. `main`'s own run of it is still going, so no computer has it yet.

A fast SSD does help when memory is short, as you expected. On the test PC held to 8 GB, 241 apps and pages stayed open with swap on the disk carrying the load, against 144 today. Swap files of our own, encrypted, hold their tests in virtual machines.

What needs you most: the one command for the next signing keys (T2576), and T2820 (may apps look for devices on your network without asking).

## Landed on main

**Image 31**

- Apps that know only X11 open, each with a server of its own (T919). Affinity opens on the test PC; its whole sign-in needs a later desktop.
- One app can no longer use up the message bus for the others (T2619, T2443).
- Sessions of development environments keep running when their window is closed (T2354).
- The voice speaks at the sign-in screen and on the installer's stick (T2650). How loud it should be, a person still has to hear.
- An open folder stays writable on a completely full disk (T2629, T2657).
- PDF pages open in packaged apps on both processors (T2647).
- A large progressive photo shows its small picture in 60 ms, before about 240 (T907, test PC).

**Image 33, with the work of image 32**

- Cosmos comes with the image (T2731). Seen on the test PC in a new account.
- Software may install, update and remove apps for the person who uses it, and no other app may (T516, T851). Tried on the test PC with a real app.
- An editor's links to a development environment: a linked app's commands run in the environment, every other app is refused (T2356). Tried with a test app on both processors; VS Code and Zed are not tried yet.
- Several files opened at once keep each its own right to be saved (T2782).
- A program in an environment may copy, and none reads what you copied (T1031).
- Settings can show the addresses of the current Wi-Fi connection (T2764).

**Image 34**

- Each page in Cosmos is shut in: no files of yours, no network of its own, no other process (T2783). Seen on the image, and with the memory pages of the M1's kind in a virtual machine.
- Terminal has its real engine, built from source (T2734, T2811). Typed text reaches the shell in the installed system; on an arm64 image it is still to be tried.
- A web link opens though the program that asked for it has ended (T2812). Without a press nothing opens.
- An app that was ended hard and left a lock behind starts again (T2802). Not tried with Minecraft yet.
- A browser with hundreds of pages no longer meets our limit of processes (T2808).

Its full run was red in four groups. Three passed when repeated on the same image. The fourth was one row of a test that asked too much; the corrected test passes on the same image.

## In progress

- **Swap files of our own** (T2785, D571). In virtual machines nothing readable reached the disk, with memory pages of 4 and 16 KiB. The outside readings found two faults of weight in our change; both are repaired at their cause. The service that makes and removes the files comes next, then the measurement on the M1.
- **Hibernation of our own** (T2713). A trial in a virtual machine comes back with its running work, and refuses a changed, copied or used image. No real computer has run it.
- **When apps are paused for lack of memory** (T2841). Today's rule would act far too early with swap on the disk. The new one looks at the room that is left. It only watches for now, and goes into image 35. What happens then stays your decision: all apps pause and you choose.
- **Names of our own apps** (T2851). Software's lists show Software and Cosmos under technical names. The repair is in image 35.
- **Image 35** is in its full run, with these two and the desktop's 83rd build.

## Decided

By the owner:

- D571: swap and hibernation of our own, as macOS does it, in files on the main partition.
- D572: help from models that run on the computer itself is part of the vision (T2096).
- The lead's nine decisions of the night before are approved (T2676). The last rename of the signing environment should not wait long.

By the coordinator:

- One app may use a fifth of the system's processes, about 12,000 with 8 GB, so that a browser with hundreds of pages does not reach the limit (T2808).
- The memory rule looks 8 seconds ahead (T2841).

## Waiting on the owner

- T2576: the command that makes the next signing keys. The rename lands with it (T2577).
- T114: which action always leads back to the desktop.
- T2452: the line on the screen when a start is slow.
- T1827: an app that speaks to the sound server directly.
- T2362: whether the machine area opens only for a system that we signed.
- T2401: certificates added to the computer.
- T2667: a private folder shared by one maker's apps.
- T2329: a name and an account for the "am I online?" server.
- T2820: whether an app asks before it finds or connects to devices on your network.
- T2057: two points about showing your screen, with what macOS does.
- T2568: your question about the contributor agreement is answered; the draft stays out of the repository.

## Problems and bottlenecks

- **Image 32 was never on `main` by itself.** Its full run was red on tests that judged wrongly (T2397, T2345, T2143, T2764). They were repaired in image 33, which carries its work.
- **Our own apps are drawn by the processor on the Nvidia test PC** (T2750). The desktop itself uses the card. What it costs a person is not measured.
- Found in Software on the test PC: after an install an app loses its picture and summary, and removing an app that is running says nothing. Both are with the apps coordinator.
- A fault of the image installer stopped a test group before any test began, for the third time (T1693). It costs a repeat each time. Whether a person's update can meet it is not known.
- Three statements of mine were wrong today and are corrected on the board: which image Affinity's sign-in needs, that a reader's point about swap was no fault, and that reading back encrypted swap was plainly faster.
- **The memory guard could give up too early** (T1622). It judged a paused app by the first 16 MiB it moved to swap, and left it when just those compressed badly. In a trial on image 34 this happened in 2 of 5 rounds, and after the repair in none of 6. The repair is in image 35; image 34 still has the fault.
- One network row was red once and green when repeated: joining a Wi-Fi network as the computer goes to sleep gave the wrong reason (T898). It is not explained.
- I lost about 20 minutes by starting a test on a new branch, which has no build cache.

## Next

- `main`'s run of image 34 read, then image 34 on the test PC.
- The arm64 image for the M1 from image 34, and Terminal tried on it.
- Image 35, then swap files with their service, and the measurement on the M1.
- The next signing keys and the rename, as soon as the command has run.
