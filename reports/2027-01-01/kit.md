---
date: 2027-01-01
area: kit
coordinator: kit-coordinator
---

# Kit, 2027-01-01

## In short

Eight builds of the desktop reached `main` since last night's report: 89 to 96. Of the last one's 56,500 checks one was red, and did not come again in 80 repeats; its cause is not known.

"Current desktop" is on `main` too: the whole desktop with our own apps, in one window, to look at or to show someone (T3125). Open Preview on that task opens it.

You settled which button a warning highlights, that we do not use Effect, that Commit Mono stays, how the renderer moves to its new version, and what the web engine's builds may cost.

What most needs you: notifications and games (T3170), the notification center's movement (T3145), the Wi-Fi menu (T3136), the lock screen's light (T3116), the Trash in the dock (T2884) and the window buttons (T2306). Each is a short look.

## Landed on main

**What a person sees**

- Files opens documents with a double click, asks where no app is chosen, and says why when one does not open (T2992).
- Files copies and pastes files and folders, between apps too (T3072), also from a window that another one covers (T3135). It shows its Trash: put back, or delete for good (T2885).
- The display for volume and brightness comes for the keys only, not for a slider (T3149). Terminal's text is at 12 points (T507).
- Files' windows come back after Quit, in their order (T3033, T3057).
- A person's own folder is called Files everywhere, and the Trash stands beside it (T2984, T2985).
- Command-Q quits every ordinary app, and Command-F goes to the search field (T3030, T3055).
- In a warning no button is highlighted, Return does nothing, and the button that loses something is red (T2938). Cancel is never the highlighted one (T3097).
- A warning when less than 10 GB are left on the disk, which says what follows from it (T3118).
- Web pages show our mouse pointers, and a page's own pointer picture (T3006).
- An install that failed can be tried again at once (T3094), and a second press on Install does not cancel it (T3074).
- Lists, the dock and the app switcher follow a change of language at once (T3130), and a search finds accents in either form (T3123).
- Setup can be walked with the keyboard alone (T3089, T3113).
- Copies of files keep what people and apps attached to them (T3079).
- Terminal shows an environment's new name when you come back to its window (T3128).
- At rest the desktop does less (T3046). On NVIDIA one cause of constant work is repaired; how much it helps is still to be measured on the test PC (T3081).

**For those who build apps**

- Files on the system's clipboard (T3076), and live queries on a small database that two programs write (T3106).
- Whether a window closes or the whole app quits (T3032).
- Links and environments follow the service's own word of a change, with no timer (T3129).
- Two small helpers for trying again and for doing only so many things at once (T3119), and the rule for saving while a person types (T3099).

Builds 94 to 96 have not been seen on a real computer yet. Image 46 is to carry 96.

## In progress

- **An app's own settings from the app itself** (T3107): built and green. Two outside readers went through it, and eleven points are being repaired.
- **Dragging files into any app** (T3142): the first piece is built (T3147), and what the outside readers found is being repaired. Dragging files out of Files is ready at Apps (T3143). Both wait for build 97, with the base system's half.
- **Opening an app's own project files** (T3138), such as EffectCraft's: our half is built and in its last run.
- **Terminal's text that starts too big when you change tabs** (T3157): repaired, for build 97.
- **The renderer's move to January's version** (T3121): it compiles with all our changes. Before a whole run: a tooltip that a screen reader no longer finds, and the checks that need a compositor.
- **The web engine** (T3001): one changed file is now built in a later job in 9 minutes, for $1.46, and not from nothing. Two paid runs today came to $10.05; $53.46 are spent since 1 January. The browser from the second run was not started yet, and arm64 has nothing kept.
- **Order in the code** (T3120): the compositor's largest file is now six (T3137, on `main`). The tests' shared tools are in one place, on `main` too (T3132).

## Decided

- In a warning no button is highlighted, and the one that loses something is red (the owner, T2938).
- No Effect in the framework and the apps; two small helpers instead (D283, the owner).
- Commit Mono stays (D492, the owner).
- The renderer moves now, with our changes put on again first, and its lists are looked at after that (the owner, T3025).
- The web engine: a trial of about $10, then $1 to $2.50 a try, at most $100 before 1 February (the owner, T3001).
- The display's own rounded corners come as a setting that is on at first (the owner, T3139).
- The coordinator's own: the Ethernet row in the Wi-Fi menu also shows while Wi-Fi is connected, as the cable carries the traffic (T3136).

## Waiting on the owner

- **Notifications around a game** (T3170): what happens as you leave it, and whether Notification Center opens over it. Lean: a dot only, and yes.
- **The notification center's movement** (T3145), third version. Lean: as shown.
- **The Wi-Fi menu with a cable** (T3136). Lean: as shown.
- **The lock screen's light** (T3116), four motions. Lean: the fourth, Calm mix.
- **The Trash in the dock** (T2884), drawn anew in the folders' style.
- **The window buttons** (T2306), A and B.
- The size of things on the M1 Air's screen (T2901), and Storage in Settings with the notice for low space (T802).

## Problems and bottlenecks

- The Mac was down to 72 GB free. 84 folders of finished tasks are removed, and with the other areas' cleaning it has 121 GB. A task's folder now goes when its work lands.
- A whole run on both processors takes one to two hours, and four of them shared the machines this afternoon. Small pieces go together for that reason.
- Show All once left windows hidden in a check. It did not happen again in about 2,900 rounds, so the cause is not known; the check now says what it saw (T3104).
- After New Folder a test window once stood in a state between two (build 96, x86_64). Not explained; the check will keep its pictures.
- One check of the lock screen was red twice on x86_64 and is not explained yet. Another was red once and did not say what it found; it is being made clearer (T3179).

## Next

- Build 97, for tomorrow's second image: an app's own settings, project files, files dragged into apps, the keys for tabs and panes, and what you say yes to before then.
- Dictation (T3167): its indicator in Open Preview first, with the question which key starts it.
- A gallery of lock screen backgrounds to compare and pick from (T3174), and our window buttons on GNOME's apps, with real screenshots (T3178).
- A mark on a Terminal tab where something works (T3161), once you have seen its look.
- The look at builds 93 to 96 on the test PC, when its turn comes.
- The display's own rounded corners (T3139).
