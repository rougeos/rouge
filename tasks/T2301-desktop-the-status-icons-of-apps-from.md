---
id: T2301
title: Desktop: the status icons of apps from the store in our menu bar
status: in-progress
owner: t2301-status-icons
area: kit
created: 2026-12-28
updated: 2026-12-29T01:11Z
---

## Goal

An app from the store that keeps running without a window shows its icon in our menu bar, so that a person sees it and can end it.

489 of Flathub's 4,224 apps ask for it through `org.kde.StatusNotifierWatcher`. No portal does the same. They may reach it (D451), and nothing answers it on our system yet.

It belongs to the rule that no app runs in the background unseen (D85), and to the owner's ruling that an app ends with its last window unless it has a status icon (T486).

## Done when

- [ ] The icon of a chat app and of a sync app from Flathub stands in the menu bar, with its menu, and goes when the app ends
  - Its Quit asks an app that has a window to quit first, as a person would (the compositor's word `{"apps":"quit","id":…}` of T111), and ends it as today where it has none
  - Blocked by T111: that word is not on main yet
- [ ] The icon is shown as the app's, known by its sandbox, and can not be taken for one of the system's
- [ ] An app sees its own icon only, not the list of the others

## Log

- 2026-12-28T05:57Z Placed in the desktop's plan ahead of T2300: it is what a person misses first, and it decides whether an app may go on without a window (T486). It begins after the network menu's round, since both add to the bar's right side.
- 2026-12-28T14:34Z assigned: t2301-status-icons
- 2026-12-28T14:38Z started: Read the design, the helper and the menu reader of T741; the plan follows
- 2026-12-28T14:38Z -
- 2026-12-28T14:39Z The plan. A new family of the desktop's helper, `kit-system statusIcons`, owns `org.kde.StatusNotifierWatcher`.
  - Where it runs: a process of its own, a child of the desktop's program on a pipe, as the families `player` and `units`. It has the name only while the bar watches the source, on a connection that has no other name. The compositor and the desktop's JavaScript never see what an app sent, only cleaned lines.
  - Whose an icon is: the bus gives the process behind the connection, and its control group and Flatpak's own facts say the app and its running instance (`kit-artwork`'s `process.rs`, as for the media players). What an app says of itself names nobody. Where it gives another connection's name, that one must be of the same running instance. A program that is in no sandbox gets no icon.
  - What an app learns of the others: nothing. The list answers with the caller's own icons, no signal is sent to anybody, and nobody can register as a host.
  - Pictures: an app sends raw pixels. They are bounded by their size before they are looked at, and scaled to 48 pixels at most in the helper. A picture in a file is decoded by the base's picture helper alone, as for the songs. With no picture of its own an app has its icon from the store.
  - An app that hangs: each icon has a task and a time limit of its own, and the last line stands meanwhile.
  - The pieces, each to land alone:
  - 1. The family and its checks with a stand-in app. Nothing on the desktop watches it yet, so nothing changes for a person.
  - 2. The icons in the bar, in a group of their own before the system's items, named by the app's name from the store. Then the pictures that are files.
  - 3. The menu: the app's rows between its name and our "Quit", which ends the app by its unit and so works for any. One reader of menus, T741's.
  - 4. The rule of T486: registrations that outlast a restart of the desktop first, then the end of an app with neither a window nor an icon.
- 2026-12-28T14:42Z The coordinator agreed to the plan. The bar's icons and the menu are switched on together, so that no icon is there before "Quit" works. A passive icon is not drawn and counts as none.
  - A program in no sandbox gets no icon. Looked through the image's apps and services: none of them asks for one today. Our own apps have no way to show an icon, the image has no other maker's app outside a sandbox, and a development environment does not reach the session's bus. So today this refuses nobody a person could have.
  - Another bound: an app that registers an icon and lets it go in turn without end is not heard for a while.
- 2026-12-28T14:56Z Piece 1, the helper: written and pushed (kit/t2301-status-icons), with a stand-in app, its check (tests/status_icons.py) and the typed source. The first hosted job stopped at a borrow (gh-52319097272); the second is running (gh-52319681291).
- 2026-12-28T15:12Z Piece 1 checked: the whole of the helper's check has 682 lines passed and none failed (gh-52321051100, arm64); 19 of 20 faults put back turned the line red that was named beforehand (gh-52321079586).
  - The twentieth, a signal said to all, was not seen: the check threw away what the stand-in had heard. The check is repaired and shown to hear first (gh-52323138549).
- 2026-12-28T15:15Z Piece 1 is ready for the outside readers, at 31e3cbe46. The missed fault is caught now (gh-52323138549), and the package's 490 tests pass (gh-52322839815). Not proven: x86_64, and a real app from the store on the image.
- 2026-12-28T15:19Z Plan of piece 2, the icons in the bar. It lands with piece 3, whose Quit it waits for.
  - Place: before the system's own items, the newest first, so that nothing that is there moves as one comes.
  - Told apart: each app's icon stands on a small tile that the bar draws. The system's items never have one. So an app that draws a battery or a fan of waves is still seen to be an app, and no icon is there unseen.
  - Named by the app's name from the store, for a screen reader and in its menu; what the app says of the icon comes second.
  - Its picture is drawn as it is sent. One that is too dark to be seen on black is drawn by its shape in the bar's ink, as macOS draws every one.
  - An icon that the app names by a file or a theme's name, or with a broken picture, is shown as the app's own icon from the store. So no file of an app's is opened for this.
  - Passive is not drawn. One that asks for attention has a dot.
  - At most 8 in the bar; the others are behind one last item that says how many, with its menu. That one comes with piece 3.
- 2026-12-28T15:24Z Piece 2: the icons of apps are drawn, each on a tile of the bar's own, over a fake of their source (ace367061). Not in the bar yet: they wait for piece 3's Quit. A job is drawing their pictures (gh-52325460228).
  - A saturated red counted as too dark in my first rule; its own test showed that. It is judged by its light now.
  - Piece 1: the first reading is in and its repair is written, not committed: it waits for the second reading.
  - The new case with eight hundred registrations could not fail: the helper kept up with them (its fault was missed, gh-52324299967). The helper is stopped now while they pile up; not run yet.
- 2026-12-28T15:52Z Piece 1: both outside readings received and judged; ready for the coordinator's reading at 6e2d81416.
  - The whole folder's checks: 697 passed, 0 failed (gh-52327778069). The status icons' own: 62 lines, 162 unit tests, and each of 39 faults seen red.
  - Not proven: x86_64, and a real app from the store on the image.
  - Pieces 2 and 3: each icon opens a menu with the app's name, Open and Quit, over fakes (6e2d81416, pictures in gh-52328588493). Proposed to the coordinator: into the bar with these two, the app's own rows once the menus' reader has moved (T741).
  - Next: Open and Quit tried on a running app, with a check in the bar.
- 2026-12-28T15:58Z Piece 1 is accepted by the coordinator. The icons go into the bar with the bar's own rows alone; two changes asked for and made (330047caf, 71f4596b9).
  - An app with a window on the screen has Force Quit in the place of Quit, read as the menu opens and again at the press; one that goes on is said to in the heading.
  - A check of the running bar, with stand-ins for the apps and the service manager: 13 lines, 6 faults. Not run yet.
- 2026-12-28T16:37Z The icons are in the bar with Open and Quit: ready to be joined at d64b5e262.
  - In the running desktop under our compositor: 13 passed, 0 failed, and 7 faults each seen red (gh-52335519455). Types, 25 tests and 9 canvas entries (gh-52338059418).
  - Not proven: x86_64, and the image, with a real app from the store and the real service manager.
  - Still to come: the app's own menu rows (T741's reader), registrations kept over a restart, the rule of T486.
- 2026-12-28T16:38Z The plan of piece 4 is with the coordinator, with four questions; nothing of it is built.
  - First, a gap of piece 2: with more than eight icons the others are in nobody's sight. An item with their number takes the first place; picking an app in its menu brings its icon into the bar.
  - Then icons kept over a restart of the desktop, as hints that are looked up again.
  - Then the rule: a start in a sandbox that had a window and has neither a window nor an icon for 10 s is asked to stop. Never while the compositor, the service manager or the icons are unknown.
  - To be seen on the image before it is switched on: the windows of an X11 app are told as that app's (T919).
- 2026-12-28T16:39Z Kit coordinator: the icons in the bar are read and accepted, and joined to the 64th build. Next: the plan for what is kept over a restart.
- 2026-12-28T16:40Z The bar's part is read by the coordinator and joined to the 64th's tree (d64b5e262). The plan of piece 4 is agreed:
  - The item for the icons with no place comes first (written, e580c0329; its check is running).
  - An app that never had a window is left alone: that is Q200, the owner's.
  - An app is asked to stop, and killed 30 s after that; a window or an icon that comes in between does not call it back. One with unfinished work is waited for, however long.
  - At first a line in the log stands in place of the end. The end itself lands only after a trial on the image that the coordinator and I have both read.
  - For the trial: the longest time an app is without a window between two of its own, before 10 s is kept; and an app that plays sound with its window closed, which this ends.
  - A window that is minimized, hidden or on another desktop is a window. A plain test for each.
  - What is kept over a restart: 32 lines at most, readable by the person's account alone, and a line that is too long is dropped.
- 2026-12-28T16:54Z Written on the branch, each in a check now and not proven yet:
  - The icons with no place: an item that says how many, whose menu brings one in (e580c0329). Two runs of its check ended before anything was checked, through mistakes of mine (a translation, a build); the third runs.
  - The icons are kept over a restart of the desktop, in their order, and the helper says when they are whole (2403adf2c to d-head).
  - The compositor tells since when a window of an app waits to be shown. Without that, an app that closes its login window while the next one loads would count as one with no window.
  - The rule of T486, for the trial: the desktop's program writes in its log which app it would end, and ends none (945f5fdff).
  - Found on the way and repaired: a value that is served on demand could be an old one at the next watch (95d08244a).
- 2026-12-28T17:07Z The item for the icons with no place is proven on aarch64 (57a7ebbeb, gh-52341580083): app-icons 14 passed, 0 failed, the types clean, four faults put in and each caught. Its pictures are looked at.
  - (In the entry before this one, the commits of the kept icons are 2403adf2c to 57a7ebbeb.)
  - The kept icons: six of seven faults caught in gh-52341306318, but my check then stopped halfway by a mistake of its own. Repaired (82862d254), and it runs again whole.
- 2026-12-28T17:16Z The kept icons are proven on aarch64 (82862d254, gh-52342845207): clippy, 165 unit tests, 70 lines of the check, nine faults each caught. The prompt for both outside readers is with the coordinator.
  - The trial of T486 is green in its clean runs (gh-52341332503). Two of its seven faults were not caught, so two of the checks proved nothing; repaired in 77c3e7023, and running.
- 2026-12-28T17:17Z On main with the 64th build (642944739). Icons of apps from the store, with Open and Quit. Left: the app's own menu, a ninth icon, and the trial with real apps on an image.
- 2026-12-28T17:24Z The first part is on main with the 64th (642944739). The branch has main merged (855390efb), for the 65th.
  - Main's helper now tells each unit's name, so a sandbox's start is known by that, and my own change in the helper is gone.
  - A job runs on the merged head: every clean run, the menu bar's own parts and the canvas's pictures.
- 2026-12-28T17:31Z Kit coordinator: both outside readings of the kept icons received, judged; one round of repairs, for the 66th build. The icons with no place in the bar go by themselves, for the 65th.
- 2026-12-28T17:35Z Both outside readings of the kept icons are received and judged; one round of repairs follows, for the 66th.
  - The icons with no place go alone into the 65th: kit/t2301-ninth, 752360916, made from main. Its check runs.
  - The trial of T486 comes with the 66th. All seven of its faults are seen red now; an app whose window is minimized is added to its check.
- 2026-12-28T17:48Z For the 65th: kit/t2301-ninth, 752360916, is green (gh-52348980623): app-icons 14, the bar's part 67, 66 canvas entries, no failure; four faults each caught.
  - For the 66th: the repairs of the kept icons are written and run on the private machine.
- 2026-12-28T18:05Z The one round of repairs of the kept icons is written (7ab3251f4 to ddc59e89e). On the private machine: clippy, 176 unit tests, six unit faults each caught, and every new check red with the helper as it was before.
  - Three clean rounds of the final head run now, and the whole check of the branch beside them.
  - In the menu of the icons with no place, a row has the icon's own title after its app's name (5402336de).
- 2026-12-28T18:33Z Ready to be joined for the 66th: kit/t2301-status-icons at ac3dee0c7, told to the coordinator.
  - It has the one round on the kept icons, the icon's own title in the menu of those with no place, and the trial of T486, which only writes log lines.
  - Job gh-52355467965: clippy, 176 unit tests, types, 595 package tests, status_icons.py 84/0, app_states 42/0, apps-left 8/0, app-icons 15/0, menubar 67/0, system-menu-key 12/0, sound-menu 12/0, 66 canvas entries with 0 failed.
  - The end itself waits on kit/t2301-let-go (358ce0e4b, gh-52355488495: left 6/0, app-icons 15/0) until the trial on the image is read.
  - Not run: x86_64, and the image with real apps. Still to come: the app's own rows, once T741's reader is in the helper.
- 2026-12-28T18:35Z The coordinator has accepted ac3dee0c7 for the 66th. Once the 65th is on main: main merged once, and the checks again on the merged head, before heads close at 03:00Z.
  - Meanwhile, with T741: what an icon's menu needs of its reader, for the app's own rows. A draft is sent; nothing is built before both are on main.
- 2026-12-28T18:37Z The app's own rows in its icon's menu (T2301 with T741): agreed between t741-commands and t2301-status-icons. Nothing is built before the reader is on main.
  - HOW IT IS USED
  - One icon's menu is open at a time, and nothing is read before the person opens it.
  - It is read from the icon's own connection (:1.x), at the path its `Menu` property has then, over a second bus connection that has no name and answers nobody.
  - It is dropped as the menu closes, as the icon goes, or as it is registered anew.
  - A press is sent once, and only for the opening it was made in.
  - T741: one commit of its own, after the registrar and the export; both outside readers see that form only
  - 1. menu.rs and reader.rs move to kit/system/helper/src/menus/.
  - 2. A menu can begin with its top as the one that opens: AboutToShow(0), `opened`, GetLayout(0) with all levels, `closed` at the end.
  - 3. The lines go to a function that the caller gives.
  - 4. The stand-in's menu object is a library.
  - 5. Later, with its build order 7: our menu component says that a submenu opens. Until then I use Ask::All where one came empty.
  - I hear of the commit before the readers get it, to say what is missing.
  - T2301, once that is on main
  - 6. The `Menu` property, the second connection, the source `statusIcons.menu` with open, close and press.
  - 7. The type of a row in `@rouge-kit/system`: id, title, isSeparator, isDisabled, mark (checkmark or radio), isMarked, shortcut, isMenu, items.
  - 8. The function from rows to our menu's entries in `@rouge-kit/components`, not in system as I first said: components depends on system. The bar and the launcher use both.
  - 9. In 8 a shortcut's key names become our notation, and one that the notation does not know is left out. `parseStroke` throws on it, and a menu formats its shortcuts as it is drawn, so an app could end the bar otherwise. It gets a check of its own.
  - Not settled: a radio mark is drawn as a check, since our menus have no other.
- 2026-12-28T18:39Z The page on the app's own rows is agreed by the coordinator as written.
  - A radio mark is drawn as a check; no new mark in our menus without a design.
  - The check of the shortcuts has a key name that the notation does not know, and an empty one: the row stays, without its shortcut.
  - The order: T741's registrar, its export, then the reader's move. If the move has not been to both outside readers by 02:00Z it is for the 67th, and this task's side comes after it.
- 2026-12-28T19:04Z Read T741's move of the menu reader into the helper (kit/t741-menu-reader, 49b468055) for the app's own rows. The form fits; two small changes are asked for by message, before the outside readings.
- 2026-12-28T19:05Z For the app's own rows: how much of a menu goes to the bar.
  - 60 rows of a menu and 300 in all, the outer menus first, cut in the helper before the line is sent, and at most ten lines a second. The shell passes over a line of more than 1,048,576 characters, and a menu within the reader's bounds can be longer than that.
  - Measured with plain Node on an Apple M5: 300 rows are read and made into entries in 0.05 ms, 2,000 in 0.8 ms at the most. Drawing them is not measured yet.
  - T741 changes three things in its reader with the points of the outside readings: a function that can hold something, reads that end with the menu, and 250 ms between two readings of an open menu.
- 2026-12-28T19:05Z Correction to the entry before: 0.8 ms is the median for the longest line of 2,000 rows; its 99th percentile is 1.9 ms.
- 2026-12-28T19:14Z In the test and development images since c679471ad (run 52346729081). No test of the base covers the icons yet: they are looked at on a real computer with an app from the store.
- 2026-12-28T19:16Z Settled with T741 for the app's own rows: a submenu that an app fills only as it opens is asked for once in an opening, after the first rows have come.
- 2026-12-28T19:35Z The 65th's joint branch (1c167502b) is merged into kit/t2301-status-icons: fa32205f73. The whole check runs on it (gh-52369916502), with the bar's new arrow-key part.
  - Here: types, translations, and the tests of the bar, the desktop's program and its feed pass. Five of packages/system fail in this worktree alone, where the password module is there twice; the job decides on those.
- 2026-12-28T19:45Z Agreed with T741: it writes the shared type of a menu's row and its reading in @rouge-kit/system now, for the launcher; this task uses them. The function from rows to our menu's entries stays here.
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). The icons with no place are in a menu of their own. Left: icons kept over a restart, the app's own menu, a trial with real apps on an image.
- 2026-12-28T20:04Z The head for the 66th is fa32205f73: the accepted one with the 65th merged. Job gh-52369916502, all as expected.
  - clippy, 180 unit tests, types, 615 package tests, status_icons.py 84/0, app_states 42/0, apps-left 8/0, app-icons 16/0, menubar 68/0, bar-walk 11/0, system-menu-key 12/0, sound-menu 12/0, 66 canvas entries with 0 failed, both faults of the trial caught.
  - Not run: x86_64, and the image with real apps.
- 2026-12-28T20:05Z Joined to the tree of the 66th build (fa32205f73): icons that stay over a new start of the bar, and the trial that only writes to the journal.
- 2026-12-28T21:41Z app-icons.shown was red once on x86_64 (kit run 52382327383) with nothing wrong in the bar: it wants the clock's box equal at two readings, and the minute turned in between.
  - It compares the clock's right end now: kit/t2301-clock, 1754e4ab03, on kit/joint-66 at c7e90c504e, for the 67th.
  - Running: that part on both processors (gh-52391444103, gh-52391460325), and a job that waits for the minute to turn between the two readings, with the check as it was and as it is (gh-52391373897).
- 2026-12-28T21:46Z The check of the clock's place goes into the 66th build as a change of the check alone: the turning minute made one of its runs red (52387375717). The bar was right.
- 2026-12-28T21:57Z The clock's repair of app-icons.shown is ready: kit/t2301-clock, 1754e4ab03, for the 66th at the coordinator's word.
  - app-icons 16/0 on arm64 (gh-52391444103) and on x86_64 (gh-52391460325).
  - With the minute turned between the two readings the new check passes and the old one is red; icons drawn after the clock are still caught (gh-52391373897).
- 2026-12-28T21:59Z Two pieces for the 67th's tree, begun.
  - The end of apps that are left: kit/t2301-let-go is merged with it (1859172645), and its check runs (gh-52394287806). Whether it waits for the trial's log on the image is asked of the coordinator.
  - The app's own menu, the plan: the helper reads one icon's menu at a time with T741's reader, on the icon's own connection; the shell draws the rows with T741's type; a press goes once and only to a row that was shown in that opening.
  - What an app gains by lying: any words in rows of its own, under its name from the store. It cannot name another's menu, move our Open and Quit once they are first, or have a press meant for another.
  - Open: how a window that such a row opens comes to the front.
- 2026-12-28T21:59Z Settled by the coordinator (#17347).
  - The end of apps that are left waits for the first day's log of the 66th on the test PC. It is handed in when green and noted as waiting.
  - What decides: an app that "would be ended now" and "is seen again" with the same start, though nobody opened it. One such case means more than 10 s, or another sign than time. If the longest gap is over 5 s, twice the longest is proposed.
  - The app's own menu: our section (name, Open, Quit) first, the app's rows under it, so that rows that come late cannot move Quit. The menu waits for them 100 ms at most.
  - The token that lets a row's window come to the front is a piece of its own after this.
- 2026-12-28T22:13Z The app's own menu is written, both halves, on kit/t2301-own-rows (821f8add5a). It needs T741's launcher branch to land first.
  - The helper reads one icon's menu at a time on a connection of its own, 60 rows a menu and 300 in all. Its check, with seven faults put back, runs as gh-52395433479.
  - The bar draws its own section first and the app's rows under it. The open menu waits up to 100 ms for the rows. Its check, with four faults, runs as gh-52396176058.
  - The prompt for the two outside readers is prepared and goes to the coordinator once both runs are green.
  - How a row's window comes to the front was read: the bar can ask for a token at the press and name the app, so that piece needs no change to the compositor or the renderer.
- 2026-12-28T22:15Z The end of apps that are left is handed in on the 67th's tree (kit/t2301-let-go 1859172645) and waits for the trial's log.
  - gh-52394287806 on arm64: clippy, types, 198 unit tests, 644 package tests, left 6/0, app-icons 16/0, none unjudged. Three faults put back were each caught.
  - Not proven: the image with real apps and the real service manager, x86_64, and the 10 seconds.
- 2026-12-28T22:16Z The end of apps that are left without a window or an icon is built and proved (kit/t2301-let-go 1859172645, gh-52394287806). It waits for the first day's log of the 66th build on the test PC, as the 10 s it goes by are a guess until then.
- 2026-12-28T22:48Z The app's own menu, checked in part (kit/t2301-own-rows).
  - The helper: gh-52399370861, 200 unit tests, status_icons.py 99/0, menus.py 99/0. Seven faults put back were each caught, five of them in gh-52395433479.
  - The bar: gh-52397930326, app-icons 21/0, apps-left 8/0, menubar 73/0, bar-walk 11/0, system-menu-key 12/0, sound-menu 12/0, 69 canvas entries. Three of four faults were caught. The case that missed the fourth is repaired and runs again (gh-52402326450).
  - The menu waits 100 ms at most for the app's rows. One press each on the hosted machine: 56 ms with no rows of an app's, 114 ms for an app that takes 60 ms, 141 ms for one that is too late.
  - The prompt for both outside readers is with the coordinator.
- 2026-12-28T22:49Z On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.
- 2026-12-29T00:29Z The app's own menu at its icon, on the 68th's tree (kit/t2301-own-rows, 0963974756): both outside readings received and judged by kit-coordinator, one round of repairs made. Green on aarch64; x86_64 is running.
  - (Entries of 23:15Z and 00:15Z were refused by the tool for a wrong option, and I had not seen it. This one has what they said.)
  - The helper: clippy, unit tests, status_icons.py 105/0, menus.py 99/0 (gh-52409387681); its faults each seen red (gh-52405771991). The helper alone on x86_64 was green before the merge (gh-52406763713).
  - The bar: app-icons 22/0, menubar 78/0, 13 more parts of the bar and the shared menu with no failure, 71 canvas entries (gh-52409404304).
  - One test of the typed source was red in that run: its stand-in did what the helper never does. Repaired; passes here, and runs on x86_64 now (gh-52413885277).
  - A menu of 60 rows is there after 86 ms, one of 4 after 64 ms.
  - The check of a menu's place went red once as the clock turned to a narrower minute; it measures from the icon now.
  - The token before a row's press, agreed with kit-coordinator for the 68th, is on top (kit/t2301-row-token-68, 944fc675e4). Its first whole run was green on aarch64, 8 of 9 faults caught (gh-52411439570).
  - The check that missed the ninth is repaired and runs again (gh-52416231980); x86_64 runs too (gh-52416254561).
- 2026-12-29T01:06Z Handed in for the 68th, both green on both processors: the app's own rows in its icon's menu (kit/t2301-own-rows, 19d5cf9eff) and the token before a row's press (kit/t2301-row-token-68, d062a27ee2).
  - The rows on x86_64: status_icons.py 105/0, menus.py 99/0, app-icons 22/0, menubar 78/0, 13 more parts with no failure, 71 canvas entries (gh-52413885277). On aarch64: gh-52409387681 and gh-52409404304.
  - The token: the compositor's steps 599/0, status_icons.py 106/0, app-icons 23/0 (aarch64 gh-52411439570 and gh-52416231980, x86_64 gh-52416254561 and gh-52419557406). Nine faults, each seen red, among them a wait that starts all the same.
  - The check app-icons went red by chance as the bar's clock turned to or from a narrow 1, which moves the icon. A case in which the clock moved is done once more now. The old check's counter-proof runs again (gh-52422341602).
  - Not proven: the image, with a real app from the store. Still waiting: the end of apps that are left (kit/t2301-let-go), for the first day's log of the 66th.
- 2026-12-29T01:09Z Two pieces are read by the coordinator and joined into the desktop's 68th build: the app's own rows in its icon's menu (branch head 19d5cf9eff), and what lets a window come forward that such a row opens (branch head d062a27ee2).
  - Not proven yet: the image, with a real app from the store.
- 2026-12-29T01:11Z reworded item 1 of 'Done when'; it was: The icon of a chat app and of a sync app from Flathub stands in the menu bar, with its menu, and goes when the app ends
