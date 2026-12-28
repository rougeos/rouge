# The desktop part's plan, in order

**Status: the working plan of the desktop's coordinator (the UI framework and the desktop environment). It is an order of work, not a set of decisions; it changes as pieces land. The board (`tasks/`) holds each item's state. The base system's plan is [os-plan.md](os-plan.md), the apps' [apps-plan.md](apps-plan.md). What was planned and landed until 2026-12-28 is in [kit-plan-2026-12.md](kit-plan-2026-12.md).**

The owner, 2026-12-18: "the priority is to get to a point where the fundamental bricks are in place so that other parts can start to be built on top of it (running the DE on top our own OS, doing some mac hardware support integration on top of our images, and so on)." And on who does what: "Apple Silicon support is worked on by a different coordinator. You're responsible of UI framework + DE. That's all for now. Actual apps will also be a different coordinator."

So one test decides what this part works on next: **does it unblock someone building on top, or does a person miss it who uses the computer for a day?** Work that only makes an existing piece better waits, unless the owner asked for it or it loses data.

This page stays short enough to read whole: a line goes out in the commit that closes its task.

## What stands today (2026-12-28)

**On `main` and in the published image:** our compositor as the session's one compositor, and one program that draws the desktop on it: the menu bar, the launcher, the Control Center and the notifications, the lock. Several desktops, moved by key or by fingers. Windows of our apps and of other makers' apps, with frames, shadows and the standard motion. The framework: a React renderer and a component library, commands and shortcuts, localization, packaging, an app's own database, system values, files and dialogs, web pages in an app.

**What a person still misses:**

- signing in from our own sign-in screen (T2326: choosing a person and signing in are on `main`, not yet tried on an image with the real account service)
- restarting, shutting down and signing out from the desktop (T2200: built, `kit/t2200-close` then `kit/t2200-ask`; to be read and joined)
- the approved look of the locked screen (T2218): on `main`, not yet in an image, where a plain cover with a field stands
- a dock (T780: its look is approved, the prototype is ready to land, the real one is planned in nine pieces in its log) and minimizing a window (T1941, with the owner); the folder icons are with the owner (T1907)
- the letters of a Wi-Fi password while it is typed (T1897: the field is on `main`, its Show Password switch is being repaired after its readings); then the menus of sound (T2222) and battery (T2223)
- typing Chinese and Korean (T1922: text input in the compositor is built and checked, `kit/t1922-piece1d`; fcitx5 on its own line is the next piece)
- a settings app (T372's design is with the owner; the apps' coordinator builds it)

## The builds

What goes to `main` goes together in one tree that has had its whole run.

- **The fifty-ninth, on `main` (2026-12-28, dee5decaf):** restarting, shutting down and signing out (T2200), composed text in a page's fields (T2303), the bar of a window that keeps the desktop's (T828), scroll bars beside round corners (T2336), the offer of the apps that did not come back (T1806), section rows (T372), a tile's arrow (T2373).
- **The sixtieth, on `main` (2026-12-28, 720176b4a):** the desktop's rounded corners on by default (T431, D271), the ground for typing Chinese and Korean, off (T1922's first piece), a catalogue's text and pictures (T2377), a toolbar's spaces (T454).
- **The sixty-first, on `main` (2026-12-28, 26caf9275):** the dock (T780) with one control for app icons (T2330), the launcher's list of commands and shortcuts (T741), Files' icons, list and columns (T775, T777), the folders and the kinds of file (T1907, T1128), sign-in's way between two people (T2315).
- **The sixty-second, on `main` (2026-12-28, 00733f960):** Settings as an app (T498), the sidebar's rows (T1593), a window's header (T545), an empty pane (T951), an app's menus read by number (T741). The image for the test computer of 2026-12-28 is made from it.
- **The sixty-third, on `main` (2026-12-28, 0076a2596):** the question for a network's password stays open and takes the typing (T2389); panes that a person sizes (T822), Software as an app that lists, watches and shows (T508), an app that asks for the apps service (T2400), apps that come with the image as Flatpaks (T2404), the list of an app's windows in the dock and its menus (T2390, T780), one shape for every app icon (T2392), the network's password shown and hidden (T1897), a jump that slides (T2394), an app's menu commands by key (T741), drawn icons in rows (T2386), the sound's menu (T2222), the lists' finished designs (T2060, T1953, T1974, T772).
- **The sixty-fourth, on `main` (2026-12-28, 50494506d):** windows minimized into the dock (T2390); the battery's menu (T2223); the icons of apps from the store, with Open and Quit (T2301); an app that was not opened says so (T2200); one that ends before its first window too (T2422, first half); an app's icon in a table (T2337); the running copies of each app, for Task Manager (T2412); Files' sidebar sized, hidden and restored (T875); a share that is gone holds nobody up (T2381); several people at one external disk, for the reader (T2421); between two people, what a change came to (T2416); a drag that stands still is judged again (T2411).
- **Beside it:** typing Korean in our compositor, the second piece (T1922), lands when the base's part is there.
- **The sixty-fifth, on `main` (2026-12-28, 3d698d72c):** the renderer's next version, with a zoom that follows the fingers (T1118), what a control opens for a screen reader (T2427) and a paste into the launcher's field (T2429); the icon grid's first frame (T2395); the sign-in screen's look (T2398) and what is on it between two people (T2316); a session behind another draws nothing (T2314); the level's pill behind the lock (T2219); a picture of one's own as the wallpaper (T1528); sums in the launcher (T143), its icons there as it opens (T1641); a folder in the dock (T774); an administrator's part in a lost password (T2424); the dock's space at the start (T2434); one empty state for lists, tables and grids (T2440); a desktop that hangs in front of a person starts again by itself (T2425); the arrows along the menu bar (T1790); the compositor's half of the app menus' reader (T741); a name edited in its row (T2382); a change meant to come at once that no longer moves when another shares its frame (T2394); one control for an app's icon in Software too (T2330); Task Manager's calls (T506).
- **The sixty-sixth, being put together:** a dock that hides (T780), folders kept in it (T780, T2417) and a large window that moves there on a computer without a graphics card (T2439); the place in a song from the menu bar (T837); a new recovery key, shown once (T1984); the first dialog of an app with a screen reader (T2414); the reader of the apps' menus, and our own apps' menus for it (T741); the icons of apps from the store are there again after the bar starts anew (T2301); typing Korean, and the way from one typing method to the next (T1922); a notice that is read from right to left (T1889); lines in the journal on a web engine that ends (T2438). What an app on offer will ask before it is installed goes with the base (T2441).
- **The sixty-seventh:** the moves between the locked screen and the desktop (T2220); the start-up picture until the desktop is there (T1631); battery, network and Restart on the locked screen (T2219); windows that meet to the pixel at every scale (T361); Command with a keyboard that types no Latin letter (T1797); the keyboard to a waiting question (T2431); the list of words for Chinese (T1922); the front app's commands in the launcher (T741, T2454).
- **After it:** a minimized window as a small picture of itself (T2393) and its way into the dock (T1941); a web engine that keeps running on a machine without a graphics card (T2438); the installer's screens (T2445).
- **Begun on 2026-12-28 for the builds after it:** the sound's menu (T2222), the battery's (T2223), what works while the screen is locked (T2219), the status icons of apps from the store (T2301).
- **Shipped before the design is settled (the owner, 2026-12-28: "I can provide feedback on the tasks later, shouldn't prevent from shipping something."):** a working version goes to `main` with the choice that the task leans to; the design task stays open for the owner.
- **How trees are put together from now on (the lead coordinator, 2026-12-27):** three to five pieces, started when three are ready or the oldest has waited an hour; a red piece leaves at once. What unblocks the owner's or another part's work goes before polish, and no new design round starts while the owner's inbox is as full as it is.

## Next, in order

1. **What a person misses first:** the sign-in tried on an image (T2326); the first dialog of an app (T1734); restarting, shutting down and signing out, with the closing of windows before a session ends (T2200, T933); the dock with minimizing, in the nine pieces of T780's log (T780, T1941); the desktop's rounded corners on by default (T431, begun).
2. **The lock, whole:** the program that draws it is on `main` (T2218); then what works while it is locked (T2219), its moves (T2220).
3. **The bar's own menus:** the network's (T1897) sets the look; then sound (T2222), battery (T2223) and Bluetooth (T2224; the base's service is there, T2246), and the window for a network's sign-in page (T2161). Beside them the status icons of apps from the store (T2301), then their menus (T2300, after the owner's answer in T741).
4. **External disks** (T2035): a drive that closes by itself when nobody uses it (T2325: two pieces on `main`, the third and the fourth in the fifty-eighth build), then the message that names who holds a disk (T111).
5. **The web engine on macOS** (T2054), then what the browser needs of the component (T2184, T2186, T2228, T2239) and a page's scale on Linux (T1688, done).
6. **Typing Chinese and Korean** (T1922; D263): the owner's condition holds in a trial. Next: text input in the compositor with a small engine of ours, fcitx5 on a line of its own, Korean with Control-Space and the menu bar's item, then the list of words and Chinese, then Settings. The base's packages can begin now. Text input for other makers' apps comes with it (T332), and text from a typing method in a page's field (T2303).
7. **Several people signed in at once** (T1939, D252, D265). This area's pieces, in order: the compositor's half of the change (T2315, with the rest of T2326; its repairs are in, one whole run is left), before the base's (T1940); a desktop behind costs nothing (T2314); the locked screen shows the others (T2316); memory, an administrator's sign-out and the real screens (T2317, with the base's T2307).
8. **Showing the screen to an app** (T2057 is the base's; ours are the sign, T110, and the picture of one window), and **an agent's own desktop** (T1927, T1952), both after the owner's answers.
9. **Games:** holding the pointer (T1672, with the owner), then what the desktop does while a game is in front (T1961).

**Small, whenever an agent is free, and none needs an answer:** whole pixels at a fractional scale (T361); a picture that a person looks at goes before the thumbnails (T681); a place in a song from the panel's line (T837); the app's name in the person's language (T2214, after its one question); one control that draws an app's icon everywhere (T2330, asked for by the owner; begun); the folders in the owner's look, for the dock and Files (T1907, chosen on 2026-12-28), drawn in rows and tiles too (T2386), and the kinds of file in the same style (T1128); a split view whose app says which panel grows (T822, its design settled on 2026-12-28); a password field's dead key on macOS (T1979); a shadow that shows through its own box (T1875); a notice's title that runs right to left (T1889); screenshots in a chosen language (T1655); a link to one page of Settings (T646); arithmetic and units in the launcher (T143); the still ring with Reduce Motion (T1936); one name for one thing in what an app writes, after the renderer's move in January (T2291); plain tests that wait for a file's change (T2052).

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
