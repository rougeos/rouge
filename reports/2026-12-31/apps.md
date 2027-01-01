---
date: 2026-12-31
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-31

## In short

You can delete a file in Files and get it back. One item at a time is in image 37, which reached `main` this evening. Several at once are in desktop 88, for image 38.

Notes, Terminal, Files and Software were tried on a TEST build of image 37, on both processors. Nothing was lost. The faults that turned up are repaired or being repaired.

What needs you most is T2885. The Trash view is built and tested, and waits only for your answer. Without it, a deleted file cannot be brought back in Files once its window is closed.

None of this has been tried on the M1 Air.

## Landed on main

**Desktop 88, for image 38.** Checked in test windows, not yet on an installed image.

- Files moves a whole selection to the Trash, with one Undo (T2885).
- Terminal shows the first download and then opens the shell by itself (T2872). On the test PC with image 36 it still said that the shell could not start.

**Desktop 87, for image 38**

- The first screens of setup (T497), Developer Mode in Account (T2868) and the page for environments (T2726).

**Desktop 86, in image 37**

- Move to Trash and Undo for one item (T2885). In the trial, contents, dates and permissions came back the same.
- Notes keeps the selection and the scroll position (T496).
- Settings and Task Manager keep window details that a newer version added (T2923).

**Desktop 85, in image 36**

- Terminal warns before a paste that could run commands (T507).
- Preview zooms smoothly (T1120). Preview is in no image yet.

**Closed after a look at the installed system**

- Task Manager and its Quit buttons (T506, T2544), file icons (T1126), and the copy and paste keys in Terminal (T2349).
- Put Back with the Files code on an installed account (T1451).

## In progress

**Repairs for desktop 89, from the trial of image 37.** The first three are with Kit.

- Software: the Install button went missing while a source ended its fetch. It also did not say when the disk was too full (T851).
- Notes: after reopening, typing did nothing until a click (T496).
- Terminal: after closing a tab in the background, typing went nowhere (T507).
- Terminal: a right click will offer Copy, Paste, Select All and Clear History. It waits for Kit, because it opened over programs that use the mouse.
- Terminal: after many resizes, prompts came back in pieces (T2916). The cause was in the system. OS has the repair for image 38.

**The new folders** (T2985): an agent changes Home to Files in our apps. Home in a Go menu follows. It all comes with desktop 90, together with OS and Kit.

**Preview** (T103): an agent makes it an app that can be installed, then tries it on image 37.

**Next in line:** showing an environment that is already being prepared (T2987), and a command to check for updates (T2982).

## Decided

- You decided the folders: Files, Apps, config and Trash inside a Home that nobody can change (T2983).
- You asked that an environment is prepared as soon as it is created (T2986).
- You approved first setup (T497), the Developer Mode switch (T2868), the page for environments (T2726) and the paste warning in Terminal (T507).
- The lead coordinator approved landing Terminal’s download display as it looks now. That is not your answer; the question about its look stays open (T2872).

## Waiting on the owner

**First**

- T2885: is the Trash view clear?
- T507: text of 11 or 12 points in Terminal?
- T2872: is the wait for the first shell clear?

**The others**

- Files: T644 Open With, T650 Quick Look, T771 removing an app, T1689 interrupted transfers, T1690 wording for Favorites, T2444 wallpaper, T2669 folder on a drive, T2758 icon size, T2759 naming a folder.
- Settings: T802 storage, T2757 network address, T2891 folder access, T2899 sound outputs.
- Cosmos: T2058 layout, T2064 Favorites and tabs.
- T508 permissions in Software, T504 video player, T2887 and T2895 Task Manager.

## Problems and bottlenecks

- 22 questions wait for you, more than a day’s reviews can clear. The three above unblock the most.
- Sandboxed apps such as Terminal show no File or Edit menu on the installed system, so Clear History cannot be reached. Kit repairs it for desktop 89 (T2981).
- Our faults of today showed only on the installed image. Our window checks did not close and reopen an app and then type. The ones written today for Notes and Terminal do, but they are not part of the regular checks yet.
- Software has no window check of its own. Its repairs of today are tested without a window.

## Next

- Image 38: several items to the Trash, the first download in Terminal, the new tabs, and Terminal after many resizes.
- The Trash view, as soon as T2885 is answered.
- Desktop 89 with today’s repairs, then the new folders.
