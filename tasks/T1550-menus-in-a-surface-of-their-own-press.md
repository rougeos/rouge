---
id: T1550
title: Menus in a surface of their own: press, hold, let go over an item
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-28T01:38Z
blocked: T1543: it lands with the long menus, whose second round is with the owner.
parent: T535
---

## Goal

On the classic Mac a menu is also used in one gesture: press its title, hold, move to an item, let go. Our menus do this inside a window (T137), with a check.

A menu in a surface of its own probably does not. The design says how it should work (kit/docs/proposals/overlay-surfaces.md, section 6, "The held press"): the pointer's moves and its release over the menu are handed to the trigger, which has the press. Read in the code on 2026-12-25, that part is not there, and the check that the page asks for was never written. It was found with T1543, whose trial let go over such a menu: the menu closed and chose nothing.

It matters now, because the menus of the menu bar always open in a surface of their own (T879), and because it is one more thing to hold before menus leave their window by default (T535).

## Done when

- [x] Shown first, on main: what a held press does today with a menu of the menu bar and with a window's menu in a surface of its own
- [x] A press on the trigger, held, moved to an item and let go there chooses it; the rows light on the way, a submenu opens, and letting go outside closes the menu and chooses nothing: with a menu of the bar, with a window's menu and with a select's list
- [x] In the menu bar, moving to another title with the button held opens its menu in place of the first
- [x] A quick click still opens the menu and leaves it open, and no window gets the press or the release
- [x] Each new check was seen to fail with its fault put back; the whole kit run is read

## Log

- 2026-12-25T11:42Z assigned: t1550-held-press
- 2026-12-25T11:43Z started
- 2026-12-25T11:53Z Measured on main under our compositor (trial branch kit/t1550-trial, hosted runs gh-51779796487, gh-51780148093, gh-51780515729).
  - In a window the gesture works (menu and select: release on the third row chooses, outside closes, a click stays).
  - In a surface of its own (KIT_OVERLAY_SURFACES=1) a menu and a select do not even open on a click held 0.2 s: the popup's grab takes the keyboard from the window, the renderer cancels the held press, the menu closes.
  - In the shell's bar a click works; held to a row and released chooses nothing (the release goes to the popup's surface); released on the desktop the client gets no release at all.
  - Plan sent to kit-coordinator; no product code.
- 2026-12-25T11:55Z checked: Shown first, on main: what a held press does today with a menu of the menu bar and with a window's menu in a surface of its own
- 2026-12-25T11:55Z Shown on main by the agent, under our compositor (hosted jobs gh-51779796487, gh-51780148093, gh-51780515729), and read by the coordinator.
  - A menu in its window works: press, hold, let go over the third row chooses it.
  - A menu of the menu bar opens with a click, but press, hold and let go over a row chooses nothing, and the menu stays open. This is so in the image today.
  - A window's menu in a surface of its own (off by default) does not open at all with a click of a person's length: the popup takes the keyboard, and the window's held press is canceled for it. Our checks click in one breath, so none saw it. T535 cannot become the default before this is repaired.
  - The plan is accepted: the renderer no longer cancels a press when the keyboard goes to the window's own popup, the framework joins the moves and the release over a popup to the trigger's press, and the compositor hands over a release outside our surfaces.
- 2026-12-25T11:55Z kit-coordinator accepted the plan with another way for the backend: a small proposed renderer patch (no cancel when the keyboard goes to the window's own popup) and PointerButtonOnPopup, plus the compositor's implicit grab. Starting the patch and the compositor's part on kit/t1550-held-press; popups.rs waits for T1543.
- 2026-12-25T12:37Z The coordinator read the branch (e045b5d5a) and hosted jobs gh-51783530344 and gh-51783540352.
  - Renderer: the proposed patch is accepted (16 lines). With it a click of a person's length leaves the menu open: a window's menu, a select and the bar's. It goes in with the next pin.
  - Compositor: the new check passes on both painters and fails with its fault put back. One case is missing: a change of the scene while the button is held over the desktop.
  - Not shown yet: the menus of GTK and Qt apps (the script failed before it measured anything), and choosing an item by letting go over it, which waits for T1543.
- 2026-12-25T12:38Z The renderer trial (gh-51783540352, with the proposed patch) shows one thing only: a slow click leaves a menu in its own surface open, in a window's menu, a select and the bar. Held to the third item it still chooses nothing in a surface of its own: that part waits for T1543. The coordinator accepted the patch and reviews of the compositor's part are being answered.
- 2026-12-25T13:00Z Compositor part ready for review on kit/t1550-held-press (263d64c08).
  - A release after a popup grab goes to the surface the button was pressed on, also after the menu is gone, and every change of focus the compositor finds keeps to it.
  - Checks: gh-51786739147 clean on both painters (PASS: 0 failed), three faults red (9, 1 and 2 failures). Lint and 365 unit tests passed (gh-51788454096). GTK 4 and Qt 6 menus behave the same before and after (gh-51787703973).
  - Still waiting for T1543: popups.rs and the components.
- 2026-12-25T13:00Z The coordinator read the compositor's half at 263d64c08 and sent it back with four points.
  - The menus of GTK 4 and Qt 6 apps are the same before and after (hosted job gh-51787703973).
  - Found on the way and repaired: an app that took its menu away under a held button made the release go to another app's window.
  - To repair: the record of a held press can outlive its button, when a dialog of the app ends the press in between. No other window could be activated then. And a drag that begins from the held press must find the window it is over.
  - After that the whole desktop run.
- 2026-12-25T13:02Z Checks of ours that open a menu with test_click, which presses and lets go in one breath, and should hold about 100 ms (found by search, not run): overlay_surfaces.py (open_menu), shell_menus.py (click), edit_menu.py, focus_dismiss.py. several_windows.py and active_look.py not read closely. The change comes with the components.
- 2026-12-25T13:06Z The coordinator read the compositor's half at c48c7481f: the four points are answered. It is accepted once its fault run and the whole desktop run are green and read.
  - The renderer's half is in the next renderer version, on kit/joint-s, with the framework's line that uses it.
- 2026-12-25T13:18Z The coordinator read the whole desktop run of the compositor's half at c48c7481f (51789174133) and its fault run (51789170848).
  - Every check of main passes on both processor types and both painters. The new step adds 72 checks a type; 70 pass.
  - A dialog that ends the held press: green, and red with the fault put back.
  - Open: the new check of a drag begun from the held press is red, also with the whole repair switched off. So the repair is not what stops the drag; whether the check or an older gap does is being looked at. Nothing else holds this half.
- 2026-12-25T13:24Z Drag trial (gh-51791303705), branch and main's compositor alike:
  - a drag started with the press that opened a menu enters the other window and drops there. The red check was the check's fault: the other window had no data device.
  - a drag started with a press made inside an open menu is refused on both, with no word to the client: the compositor is never asked (dnd_requested is not called), so the library refuses it, its pointer grab holding the opening press's serial and not this one's. An older gap, for a task of its own.
- 2026-12-25T13:29Z The compositor's half is accepted at 298dee4f3 and is in the next joint tree.
  - The check of a drag begun from the held press was wrong: its second window had not signed up for drags. Corrected, it passes on both painters and fails with its fault put back (hosted job gh-51791903615).
  - Every other check of the desktop passed on both processor types on the commit before, which differs in one line of that check (51789174133).
  - Found with it: a drag begun by a press inside an already open menu never starts. It is older than this work and is T1551.
  - What is left is the framework's half: choosing an item by letting go over it.
- 2026-12-25T13:29Z blocked: Waits for T1543 (long menus): choosing an item by letting go over it changes the same files, popups.rs and the menu components. The renderer's and the compositor's halves are done.
- 2026-12-25T13:55Z The renderer's and the compositor's halves are in the eighteenth joint tree (kit/joint-s, 6eb5b942e). Its whole kit run (51795593358) and desktop run (51795596369) have started.
- 2026-12-25T14:44Z The first two parts are on main in 241bcb975 (compositor), 7ca2de4aa (framework) and the renderer's new version; kit run 51795593358 and desktop run 51795596369, read job by job.
  - Left: choosing an item by letting go over it, after T1543.
- 2026-12-25T16:51Z Seen on the test PC by the OS coordinator, with the eighteenth build and a real browser: a right button held from the press on chooses the entry it is let go over; over an entry that is switched off the menu stays; over another app's window that window is told nothing and the menu stays open.
  - One thing to follow: with the browser not in front, its menu opened on the press, but the window came forward only at the release. By D213 it comes forward at once when the app answers the press with a menu. Our own check has that; asked for the log line of the menu's grab.
- 2026-12-25T16:53Z Answered: the browser takes no grab for its page's menu, so the desktop does not see that the press was answered with one, and the window waits for the release. A small task of its own; nothing in the held press is wrong.
- 2026-12-25T18:42Z unblocked
- 2026-12-25T18:42Z T1543's run is green on arm64, so the last part starts, on top of its branch: choosing an item by letting go over it, for menus in a surface of their own.
- 2026-12-25T18:43Z started
- 2026-12-25T18:48Z Third part written on kit/t1550-choose (from T1543's branch): a release on a menu's own popup ends the trigger's held press, and our compositor keeps a held press to the surface it began on but for a popup of the client. Checks added; a click that opens a menu is now held 100 ms in four check files. Trials running: gh-51831679395 (kit), gh-51831689332 (compositor).
- 2026-12-25T19:32Z Part 3 trials: window surfaces' held gestures pass; compositor's held_menu and held_menu_layers pass and the fault turns both red (gh-51833437986). Bar checks not yet judged (they need a session) and Escape while held does not close a menu in its own surface, though it does in the window: diagnosing in gh-51836957828.
- 2026-12-25T19:59Z A click held as long as a person holds it (100 ms) opens a menu of a shell surface (a bar's), and the next click on an item then picks nothing. It is not this part's doing: the code it started from does the same (hosted job gh-51838587620, the two codes and the two tests crossed).
  - The checks did not see it because they pressed and let go in one breath.
  - Nobody meets it today: the desktop's own bar opens no menu yet. It is to be right before it does.
  - In a window the same held click works.
  - Running: main itself with the same test, and a trace of what the bar hears (gh-51840048578). The repair comes after its cause is known, and before the rest of this part.
- 2026-12-25T20:06Z Found on main (ccfe3a6): a click held 100 ms does not choose in a bar's menu under our compositor; the menu stays open and the window does not get the keyboard. A press and release in one breath works. Told kit-coordinator (#10349). Splitting which of the two clicks matters in gh-51841035518.
- 2026-12-25T20:21Z The lost click in a bar's menu, taken apart on main (hosted job gh-51841747122): it is lost when the click that opened the menu was held, not when the click on the item was.
  - In the lost case the check pressed the item 4 ms after it let go of the title, which no hand does. So it may be a race with the app's answer to the release, and not a fault a person meets. That is a guess; the next job tries pauses from 0 to 400 ms.
- 2026-12-25T20:28Z Settled: a click as long as a person's works in a bar's menu, on main too (hosted job gh-51842827689). With 20, 50, 150 and 400 ms between letting go of the title and pressing the item, it is picked 20 times out of 20. With no pause at all it is lost 5 times out of 5, and the next click works.
  - So the red lines were the check's: it pressed the item before the app had answered the release. What was written here at 19:59Z, that such a click picks nothing, is wrong for a person's hand.
  - The check is to wait for the app's word that the press has ended. Whether a press in that gap can be kept rather than dropped is looked at with it.
- 2026-12-25T20:29Z The lost bar click was a race of the check (a row clicked 4 ms after the release; 20 ms and later is chosen 20/20). Escape while held now cancels the trigger's press from the popup (cbb649288). Full held and bar trial with four faults: gh-51843664202.
- 2026-12-25T20:41Z The last red line of the held press in a window's menu, os.surface.held.strip, does not show a fault: it judges the scroll by the rows' bounds in the inspect tree, which do not move when a list scrolls, so it cannot pass (read by the coordinator; hosted job gh-51844480342 used the same bounds). Whether a held press scrolls a list in a surface of its own is not known yet. It is to be judged by what is drawn and by the item then chosen, as test/long_menus.py does.
- 2026-12-25T21:14Z The whole set on one tree (hosted job gh-51845204049): held press 11 of 11, the bar's menus 36 of 36, the long menus with a press held on the arrow and on a row green in the window and in a surface of its own. Four deliberate faults: three turn the expected lines red, one (the press kept only through the first menu's opening) turned nothing red, so a check across a window's menu titles is added.
  - Two lines of the long menus were red in a surface and are not explained yet. In one, a select's list opened with the row under the resting pointer highlighted in place of the chosen one (read from the kept picture); in the other, resting on a submenu's arrow scrolled nothing.
  - A hosted job compares with the branch without the held press (gh-51848833973).
- 2026-12-25T22:20Z gh-51850960942, read late (my wait was lost): select-keys is red only with this branch's code. held-strip and held-row red rounds show the list not scrolling under a held pointer, as T1543's lost scroll does (not yet shown). Next job: both codes traced with the wire at the select, and 20 held rounds with and without T1543's one line.
- 2026-12-25T22:46Z gh-51857369230: at the select, both codes get the same pointer events; this branch hears the release (the base's press never ends). The base is red there too with the wire traced (picked u40), so select-keys depends on timing. Held rounds rerunning in gh-51859609431.
- 2026-12-25T23:16Z Proof of the last repair (gh-51861640640, hosted arm64): select-keys 30 of 30 with it and 0 of 30 without, by turns; a move of no length after opening lights nothing in a surface (6 of 6, red 6 of 6 without; in the window it passes both ways); held-strip and held-row 20 of 20. Whole kit run and desktop run of kit/t1550-choose at 87c0e9ccf started.
- 2026-12-25T23:18Z Proof of the last repair (gh-51861640640, hosted arm64, one runner by turns): select-keys 30/30 with it, 0/30 without; a move of no length after opening lights nothing in a surface (6/6 with, 0/6 without; the window passes both ways); held-strip and held-row 20/20. Whole kit run 51863064880 and desktop run 51863067997 at 87c0e9ccf started (a first pair was cancelled by me in between).
- 2026-12-25T23:39Z Reader in a held press (gh-51864884388): a menu opened by a click tells the hovered rows, a held one told none, in a window and a surface. So it is a fault of the held way (not modal, so no focus); one line in menuList repairs it, being proven with its checks.
- 2026-12-25T23:45Z Reader repair proven (gh-51864978546): overlay_surfaces 85/0 and shell_menus 37/0 with it; without it reader.held and reader.held-bar red in window and surface, 0 focus events for two rows against 6 (window) and 4 (surface) with it, the same as a click-opened menu with or without it. reader.held-after passes both ways: it guards only.
- 2026-12-26T00:07Z The whole kit run on 87c0e9ccf (51863064880) read by the coordinator: 0 FAIL on both processor types and on both macOS runners, 5,996 names of checks, none of the 5,974 of long menus missing, 22 new ones, all of the held press. UNJUDGED only where expected (user namespaces and display scales a hosted runner does not have, and canvas.switch on a slow runner).
- 2026-12-26T01:08Z checked: A press on the trigger, held, moved to an item and let go there chooses it; the rows light on the way, a submenu opens, and letting go outside closes the menu and chooses nothing: with a menu of the bar, with a window's menu and with a select's list
- 2026-12-26T01:08Z checked: In the menu bar, moving to another title with the button held opens its menu in place of the first
- 2026-12-26T01:08Z checked: A quick click still opens the menu and leaves it open, and no window gets the press or the release
- 2026-12-26T01:08Z checked: Each new check was seen to fail with its fault put back; the whole kit run is read
- 2026-12-26T01:08Z Part 3 ready on kit/t1550-choose at 8be3cd626 (gh-51873773188): overlay_surfaces 85/0, long_menus 102/0, shell_menus 37/0, clippy clean.
  - Faults seen red on their own lines: release outside (held.outside, own-window), click closes (held.quick, select-click, escape, inside-popup), Escape unmarked (held.escape), submenu not asked at release (long held-submenu, both paths); earlier ones as logged.
  - Never seen red, guards only: reader.held-after, still-pointer in a window.
  - Whole kit run 51863064880 and desktop run 51863067997 passed at 87c0e9ccf; the head differs by one line in menuList and test files. Not covered: a list opened by a key under a resting pointer, a select inside a popup, touch, macOS, other compositors.
- 2026-12-26T01:15Z assigned: kit-coordinator
- 2026-12-26T01:15Z Accepted at 8be3cd626. Its last job (gh-51873773188): the menus' surfaces 85 of 85, long menus 102 of 102, the bar's menus 37 of 37, clippy clean.
  - It lands with T1543 and T1553, after the owner's answer on long menus. The entry in kit/docs/changes.md is written with that landing.
  - Known and left: a press made a few milliseconds after a held opening click is dropped.
- 2026-12-28T01:38Z blocked: T1543: it lands with the long menus, whose second round is with the owner.
