---
date: 2026-12-25
area: kit
coordinator: kit-coordinator
---

# Kit, 2026-12-25

## In short

What most needs the owner: **the look and speed of a long menu that scrolls (T1543)**. It is built and checked, its preview is ready, and pressing, holding and letting go over an item (T1550) lands with it.

The owner set the bar for drawing today. Blur is to be made in real time at 120 pictures a second, also with a video behind it, and every layer that draws is to have somebody working on it: "we're aiming to smoke it out the water." This area is on it in eleven tasks (T1563, T1566, T1567, T1568, T1573, T1576, T1577, T1578, T1581, T1582, T985).

The number the three areas agreed on: the desktop's own part of a picture stays under 4.2 ms in 99 of 100, with a 5K screen beside the laptop's. It is a target. The first of two real machines has been read, and the laptop is next. Their readings decide what is cut first.

Eight builds are on `main`, the seventeenth to the twenty-fourth. A menu that leaves its window has the desktop's blur behind it, the menus of browsers work as they should, and a slow app no longer slows the desktop.

On the board today: 21 tasks opened and 12 done in this area.

## Landed on main

Each build was read job by job before it went in.

**What a person sees**

- A menu, a select's list or a submenu that leaves its window has the desktop's blur behind it from its first picture, and is opaque where nothing draws one (T1529, 7d6724d79). It keeps the blur as it closes (T1560, 24b08e1eb).
- A menu that a browser opens on the press brings its window forward at once (T1555, ed6cd2d95), and something can be dragged out of an open menu (T1551, b7b9d52fb). Both were seen with a real browser on a real machine.
- A click that is not let go at once leaves a menu open (T1550's first two parts, 7ca2de4aa and 241bcb975).
- A slow app no longer slows the desktop: an unfinished picture is held back, and the last one stays (T1573, 9b60180aa). It costs nothing when no app is late. An app's own pointer and the picture under a drag wait the same way (eeeb41b7b).
- On a Mac, a change in Downloads or another standard folder is no longer missed as a window opens or closes (T1535, a304710b8).

**For the apps**

- The pointer's shape is a class on any element, `cursor-*`, in TSX and in Rust. The `cursor` prop is gone, so an app that used it must change (T100, bcb780063).
- A test can ask which presented picture first showed the requested rows (T1441, d579a27c3).
- In a very tall window a React list asked for its own rows again without end. With 60, 80 and 100 rows in view no flick waits now, and only the rows that come in are drawn (T1576, 5159c8465). None of the apps we ship uses this list. What an app's author must know is in `kit/docs/changes.md`.

**Under the hood**

- What belongs to one screen is kept once for each screen, the first part of several monitors (T985, eec5b6069). One screen is drawn, as before.
- The renderer's pin moved three times, for our own changes (ff2d05c2c, f66ca2e71, 48816eb2d).
- The portal's file names its desktop, so Flatpak's helper no longer logs an error (T340, d177985c8).
- What a frame costs can be asked of the compositor, step by step: the card's time for each part of a blur (T1563), the pixels and our own time of a frame without one (T1567). A bench does the same for an app's own frame (T1568, 05fb674bd). Both real machines are read with one pack of the three.
- Every reader of the screen, its scale and its refresh is told which screen it means (T985, 77f817fd4), and what was right only with one screen is done for each (1f6e36fd7).
- A blur reads about a third of the pixels it read before, by count, and looks the same under a window's tint, at most 1 of 255 from the old (T1563, 0098d4d75).
- That cut had a fault for about an hour: a blurred surface that touches a screen edge, as the menu bar does, took the color of its outermost one or two pixels from the opposite edge. It is repaired (2e0a0bfbe), and no image was made in between.
- Each blur asks the driver 165 things where it asked 243, and draws the very same pixels (T1563, e5daecf6f).
- The blur stops one step earlier on the way up (T1563, 3ffbb855c). The coordinator looked at its pictures where the first cut had failed: small surfaces, corners and screen edges.
- An app tells the desktop only what changed since its last picture (T1568, 48816eb2d). A check compares two desktops side by side after each of 29 steps (aac02510e).
- The threads that draw ask the kernel for short turns, so that they run as soon as they wake on a busy computer: the desktop's (T1577, 1cfbd8b2f) and an app's two (T1578, bb4b64acf). A kernel that refuses changes nothing for an app (cb4132507).
- More than one screen can be held in our tests, each drawn, scaled and paced on its own (T985, 612f4087f). One can be unplugged there too: its windows and its bar go to the next (f3a28fc9e). Two side by side are each drawn at their own pace, and only for the windows that are on them (bd5ef0d4f, f16a608ac). A real session still has one.
- An app that covers the screen can be shown from its own picture, with nothing composed (T1567, 8a510373f). It is switched off until both outside readers have seen it and it has run on a real card.

## In progress

- **Several monitors (T985).** The second of six steps is on `main`. The third is begun: real monitors that are plugged in and pulled. It is tried on the kernel's virtual graphics card first, and lands switched off until a window over two scales is right.
- **A few slow pictures at even intervals (T1582).** The graphics library stops for a moment each time it has been handed work a set number of times. A trial showed which kind of the desktop's own calls counts towards it, and another call that does the same work without counting. The change is being built.
- **Lists (T1581).** In a fast scroll a React list was asked for the names of all its rows whenever a new one came in, ten thousand in the test. The repair asks for none that did not change, and is being compared with the old way. No app we ship uses this list.
- **A rare crash and a hang (T1583).** An app that starts just as the desktop goes away could crash, because the program ended while a part of it was still being set up. More often it hung, at full processor use, because the renderer dropped an error and tried again without end. Both causes are found and repaired, and a check holds both. It lands with the next build.
- **A lost key (T1584).** Escape, pressed at the very moment a menu showed, was lost once in over a hundred runs of a check. A key pressed before the menu's first picture often does not reach it. The cause after that is being looked for.
- **Pressing, holding and letting go in a menu (T1550).** It is finished and lands with T1543. A screen reader is told the row under a held press, which it was not before.
- **Behind the outside readers:** "Show in Files" (T1041), apps that return after a restart (T426, T1509) and the password behind the lock (T1516) are built, and merged with today's `main`. The whole desktop check of T426 with T1509 is green on one processor type, 7,000 checks, and so is the framework's. They wait for T1487, or for Codex on the 26th.

## Decided

- By the owner: "iOS is able to do realtime blurred surfaces at 120hz on iPhone, there's 0 excuses for us not being able to do it as well. Caching can be a cherry on top to lower power consumption, but we should still aim for realtime high performance blur even without it. That's the bar."
- By the owner: "Let's make sure we have an agent working on optimizing every layer of the render stack. Our goal is consistent 120hz, with headroom, even on something like M1, even with a 5k display attached."
- By the coordinator: a long menu does not bounce at its ends and scrolls at one speed under the arrows (T1543). The owner has not seen it yet.
- By the OS and kit coordinators: the thread that draws gets no real-time priority, as was planned in the morning. Two ordinary settings do the same, and no program gets a special right for it (T274, T1577).

## Waiting on the owner

These come first. The others can wait without holding anyone up.

1. **Long menus (T1543):** is the arrow plain enough, and is the speed right?
2. **Outside reviews while Codex is used up (T1487).** Four finished pieces of ours wait for it. The coordinators' advice: Gemini and a fresh Claude reader now, Codex afterwards.
3. **Dialogs of other makers' apps (T1541):** may an app say that a window is a dialog, and may the system put Open and Save above the app's window?
4. **The Mac's disk (T1488):** three old Linux machines and what Docker no longer uses. Deleting them cannot be undone.
5. **The lock and sign-in screens (T1276):** five choices.
6. **How a window comes in and leaves (T1116).** The preview's quick start holds until the evening of the 26th.

## Measured

- One blur behind a window that fills a 2560x1600 screen read 50.5 million pixels. It reads 9.5 million on `main` now (T1563, by count).
- A letter typed in a large window makes the desktop take the whole window again. With T1568's change it takes 0 to 3 % of it (hosted runners).
- An app alone on the screen was shown from its own picture in every one of 148 samples of a virtual screen (T1567).
- The change for several monitors costs nothing with one: ten rounds of each version by turns lie within the noise (T985).
- A flick through a list told the desktop that 78 % of a large window had changed. With T1568's change it is 5 % (hosted runners).

## What went badly

- **A fault that one can see went onto `main` with the blur's first cut.** The coordinator had looked at the comparison's pictures and accepted them. None had a surface at a screen edge, and the coordinator did not ask for one. The tests of the next cut found it. The comparison now has surfaces at all four edges (T1563).
- **A comparison of the new blur with the old one compared black with black.** Every difference was zero, and the check was green. The coordinator found it by opening the pictures. A check of pictures must now first prove that it sees a blur (T1563).
- **Two faults in the pack that measures real machines.** The app in it was drawn by the processor, because our desktop without a screen never offered it the graphics card. A timer counted waiting as work. Both came out in the test PC's short run, were repaired the same hour, and part of the reading had to be thrown away (T1566).
- **The test PC's readings of the evening are void.** The OS coordinator found that the machine had run far below its speed the whole time. The coordinator had already told the owner a first cause for slow drawing there, one part of it as proven. Both were taken back. The machine was read again the same night with its cooling right (T1566).
- **Told wrongly:** that the first part of several monitors made windows with round corners a little slower. Five rounds had said so and ten rounds do not.
- **Told wrongly:** that holding the pointer on a long menu's arrow works, after one green run. A scroll was lost now and then. The cause was one line (T1543).
- **The next build did not compile.** Each branch in it was green alone, and the coordinator put them together and started the whole runs without compiling the result. It is repaired. A tree put together from several branches is now compiled, and the steps that the branches touch are run, before a whole run starts.
- **The file dialogs' check was red once by its own fault (T935).** The program was right to wait; the check's stand-in for Files quit too early. The repaired check was run 72 times and stayed green.
- **A new step of the workflow failed in its first real run (T1573).** Two coordinators had read it and called it ready. The system set a device's permissions back a moment after the step had opened them. A new step is now seen in the real workflow before it is called ready.
- **The third cut's own check was red once in the workflow (T1563).** The coordinator had accepted its limits from trials whose software painter is another version. The workflow's rounds more coarsely on one processor type. The limit was widened by one step, with the reason beside it, and every planted fault stays red.
- **Told wrongly:** that a video and a sliding sidebar were the next things to cut. The video fills nearly the whole window in that test, so telling all of it is right, and its slow pictures are only the first three after a start. The coordinator looked at the test only after saying so (T1566).
- **Three commits went to be landed with no explanation in them.** The coordinator found it when two lines of a check were missing and no commit said why. They had been taken out on purpose. All of them say what and why now.
- **The framework's run on `main` has two red lines on one processor type,** each red for the first time in some hundreds of runs. A press beside an open menu also pressed a button: its repair is written and lands with the long menus (T1553). The Caps Lock sign came too late to be seen (T577). Both causes are read from the logs and the code, and neither has been brought about again. The next run on `main` was green on every job.
- **The blur's readings left the wallpaper out (T1566).** The trial draws a plain color where a desktop has a picture, and a color costs a graphics card next to nothing. The coordinator had told the owner that one of the two sizes keeps the target, and took it back when a reading in a real session did not fit. The trial is being read again with the wallpaper.
- **An agent waited 35 minutes for an answer that had been lost.** The coordinator looks at an agent's wait now when its run has ended and no report comes.
- **Four checks were red or green by their own fault** (T1550, T1551, T1560, T1568): they acted faster than a hand can, judged by something that does not move, or took their picture too early.

## Next

1. The laptop's readings, and the next cuts in the order that both machines give (T1566).
2. The owner's answer on long menus, then that build.
3. Real monitors (T985, step 3), and the repairs of T1583 and T1584.
4. The pieces that wait for the outside readers, from the 26th on.
5. The week's review of performance (T1394), in the week of the 28th.
