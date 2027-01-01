---
date: 2026-12-31
area: kit
coordinator: kit-coordinator
---

# Kit, 2026-12-31

## In short

Four builds of the desktop reached `main` since last night's report: 85, 86, 87 and, this evening, 88. Everything in 88 passed on both processors before it landed; `main`'s own run of it is still going.

You settled the monospace font, the volume curve and, over ten rounds today, the look of tabs.

Our own web engine builds whole from source on x86_64, in 67 minutes for $10.85 (T2736). The build for arm64 is next.

What most needs you: what an app's first question says about folders (T2882, below), the size of the icons in the top bar (T2979), the films of the way back to the desktop (T107), and the unread number in lists (T1973). Each is a short look.

## Landed on main

The eighty-fourth build landed late last night, after yesterday's report. It brought the menu bar over a full screen app, menus longer than the screen, and games that may hold the pointer.

**What a person sees**

- Code and terminals are drawn with Commit Mono (T2934), and the lines of a table in a terminal meet with no gaps (T2933).
- A swipe of three or four fingers goes as far as the fingers do. Before, it went about a quarter of the way (T2925).
- A maximized window ends at the dock's drawn edge (T2892), and the corners of the menu bar take a press (T2768).
- The menu bar shows the picture of the song that plays, also one that a player names by a web address. A press on it opens the player (T677, T2913).
- A new wallpaper fades in (T2930), and the accent color can follow it (T2949).
- An app's own new window stays in front (T2968), and an app that was quit to be linked comes back in front (T2969).
- A click in a window that does not answer says so (T2857).
- The volume follows the curve of macOS on every output, so that quiet settings are heard (T2922).
- Two fingers on the trackpad move the brightness and the volume (T2900).
- Web pages glide after a flick and have our scroll bars (T2869, T2881), and apps built with GPUI scroll as ours do (T2908).
- The terminal asks before it pastes several lines into a program that does not mark a paste (T2809).
- Tabs have their new look: the icon at the left, the close button at the right, and room for an app's own pictures. Terminal has them already (T2814).
- Files moves several items to the Trash at once, with one Undo (T2885).
- Terminal shows the first download of its environment, then opens the shell you asked for (T2872).
- An open app that is removed keeps its icon and name in the dock until it closes (T2850).
- Going along the menu bar, there is a menu in every frame (T2931), and in a long menu the row under the pointer is lit at once (T2975).
- When another player takes over, its panel starts closed (T2936).

**For those who build apps**

- Tabs for a window's documents or sessions (T2814), and a playback bar for a song or a video (T2902).
- Rows and icons can be dragged out of a window as files, and an app hears how its drag ended (T2888, T2903).
- A document opens again where the person left it (T791).
- An app can ask for a folder with the desktop's dialog (T2943), and remove one item from the Trash for good (T2889).
- What setup and Settings need: the computer's name, the privacy answers, time zones, cities by what is typed, a change of language at once, and the colors and apps of development environments (T2947, T2959, T2961, T2962, T2957, T2940, T2952).
- An app's database can change in steps that the version before can live with (T2919).
- Agents look at stills and movement with no window on the Mac (T2924).

Not checked on a real computer yet: most of build 87 and all of build 88. Image 38 is to carry them.

## In progress

- **The new folders**, Home with Files, Apps, config and Trash (T2984): our half is being built for build 90. Apps' half is ready.
- **Menus of our own apps that run in a sandbox** (T2981): they do not reach the menu bar today. Being repaired for build 89.
- **Terminal's menu on a right press** (T2989): the library's part, for build 89 if it is ready.
- **Build 89** is open. It has Apps' repairs in Software, Notes and Terminal, and lets Settings and Software show which folders an app was given.
- **The way back to the desktop** (T107): built, filmed and checked. It joins a build after you have seen the films.
- **Our own web engine** (T2736): $16.68 spent, with one failed try of $5.83. About $39 more is expected, so about $55 in all, under the limit of $65.
- **Settings** (T372): sixteen rounds, two things left to look at.
- **An app offered after Link** (T2971): three wordings are in a preview.

## Decided

- Commit Mono for code, then Noto Sans Mono, then DejaVu Sans Mono (D492, the owner).
- The volume follows the curve of macOS on every output (D493, the owner).
- Links into apps: a scheme asks the first time, a verified domain never asks (D491, the owner). The format for domains is still to be decided (T2932).
- Tabs: the icon at the left, the close button at the right, a light track, and no transition under the pointer. Apps can draw their own at both ends (the owner, T2814).
- A folder that is away in a sidebar: a changed icon, a button and a tooltip, no badge. A count always shows whole and the name fades (the owner, T1974).
- Home holds Files, Apps, config and Trash, and nothing can be written or renamed in Home itself (D577, the owner).
- The coordinator's own: the narrowest tab is 100 points, from 120.

## Waiting on the owner

New today, or more pressing than before:

- **What an app's first question says about folders** (T2882). Since image 37 an app that asks for Downloads gets Downloads alone, but the question still says "your folders". The new words name the folder and are in a preview. Lean: as shown.
- The size of the icons in the top bar (T2979). Lean: 18 points, from 16.
- The films of the way back to the desktop (T107). Lean: all windows come back together, as built.
- The unread number in lists (T1973). Lean: black or white by the color; white on gold is hard to read today.
- What is said after Link about an app that is closed (T2971).
- Which button a dialog highlights (T2938), and how links to a web domain open their app (T2932).
- The Trash in the dock (T2884), the default fonts (T2941), and what an older system does with newer notes (T2919).
- Apps that want to run commands on the computer (T2980, asked by OS). Lean: explain it, never block the app.
- Windows beside each other (T2905), and the now playing visualizer, border and way out (T2911, T2915, T2907).
- Chrome's and Firefox's tabs under our title bar or at the top (T2535).

About sixty older tasks wait on an answer too. Few of them hold up other work.

## Problems and bottlenecks

- **The number of open questions** is the longest wait in this area: 77 of our open tasks wait on you. I could put the ten that matter most first, in one list, if that helps.
- The machine for the web engine was not open to public repositories. The first try waited 20 minutes and cost nothing. The next one failed after 36 minutes because a library was missing there; a free check now finds that before any paid run.
- The quick checks of a build hung for half an hour, because their folder had no packages installed. They now stop at once and say so.
- A highlight in long menus came one or two seconds late in about one try in seven on x86_64. The cause was in the renderer, and finding it took most of the day (T2975).
- The new year in UTC turned two checks of the Tasks app red this evening: they did not expect a year in a date. Repaired.
- I told you two wrong numbers about tabs today and corrected both in the thread.

## Next

- Close build 89, then build 90 with the new folders.
- Look at builds 87 and 88 on the test PC once image 38 is there.
- The web engine's arm64 build, then the second builds that show whether the same source gives the same bytes.
- What you answer in the threads, first.
