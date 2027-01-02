# The desktop part's plan, in order

**Status: the working plan of the desktop's coordinator (the UI framework and the desktop environment). It is an order of work, not a set of decisions; it changes as pieces land. The board (`tasks/`) holds each item's state. The base system's plan is [os-plan.md](os-plan.md), the apps' [apps-plan.md](apps-plan.md). What was planned and landed until 2026-12-28 is in [kit-plan-2026-12.md](kit-plan-2026-12.md).**

The owner, 2026-12-18: "the priority is to get to a point where the fundamental bricks are in place so that other parts can start to be built on top of it (running the DE on top our own OS, doing some mac hardware support integration on top of our images, and so on)." And on who does what: "Apple Silicon support is worked on by a different coordinator. You're responsible of UI framework + DE. That's all for now. Actual apps will also be a different coordinator."

So one test decides what this part works on next: **does it unblock someone building on top, or does a person miss it who uses the computer for a day?** Work that only makes an existing piece better waits, unless the owner asked for it or it loses data.

This page stays short enough to read whole: a line goes out in the commit that closes its task.

## What stands today (2026-12-28)

**On `main` and in the published image:** our compositor as the session's one compositor, and one program that draws the desktop on it: the menu bar, the launcher, the Control Center and the notifications, the lock. Several desktops, moved by key or by fingers. Windows of our apps and of other makers' apps, with frames, shadows and the standard motion. The framework: a React renderer and a component library, commands and shortcuts, localization, packaging, an app's own database, system values, files and dialogs, web pages in an app.

**What a person still misses:**

- typing Chinese and Korean switched on for them in an image (T1922: Korean, the words and the page in Settings are on `main`)
- the window for a network's sign-in page (T2161), and a printer, a scanner and other devices in Settings, which are the apps' (T498)
- the disk in Files, which is the apps' (T2031)
- a settings app beyond Battery and Sound (T372's design is with the owner; the apps' coordinator builds it)

## The builds

What goes to `main` goes together in one tree that has had its whole run.

- **The sixty-fourth, on `main` (2026-12-28, 50494506d):** windows minimized into the dock (T2390); the battery's menu (T2223); the icons of apps from the store, with Open and Quit (T2301); an app that was not opened says so (T2200); one that ends before its first window too (T2422, first half); an app's icon in a table (T2337); the running copies of each app, for Task Manager (T2412); Files' sidebar sized, hidden and restored (T875); a share that is gone holds nobody up (T2381); several people at one external disk, for the reader (T2421); between two people, what a change came to (T2416); a drag that stands still is judged again (T2411).
- **The sixty-fifth, on `main` (2026-12-28, 3d698d72c):** the renderer's next version, with a zoom that follows the fingers (T1118), what a control opens for a screen reader (T2427) and a paste into the launcher's field (T2429); the icon grid's first frame (T2395); the sign-in screen's look (T2398) and what is on it between two people (T2316); a session behind another draws nothing (T2314); the level's pill behind the lock (T2219); a picture of one's own as the wallpaper (T1528); sums in the launcher (T143), its icons there as it opens (T1641); a folder in the dock (T774); an administrator's part in a lost password (T2424); the dock's space at the start (T2434); one empty state for lists, tables and grids (T2440); a desktop that hangs in front of a person starts again by itself (T2425); the arrows along the menu bar (T1790); the compositor's half of the app menus' reader (T741); a name edited in its row (T2382); a change meant to come at once that no longer moves when another shares its frame (T2394); one control for an app's icon in Software too (T2330); Task Manager's calls (T506).
- **The sixty-sixth, on `main` (2026-12-28, a936014a4):** a dock that hides (T780, T2450), folders kept in it (T780, T2417) and a large window that moves there without a graphics card (T2439); the locked screen's own bar with battery, network and Restart (T2219); the start-up picture until the sign-in screen is ready (T1631); typing Korean, and the way from one typing method to the next (T1922); the place in a song from the menu bar (T837); a new recovery key, shown once (T1984), and a password of one's own in Settings (T2446); the first dialog of an app with a screen reader, and a question that comes by itself is said (T2414, T2431); the icons of apps from the store are there again after the bar starts anew (T2301); a name changed in its place in Files' icons (T775); a paste and what is typed in a pop-up's field (T2429, T2465); windows that meet to the pixel at every scale (T361); the pointer's last shapes (T160); our apps' menus for the desktop, and the program that reads every app's (T741); a notice that is read from right to left (T1889); lines in the journal on a web engine that ends (T2438). Not seen by a person until an image has them.
- **The sixty-seventh, on `main` (d3b0f0577):** a minimized window as a small picture of itself in the dock (T2393), and the dock pressed at the very edge of the screen (T2474); a saved network joined from the locked screen (T2219); the page for choosing keyboards (T1922), their names in the person's language (T2481) and shortcuts by the key's place on keyboards without Latin letters (T1797); disks from Windows (T2468, T2031); web pages where a computer draws in software (T2438); initials in every script (T2483); bundles that hold only what an app uses (T2490); a check that judged nothing is no pass (T2488).
- **The sixty-eighth, on `main` (fbf812412):** the moves between the locked screen and the desktop (T2220), and a window's way to the dock and back (T2464); the question for an administrator's password, drawn by the desktop alone (T2380); the question when memory runs out, and apps that are paused and not lost meanwhile (T1485, T2487); the microphone's sign (T110); a store app's own rows in its icon's menu (T2301); the front app's commands in the launcher, and its shortcuts at Command-? (T741); several keyboard layouts, at the locked screen too (T2485); a window moved from the dock's menu (T2456); the blur behind the switcher, the questions and the notices (T2491); a title bar that follows the app under it (T1534); music paused behind another person's desktop (T2489), and nothing out of sight keeps the screen on (T868); the clock right after a sleep (T1866); memory given back at rest (T2484).
- **The sixty-ninth, on `main` (74d797e86):** the renderer's next version; the accent a person chooses, in our own apps (T1530, D279); the menus of the app in front in the menu bar (T2369); no app holds up the others (T109, most of it); Restart and Shut Down at the sign-in screen (T2455, our half); who holds an external disk (T111); a changed password and a full memory said at the sign-in screen (T2499, T2507); our frame for apps that name none (T1680); windows past the most blurs drawn opaque (T1608); windows kept on the screen and in their place (T122, the first part); sections for charts and pictures (T1630); the clock's width kept (T2505).
- **The seventieth, on `main` (321a7949e8):** what the owner met on the test computer comes first: a Settings row in every status menu (T2533), Quit and Force Quit in the dock (T2501, T2541) and for Task Manager (T1151), the menu under every app's name (T2537), our corners and window controls on Chrome and Firefox (T2535), the first dialog's look and moving (T2540), no mark of a crash after a normal close (T2545), web links from apps in a sandbox (T625, with the base's T2055). Then a file dragged out of a window (T1627), a faster first press (T2515), a game in front (T1961), late menus (T2516), a row's own menu in lists (T2539), KDE's apps in our colors (T2534), lines of equal length (T1602).
- **The seventy-first, on `main` (7fa4482bd6):** a selection that goes from one text into the next (T2575, T2561); a dialog's buttons that wrap (T1677); Calc and Writer under their own icons (T2549); the sidebar's ring on its first row (T2560); the saved answer about the microphone (T2569); the installer's pages (T2445).
- **The eighty-eighth, on `main` (ab0611d25c).** The builds between the seventy-first and this one are in the day's reports.
- **The eighty-ninth, on `main`:** repairs of Software, Notes and Terminal from Apps (T851, T496, T507); which folders an app asks for and was given (T2882, the library's half); the menus of our own apps that run in a sandbox (T2981); what Terminal's context menu needs of the library (T2989). What the owner answers by then joins it: T107, T1973, T2979, T2971, and the first dialog's words of T2882.
- **The ninetieth to the ninety-fourth, on `main` (8bb87493d):** the new folders of a person (T2984), our cursors over web pages (T3006), the windows' order and places (T3057, T3070), copies that keep what people and apps attached to a file (T3079), no Cancel as a main button (T3097), Shift at sign-in (T3096).
- **The ninety-fifth, on `main` (238692235):** a warning highlights no button (T2938), low disk space is said (T3118), files on the clipboard for apps (T3076), live queries that two programs share (T3106), the second surface on NVIDIA (T3081).
- **Between the two, by themselves:** Current desktop in the canvas (T3125) and the compositor's largest file in five (T3137), both on `main`; the tests' shared tools (T3132) followed the ninety-sixth.
- **The ninety-sixth, on `main` (042263a54c):** the clipboard through the window in front (T3135), copying files between apps (T3072), Files' Trash (T2885), Files follows a change of language (T3130), the volume and brightness display on the screen only for the keys (T3149), Terminal's text at 12 points (T507). In image 46.
- **The ninety-seventh, on `main` (6dded88ba7), for image 47:** an app's own settings (T3107); file types that an installed app brings (T3138), with the base system's half; files dragged into sandboxed apps, held back until they are dropped (T3142, its first piece T3147), only in one image with the base system's half for X11 apps (T3164); too many files in one drag refused (T3172); Terminal's first frame after a tab is changed (T3157); and from Apps files dragged out of Files (T3143), shortcuts in every app (T3165), Terminal's panes and keys (T3156, T3158, T3162, T3163) and the first size of Preview's window (T3150).
- **The ninety-eighth, on `main` (3674a48aae), for image 48:** several items chosen by dragging, in icons and in lists (T3181), and in Files, its Trash and the Open dialogs (T3182); an app's keys over a web page (T2859); the dock's size as a number, and a dock with many items (T3183); the system menu's key on a busy computer (T3191); and from Apps T3185, T3187, T3188, T3189 and Terminal's part of T3165.
- **After it:** what the owner says yes to of the notifications' movement (T3145) and the row in the Wi-Fi menu (T3136); the first menu after a start (T3192); what gives way in a dock at its smallest icons (T3190); what a terminal says about the work in it, for a mark on a busy tab (T3161); an app's keys out of a terminal (T3168; a web page's half is in the ninety-eighth), and none of a window's while a menu is open (T3176); a page's own pointer picture in Cosmos (T3177); our window buttons on GNOME's apps (T3178); a gallery of lock screen backgrounds for the owner to pick from (T3174); the display's own rounded corners, above everything, as a setting (T3139); the renderer's move to January's version (T3121) in a build of its own.
- **Dictation (T3167, the owner, 2027-01-01):** first the indicator's design in Open Preview, which needs no model; then the key, the recording and the text put into the focused field, against a stand-in of the service; live once the base system has a model to give (T3166). Apps draws its page in Settings.
- **The ninetieth:** the new folders, Home with Files, Apps, config and Trash (D577, T2984), in one image with the base's half (T2983) and the apps' (T2985). Nothing else that can wait goes in with it.
- **Beside the builds:** our own web engine from source (T2736), one paid run at a time.
- **Later:** menus that a package declares (T2542); a dialog with no default button (T2538); the overview of every window (T801).
- **Shipped before the design is settled (the owner, 2026-12-28: "I can provide feedback on the tasks later, shouldn't prevent from shipping something."):** a working version goes to `main` with the choice that the task leans to; the design task stays open for the owner.
- **How trees are put together from now on (the lead coordinator, 2026-12-27):** three to five pieces, started when three are ready or the oldest has waited an hour; a red piece leaves at once. What unblocks the owner's or another part's work goes before polish, and no new design round starts while the owner's inbox is as full as it is.

## Next, in order

**What everything is judged by now (the lead coordinator, for the owner, 2026-12-29): daily work on an M1 MacBook Air that runs Rouge.** Polish waits. In this order:

1. **The web view, for the browser:** copy and paste in a page (T2342), pages that open and close (T2685), profiles (T2686), a sideways stroke that a page has no use for (T2692), landed together. Then downloads, and tabs and popups.
2. **A terminal in an app:** the control (T2721; the owner chooses its engine, Q150), and a service call that becomes a stream (T2723). The Terminal app (T507) waits for both.
3. **What Files and Software need:** ejecting a drive (T2031), and the dialogs of T935.
4. **Stability and speed on the M1** (T1566, T2683).

What was in order before this comes after it:

1. **What the test computer shows** (now T2472, T2474 and T2475): a fault that a person meets there goes before new work.
2. **The lock, whole:** its menus (T2219), its moves (T2220) and Restart and Shut Down at the sign-in screen (T2455) are there; the base's half of the last one comes with an image.
3. **The bar's own menus:** the looks that wait for the owner (T1897, T2222, T2223, T2224), the window for a network's sign-in page (T2161), the menus of apps (T741, T2300).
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

- The way back to the desktop that no app can take: Command-Escape, or a swipe up (T107, D575, the owner, 2026-12-31), in the 87th build. Windows docked to the left or right half of the screen (T2905) wait for the owner's look.
- Our own close, minimize and maximize buttons in an app that draws its own top bar: a small protocol by which the app leaves the room and the compositor draws and handles them (T2894, the owner, 2026-12-30: "let's have a task for the custom protocol too"). After what the owner met on the laptop (T2869, T2881, T2884, T2892). Its first user is our web engine. Chrome and Firefox as they come do not speak it: they have T2535's way.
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
