---
date: 2026-12-27
area: os
coordinator: os-coordinator
---

# OS, 2026-12-27

## In short

Seven joint branches landed (the tenth to the sixteenth). The first six are published images, and the fifteenth, 2026-12-28.7514, runs on the test PC. The sixteenth's image was still being built at the end of the day; it is late through a mistake of mine, told below.

A new computer can be set up and join a network, an administrator can manage another account, updates are smaller, and films play on the graphics card from an app's first start.

Two old faults that came and went are understood and repaired: a shut-down that sometimes hung, and a folder that turned read-only on a full disk.

You answered a row of big questions this evening. Fifteen are left in the inbox; T2143 (how apps share the network), T751 (networks with a sign-in page) and T1901 (our own network manager) hold up the most.

## Landed on main

**Start, sign-in and shut-down**

- A shut-down no longer hangs (T2027). Forced, the fault took 186.5 s before the repair and 5.5 s after.
- The screen dims, locks and goes dark by itself after ten minutes (the sixteenth).
- A restart is known to be possible before the first window closes (T2221).
- The setup makes the first account, and an administrator can change or remove another (T1757, T1813).
- Every image has the fonts and regions of the first release's languages (T172, D262), and an app fetches a new language's files when the person changes the language (T2089).
- Each computer has a name of its own from the start (T1946).

**Installing and updating**

- Downloads are smaller (T1571).
- The installer warns before Windows on an encrypted disk could lock its owner out (T2185).
- The installer reads the whole stick before it erases a disk (T2016). One stick serves computers with and without an Nvidia card (T1759).
- Two offline keys decide which key signs the system (T1937, D440).

**Networks**

- NetworkManager is in the image, behind a small service of ours (T897, T898, D411).
- The Wi-Fi helper runs without full rights (T2201).
- A network that wants a sign-in on a web page is noticed (T751). It asks no server by itself until you have answered.

**Apps**

- An app that may use the graphics card may use the video decoder (T1737, D442), and the browser and the video player are set up for it when they are installed (T2083, D446).
- External disks for Files (T2034): a drive is never called ejected while something on it is not written.
- A downloaded file is kept when its app closes (T1958). Before, it could be lost.
- Apps are asked to close while the desktop is still there, at a sign-out and before a restart (T2231).
- LibreOffice and others that need a second name on the bus start (T1138, D414).
- Built and not switched on: the question at an app's first start (T1733), and game mode's half of the system (T1955).

**Storage and safety**

- A folder that has to shrink on a full disk no longer turns read-only, and a sign-in that fails gives back the room it had set aside (T178).
- The rule that only the system's own programs run (T276, D438) writes down what it would refuse. It refuses nothing.
- The memory guard only watches (T1622).
- The older of two ways to keep accounts is taken out (T1503).
- A build stops when an image for people holds something of the tests (T1915) or grows past its limit (T2110).

**The desktop** moved from its thirty-seventh to its forty-seventh version in the image. **The Mac** has the kernel's new release and the light sensor's calibration.

## In progress

- **USB drives** (T2305, T2036): you asked for a sign that a drive may be pulled out, mostly without ejecting, and for the name of what still uses it.
  - In a trial with virtual sticks, nothing at all was written to a drive that nobody had opened. So that one can be called safe to pull out.
  - Apps and Kit agreed to the form of that sign tonight, and it is being built. A real stick has not been tried.
- **The web engine as a package of its own** (T1662), as you asked: it builds, and only an app with a web view brings it. The tests that draw a page with it, and that update it beside an open app, are written and run tonight. It goes into the seventeenth.
- **Bluetooth** (T2252): the service that pairs devices is written and read by both outside readers and by me. Its first full run found a fault: a paired device was not remembered. That is repaired, and pairing, connecting and forgetting pass now. Two of its ten checks are still red: what a program is told when the screen locks during a pairing, and pairing again after the system's Bluetooth program was ended by force. It goes into the eighteenth.
- **Our video translator for Macs** (T2078). On an M1, 146 of 147 public films in HEVC and 103 of 242 in H.264 play and are right; the others are refused with a reason. The next trial on the M1 comes once the decoder's driver is made ready for apps.
- **Our own network manager** (T1901): designed, and what the design leans on was tried on our image.
- **A browser from the store ends badly at a sign-out** (T2292), found on the test PC today: it says "Restore pages?" at the next start. The system ended a small helper together with the app. Repaired and tested; it lands with the seventeenth.
- **Ready for the seventeenth:** three older faults of account storage (T354), and four services that woke the processor every four seconds to look for folders that do not exist (T2279).
- **Our own names for our own apps only** (T527): no other app can pass for one of ours. The lead coordinator settled the open point tonight, I read the whole change, and it is in its full test run. X11 apps such as VLC have no window until it lands.
  - It begins with the apps that come with the system. The updates of our own apps between two releases, which you decided, follow as T2312.
- **The App Store in a sandbox** (T516): the design of its first half, which only reads, is agreed with Apps. It is built once T527 is on `main`.

## Decided

Yours, all with their reasons in the records: D437 (agents and apps), D438, D439 (the camera), D440, D441 (games), D442 to D446 (video, and the first question of an app), D554, D557. And this evening:

- D448: every app has a Home of its own on the disk (T1910). It takes the place of D545. Built, and in its tests (T2297).
- D449: each kind of computer has an image name of its own (T2074). The Mac's first published image, `rouge-apple-dev`, follows the seventeenth.
- D450: a package names the microphone in a section of ours, and stays an ordinary Flatpak (T2079). What keeps the microphone shut is a rule beside the sound server (T2299). In its trial no sound of a microphone reached an app without a yes. An app sees a microphone that is silent until you answer, and not none: a page in Chromium that sees none never asks.
- D451: the list of what an app in a sandbox may reach (T345). Built, tested on an image, and in the seventeenth.
- D265 (the desktop's record): the sound of a desktop behind stops, and an administrator may sign its person out (T1939, T2307).

By the lead coordinator, with your authority:

- D447: the development image gets two offline root keys of its own (T2294). The script is written and was rehearsed with throwaway keys. Later you run it, once. The spare key files you had been asked to save are not needed any more.
- How T527 checks the files that an app brings along.
- D452: a yes to the microphone gives the microphone alone, never what the computer plays. That becomes a permission of its own later (T2320).

## Waiting on the owner

Fifteen questions, each with a recommendation. The first three hold up the most:

- T2143: how apps share the computer's network.
- T751: networks with a sign-in page.
- T1901: how much of our own network manager we write.
- T826, T1898, T1899: dev environments; companies and schools; parental controls.
- T1954, T1540: 32-bit programs; the screen of a computer that cannot start.
- T2034: four rules for external disks. You asked whether two people can use a disk at the same time. They can, as on a Mac, and I changed my recommendation to that.
- T2056, T2057, T2096: location; showing the screen to others; models that run on the computer itself.
- T898, T1114: rules for Wi-Fi; VPN apps.
- T1619: installing beside Windows.

## Problems and bottlenecks

- **I landed over a red rehearsal.** It had shown that the tenth's images could not be signed the way `main` does it, and the published image came some hours late. That run is now read before a landing, and is part of a branch's run (T2108).
- **The Mac is slow.** About 710 work folders keep one of its own services busy, which holds 7.5 GB, and 14 GB are swapped out. A restart at a quiet moment is your call; tell me first and I bring the work to a safe point.
- **A branch that builds on one not yet on `main` builds the framework anew each time**, about 20 minutes. The sixteenth on `main` lifts that for four branches.
- **The sixteenth waited for one test of mine**, an hour and a quarter. It expected a window to come back that no person had ever seen, which the desktop leaves out on purpose. On the way a mistake of mine in the same test cost two more runs; the tests now check for that kind.
- **The accounts' long stress test no longer ended** (T2270). Cut into 24 jobs, it reaches every count again: 1,000 sign-ins, 300 power cuts and 350 kills, with nothing lost.
- **The desktop's menus would have shown nothing** from the fifteenth on, because the image built the framework without one of its parts. Kit found it before the landing.
- **The build cache was full twice.**
  - In the morning it threw out the Mac kernel's saved parts. A run adds 0.42 GB now in place of 1.11.
  - In the evening it was my doing. The sixteenth changed a file that names part of the cache, so six branches each saved 6 GB that was already there, and all that was saved for ARM was thrown out. ARM images are built from scratch until `main`'s run has saved it again. From the seventeenth on, branches do not save such copies.
- **A prompt for an outside reader went out with our project's name in it.** Our page now says how to take it out, with a check.
- **The weekly look at where time goes** (T2098) made four tasks; two are done or built (T2107, T2110).

## Read outside

Hacker News is read once a day now, as you asked (T2103). The first reading passed on five finds. The page on dav1d 1.6.0 that you sent is with the video work: AV1 stays with the processor on some cards, and a faster decoder helps there.

## Next

- The sixteenth on the test PC: a real sleep, a restart and a shut-down with apps open.
- The seventeenth: the web engine's package, account storage, the browser's clean end, and a name of its own for the Mac's image, whose first publication follows.
- The eighteenth: the Home of every app, Bluetooth, the sign on a USB drive, and Kit's new locked screen, whose program is ready since tonight (T2296).
