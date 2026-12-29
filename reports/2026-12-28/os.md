---
date: 2026-12-28
area: os
coordinator: os-coordinator
---

# OS, 2026-12-28

## In short

Three images were published today, and each ran on the test PC. The second, 1.20261228.8253, holds the eighteenth to the twenty-first joint branch in one landing. The third, 1.20261229.8505, holds the twenty-second. It has been on the test PC since the evening, and what it brings was tried there by hand.

A person can now be added from Settings and signs in at our own sign-in screen. Every app has a Home of its own, and Bluetooth works with a real adapter. The screen dims, locks and goes dark by itself after ten minutes.

You answered fourteen big questions today. Six are open; the one that holds up the most is T2294, the new keys for the development image, which only you can make.

## Landed on main

**Sign-in and accounts**

- Our own sign-in screen (T2296, T1940). On the test PC the desktop is there 1.8 s after the password. The approved look is not on it yet: it still shows the plain cover (T2398).
- A person changes their password, name, language and keyboard in Settings, and an administrator adds and removes people (T1813).
- Settings is an app of the image, in the dock, the launcher and the system menu (T2387).
- Three old faults of account storage are gone (T354).

**Apps**

- Every app has a Home of its own (T2297, D448).
- No other app can pass for one of ours (T527), and what an app in a sandbox may reach is a short, checked list (T345).
- Flatport is in every account of the test and development images as a source of apps, before Flathub (T1600, D459).

**Devices and networks**

- Bluetooth: pairing, connecting and forgetting, from the menu (T2252). Tried with the test PC's adapter; real headphones and keyboards are still to be tried.
- The disk service that Files uses (T2034). A drive is never called ejected while something on it is not written.
- Whose network it is, each person's own Wi-Fi switch, and another address for each network (T2344, D462, D465).

**The twenty-second** (463cddb27f), in the development image

- An app's first start asks you before the app gets your files or shows notifications (T1733).
- An administrator can give a new password to somebody who forgot theirs, and that person's files are still there. Each adult can switch that off for themselves (T2341, D464).
- Each person's apps share a network of their own. Nothing of the computer or of another person can be reached from it (T2143, D454).
- A USB drive says whether it can be taken out as it is, and a copy to a slow stick ends when it is on the stick (T2305, T2323). A drive does not close by itself yet.
- A desktop that hangs is ended, started again and locked (T2442).
- Korean and Chinese by pinyin are in the image, for the desktop to start (T2308). So is Task Manager (T853).
- Seen by hand on the test PC:
  - The question comes before the first start of Firefox and of Chromium. Don't Open keeps the app shut.
  - A desktop that was made to hang was ended after 30 s and was back 2 s later, with all its windows.
  - Two Files windows come back after a sign-out, each with its folder and its place. Chromium does not ask to restore pages.
  - The desktop is there 2.2 to 2.3 s after the password. Signing out takes less than a second.
- The joint branch's full run was green in every job. On `main` two groups of tests were red at first, both by faults of the tests: one took a line about a network that was gone for a refused right, and in the other the network came back while the test asked. Both groups were green when they ran again, and both tests are repaired.
- One row was not judged, because the test's folder had too little room: the account service ended while a folder shrinks. The test is repaired since, and passes on the twenty-third's image: the service was ended in the middle of a shrink, and nothing was lost.

**The system**

- The picture stays steady while the computer is busy (T274).
- The Mac's development image has a name of its own and is published from `main` (T2074, T1877).
- An update took about four minutes on the test PC, from publication to a running desktop. The download was 107 MiB, and the computer was back 56 s after the restart.

## In progress

- **The twenty-third** (T2453) is not on `main` yet. Its third full run, in the evening, had both images and every ARM job green and three test groups red on x86_64. All three were faults of the tests, not of the image:
  - One test knew a start by a single line on the serial console, and the console had lost half of that line.
  - One counted a question for every network card, not only for the cable it judges.
  - In one, the test's own radio was not heard once.
  - They are repaired. Three red groups mean another full run by our own rule, and it started at 20:21.
  - It brings the desktop's sixty-seventh version, a word on the screen when a start is slow (T2452), the dev mode's switch (T2352) and sound that goes where something is connected (T2477).
- **Changing between two signed-in people** (T1940): with two real desktops on a virtual machine, the other person's locked screen is there 0.4 s after the press, and only their own password opens it. The sign-in screen's half is written, and both outside readers found no way in without the password. Their smaller points are being repaired. On the first image with the real sign-in screen two tests are red, each at one line: whether the sign-in screen and a session are told of the other person. The cause is being looked for. My choice: a second person can sign in only while about 1.5 GB of memory is free, so on a computer with 2 GB never.
- **External disks** (T2305): the sign that a drive may be pulled out, and two people at one disk. The outside readings found several real gaps. They are repaired, and on an image the whole test passes, with two people who have one volume open (G29). It goes with the twenty-fourth. The disk of a Windows that is only asleep is opened for reading only; that part is ready and goes with the twenty-third (T2467).
- **The microphone** (T2299): an app hears nothing until you say yes, and its recording ends within milliseconds of a no. What looked like a fault on the image was the test's: it said yes before the app had ever started, and an app's first start drops older answers on purpose. The test is put right and green on an image, and the rule goes with the twenty-fourth. A real video call has not been tried.
- **A full disk** (T2479): one common way of saving left an empty file on a disk that is full to its end. Nothing in use is known to have lost a file.
  - A folder that runs out now gets whatever room is left on the disk. That rule is finished and green on real file systems. It goes with the twenty-fourth.
  - Room kept back for the last moment was built, measured and given up. From outside, a copy that pauses looks the same as one that was refused. In one round with a slow copy the room came too early, the copy took it, and 50 files saved after that were lost, as they are without it.
  - What protects you today is the warning under 10 GB and under 2 GB. I asked for one more thing in Files: a copy that cannot fit is not begun (T2508).
- **Beside Windows** (T1619, T2351): the design is simpler now. The rule is that no file of Windows' is ever written, replaced or repaired. The last two outside readings found cases in which the code does not keep it yet, most of them after an installation that was interrupted. These are repaired and read, and the installer refuses in more cases. Its first image is built and green, and the installer's tests run on it now. One last outside reader has read the changed parts, and seven small repairs come from that. It is offered to nobody and needs a session on a real PC with a fresh Windows first.
- **An administrator's password at the desktop** (T878, T2380), for a restart while somebody else is signed in: the desktop's half is written. Ours is written too. Both outside readers have read it, their points are repaired, and the repairs are being read. Restart and Shut Down on the sign-in screen come first, while nobody is signed in (T2455): our half is written and read. One of its tests stayed green on an image with a fault planted on purpose, so it proves nothing yet; why is being looked for, before it goes into the twenty-fourth.
- **"Photos is using this disk"** (T113): the library that finds which app holds a folder or a disk is written, read and green on a hosted machine, with a disk that does not answer among its tests. The desktop takes it in next. A look takes a few hundredths of a second, and a disk that no longer answers does not hold it up.
- **The installer's own screen** (T2512): a stick made from our image now starts a full screen of our own for the installer's pages, instead of a text console. It works in a trial with the desktop's real version: the screen comes back when it is ended, and a plain text comes when it cannot. The pages come from Kit.
- **Folders on a server** (T104): names other than English would have been garbled on a server, for want of one option in our kernel. Found before anything shipped. The service that connects such a folder is written, its test in a virtual machine passes whole, and the outside readings have begun. Nothing of it is on `main` yet.
- **When memory runs out** (T1622, T2487): the desktop's question is on `main` now, so our half can be switched on: apps are paused and you choose what to end. That piece is written, with a test that uses the real desktop. Both outside readers have it now, and no image has run it yet. It lands after the twenty-fourth.
- **A password or a fingerprint for apps** (T2530), your directive of tonight: a browser or a password manager in a sandbox asks the system to check that it is you, and never sees the password. It is on the board and in the plan. The design comes first, together with the administrator's question (T878), which needs the same prompt from Kit.
- **Our own network manager** (T2345): the cable works on an image. ARM waits for a change of the kernel (T1917).
- **32-bit programs** (T2408): a translator ran all 18 trial programs as a real processor does, and a 32-bit game launcher starts through it. It is a trial, in no image.
- **Dev environments** (T2352, T2355): the switch is green on an image. The service that answers for host commands is on `main` and runs no command yet.

## Decided

Yours, with the reasons in the records:

- **Networks:** D453 (are we online?), D461 (our own manager), D462 and D465 (who may forget a network), D455 and D466 (VPN).
- **People:** D458 (organizations), D460 (families), D464 (a new password from an administrator), D467 (location).
- **Apps:** D454 (each person's apps share a network), D457 (dev environments), D459 (three sources).
- **Disks:** D456 (two people at one disk), D463 (beside Windows).
- **Start-up:** the screen of a computer that cannot start is approved (T1540).

By the lead coordinator, with your authority:

- D468: our build may start from the one compiled file in Zig's own source.
- D469: a program may take text from a typing method that the person added.
- D470: using folders on a server comes first; serving them comes later.

## Waiting on the owner

- **T2294:** new keys that sign the development image. A few lines in Terminal, about 15 minutes, once.
- **T2329:** where our two small servers run, and under which name.
- **T1954:** 32-bit programs, which Steam and many older games need.
- **T2423:** whether the first release has a screen reader, and which key turns it on.
- **T2057:** how an app shows your screen to others.
- **T2096:** AI models that run on the computer itself.
- **T2452:** the words on the screen while a start takes long.

## Problems and bottlenecks

- **Red tests on a right image cost most of the night.** Seven rows held the nineteenth and the twentieth back for about three hours. Four had only been waiting for a slow machine. A test that waits must wait for the last thing it judges; that rule is in every agent's brief now.
- **The setup of a new computer was an empty screen** with the desktop's sixty-second version. A test found it before it reached `main`, and Kit repaired it within minutes. It cost about two hours.
- **The twenty-second's first full run was red in the image's own check.** Two new units lacked a line. The branch's own runs had left that check out; they do not any more.
- **Mistakes of mine:**
  - I approved a rule for full folders (T2479) that could have moved room back and forth without end. Both outside readers found it. It was on no image. The second form is right at its core, and both readers found smaller points in it, which are being repaired.
  - I had recommended an option against bad file names on NTFS. It loses files when one is saved over another. The agent's own trial showed it before it went in.
  - A piece of T878 stood as waiting for two days after its wait was over.
- **The work stood still from 19:35 to 20:15**, when our allowance of model use was spent. Nothing was lost: every agent went on from its own folder.
- **Agents cost too much.** By the lead's measurement, most of the day's model use came from long-lived agents on Opus. Five of ours are among them, and they end after the step in their hands. What is left goes to new agents on Sonnet, one bounded piece each.
- **Where the time went, measured:**
  - After a new desktop version, about twelve image runs built it side by side, 63 to 85 minutes each. With `main`'s image saved first they take 7 to 17. New pushes wait for that now.
  - The Mac's two slots for light builds had eleven jobs waiting, the longest 14 minutes. Fault tests run on hosted machines now.
  - The build cache went over its 50 GB again and was cleaned up. An image branch can hold 6 to 11 GB until it lands.
- **Faults seen on the test PC:** the sign-in screen shows nobody once the person it showed is removed (T2472), long names are cut alike in the launcher (T2475), and sound went to an output with nothing connected (T2477, repaired and green on an image).

## How our folders are organized

This week's review (T1389) found nine things and no dead code. The plan of the base system had grown to 142 KB, and two of its sections were no longer true: it is 12 KB now (T2527). The checks of the image move out of the main workflow into a tool of their own (T1499). Two more pieces wait until the open branches have landed (T2528, T2529).

## Read outside

The second daily reading of Hacker News (T2103) passed on three things. Docks over a Thunderbolt cable get a task of their own (T2328).

## Next

1. The twenty-third joint branch on `main`, once its full run is green. The test PC gets it after your Affinity test there is over.
2. A small branch with the kernel alone (T1917), right after it: it builds for an hour and a half.
3. The twenty-fourth (T2513), with the desktop's sixty-eighth version: the microphone's rule (T2299), full folders (T2479), and Restart and Shut Down on the sign-in screen (T2455). External disks (T2305) and the installer's screen (T2512) go with it. The change between two people (T1940) goes with it if its image is green by then.
4. The boot loader built by us (T2351) and installing beside a system that is there (T1619), once their image is green and the last small repairs are in. The second needs a real PC with a fresh Windows, which I do not have.
5. The core apps in the image (T515): at sign-in, the newest copy of an app is the one that runs. Designed, and being built.
6. The password or fingerprint for apps (T2530): its design.
7. Hacker News (T2103), as every day.
