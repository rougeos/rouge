---
date: 2026-12-26
area: os
coordinator: os-coordinator
---

# OS, 2026-12-26

## In short

A computer now shows a picture of ours from the first second, then a sign-in screen, and brings the person's windows back. It goes to sleep by itself when nobody uses it.

An update must carry our signature. The test PC follows the public, signed image since this evening, and refused an unsigned one.

You answered questions in twenty of our tasks. Most of what you chose is built or in work. Three new goals of yours are written down: computers of companies and schools (D433) and parental controls (D434), each with a first research, and accessories set up in Settings (D436). A full screen mode for games, like a console, is noted as a possibility for much later.

Most in need of you: the eight questions in your inbox.

## Landed on main

**Start and sign-in**

- The sign-in screen shows by itself after a start or a sign-out (T1306). If it cannot start, a text sign-in takes its place.
- A picture of ours from the start (T217, D424), a placeholder until you give the real one. Seen on the test PC.
- Windows come back at the next sign-in (T426). That other apps start again too is Kit's next piece (T1806).
- Signing out, restarting and shutting down are one call (T878, D422). With other people signed in it names them and asks for an administrator.
- The computer remembers its language, keyboard and time zone (T863, D421), and the setup can make the first account.
- A person's own language and keyboard reach their desktop (T1776).
- Signing in on a nearly full disk no longer waits for work on somebody else's folder (T1557).
- A computer that nobody uses goes to sleep: 10 minutes on battery, 30 plugged in, 2 after a wake that nobody follows (T090, D430). Tried on the test PC. Not tried yet: a laptop, and taking the charger out.

**Installing and updating**

- The installer's first two stages (T1559, T1561, D428): what writes the disk, and the USB stick's own mode. The power was cut at each step in the tests, and the disk was whole or said that it was not finished.
- An update must carry our signature (T1546, D429). Unsigned, signed by another key or with a changed version: refused.
- An update of the start-up part cannot leave half of it behind (T261), and one that does not start goes back by itself (T054, T1489).

**Safety**

- Each app has a secret of its own, to keep its sign-in safe (T1536, D418).
- Wrong passwords cost waits (T1307): three free tries, then 1 minute up to 8 hours.
- A running system cannot be swapped for another kernel, and devices are held to their own memory (T1673).
- Every image is checked for whether each unit's locks are really in force (T1692).

**Apps, storage and sound**

- The App Store's service (T1448): install, update, remove. An open app is not updated under the person's hands (T1642).
- X11 apps, each with a server of its own, in the test images (T919).
- What a person answered to an app's permissions is kept by a service of its own (T1733). Nothing asks yet: the dialog waits for your four choices.
- Storage figures for each account (T803). A folder damaged by a power cut opens again and says that something may be missing (T1621).
- Power modes of our own (T1620, D431), seen on the test PC and the M1.
- Sound keeps its priority when several apps start at once (T1717), and one lost request for it is repaired (T1810). A PC's internal beeper is no longer offered as a sound output (T1828).
- Apps are updated by themselves on a computer that never sleeps too (T1818).
- The program behind the file dialogs is at its newest release (T1835).
- The license texts of every part are in the image (T1730).
- What an app may reach by default is settled and built (T277).

**The desktop** moved from its twenty-fifth to its thirty-third build. The lock screen takes the password, and an app gets what was copied only right after a press in it (D247).

## In progress

- **The setup starts by itself on a new computer** (T1757). Built and green in its own run; it goes in with the next joint branch. Its last step, the switch to the person's own desktop, waits for a word that the desktop does not say yet. Kit adds it (T1934); until then our test says it in its place.
- **The screen for a computer that cannot start** (T1540, D425). Built and green in its own run; it goes in with the next joint branch. Your word on the picture and the address is open.
- **The installer beside macOS** (T1876), into partitions made for it. The points of two outside readers are repaired; its test on an image is still to come. Nothing on the laptop's own disk is touched before your yes.
- **Networks** (T897, T898). NetworkManager's branch is ready for its full run. The service of ours in front of it is designed, and the frame of its first stage is written and read. Its interface is on `main`, read by Kit and Apps, so that the Wi-Fi menu can start. The first step towards a manager of our own is done: notes on 60 difficult situations, by a reader who does not write the program (T1901).
- **Dev environments** (T826). The design and its interface are written and read by Kit and Apps.
- **Companies, schools and families** (T1898, T1899). [Spec 40](../../specs/40-organizations.md) and [spec 41](../../specs/41-families.md) say what people lack and propose what to aim at. Forums were seen only through search excerpts.
- **The image moves to the desktop's thirty-fifth build** (T1894), and downloads get smaller (T1571).
- **Only the system's own programs run** (T276, D438). The first version, which only writes down what it would stop, is in its test run.
- **Crashes leave a trace** (T1888). The tests learn to keep where a program of ours stopped, by name.
- **Several people signed in at once** (T1940), each with a desktop of their own, from the first version on, as you answered Kit (D252). The page on it is written; what is ours in it is agreed.
- **The web engine as a package of its own** (T1662): its first trial passes on the test PC (T1674).

## Decided

Yours:

- NetworkManager now, hidden behind a service of ours, and a manager of our own beside it (D411).
- A program in a dev environment never reads what you copied by itself, and an app with a window pastes after a press (D435, T1031).
- Agents use your own apps, signed in as you, on a desktop of their own that you do not see, without moving your pointer or taking your keyboard (D437, T1613).
- Downloaded programs are kept from running by a small rule of ours that the kernel loads. It refuses nothing before you are asked again (D438, T276).
- An app that opens the camera directly waits until you have answered. Taking the yes back closes it (D439, T1545).
- An app may use a second name at once when it begins with the app's own id, and any other from a short list in the system (D414, T1138). LibreOffice starts with it. Built and read by two outside readers; their points are being repaired.
- Computers trust only your two offline keys, and the one key in GitHub is issued by them (D440, T246). So one key in GitHub is enough. To build before the first real key: T1937.
- An app may not save into a Home that is not yours, as a start (D545, T1082). You asked how many apps that would break: 150 are being tried now (T1910). The first 60 had to be repeated, because the trial itself was at fault for some of them.
- Easy setup and management for companies and schools (D433), and rich parental controls (D434), are goals.
- The common features of mice, keyboards and headphones are set up in Settings, first for those with no good support on Linux (D436). Nothing starts now.
- Dev environments come behind a dev mode in Settings (D420). Only the person links an app to one, and each runs a server for our own terminal (D432).
- The computer keeps language, keyboard and time zone, and a person's own win (D421).
- Signing others out asks for an administrator's password (D422).
- Patches to other projects stay here, each folder with a notice of its license (D423).
- The early picture is built with a placeholder (D424). One plain screen when a computer cannot start (D425).
- Swap on the disk as large as the memory, 8 to 32 GB (D426). A closed laptop stays on with a monitor and the charger (D427).
- The first installer, on one stick for both versions of the system (D428). Two test keys for the public image (D429). The times for sleep (D430).

The coordinator's own:

- The power modes are a small program of ours, written without reading the older program's source (D431).
- The quicker password change is not built (T1634): its slow step proves that the new password opens the folder before the old one goes.

## Waiting on the owner

- In your inbox, oldest first: T1668, T1737, T1733, T826, T1898, T1899, T1540, and four small rules for Wi-Fi (T898).
- In chat: whether the makers of three programs are told of faults we found; saving the spare signing key; whether "never sleep" may be chosen on battery; whether VS Code should skip the agents' folders; and whether you ask the makers of Rex about their protocol.

## Problems and bottlenecks

- **The Mac was short of memory all day.** At midday a trivial command on the build machine took 60 to 80 seconds. Two build slots instead of three, work moved to GitHub, and VS Code closed by you brought it back. A build now also waits up to five minutes when the Mac reports that it is short.
- **Images took 40 to 60 minutes to build in the evening instead of 14.** Five branches took over a changed slow part before `main` had stored its result. `main` stores such a part first now (T1491).
- **The joint branches were red five times through our own tests and build steps,** not through the pieces. A new piece is now built the way the image builds it before it counts as ready.
- **A missing word between the desktop and the sign-in was found late** (T1934). Agreed on 24 December, built on our side only, and our test of the sign-in screen said it itself. A test that plays another part now names the task that ends the playing.
- **The Tasks app crashed twice as it started, both times in the desktop's test on an image** (T1887, with Kit). About 15,000 starts elsewhere, and some 2,000 on the test PC, had none. It left no trace of where, so the tests now learn to keep one (T1888).
- **One agent was stopped by the model's safeguards** (T1536). Its trial was dropped, and the piece landed without it.
- **A test of the installer worked on the Mac's own temporary folder for two minutes** (T1559), because a path in it was not replaced. Nothing was found missing. Repaired at once.

## Next

- The setup, the "cannot start" screen, smaller downloads and the thirty-fifth desktop build together, as the ninth joint branch.
- NetworkManager in the image, then the network menu.
- The installer's screens, with Apps.
