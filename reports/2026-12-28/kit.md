---
date: 2026-12-28
area: kit
coordinator: kit-coordinator
---

# Kit, 2026-12-28

## In short

The desktop has its dock (T780). It went to `main` in the night, with the launcher's commands, rounded corners and Files' three views, and tonight's image for the test computer is made from it.

Settings is an app of its own (T498), with Battery and Sound as its first pages, and Software lists what can be installed (T508). The menu bar has a sound menu (T2222), and the question for a network's password stays open while it is typed (T2389).

A window can be minimized into the dock, the battery has a menu, and apps from the store have their icons in the menu bar (the sixty-fourth build).

The sixty-sixth build went to `main` at 22:48 UTC, and the sixty-seventh at 00:03 UTC. The base system's twenty-second image has the desktop up to the sixty-fifth, and the twenty-third brings what came after it.

The owner said that a working version may ship before its design is settled. So several pieces are on `main` with the choice their task leans to, and the design tasks stay open.

What most needs the owner now: the shape of other makers' app icons (T2392), and a look at the dock on the test computer.

## Landed on main

**What a person sees**

- The dock: the apps a person keeps, those that run with a dot, the launcher's button, and a menu for each app (T780, bf0ef2b07). On a screen lower than 680 points the launcher's first picture comes a moment late.
- One way to draw an app's icon everywhere, with a sign for an app that has none and a veil for one that does not answer (T2330, bf0ef2b07).
- The desktop's corners are rounded by default (T431, D271, 1b5a23aa6).
- The launcher lists an app's commands, and has a list of every shortcut (T741, 31839d883). No app is asked for its commands yet.
- Files has icons, a list and columns (T775, T777, d5ac63ca1), with folders and kinds of file drawn in the look of our app icons (T1907, T1128, 9b130f5b7).
- Two people at one computer: the locked screen and the sign-in screen change over without either desktop being seen (T2315, 093ecc9b6), and a person is chosen at the sign-in screen (T2326, 0f86b8421). The account service does not use it yet.
- The system menu restarts, shuts down and signs out, after asking the apps with unsaved work (T2200).
- A network that needs a password asks for it where it was chosen (T1897, 5ce528192), and one that could not be joined is said in a notification.
- Bluetooth has its item in the menu bar and in the Control Center (T2224, 8b5283351).
- Command-Tab shows the open apps in a row while the key is held (T2208, 1ffd554bc).
- Command works in the apps of other makers (T1796, 90dd0e9ae).
- Settings, with Battery and Sound (T498, c612fb1f5).
- Software, the app that lists and installs apps, as far as the list and what it watches (T508, 6d156e79f). Installing in it is the apps coordinator's next piece.
- Sound in the menu bar and behind the Control Center's tile: how loud, and which speaker or headphones (T2222, eb54666aa).
- The dock knows the windows: an app's menu lists them, and an app that ended by a fault says so (T2390, 9e80af576; T780, f6c2172cf).
- Every app's icon has one shape and one shadow (T2392, ff14f6136). Whether some may stand free is still the owner's to say.
- The question for a network's password stays open and takes what is typed (T2389, 0076a2596), and its letters can be shown (T1897, d0aa86edd). The question says who can help where only an administrator may join (T2344).
- Rows of the sidebar and of lists can be dragged into another order, and an item that is away is shown paler (T2060, T1953, T1974, T772, 6c364fda8).
- After a crash the desktop offers to open the apps again that did not come back (T1806).
- A window is minimized into the dock by its button or by Command-M, and comes back by a press there, with its place and size as before (T2390, 642944739).
- The battery has a menu in the menu bar: the charge, where the power comes from, and the time left (T2223, 642944739).
- Apps from the store have their icons in the menu bar, with Open and Quit (T2301, 642944739). The app's own menu there comes later.
- An app that was not opened says so and why, in its dock item's menu and by a mark (T2200, T2422, 642944739).
- Tables draw an app's icon as every other place does (T2337, 642944739).
- A window that is dragged no longer stands still for a moment on arm64 (T2411, 642944739).
- The setup of a new computer shows its program again (T2432, 53ad054d4). It had been missing since the sixty-first build; see Problems.
- The sixty-fifth build, on `main` at 19:56 UTC (3d698d72c), two and a half hours before its hour. Everything in it was green on arm64 and x86_64 in the compositor's checks, and on arm64 and macOS in the framework's.
  - The sign-in screen has its approved look (T2398), and shows what is needed between two people (T2316). The last one is switched off until the base's part is in.
  - The launcher works out sums (T143), takes a paste (T2429), and has its icons as it opens (T1641).
  - A folder can be kept in the dock, Downloads for one (T774), and the dock's space is there from the start (T2434).
  - A picture of one's own can be the wallpaper (T1528). The choice in Settings is still to come.
  - A picture zooms under the fingers (T1118).
  - A name is changed in its own row (T2382), and the arrows go along the menu bar (T1790).
  - The volume's and the light's pill is seen on the locked screen too (T2219).
  - A desktop that hangs is started again by itself after 30 seconds (T2425).
  - A desktop behind another person's draws nothing, and so costs nothing (T2314).
  - A screen reader hears that a control opens something and whether it is open (T2427), and what the launcher holds (T2430).

- The sixty-sixth build, on `main` at 22:48 UTC (a936014a4). The compositor's checks were green on arm64 and x86_64. The framework's were green but for three lines about a screen reader, whose fault was in the checks and is repaired (see Problems).
  - The dock can hide by itself, and comes back at the screen's bottom edge (T780).
  - The locked screen's bar has the battery, the network, and Sleep, Restart and Shut Down (T2219).
  - A press or a drag on the line of a song goes to that place in it (T837).
  - A new recovery key is drawn once by the system, and no app ever has it (T1984).
  - Korean can be typed, and the way for Chinese is there (T1922). The page for choosing a keyboard comes with the next build.
  - A password can be pasted in the network's question (T2429), and what is typed in a pop-up's field is drawn at once (T2465).
  - The first question of a new app is said to a person with a screen reader (T2414, T2422, T2431).
  - The start-up picture stays until something finished is there to see (T1631).
  - A large window moves smoothly on a computer without a graphics card, a little soft while it moves (T2439).
  - Two windows side by side meet without a gap at 1.25, 1.5 and 1.75 (T361).
  - The icons of apps from the store are there again after the bar starts anew (T2301).
  - All shapes of the pointer are drawn (T160), and Files changes a name in place in Large Icons and Columns (T775).

- The sixty-seventh build, on `main` at 00:03 UTC (d3b0f0577). The compositor's checks were green on arm64 and x86_64, and the framework's on both and on macOS, but for the two lines under Problems.
  - A minimized window is a small picture of itself in the dock (T2393). With 64 of them there and nothing changing the desktop does nothing, read without a graphics card.
  - The strip under an app in the dock is that app's (T2469), the dock is right at once after another scale (T2470), and it is reached at the very edge of the screen (T2474).
  - A network that the computer has saved can be joined from the locked screen (T2219).
  - Shortcuts go by the key's place on Russian, Greek, Hebrew and Arabic keyboards (T1797), and keyboards are named in the person's own language (T2481).
  - The list of words for typing Chinese, and what Settings needs to switch a way of typing on (T1922).
  - A long name in the launcher has two lines (T2475).
  - A name that Windows cannot use is refused on a disk from Windows, and a full disk is said, in the save dialog too (T2468, T2031).
  - The sign-in screen shows the next person when an account is removed (T2472).
  - A person's initials are right for names with brackets, quotes and other alphabets (T2483).
  - A screen reader meets one dialog where it met two (T2476).

**For the apps**

- One set of spaces for fields, menus, dialogs and toolbars (T454, T1612).
- A field says why a value is wrong, in one way (T1900). Table rows open to show more (T1661).
- A grid of icons (T777), and a cross-fade for text that is centered (T545).
- A window's height can follow its content, and an open window can be given another size (T2309).
- Panes that a person sizes (T822), a pane with nothing in it (T951), a window's header with back and forward (T545), and rows with a title and a preview (T1593).
- A new person can be added, and a recovery key made, only when somebody has kept the key (T2407).
- An external disk closes by itself when nobody uses it, and stays open for an open document (T2325).
- An app can read who else at this computer has a disk open (T2421), and Task Manager can read every running copy of an app (T2412).
- When the sidebar closes, the keyboard goes back to the folder it came from (T2426).
- An app can say why it wants the microphone or the camera (T2304), and read a catalogue's text and pictures through the apps service (T2377).

- An app's bundle holds only the parts of the library that it uses (T2490). An app with one button went from 361 to 221 KB, and its first frame comes after 106 ms in place of 123, read on a hosted machine.
- Two styles that take a part of one value from each other are refused by name, where one of them was lost without a word (T1908, T2348).

**Under the hood**

- The ground for typing Chinese and Korean, switched off (T1922, 9a9b954c1).
- On macOS too, a web page runs in a program of its own (T2054, f113ad879).
- The checks on macOS 27 run after `main`'s other checks and no longer hold them up (T2365).

## In progress

The sixty-eighth is open and closes in the morning. In it so far, read and joined:

- The locked screen and the desktop come and go with the approved move (T2220).
- Several keyboard layouts, with Control-Space between them (T2485), and shortcuts in other makers' apps on keyboards without Latin letters (T2376).
- The launcher shows the shortcuts of the app in front at Command-? (T741).
- Music pauses as another person's desktop comes to the front (T2489), and the clock is right soon after sleep (T1866).
- Apps stand still while the computer has no memory left, for the question that comes with it (T1485).
- A Paste button in a window behind pastes what was just copied, in LibreOffice too (T1683).
- The app switcher and the question for the microphone have their blur (T2491).
- An app asks once more whether a disk is safe to unplug, before it says so (T2497).

For it or the one after:

- the administrator's question in the system's own hands (T2380), and the question when memory runs out (T2487);
- a store app's own menu at its icon (T2301), and a sign while the microphone is in use (T110);
- less memory for the desktop's own programs (T2484);
- a window's way into the dock on a curve (T2464), and the accent color in our own apps (T1530).

A study of an overview of all windows is written, with pictures to choose from (T801).

## Decided

- D271 and the decisions D268 to D278 were written down today (T2383).

## Waiting on the owner

- T2392: whether every app icon is cut to our shape, or some stand free.
- Designs that are on `main` with the leaning choice: T1128, T545, T951, T1593.
- Small choices of ours to look at, each easy to change: two people with the same full name are shown with their sign-in name behind it, "Alex Smith (alex2)"; and the launcher stays open after a sum was copied, with "Copied" for a moment.
- Also ours, each to be seen on the test computer or by Open Preview:
  - the Keyboards page of Settings (T1922), and the locked screen's network menu, with the names of saved networks after a press on the sign (T2219);
  - at a store app's icon in the menu bar, our own rows (its name, Open, Quit) stand first and the app's own under them, so that late rows never move Quit from under the pointer (T2301);
  - whether a question that came by itself should show the key that goes to it, Control-Command-N, in small text (T2431). A screen reader says it from the sixty-eighth on;
  - the badge under the small picture of a very wide window in the dock (T2393);
  - Electron and older Qt apps tell that they have a menu, and not which of their windows it belongs to. With two windows open the bar would show the app's name alone (T741).
- Older ones, each in the inbox: T102, T372, T614, T1639, T1870, T1941, T1960, T2072, T2306, T2360, T772.

## Problems and bottlenecks

- From the sixty-first build to the sixty-third the setup of a new computer showed an empty screen (T2432). A rule for the sign-in screen, that nothing runs there but the program which signs people in, held for the setup too. The base system's tests of an image found it, not ours: we had no check that starts a setup. There is one now, seen red with the fault put back.
- Runs of `main` follow one another and are never cancelled, so a build's checks on both processors begin only when the ones before have ended. Two builds in an hour share one run.
- The owner's Mac was busy for most of the evening, so tests that can run elsewhere ran on hosted machines.
- One check of the launcher at another scale was red on every build of the evening. It was the check's fault, not the launcher's, and is repaired (T2396, 642944739).
- The web view's engine ended by itself soon after its start in 2 of 6 tries on an image (T2438). No app that we ship has a web view yet, and none will before this is found.
- A program that is ended while it saves to a server that is gone stays until the server is back, and holds up signing out and sleep (T2381). The base system decided what the person is asked then.
- For half an hour in the evening the compositor's checks on GitHub ended green whatever failed: a repair of ours read the exit code of the wrong command (T2411). An agent found it by reading the lines. Every run of that time that a landing rests on was read again by its lines, and none had failed.
- A change to a control broke eight of Files' tests, and the control's own proof had not run them (T2382). The joint tree showed it before the landing.
- A joint build waits longest for repairs to checks, not to the product: of the red lines of the sixtieth and the sixty-first, one was the product's.
- Three lines about a screen reader were red in the sixty-sixth on both processors. A helper of the checks started a second bus for the reader and took the first one with it. It is repaired, and seen green twice on both (T2422).
- A run of the compositor's check with a misspelled name of a step did nothing and passed. Such a name is refused in the sixty-seventh, and a run in which nothing was judged is no pass (T2488).
- Every app's bundle held parts of the library that it does not use. Repaired in the sixty-seventh (T2490).
- The sixty-seventh's framework run had two red lines, both explained before it went to `main`. One was a list of the checks that did not name a new field, and is repaired. The other compares two pop-ups on arm64: one with a text field opens in 10 ms since this build, 6 before. Nobody sees that, and its cause is being looked for (T2496).
- When the last notice on the screen leaves, most of its card is gone at once and only its top fades (T2495). A repair is being checked.
- Behind a notice, the question's card and the app switcher nothing was blurred, though their look has it (T2491). The last two are repaired in the sixty-eighth; the notice is being checked, as its blur costs time on a computer without a graphics card.
