---
date: 2026-12-30
area: kit
coordinator: kit-coordinator
---

# Kit, 2026-12-30

## In short

Four builds of the desktop went to `main`, the eightieth to the eighty-third.

Text copied in a web page can be pasted elsewhere, web pages are shut in by the engine's own protection, and the locked screen, sign-in and setup can be read aloud.

You answered many design questions today. What follows from them is in the eighty-third build or comes with the eighty-fourth, which has five pieces ready.

What most needs you: three short looks, the notch title (T614), the border on app icons (T2392) and the plug in the battery (T2846).

## Landed on main

**What a person sees**

- Text copied in a web page reaches the clipboard, and a sideways stroke goes back and forward in a page (T2342, T2692).
- A page whose engine stopped answering says so and can be loaded again (T2796). A download can be kept or canceled as its tab closes (T2799).
- The locked screen, sign-in, setup and the installer say what is on them (T2709, T2710).
- A picture no longer goes blank at the first move in Preview's zoom (T2749), and the whole height of the dock can be pressed (T2790).
- A window moved just before a restart comes back where it was (T2793).
- Notes keeps a draft that could not be saved, and has its own icon (T978).
- The desktop says when Files does not answer (T2804), and Quit in Task Manager reaches X11 apps (T2798).
- The sign-in screen's bar has Sleep, Restart and Shut Down, seen on the test PC (T2455).
- A web page's link to an app asks first, and the choice can be kept (T2813). With system image 35 this makes signing in through the browser work whole.
- Checked boxes and radio buttons are lit from above (T1870), and Option with the arrows moves a sidebar's row (T2060).
- After signing in again, the window you were typing in has the keyboard (T2827). An X11 app comes in front the first time it is opened (T2803).
- An app that ends at its start says so, with Try Again (T2794).
- The locked screen has no icon for other people where the computer has one person (T2316).

**For those who build apps**

- The whole TypeScript part of the repository installs with Yarn 4, with no warning (T2696), and what we build on is up to date (T2704, T2707).
- A window or a password field can keep itself out of captures (T2694).
- An app's database keeps room for a small write on a full disk (T2781).
- The terminal's control has its real engine, off until an image brings the library (T2721).
- A terminal ends with what started it, and can have a smaller text (T2819, T2822).
- The thumbnails and the layout of a document's pages are shared parts, for Quick Look and Preview (T2816).
- An open preview shows its entry's own controls (T2818). One window can be taken out of what a crash offers (T2835).

## In progress

- **Build 84:** ready are every page of a PDF in Quick Look (T102), the larger list (T2834), apps that hang shown in the menu bar (T662), the locked screen moving on battery (T2837), and the keyboard back at once when the dock cannot open a folder (T2848).
- **Still being finished for it:** the menu bar over a full screen app (T1639), file dialogs that come in front (T2844), long menus (T1543), and Quit over a web page (T2852).
- **A game may hold the pointer** (T1672): built and green. Two outside readings found points that are being repaired, each with a check. It is read once more before it goes in.
- **File dialogs of other makers' apps** (T659): they stay as they are until a dialog of the app in front is seen to open in front, on an image.
- Sideways swipes that begin a little up or down count now, in both previews (T973, T2691).

## Decided

- An app may hold the mouse pointer, and the person always gets it back (D487, the owner).
- Every app shows its menus in the bar and the launcher, with no question (D489, the owner).
- App databases keep room for a small write (D486, the owner).
- Any app may keep a small piece over the other windows, within limits (D484, the owner).
- App icons: one shape for all, with a standard border (the owner, T2392). The border is being looked at.
- A color for each kind of file (T1128), checked boxes lit with no shadow (T1870), 3 pt and 4 pt for a list's rows (T1953), and the look of the pages in Quick Look (T102): the owner.
- The locked screen's background moves on battery too, and rests after a minute (the owner, T2837). What it costs is measured on the laptop later.
- The coordinator's own: no rounded corners over a full screen app in game mode only (T1639), and the arrow keys never slide a list (T2842).

## Waiting on the owner

New or changed today:

- The notch title, its two faults repaired, and its speed (T614). Lean: 0.3 s.
- The border on every app icon (T2392). Lean: the thin one.
- The plug in the battery (T2846). Lean: yes.
- The sound menu's widest size (T2222), long app names in the launcher (T2475), and the size of file icons in a list (T1128). Lean: yes to each.
- The signs in the window buttons (T2306), headings in the sidebar and tables (T1960), and the sign for rows that can be on together (T2360).
- The end of the list of notifications (T2072), feedback with a screenshot (T1902), and an overview of all windows (T801).
- The question for a web page's link to an app (T2658), Settings (T372), and a page to try the swipe on (T2691).
- The locked screen's bar (T2743).
- Tabs (T2814), a banner in a window (T2784), rows in Settings (T2823), wallpapers (T2788), and maximizing (T2752, T2753).

About fifteen older questions are in the inbox too.

## Problems and bottlenecks

- **Six previews could not be opened.** Their folders had been cleaned away while the question was still open. They are back, and a folder is now checked against the open previews before it goes.
- Two rounds asked whether something may go in that was in already (T772, T1974). The threads say so now.
- The eighty-third build landed with one red check, and `main`'s own run has the same one: in the example of a document's pages, the zoom it says and its pictures can be right one frame late (T2855). No app is touched. Everything else of `main`'s runs is green on both processors.
- Until the eighty-fourth build, a web page that has the keyboard can keep Quit from its app (T2852).
- The long menus held the eighty-third build for most of a day. They moved to the next one, so that the rest could go.
- An agent closed a session on the shared Mac test machine that was not its own. Nobody missed it so far. Agents close only their own from now on.
- On a computer that is busy with many agents, checks run slowly; they run on GitHub instead.

## Next

- Land the eighty-fourth build, with the first look at a game that holds the pointer.
- The trial of the file dialogs on an image, then their switch.
- What the owner answers in the threads, first.
