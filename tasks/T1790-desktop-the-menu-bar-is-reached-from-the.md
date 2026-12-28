---
id: T1790
title: Desktop: the menu bar is reached from the keyboard
status: done
owner: t2200-system-menu
area: kit
created: 2026-12-26
updated: 2026-12-28T19:56Z
---

## Goal

Whoever uses the keyboard alone, or a screen reader, cannot reach the menu bar today: not the system's menu, not the clock with the Control Center behind it, not the status items.

A menu opened by a key has its first item chosen since T1756. What is missing is the way into the bar.

On a Mac it is Control-F2 for the menus and Control-F8 for the status items. Which key it is here is a small question of its own, asked with a proposal, and it goes on the list of the system's keys.

## Done when

- [x] A key brings the keyboard to the bar from any app, and Escape or the same key gives it back to the window that had it
- [x] The arrows go along the bar and open its menus with their first item chosen; a screen reader hears each by its name
- [x] No app can take that key, and it does nothing while the screen is locked

## Log

- 2026-12-27T13:32Z The owner, 2026-12-27, on T1639: "That key can also work outside of fullscreen mode, to maybe open the first menu to the left, so that left right up down keyboard nav is easy from there, and ESC closes the menu and restores focus where it was."
  - So it is one key everywhere:
  - Over an app in full screen, and in a game that has taken the pointer, it brings the bar with the first menu open.
  - Anywhere else it opens the first menu at the left.
  - Escape closes the menu, and the window that had the keyboard has it again.
  - It can be tried in T1639's next preview with a stand-in key. Which key it really is, is asked here.
- 2026-12-27T14:23Z From T1639: a kit menu closed with Escape leaves the focus on its title in the bar, not where it was before (kit/crates/backend-rune/src/overlay.rs: the overlay returns focus to its anchor, focus_return(key)). The preview puts it back itself; the real key needs this from the bar or the compositor.
- 2026-12-27T21:24Z The bar has no menu of its own to open yet: the mark at the far left opens nothing. So this goes on together with the system menu, in one design round; which key it is, is asked there.
- 2026-12-27T21:25Z assigned: t2200-system-menu
- 2026-12-28T01:02Z The library's half is on main with 1df86d3c0: a menu opens with its first item chosen by a request, and closes by the same key. The key itself waits for the owner's answer to T2200's round.
- 2026-12-28T12:48Z The key is on main since 58f22078d: Control-Escape opens the system menu from any app, Escape gives the keyboard back, no app can take it, and it does nothing while the screen is locked. Item 2, the arrows along the whole bar and what a screen reader says there, is still to be checked.
- 2026-12-28T15:44Z Item 2, the arrows along the whole bar, begins now that the system's, the network's, the sound's and Bluetooth's menus stand.
- 2026-12-28T15:44Z started
- 2026-12-28T15:47Z Began on kit/t1790-bar-keys, from kit/joint-63c. What stands today: the key opens the system menu; Left and Right do nothing in it, as each item of the bar is a menu by itself.
  - The plan is with the coordinator, since the library's Menu has to change: a row that menus join by themselves, with the next one found by where it is seen.
  - Where an arrow has two meanings: a menu whose first row is a slider opens with no row chosen, so the arrows go on along the bar; Down chooses the slider, and then they move it. In the Control Center they go along the bar until Down or Tab goes in.
- 2026-12-28T15:56Z The plan is approved, and the first whole state is e106136ab on kit/t1790-bar-keys, on top of T2389's branch.
  - A row that the bar's menus join by themselves; the clock takes a place in it.
  - Plain tests pass: the order as seen, mirrored too (5), the arrows in a row's menus and in a menu alone (6), the edge given back once the keyboard has gone, or after one second at the latest (5).
  - Two hosted jobs are running: ten parts on the real programs, and the new check with ten faults, plus one for a menu alone.
- 2026-12-28T16:13Z First run on the real programs (gh-52331061904, e106136ab): nine of the new check's ten lines pass, and the nine other parts are green (menubar 61, column 35, menus 50, wifi-question-stays 44, shell-menus 30, sound-menu 12, system-menu-key 9, commands 8, menu-key 6).
  - Red: what a screen reader is told. Two causes, taken apart now:
  - The renderer's bridge to the accessibility bus on Linux passes on neither 'opens a menu' nor 'is open', for any control of ours. The kit sets both.
  - With a client reading, Right from the system menu closed it and opened nothing. A traced job (gh-52334219952) runs that step with and without a client.
- 2026-12-28T16:33Z The faults, read line by line (gh-52331074892). The job calls all eleven red, but the reader's line was red in every turn, with no fault too, so that word proves less than it says.
  - Seen red for their reason, eight: no way round, the slider chosen, the focus inside the column, the arrows staying the bar's, Escape, the edge given back too early, the edge never given back, a menu alone that steps.
  - NOT seen, two: the rule for a held arrow, and the listener for keys while the edge comes in. The new check passes without either.
  - The place in words: the reading changes with the fault, but its line was red already. To be shown once that line is green.
  - The rule for a held arrow is taken out: the next menu is a surface of its own and gets no repeats of a key pressed before. The listener is measured next, and goes too if nothing needs it.
  - The first trace of the reader's step failed by its own script; it runs again as gh-52337661550.
- 2026-12-28T16:41Z The reader's step, traced (gh-52337661550): a client that reads is NOT the cause. Right opens the sound's menu in all eight variants, with a client and without, also after seven seconds.
  - What differs in the check is the step before it: a press on the clock leaves the pointer resting on the bar. The next trace asks for that, and measures how soon a second key is heard as the edge comes in, with the listener and without.
- 2026-12-28T16:56Z Why Right sometimes opens nothing along the bar: a fault in the renderer, found by a trace (gh-52339229284).
  - Once something on the bar was pressed with the pointer, the next menu asks for its grab with that old press, and the compositor refuses it. Where the pointer rests and a screen reader make no difference.
  - The repair is a patch for the renderer: `kit/t1790-older-press` e56faa226, on T2427's head. Asked of the coordinator for tonight's pin. Not proven yet: gh-52341939847 runs with it.
  - New line of the check: `bar-walk.after-a-press` (`kit/t1790-bar-keys` 8c87e5195).
  - The column's key listener is taken out. With it and without it, a key 10 to 80 ms after the arrow is heard; one sent in the same moment as the arrow is lost either way.
- 2026-12-28T17:26Z The renderer's patch is proven and goes into tonight's pin (`kit/t1790-older-press` e56faa226). Run gh-52341939847, arm64:
  - Without the patches `bar-walk.after-a-press` is red: after an old press on the bar, Right opens nothing. With them it is green.
  - The neighbours are green with them: shell-menus 30, wifi-question-stays 44, menus 50, menu-key 6, system-menu-key 9, menubar 61, column 35, sound-menu 12.
  - Still red: `bar-walk.reader`, for one thing. At the Control Center a screen reader is told the name, the place and that it is open, but not that it has the focus. T2430's patch for the renderer is being tried on it.
  - Main at the 64th is merged in (f3823d445). The battery's menu and the icons of apps from the store take their place in the row by themselves; `app-icons.arrows` checks the icons (9c548c731). The battery's is not checked.
  - Now running: gh-52347419840 (ten parts on the merged head) and gh-52342796492 (the faults).
- 2026-12-28T17:37Z The faults of the arrows along the bar, each put back and seen red in the line it should break: gh-52342796492, ten of ten (arm64, with the renderer's patches, on 8c87e5195 before main was merged).
  - No way round, the slider chosen, the column taking the focus inside, the arrows staying the bar's, the focus coming late, Escape doing nothing, the edge given back too early or not at all, no place said, a menu outside a row stepping.
  - "No place said" is the weakest: its line `bar-walk.reader` is red anyway for the Control Center's focus. What it reads does change (the places are gone), and it is shown again once that line is green.
- 2026-12-28T17:46Z On main at the 64th, with the three patches for the renderer, all ten parts pass: gh-52347419840 (arm64, 9c548c731). bar-walk 11, app-icons 14, shell-menus 30, wifi-question-stays 44, menubar 67, system-menu-key 12, column 35, sound-menu 12, menus 50, menu-key 6.
  - What a screen reader hears is right at all three now: the name, the place, that it is open, and the focus. The Control Center's focus needs T2430's patch.
  - The check of the network's question after a menu reached by the keys (T2389) is on this branch: head c9d2e292a.
  - Last runs, on that head: gh-52350863582 (that check and two faults), and one on x86_64.
- 2026-12-28T18:06Z checked: A key brings the keyboard to the bar from any app, and Escape or the same key gives it back to the window that had it
- 2026-12-28T18:06Z checked: The arrows go along the bar and open its menus with their first item chosen; a screen reader hears each by its name
- 2026-12-28T18:06Z checked: No app can take that key, and it does nothing while the screen is locked
- 2026-12-28T18:06Z Final head for the 65th: `kit/t1790-bar-keys` c9d2e292a. It needs tonight's pin with three patches: T2427's, this task's own and T2430's.
  - arm64, gh-52350863582 on that head: wifi-question-stays 56 of 56, and two more faults seen red (no place said; a menu that steps nowhere). gh-52347419840: ten parts green, before the last commit, which changes one check alone.
  - x86_64, gh-52350889154 on that head: bar-walk 11, app-icons 14, wifi-question-stays 56, system-menu-key 12, shell-menus 30.
  - Items 1 and 3 are on main since 58f22078d; the compositor's own check has the lock and an app that wants the key. Item 2 is shown on this branch and waits for its landing.
  - Not tried: the battery's menu in the row, Orca, an image, and right-to-left on a real bar (the plain test alone, Q86).
- 2026-12-28T18:06Z unchecked: No app can take that key, and it does nothing while the screen is locked
- 2026-12-28T18:06Z Correction of the entry before: the compositor's own check does NOT try the key under the lock. I wrote that it does without having read it.
  - Read now: the code refuses the key while the screen is locked (`menu_surface` in `desktop/compositor/src/menu_key.rs`), and no line of the check shows it. That a window in front does not get the key is checked.
  - So item 3 is not ticked. It needs one line in `menu_key` of the compositor's headless check, seen red with the lock's condition taken out.
- 2026-12-28T18:07Z The line for item 3 is written, on the coordinator's word: the menu's key on the locked screen goes to nobody, and once open again the window has the keyboard and the key works as before. kit/t1790-key-under-lock, from main, the compositor's headless check alone. A hosted job runs it three times with each renderer, and once with the lock's condition taken out.
- 2026-12-28T18:13Z The line for the locked screen passes, six of six (gh-52354550765), but its fault was NOT seen: with the lock's condition taken out of the menu key, the line stayed green.
  - Why: the lock is asked for in two places, by the menu key and by the function that gives a bar the keyboard (`focus_layer`). Either holds alone, so the key is kept back twice.
  - The line now also reads whether the bar was given the keyboard, and the fault takes both conditions out. It runs again.
- 2026-12-28T18:21Z Second run (gh-52355668150): the line passes six of six, and the fault was again not seen, with two conditions out.
  - There is a third: `give_keyboard`, "the one way a surface gets the keyboard", gives it to none while the screen is locked, whoever asks. I had not read that far.
  - So the key is held back three times over. The line can only turn red with all three out, and that is what gh-52357020351 runs now (95ed663b4, unchanged).
- 2026-12-28T18:27Z checked: No app can take that key, and it does nothing while the screen is locked
- 2026-12-28T18:27Z Item 3 has its line now: `kit/t1790-key-under-lock` 95ed663b4, two commits from main, the compositor's headless check alone.
  - On the locked screen Control-Escape reaches neither the bar nor the window, and the bar is not given the keyboard. Open again, the window has the keyboard and the key works as before.
  - Seen red with both renderers (gh-52357020351), with all three places out that ask for the lock: the menu key, the giving of the keyboard to a bar, and the one way to the keyboard. With one or two of them out it stays green, as the rest still hold the key back.
  - Green 14 times in three runs, arm64. Not run on x86_64.
- 2026-12-28T18:41Z The renderer's patch of this task is in the pin for the 65th: tag pin-2026-12-28e, commit 6dc0e9b9 of the fork, on branch kit/t1118-pin (59e0c1a5d). Not on main yet.
- 2026-12-28T19:56Z done

## Result

On main with the 65th build (3d698d72c). A key reaches the menu bar from any app, the arrows go along its menus, and Escape or the same key gives the keyboard back. It does nothing on the locked screen.
