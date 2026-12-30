---
date: 2026-12-29
area: os
coordinator: os-coordinator
---

# OS, 2026-12-29

## In short

Seven images' worth of work reached `main` today, the twenty-third to the twenty-ninth. The test PC still runs the twenty-fourth: each full run of `main` since then ended red, so nothing newer was published for it. The run for the twenty-ninth is going as this is written, with nothing red so far.

New for a person: no app hears the microphone before your yes, a sandboxed app opens a web link in your browser right after a press, and an app's temporary files stay while you need them.

The development image is signed with its new keys, which two offline roots issue (T2294, D476). The test PC moves to them once `main` is green.

What needs you most: T2401 (who may add certificates), T2362 (the machine area) and T2332 (external disks).

## Landed on main

**Apps**

- The microphone stays shut until you say yes to that app (T2299). Tried in real calls in Chromium and Firefox.
- An app's temporary files are in one folder on disk. They stay over closing it, a crash and a sign-out, and go at the first sign-in after a restart or after ten days without use (T2546, D474).
- A sandboxed app opens a web link in the browser, only right after a press in that app (T2055, D255).
- Where the store made a package itself, the first dialog no longer names a maker who did not make it (T2599).
- A changed key of Flathub's reaches the accounts that exist already (T2343).
- Downloading and installing apps has a limit on memory of its own (T2605). With an app of 1.4 GB the peak went from 1.5 to 0.8 GB in the same time.

**Accounts and files**

- A person changes their own password in the installed Settings and signs in with the new one (T2447).
- A folder full of tiny files gets room from the others when the disk is all given out (T2494, T2652).
- An app that was ended while it was paused for memory opens again (T1622).

**The system**

- The screen reader and its voice are in the test and development images, not switched on yet (T2423, D478).
- A development environment has a container engine of its own (T2353, first piece).
- An installation puts our system first in the computer's own start list (T2624), and a Windows on another disk is in the list we show (T2493, tried with stand-ins).
- The translator for 32-bit programs is in the image, switched off (T2408).
- What each service keeps is one table (T2082).
- Our own programs under `os/` are GPL-3.0-only, and what others write against stays MIT OR Apache-2.0 (T2564, D477).

**How we work**

- A test in a virtual machine on the Mac waits for memory and no longer holds a build slot (T2639).
- The board tells whoever waited for a task that it is done (T2640).
- Agents' short jobs run on hosted runners (T2606).

## In progress

**Image 30** is in its second full run, nothing red so far. The first run had nine red rows. Two were real faults: a reserved name on the message bus was missing, and the web engine's program no longer compiled. The others we have explained were faults of the tests.

- Start-up keys beside Windows (T2625), devices at home that reach an app after your yes (T2334), and external disks that are safer to pull out (T2305).
- One thing is not explained yet: now and then the test does not see a new stick.

**Image 31** is put together and passes every check that runs without an image. It waits for image 30.

- Apps that know only X11 open and work (T919). Seen in a virtual machine: VLC plays a film.
- Programs in a development environment go on when their window is closed (T2354).
- Sound and a voice before anyone is signed in (T2650), the system's video decoder (T2628), and limits for each app on the message bus (T2619).
- "Is it really you?" (T2530): seen in pictures, with the right password, Escape and a locked screen. It is on in the test image alone. In the images for people the administrator's question is still off.
- A web page whose engine stopped by itself now and then (T2435): none of 80 did on image 29, against 2 in 60 before.

**Image 32** is being collected.

- A laptop with an empty battery turns itself off cleanly, also when it sleeps (T2671). The limits of 10, 3 and 5 % are the coordinator's proposal, and no real laptop has run it.
- The menu says whose network it is and what it lacks (T2345), and changing between two people is finished (T1940).
- Swap on the disk (T086): built, switched off, and being changed after both outside readings. It paused apps earlier than compressed memory alone does, and that must not be.
- The screen reader in setup and in the installer, and a computer that remembers it was on (T2711, T2712, begun today).

**Other work**

- Hibernation of our own: you asked whether we could build it ourselves (T2670). A trial in a virtual machine began (T2713).
- 32-bit games: both outside readers are reading the translator (T2700). Steam on the test PC follows if they find nothing that speaks against it (T2701).
- "Am I online?": the Worker is written and tested in a new private repository, and nothing is deployed (T2329).
- The web engine for arm64 (T1662), and an image for Macs with 16 KiB pages (T1674), are being built.
- The libraries of all our services are brought up to date (T2706).

## Decided

By the owner:

- D474 (temporary files), D475 (an app may ask whether it is you), D476 (where the root keys are kept), D477 (licenses).
- D478 (a screen reader in the first release) and D479 (video on the chip, else with the system's decoders).
- D565 (our small services on one Cloudflare Worker, for now) and D568 (32-bit programs through our translator, and Steam tried with it).

By the lead coordinator: a package is never called confirmed unless its maker is verified.

## Waiting on the owner

- T2096: whether models on the computer itself become part of the vision.
- T2057: how an app shows the screen to others.
- T2452: the line on the screen when a start is slow.
- T2568: the contributor agreement.
- T1827: an app that speaks to the sound server directly.
- T2362: whether the machine area opens only for a system that we signed.
- T2401: certificates added to the computer.
- T114: which action always leads back to the desktop.
- T2667: a private folder shared by one maker's apps.
- T2332: external disks, for apps and agents.
- T104: one point about folders on a server.
- T2329: putting the Worker on the internet, when you want to.

## Problems and bottlenecks

- **`main` was red all day, and the test PC got nothing new.** The causes: one of 117 network tests failed on a busy runner (T2651), Software's test met the desktop's newer package (T2661, T2688), and one test of the account service is unsteady on arm64 (T2672). None was a fault that a person would meet. The first two are repaired on `main`, the third in image 31.
- **A full run takes about two and a half hours, and one red row costs another.** Each image compiled the kernel twice. That is found and repaired for image 32 (T2679), and the build cache's names for image 31 (T321).
- My question to you about the Worker was badly explained and partly wrong. One Worker is enough, and the record says so now (D565).
- Quit in Task Manager asked no app on a real system. The desktop's own test had made the marker that it looks for (T2648).
- Two looks at 46 old tasks closed ten that were long done and found 24 that could start at once.
- The Mac's one large build slot was held for up to two hours by tests that build nothing (T2639, repaired).
- The Mac's disk was 95 % full at midday. Four old test disks of ours are gone (20 GB).
- One sentence meant for a private note was public in a commit of the video decoder's branch. It states only our ordinary rule.

## Next

- Image 29 on the test PC, with the new keys, and then the Mac's image.
- Image 30 on `main` and on the test PC, then image 31's full run.
- One sitting at the test PC for everything that waits for real hardware: a stick pulled out, sound, a graphics card, X11 apps.
- The outside readings of the translator judged, then Steam.
