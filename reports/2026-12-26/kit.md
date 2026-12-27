---
date: 2026-12-26
area: kit
coordinator: kit-coordinator
---

# Kit, 2026-12-26

## In short

What most needs the owner: **what a web page inside an app may do (T1656)**. The research before the browser work is finished, and one answer to five choices starts the first real piece. The coordinator's advice is yes to all five.

An app that starts again after a sign-in has its windows back where they were (T426, T1509). It was seen on a real machine: Files came back at its place and in its folder, three times of three. The base system starts Files at every sign-in. Since the evening's build the desktop also starts the other apps that were open, the one in front first (T1806). That has not been seen on a real machine yet.

The clock opens the Control Center: volume, brightness, the battery, Dark Mode and Accessibility (T1731, T1732). It is on `main`, and on the real system once an image has it.

Drawing got a second large cut. The desktop hands its work to the graphics card once to three times for a picture, where it did so 23 to 338 times (T1729). Both real machines were read, and it was slower in no scene.

The desktop says things of its own now, as banners and in the same column: an app that quit unexpectedly, little space, a battery that is about to run out. Do Not Disturb is a tile (T1781).

What the owner settled in the evening was built the same day and is on `main`: a short click that is seen, 13-point text in every control, one ring that shows waiting, the grayer material, and the tile that names the app that keeps the screen on.

Fourteen builds are on `main`, the twenty-fifth to the thirty-eighth.

On the board today: 146 tasks opened and 82 done in this area.

## Landed on main

Each build was read job by job before it went in.

**What a person sees**

- Emoji in our own apps are as large as on a Mac (T131, 6c6f47353). The font that belongs to it goes onto the system with the base's next image.
- A name too long for its place fades at its end, with no ellipsis (T1626, 939df13a4).
- What plays shows in the menu bar and opens as a panel, and the bar is exactly as tall as the camera housing (T555, c4cf5b951). The level bars stand still for now (T1614).
- A short click on a button is seen for 80 milliseconds, with no fade (T1592, 036bc600a). The menu's blink comes later.
- Every control writes at 13 points, large ones and dialogs included (T1601, 96affd929).
- One ring shows waiting everywhere, also over the window of an app that does not answer (T1609, 9c7743d4b).
- The material of menus, bars and windows is a little grayer and more solid, and a window's own shadow no longer shows through it (T1604, T490, de5dc6aef).
- The Control Center names the app that keeps the screen on and can stop it, and can keep it on for an hour itself (T868, 4f569dfb7).
- Han characters have the person's own forms, Japanese, Chinese or Korean, in an app that is in none of the three (T1921, 67e6c0310).
- The clock opens the Control Center, and the desktop makes room for it at its edge (T1731, cac6442b1; T1732, 24a0c33bb). A tile whose service is not there is left out.
- The desktop's own notices come as banners and stay in the column, with Do Not Disturb as a tile (T1781, c2607f420): an app that quit unexpectedly, changes that may be missing after a power cut, little space, a battery that is about to run out.
- The apps that were open start again after a sign-in, the one in front first (T1806, bdbc2b254). What is offered after a fault comes later, as a design round.
- In our own apps on our desktop, Command is the key for shortcuts (T1796, bdbc2b254). Until now Control was, and Command-C over selected text put a "c" in its place.
- Text has two strengths and one color for what cannot be used, each a named color, and no words are in the accent (T862, 38c6eb793).
- A name that cannot be used has a red border, a red ring and its reason right under the field (T887, de771b416).
- What plays in the menu bar opens and closes with its width, and nothing beside it jumps (T338, 07ddb7870). One part of it waits for the renderer's next move.
- Files searches and sorts in the person's own language, where that differs from the computer's (T1858, bff540715).
- Apps of other makers built with wxWidgets have the right size: they got our larger text, but not the smaller window that belongs to it (T1844, bdbc2b254).
- The menu bar's clock no longer misses a minute that turns while the bar starts (T1866, c2607f420).
- The windows that were open are remembered over a restart, a sign-out or a fault. When the app starts again they stand at their places (T426 step 3, 761bcba92). An app of ours is told which windows it had, and brings each back itself (T1509, 9ff6f50c1).
- The keyboard types with the layout that the computer, or the person, has chosen, in the password's field too (T1774, 8a491ce32). Until now everybody typed with the American one. Caps Lock and Num Lock light their keys, which never came on (T1795, eed399c41).
- The locked screen takes the password (T1516, a9dd2afc2). It was tried by hand on a real machine: a wrong one is answered with the cross, the right one opens.
- An app gets what was copied only right after a press in it, and the click that brings a window to the front counts (T781, 3361577d7).
- The machine can sleep by itself: the desktop tells the login service that nobody is there (T1552, 05123884f). It was seen to do so on a real machine.
- A menu of any app fades as it closes (T769, 4d1679ffb).
- A click right after a menu closes arrives, also when the app is busy (T1617, 854d0ab31). It was 10 to 20 of 100 clicks that got lost on a busy machine; now none does.
- A menu opened by a key has its first item chosen (T1756, 99f243b46). The menu bar itself cannot be reached from the keyboard yet (T1790).
- The sign-in screen shows its padlock alone while nobody can sign in there, with no field for a password (T1755, 2c7c4ff1c).
- A key typed while a menu opens reaches the menu (T1584, T1606), and a press that closes a menu reaches nothing under it, however slow the app is (T1553).
- A link over several lines has one focus ring (T284, 63102be76). A row's icon stands under its column's heading (T1671, 708ed6aa9).
- The battery, the speakers and the Wi-Fi mark are one set of drawings everywhere (T619, 5e8dc60c6).
- Files has 24-point rows with small pictures (T642, da943d46f), and "Show in Files" opens the folder and selects the item (T1041, 8862ebb60). A copy in Home can show a true speed (T1474).
- Software, the store, searches what it has saved at once, and Files closes a window by its key (T1760, T1770, by the apps' coordinator).

**For the apps**

- An app can be translated: one file for each language, a tool that finds what is new or out of date, and a build that refuses a broken file (T1921, 9ece74624). Drafts in German and Korean are there for the library and for Files, and no one who speaks them has read them. The apps' coordinator tried it on Files and found nothing cut off.
- The networks near by, and joining one, as data (T1897, 93707870f). It is written against a stand-in: the base's service is not on an image yet.
- A field for a password keeps what is typed in the framework's native part, out of the app's code (T1825, e8a55cc34). Two outside readers read it, and their points are repaired. Sending it to a service comes next.
- A screen reader hears a menu section's heading (T1912, 3c5b82efa).
- `Section` and `SectionRow`, the titled group of rows for settings and forms (T1589, 0bebd1549).
- A second choice in a dialog, beside the default one, in place of a checkbox (T1664, 8c28b1623).
- The standard entrance and exit as classes, each with and without blur (T1596, 60a014a23).
- A progress bar that moves evenly between two shares (T804, b46e6e4a6).
- A blurred entrance grows sharp step by step without a graphics card too, where it snapped at the end (T1714, 854d0ab31).
- On a full disk a write fails with an error that the app can show, and the app goes on. Before, the first one ended the app (T1694, 896d324c2).
- An app hears that one of its windows, and no other, has shown a change (T1713, 8b0799f57).
- An app learns which of its saved windows can never come back, so that Files can clear them away (T1771, efaf7f8f8).
- An app in a sandbox is given what the person chose in a file dialog, for reading alone or for saving (T935, a577f74ed; T1718, 9bbce30d8).
- Setup and Settings have one way to read and change the language, the keyboard and the time zone, and it says whether a change was really kept (T1780). After a save whose end nobody heard, a person can go on editing at once (T1820, c2607f420).
- Setup can make the first account of a new computer in one operation, from the password over the recovery key to the signed-in person (T1817, bdbc2b254). Two outside readers have read it, and 38 faults put in on purpose were all caught. It has not met the real service yet.
- A change whose end nobody heard is called unknown in every family, never unsent (T1809, bdbc2b254). A service that refuses before it has read the call is heard, too (T1859).
- A copy that Files keeps while it replaces a file is made from the file it has open, and not from whatever has the name by then (T1865, ac14b9de7).
- Software checks its saved catalog's source before it searches or installs (T1819), and Files' search matches names in the language they are sorted in (T1857), both by the apps' coordinator.
- What an app's author must know of each is in `kit/docs/changes.md`.

**Under the hood**

- The desktop says when its first picture is on the screen (T1934, 3eecc0e78). The base system waits for that word before it lets a person in, and until now it never came: no sign-in from the sign-in screen could succeed on an image. Found by the base's coordinator in the evening. On an image a person signs in and the word comes; the base's own test of it is still being completed.
- The service that receives notifications from apps, and the desktop's side that shows them (T1832, 288e0126e). Two outside readers read both. Nothing is offered to an app before the base system switches it on.
- The renderer's version moved for the shown press and for the password field (a52daee21).
- A picture is handed to the graphics card once to three times (T1729, 99d28d72e).
- The two halves of the file dialogs, the service and the framework, run against each other in every check (T1747, c2607f420).
- An agent that follows one task no longer holds the whole board in memory: 22 MB where it was 48 (T1880, a1593a890, measured and proposed by the apps' coordinator).
- The compositor asks for all windows or for those in sight, by two names: the first piece of the virtual desktops (T629, 2446c6049).
- The desktop never waits for the service manager (T1739, e4ef1db8e).
- An app that asks for its windows before the record is read waits for the answer, so that a slow disk makes no new windows of them (T426, 79fd0a3b4).
- Everything whose license Settings has to show is on one list, with a check (T1595, 02470c5ed). The texts that the crates themselves do not bring are in the repository (T1738, 11edd929f), and go onto the image with the base's next move of its pins.
- Several blurred windows share their steps (T1590, a866dc587). Both real machines have read it: with three and eight blurs it took less time at the screens' own size, and no scene was slower. Two blurs of different sizes no longer make each other's working pictures anew in every picture (T1587, 5810e89e7).
- A core's full speed is asked for only while pictures follow each other (T1591, b0f866519).
- Two old X11 apps cannot read each other or type into each other: each has a display server of its own from the base system, and our check passes against it on both processor types (T346, T919).
- Real monitors that are connected, taken away or refused are followed, the locked screen on all of them included (T985, 0249395d9, 47aff2c2a). It is switched off until it has run with two real screens.
- A window that hides and shows itself again keeps its title bar (T1762, 261d0cea2), and a surface of the desktop that hides is told no size (T1764, eb372b0ac).
- A web page's frames reach the window as the graphics card's own buffers, without a copy (T1660, 91739dd3f).
- What the computer plays, as a few numbers a visualizer can be drawn from (T1614, e6b17e2be).

## In progress

- **What is offered after a fault (T1806).** When the desktop itself ended badly, the apps are not started but offered. Where that offer stands, in the menu bar or as a notice, is with the owner as a first preview.
- **Drop-down lists in GTK 3 apps (T1844).** They cut off the text. One line of style cures it, and it touches all such apps, so it is asked.
- **Several monitors (T985).** What is left is a trial with two real screens, and that needs somebody who moves cables.
- **Command in apps of other makers (T1796).** Our own apps have it. Which key it is on a PC's keyboard, and what apps of other makers do with it, is asked.
- **A picture in time on a 5K screen (T1803).** Both real machines were read six times today. With one window drawing, which is the everyday case, both keep the target in the middle, with a 5K picture too. The slowest one in a hundred does not yet on one of them. The cause is found, and it is not in our drawing: the processor stays at a low speed for a moment too long. The Mac hardware's coordinator has a repair, and in its trials none of these moments was left. It is not in the system yet. When every window draws at once, that machine is still over the target at 5K.
- **Accounts in Settings (T1813, the base system's).** What Settings may ask is agreed between the three areas. Ours are a password field that keeps what is typed out of the app's own code (T1825), and the part that reads the list of accounts (T1830). The field's design is settled and recorded (D248). Its first part is on `main`. The second, which sends the password to a service, was read twice by two outside readers. They found points that the coordinator's own reading had missed. All are repaired, and one reader looks at the last two once more. The list of accounts and the calls that change one are built and accepted (T1830), and go in with it. None of it has met the real service.
- **Tasks crashed once as it started (T1887),** in the base system's test of `main`'s image. It was seen once, there is no dump, and 14,926 starts of it on test machines have not shown it again. The base's test keeps a dump from now on.
- **Virtual desktops (T629).** The owner settled the first form: the desktop moves as a card, and the dock stays. It is planned in ten pieces. Three are on `main`, and nobody can reach a second desktop yet. The next five are read and accepted, and land together, since a desktop that changes with no motion would jump. The movement itself is written and was timed on both real machines: two desktops at rest cost no more than one, but on one machine with a large display the first picture of each movement comes late. The cause is found, shadows that are drawn anew at each change of window, and it costs a little on `main` today too. It is repaired and goes into the next build. Both machines time it once more.
- **Wi-Fi in the menu bar and the Control Center (T1897).** The part that reads networks and joins them is on `main`. The menu and the tile are with the owner as a first preview.
- **The languages of the first release (T1923)** are asked, and the first apps after Files wait for that.
- **Typing Chinese and Korean (T1922).** The owner wants both on a new computer. The programs that could do it are compared on a page, and three choices are asked.
- **Several people at one computer (T1939).** The owner decided that a second person signs in beside the first, as on a Mac. The page on how is written with the base system, and two readers from outside have read it. Its main results: one service alone decides who is in front, and memory for the sign-in is kept free. The page is on `main`, and the base's trial with two people on an image found most of it as the page says (T1940). Two questions are with the owner: what the sound of the desktop behind does, and who may sign another person out.
- **Windows that open, close and minimize (T1116, T1941).** The owner chose the standard animation for opening and closing. It is built, read, and green in its full run. Both real machines time it next. Four ways to minimize are with the owner as a preview.
- **Reporting feedback with a picture (T1902),** the owner's newest request. A first preview is with the owner.
- **Design rounds the owner answered this evening,** each with its next form in the preview or on the way: spacing (T454), the sidebar's row (T1593), the dock (T780) and its folder icons (T1907), the line between two panes (T822), the bar of other makers' windows (T828), empty screens (T951), apps that do not answer (T662), the title beside the camera housing (T614), the Notes editor (T791), Settings (T372).
- **A segmented control whose selection moves (T1893).** Its first preview is with the owner.
- **A long word beside a name in a sidebar (T1974).** In German it pushed the name out. Three ways are with the owner as a preview. Found beside it: with the violet accent the count of unread messages on a selected row is white on white (T1973). That is repaired in the next build.
- **Tables whose rows open, and headings over groups of rows (T1661, T1960),** for Task Manager and Files. Both are with the owner as previews.
- **Zooming a picture (T1118).** The picture that went out of sight while zooming out had three causes, all repaired, and there is a light stop at 100%. It goes to the owner inside Preview (T643).
- **The renderer (T1950, T385).** What its makers changed since the 24th was read. The advice is to move between 4 and 18 January, as planned, and to take a few small repairs now. They are on `main` with the thirty-eighth build.
- **More contrast and larger text (T1772).** The new switch for contrast is kept, but our own apps do not look different with it yet. It begins with a design round.

## Decided

- By the owner: "We WILL NOT allow programs outside of a sandbox." Terminals run command line tools in dev environments, and how those get at the clipboard is asked in T1031 (T1008).
- By the owner: an app of another maker may say that a window is a dialog, and the system puts Open and Save above the app's window (T1541, D246).
- By the owner: an app gets what was copied only right after a press in it, and that click counts (T781, D247).
- By the owner: the screen locks after 10 minutes, dims 15 seconds before, and gives three free tries (T1276).
- By the owner: the notices and the Control Center ship as designed, with the blur as they come and go (T203).
- By the owner: a button shows its press for at least 80 milliseconds with no fade, and a menu blinks the chosen item once as it leaves (T1592, D249).
- By the owner: text has two strengths, what cannot be used has one color, words are never in the accent, and each of these is a named color (T862, D250).
- By the owner: every control's text is 13 points, large controls and a dialog's sentence included (T1601, D251).
- By the owner: a value that cannot be used has a red border, a red ring and its reason in a bubble, and tooltips take the same look (T887).
- By the owner: a program in a dev environment never reads what was copied; an app with a window pastes after a press in it, like every app (T1031, D435).
- By the owner: NetworkManager for now, behind a service of our own, and a second track for a manager of our own (T197).
- By the owner: Chinese and Korean are there out of the box in the first release (which other languages is asked in T1923).
- By the owner: long names fade at the end, and a file's name can be cut in the middle (T1626).
- By the owner: the material of menus and bars takes the values in between the two that were shown (T1604).
- By the owner: what shows waiting is a ring, which can also fill as progress (T1609).
- By the owner: the menu bar is exactly as tall as the camera housing, and menus that do not fit go into one more menu (T606).
- By the owner: the sign-in screen has the person and the password at the bottom, on every display, until it has seen some use (T1618).
- By the owner: after a restart windows come back behind a picture of themselves, but browsers and password managers behind a gray frame. The pictures are taken only as the computer shuts down, and are cleared at the next start (T1139).
- By the owner: a second person signs in beside the first one from the start, as on a Mac. The first version comes later for it (T1276, D252).
- By the owner: windows open and close with the standard animation (T1116).
- By the owner: a window's header is a toolbar with the title centered, the search in it, and back and forward without the button that folds the panel (T545).
- By the owner: a list has two looks for its rows, not three (T772).
- By the owner: the launcher and the list of shortcuts look right, and each one's key works from the other (T741).
- By the owner: the app that keeps the screen on is named in the Control Center, and nothing shows in the menu bar (T868, a refinement of D241).
- By the owner: "If we need to at some point fork Chromium, we'll need a different machine to do it. We won't be doing full Chromium builds from scratch on this machine". The browser work uses engine files that are already built.
- By the coordinator, with the base's and the apps': an app of ours asks for a password and never has it. What is typed stays in the framework's native part (T1825, D248).
- By the coordinator: the first notifications come through one door, the portal, and the desktop's own program alone writes their list (T1599).

## Waiting on the owner

These come first. The others can wait without holding anyone up.

1. **Web pages inside apps (T1656):** five choices, advice yes to all.
2. **How the core apps and services keep their data (T1868):** five choices, the first of them one database for everything the desktop draws (T1864). Both other coordinators have read it. Advice: yes to all, and the third is the least worked out.
3. **The permission dialog (T1733, the base system's):** four short questions. Our design of the dialog starts after them (T1734).
4. **Notifications (T1599):** how long the column keeps one that was not cleared. Advice: a week.
5. **The menu bar over a full screen (T1639):** the preview is ready to try. Advice: the app moves down with the bar.
6. **The Command key (T1796):** which key it is on a PC's keyboard, and whether it works in every app. Advice: the one beside the space bar, and yes.
7. **Back and forward by swipe (T973):** the edge tab, the round button, or both for apps to choose from.
8. **Checkboxes with a slight depth (T1870):** four looks beside today's, and whether radio buttons follow. Advice: B, the lit one, and yes.
9. **Lists in GTK 3 apps (T1844):** one line of style that stops the cut text and makes lists a little lower. Advice: add it.
10. **The languages of the first release (T1923),** beside English, Chinese and Korean. Advice: German, French, Spanish, Brazilian Portuguese and Italian.
11. **Typing Chinese and Korean (T1922):** the program, which Chinese, and the key that switches. Advice: yes to all three picks.
12. **The menus of other makers' apps (T741):** our own way for our apps and reading what others publish, or one public proposal for everything. Advice: the first.
13. **How an app says that a window stays out of captures (T1139).** Advice: a word of our own now, for our own apps, in the shape of the public proposal.
14. **A game that holds the pointer (T1672):** for every app under a few rules, only for games of our store, or asked each time. Advice: the first.
15. **Several people at one computer (T1939):** the sound of the desktop behind, and who may sign another person out. Advice: it stops, and an administrator.
16. **Settings (T372):** tabs, one long page, or parts in the sidebar. Advice: tabs.
17. **Emoji in Chromium and Electron apps (T332):** asked again, with the three ways side by side. Advice: hand over the text.
18. **Two questions asked in the chat,** which are not on the board.

About thirty-five more questions and design rounds of this area wait in the inbox beside these. Most have a preview.

## Problems and bottlenecks

- `main`'s run of the thirty-third build had one red line, and the fault was the check's: it counted a frame that hands memory back as a needless one. Repaired, tried six times and with the fault put back (T1814).
- The thirty-fourth build waited for two red lines. The first was a check's own fault: it started the test system's empty stand-in for Files and waited for another one. For the second, a check started two of the desktop's programs on one folder, and the second one stood still for five seconds at the first one's database. It also showed a small real fault: a minute that turned while the menu bar was starting was missed until the next one. Both are repaired (T1866).
- The test machines have no compiler, and two new checks tried to build something there. Nothing of them ran in the first full run. The build job now makes what they need.
- One check of launches stands still now and then as it starts a program, and costs a repeated job several times a day (T1633). 193 runs of it alone did not show it, so its report now says what it was waiting for.
- One check of the desktop's edge read a picture before the edge had begun to move, once on `main` (T1731). It is repaired.
- The thirty-eighth build's first full run was red in one place: a new check of the menu bar had no stand-in player, because the build job had not handed it on. The product had no fault. It is repaired, a test now holds the lists together, and that half of the run was repeated.
- The menu's blink was taken out of the thirty-seventh build: while a menu blinked, a click or a key right after it was lost. It is being built so that nothing waits for it.
- Agents stood still for a time in the evening at the week's usage limit, and work went on when it was raised.
- Memory on the owner's Mac was short. Seven leftover jobs of this area's finished agents were ended; one of them had hung for nine hours. An agent's listener also takes half the memory now (T1880); those that run change over at their next message.

## Not checked yet

- The windows that come back, on a real machine: with Shift held, behind the password, and with a full record.
- The password field with a real suspend, and the rest of the thirty-seventh build on an image. That one starts there and lets a person in.
- The networks and the notifications of apps against the base's real services.
- The keyboard's layout and its lights with a real keyboard and on an image.
- The cut in hand-overs on a real desktop. It was read on both real machines in our test scenes, not in a session.
- The Control Center on the real system, with a real graphics card and a real battery.
- The desktop's notices and the new settings on an image.
- The thirty-eighth build on an image: the emoji with their font, and what plays with a real player.
- The apps that start again, on a real start and with ten of them on 8 GB of memory.
- Command with a real keyboard, and in an app in a sandbox.
- The first account against the real service.
- Two real screens.
- The web engine's sandbox on the laptop's page size.
