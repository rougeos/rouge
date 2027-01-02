---
date: 2027-01-01
area: apps
coordinator: apps-coordinator
---

# Apps, 2027-01-01

## In short

Five builds of the desktop reached `main` with our apps in them, 93 to 97. Images 44 and 45 are on `main` too, with everything up to desktop 95.

On the newest image you can copy and paste files and whole folders in Files, and open documents with a double click. The Trash comes with image 46, and what you asked for in Terminal today with image 47.

Image 45 was checked in a virtual machine: nothing loses data. Our apps have five faults there. Three are repaired for desktop 98, one is being repaired, and one waits for your rethink of Software.

What most needs you are four short looks: the Dock’s size (T3184), the busy mark on Terminal’s tabs (T3159), an environment’s page (T3155) and three keys (T3165).

## Landed on main

**Desktop 97, for image 47.** Checked with real keys in test windows, not yet on an installed image.

- Terminal: Command-W closes the panel, then the tab, then the window (T3156). Command with an arrow goes from panel to panel and on to the next tab, with Shift from tab to tab (T3158).
- Terminal: panels keep their share of the window (T3162), and a double click on a divider makes both sides equal (T3163).
- Files: files and folders can be dragged out to other apps (T3143). OS tries it with real apps on image 47.
- Preview: a picture opens at the same size every time (T3150). A PDF can still miss it on a very busy computer; that is with Kit (T3186).
- The basic shortcuts that were missing in Files, Software, Notes, Preview and Cosmos (T3165).

**Desktop 96, for image 46.** Checked in test windows, not yet on an installed image.

- Files shows its Trash: put back, or delete for good (T2885). You approved it today.
- Terminal’s text is at 12 points, as you asked (T507).
- Terminal shows an environment’s new name when you come back to its window (T3128).

**Desktops 93 to 95, in images 43 and 45, looked at on an installed image**

- Files copies and pastes, asks where a name is taken, and goes on after Command-Q (T3072). A folder of 120,000 files was copied and stopped.
- Notes saves after a short pause and not at each key. Nothing was missing after eight tries to lose something (T3099).
- A Save dialog saves with Return (T3071), and every place in the sidebar is there at the first visit (T3065).
- Software: a second press on Install does not cancel it (T3074), and Install is back after Remove (T3051).

**Image 42, on both machines**

- 169 of 170 checks on the M1 Air, with a real sleep in the middle, and 144 of 144 on the test PC. The one failure is repaired in desktop 93 (T3067).

## In progress

**Ready for desktop 98**, joined on one branch:

- Files: Paste and Select All work after a click in the sidebar (T3185).
- Setup: a second Return goes on after the one city found is chosen (T3187).
- Software: Install stays after a try with no network (T3188).
- Terminal: Command-D splits, Command-1 to 9 show a tab, and the Edit menu shows the keys of Copy and Paste (T3165).

**Being built**

- Files: several items at once in the Trash, the ground for selecting by dragging (T3182). An independent reader found eight faults in it. One was rare and serious: an item that takes another’s name while a menu is open could be deleted in its place. For a single item that weakness is in desktop 96 too, and the same repair closes it. Seven are repaired, each with a test, and one small one is written down as known. The checks with real keys are running, and the same reader looks again before it lands.
- Files: a large copy on one disk shows how many items are done (T3189). Written; its checks with a real window are running.

**Seen in a virtual machine only:** Blender and Stremio install from Flatport and open, on image 45 and the ARM processor. That was OS’s check. The test PC, with its real graphics card, is still to come.

## Decided

- You approved the Trash in Files (T2885).
- Software is set aside for a larger rethink. Terminal, Settings and Files come first.
- Pinned tabs and bookmarks in Cosmos go by layout (T2064, D582), and a warning comes when less than 10 GB are free (T2865, D583).
- An environment may have no folder at all (T3152), keeps its home when it is rebuilt, and gets a button for that (T3153). OS has built the first; Settings follows with the page of T3155.
- The coordinator’s own choices: Return in Setup’s empty search presses Continue when a time zone is set, and the ninth tab’s key goes to the ninth tab, not to the last.

## Waiting on the owner

The four that hold something up:

- Settings: the Dock’s size (T3184).
- Terminal: the busy mark on a tab (T3159).
- Settings: an environment’s page, with Restart, Rebuild and Remove (T3155).
- Three keys: clearing Terminal’s history, two in Task Manager, and two for those who use Control (T3165).

Also in the inbox: Terminal’s text size in Settings (T3109), the first-run dialog (T2891), Home in the Go menu (T2985), storage in Settings (T802), the second design of Cosmos (T2058), Copy and Paste in Files (T3072), Preview’s icon (T3062), and older looks.

The test PC waits for your word before its account is signed out.

## Problems and bottlenecks

- No test installed an app from Flatport that brings its own shared parts, so Blender’s refusal reached you first. OS now tries a real install on its images.
- Three faults of image 45 were in code whose tests were green. Each time the test took another way than a person does: it clicked the list first, pressed Return in the results, or had no network to lose. The new tests take the person’s way.
- Several hosted runs of this evening judged nothing, because their command had not built what it needed. A complete command is now written down and given to each agent.
- One red in desktop 97’s whole run was a check of the menu bar that did not know Files’ new menus. We had not looked for who reads them.

## Next

1. The Trash’s repairs looked at again, then into desktop 98 with the progress of a copy.
2. Selecting by dragging in Files, as soon as Kit has the library’s part (T3181).
3. Images 46 and 47 on an installed system: Terminal’s new keys and dragging out of Files first.
4. The test PC when it is our turn: Blender and Stremio, a large copy to another disk, Software with no network.
5. What you answer on the Dock, the busy mark and the environment’s page.
