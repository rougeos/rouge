# The desktop part's plan, in order

**Status: the working plan of the desktop's coordinator (the UI framework and the desktop environment). It is an order of work, not a set of decisions; it changes as pieces land. The board (`tasks/`) holds each item's state. The base system's plan is [os-plan.md](os-plan.md), the apps' [apps-plan.md](apps-plan.md). What was planned and landed until 2026-12-28 is in [kit-plan-2026-12.md](kit-plan-2026-12.md).**

The owner, 2026-12-18: "the priority is to get to a point where the fundamental bricks are in place so that other parts can start to be built on top of it (running the DE on top our own OS, doing some mac hardware support integration on top of our images, and so on)." And on who does what: "Apple Silicon support is worked on by a different coordinator. You're responsible of UI framework + DE. That's all for now. Actual apps will also be a different coordinator."

So one test decides what this part works on next: **does it unblock someone building on top, or does a person miss it who uses the computer for a day?** Work that only makes an existing piece better waits, unless the owner asked for it or it loses data.

This page stays short enough to read whole: a line goes out in the commit that closes its task.

## What stands today (2026-12-28)

**On `main` and in the published image:** our compositor as the session's one compositor, and one program that draws the desktop on it: the menu bar, the launcher, the Control Center and the notifications, the lock. Several desktops, moved by key or by fingers. Windows of our apps and of other makers' apps, with frames, shadows and the standard motion. The framework: a React renderer and a component library, commands and shortcuts, localization, packaging, an app's own database, system values, files and dialogs, web pages in an app.

**What a person still misses:**

- restarting, shutting down and signing out from the desktop (T2200, with the owner)
- a key that switches apps and windows (T2208, with the owner)
- the approved look of the locked screen (T2218); today it is a plain cover with a field
- a dock (T780, with the owner) and minimizing a window (T1941, with the owner)
- choosing a Wi-Fi network in the menu bar with a password (T1897, with the owner), the menus for sound, battery and Bluetooth (T2222, T2223, T2224)
- typing Chinese and Korean (T1922: decided, not begun)
- a settings app (T372's design is with the owner; the apps' coordinator builds it)

## The builds

What goes to `main` goes together in one tree that has had its whole run.

- **The forty-seventh, on `main` (2026-12-28, 1df86d3c0):** the screen is locked before the computer sleeps (T2204), and dims, locks and goes dark by itself after ten minutes (T2205); the desktop's texts in the first release's eight languages (T2209); an app that is told to end finishes what it writes (T2231); the sound's volume in the desktop's database (T1864); the lock screen's look as a package of its own (T2218, first part; T1945); a dialog with one button and a menu that a key opens (for T2200 and T1790); one piece of the apps' own (T2249).
- **The forty-eighth, on `main` (2026-12-28, 3631de379):** a hung menu bar is started again (T2211); the click that brings a window forward does not delete anything or move the caret (T2210); Korean lines break between words (T2236); three ends of Files' transfers (T2258, T2259, T2262); the Tasks app's clock by the person's region; the native module compiles with exactly the parts that the image names; how this part's pages and checks are laid out (T2268).
- **The forty-ninth, on `main` (2026-12-28, daccc5323):** external disks for apps: what is there, open, eject (T2035); a monitor that leaves while the screen is dark keeps its windows (T2261); an app that is kept running and crashes again and again, shown against a real service manager (T714); a short run for a change to our apps alone, which the apps' coordinator lands (T2287); priority in the Tasks app (T2285). It is the desktop of the base's seventeenth image.
- **The fiftieth, on `main` (2026-12-28, fe2995bd9):** what an app asks of a popover in a surface of its own reaches it (T2217); the calls for Bluetooth, with a stand-in (T2224); the compositor's line to the program that draws the locked screen (T2218); the image's module is compiled with the image's own set of parts in the checks (T2213); a check's stand-in app no longer answers for a window it has closed. Its repair is 409b169fc.
- **The next one:** the program that draws the locked screen (T2218), read and accepted; the web engine's program on macOS (T2054); web pages drawn at the screen's own scale on Linux (T1688), then the first press on a page in a window behind another (T2239); what the desktop's own program does at rest (T2289): the cause is read on a real computer, the repair begins with the column.
- **Beside them:** a copy that was once not there in an app's second window (T2293): Copy in a menu and the pointer off it at once lost it every time; the repair is in the renderer and being checked.
- **How trees are put together from now on (the lead coordinator, 2026-12-27):** three to five pieces, started when three are ready or the oldest has waited an hour; a red piece leaves at once. What unblocks the owner's or another part's work goes before polish, and no new design round starts while the owner's inbox is as full as it is.

## Next, in order

1. **What a person misses first, once the owner has answered:** the system menu with the closing of windows before a session ends (T2200, T933, T1790), then the switcher (T2208), then the dock with minimizing (T780, T1941).
2. **The lock, whole:** the program that draws it (T2218), what works while it is locked (T2219), its moves (T2220).
3. **The bar's own menus:** the network's (T1897) sets the look; then sound (T2222), battery (T2223) and Bluetooth (T2224; the base's service is there, T2246), and the window for a network's sign-in page (T2161).
4. **External disks** (T2035): the calls and the state for Files are on `main`; Files' half is T2031; then the message that names who holds a disk (T111).
5. **The web engine on macOS** (T2054), then what the browser needs of the component (T2184, T2186, T2228, T2239) and a page's scale on Linux (T1688).
6. **Typing Chinese and Korean** (T1922; decided, D263): first a trial of what the owner's condition asks, that all fcitx5 shows is drawn by us, with the compositor's part of the protocols; then Korean, Simplified Chinese, the menu bar's item and Settings, Traditional Chinese. Text input for other makers' apps comes with it (T332).
7. **Several people signed in at once** (T1939, D252), after the lock's own drawing. The page's first two pieces are this area's.
8. **Showing the screen to an app** (T2057 is the base's; ours are the sign, T110, and the picture of one window), and **an agent's own desktop** (T1927, T1952), both after the owner's answers.
9. **Games:** holding the pointer (T1672, with the owner), then what the desktop does while a game is in front (T1961).

**Small, whenever an agent is free, and none needs an answer:** whole pixels at a fractional scale (T361); a picture that a person looks at goes before the thumbnails (T681); a place in a song from the panel's line (T837); the app's name in the person's language (T2214, after its one question); a password field's dead key on macOS (T1979); a shadow that shows through its own box (T1875); a notice's title that runs right to left (T1889); screenshots in a chosen language (T1655); a link to one page of Settings (T646); arithmetic and units in the launcher (T143); the still ring with Reduce Motion (T1936); one name for one thing in what an app writes, after the renderer's move in January (T2291); plain tests that wait for a file's change (T2052).

## With the owner

Each is in the owner's inbox with one question, and nothing that hangs on the answer is built before it. The day's report ([reports/](../reports/)) lists them with what each holds up. A design round comes back only with finished, looked-at work.

## Waiting for others

- **The base's next images:** the one of 2026-12-28 brings the desktop's forty-fifth build, menus that open out of the menu bar, and apps that end while their screen is still there; the one after it the forty-seventh build and what the closing of windows before a session ends needs (T2221).
- **The web engine as a package of its own (T1662):** the base builds it; the framework's packaging gets one addition for it.
- **The laptop:** the scroll curve (T369, T755), rounded corners (T431, T377), a dragged window's resistance (T451), the menu bar beside the camera housing (T430).
- **January:** the renderer's move to a newer upstream, between 4 and 18 January (T385, D215), and what waits for it: T297, T338, T1605. An app's declaration for agents (T1952) after it.

## Later, not placed

- The overview of every open window, grouped by app, where things keep their place (T801). The agent mode built into the desktop (T116) and the key into it (T742).
- Windows across several monitors: no flash when one is plugged in (T121), layouts kept for each (T122), more than two screens (T985's later steps).
- Seamless updates of apps behind a picture (T112). An indicator for what runs unseen (T108). The camera's and the microphone's signs (T110).
- More contrast and larger text (T1772). A wallpaper of the person's own (T1528) and an accent of their own (T1530).
- Correction from the sentence by a model on the machine (T648). A clipboard history (T743). Work that goes on between devices (T628). Tablets and pens (T1681).
- Controls: forms (T279), dates and colors (T280), navigation (T281), data display (T282), a list's movements (T45), a range of rows (T944).
- "Look" packages, one choice that sets the accent, the wallpaper and other toolkits' colors together: the owner, 2026-12-23: "We might have some "look" packages like this, but not a requirement for launch." No task until it is taken up. Shell plugins: "not for now".
- The Rust interface, and moving the image's pieces to it (D203): the owner: "let's keep things TSX for now, with Node in the image."

## Standing

- The weekly reviews of performance (T1394) and of the repository's organization (T2268 is this week's).
- The board watch, the answers to the base system, the apps and the Mac work, and the page that tells apps what changed (`kit/docs/changes.md`).
- The renderer's upstream is read for security repairs between two moves (D215).

## The bricks

The first order of this plan, of 2026-12-18, had five bricks, and decisions refer to them by number. All five stand: (1) our apps on our own image; (2) the framework as elements of the image; (3) our own compositor; (4) what an app is written with beyond components; (5) the desktop's pieces. Their table is in [the page of December](kit-plan-2026-12.md#the-bricks-in-order).
