---
id: T2485
title: Keyboard: more than one layout, and the way from one to the next
status: done
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-29T09:52Z
parent: T1797
---

## Goal

A person who writes Russian and English, or French on a Swiss keyboard and Greek, needs two layouts. Today the account has one, and the list of typing methods passes over a second.

The key that goes to the next one, the menu bar's item and the list in the account's settings are there already for Korean and Chinese (T1922). A layout is one more kind of row in them.

## Done when

- [x] A person with two or more layouts in the list goes from one to the next with the key and with the bar's item that typing methods have, and every app follows
- [x] Layouts and typing methods stand in one list, in the person's order
- [x] A password at the locked screen is typed in the account's own layout until the person changes it there, and the screen says which one is on
- [x] Shortcuts stay where they are, by the letter or by the key's place, whichever layout is on
- [x] What it costs an app of another maker, seen in one of each toolkit

## Log

- 2026-12-28T21:46Z started
- 2026-12-28T22:13Z Plan for several layouts, half a page (T2485). Nothing is built yet.
  - **How a switch is done:** a new keymap, with the layout in force alone. t2395-grid-frame and I agree on it (T2376).
  - The other way is one keymap with all of them as groups, and a switch locks another group. GNOME, KDE and sway do that, as far as I know them. It sends less, but tells every app which layouts the person has.
  - An app reads the new keymap as it does today when the account's layout changes. What that takes GTK, Qt and Chromium, and an X program through Xwayland, is not measured: t2395-grid-frame times it in the job for T2376.
  - Each keymap is compiled once, when the list is read, and not at the switch.
  - **Shortcuts by the key's place (T1797) and the Latin group (T2376)** go by the layout in force. Both are made where a keymap is made, so a switch brings them along.
  - **One layout for the whole desktop,** not one for each window: as typing methods today.
  - **The list** is the one that there is, `"methods"` of the desktop's keyboard file: `{"layout":"ch","variant":"fr"}` beside `{"typing":"korean"}`, in the person's order. The account's own comes first and is not written there.
  - The bar is told each with its code, variant and name, and names the one that is chosen by both: `ch` and `ch(fr)` are two.
  - Under Korean or Chinese the account's own layout holds, as today.
  - One that cannot be compiled is passed over, with one line in the log.
  - **The switch** is the key and the bar's item that typing methods have. A word is finished first, and what waits for an answer goes out in the layout that it was typed in.
  - **At the lock** the account's own holds from the first moment, however it was before. The bar's sign says which one is on, with a menu of the layouts alone, and no typing method.
  - It holds until the person changes it there, and the next lock begins with the account's own again. What is typed already stays as it is.
  - After the way in, what was on before the lock is on again, as with typing methods.
  - **In pieces, each of which can land alone:**
  - 1. The compositor: layouts in the list, the switch, what the bar is told; the lock with the account's own.
  - 2. The bar's rows, and Settings' way to add one.
  - 3. The lock's sign and its menu, T2219's last row.
- 2026-12-28T22:42Z Piece 1, the compositor, is written as a draft on kit/joint-67 (branch kit/t2485-layouts, 3813f10b8e). Nothing of it is seen yet: its first run is gh-52401354080.
  - The coordinator has settled two things: Control-Space switches at the lock too, among the layouts alone, and the lock's sign is there with two or more.
  - A switch costs other makers' apps 1 to 11 ms more for the next key, measured by t2395-grid-frame on arm64 (gh-52399328203). None of 60 letters was typed in the old layout.
- 2026-12-28T23:20Z Piece 1 is read by the coordinator and in kit/joint-68: the compositor takes layouts in the person's list, and Control-Space and the bar's item go to them. Two layouts of one code are US₁ and US₂ in the bar.
  - 13 faults seen red (gh-52403597866, gh-52405186432, gh-52406345127, gh-52405486007).
  - Found by reading and repaired before the hand-in: a typing method that gives up took the layout with it, and the lock's picture at rest had the session's layout.
  - Next: the lock's sign and menu (kit/t2485-lock, the compositor's half runs), then Settings' page.
- 2026-12-28T23:24Z Read by the coordinator and in the 68th's joint tree (kit/joint-68).
- 2026-12-28T23:42Z The lock's sign and menu are written (kit/t2485-lock), and nine faults of the compositor's half are seen red, each at its line (gh-52407841907).
  - A person with two layouts or more reads at the lock which one is on. Control-Space and a menu go to another, and never to Korean or Chinese.
  - A lock begins with the account's own layout, and it holds whenever the plain cover is seen.
  - The whole runs on both processors are under way, on the 68th's tree.
  - Settings' page can add layouts, as a draft on kit/t2485-settings. Its first pictures are being made.
- 2026-12-29T00:14Z The lock's sign and menu are handed in for the 68th: kit/t2485-lock, 2b1daf333b, on the joint tree 849d063e0d. They wait for both outside readings, as the lock's program has one new word to say.
  - Compositor: 1,255 lines pass on each processor (gh-52408718974, gh-52408738413). Kit: 238 on arm64 (gh-52408760747).
  - On x86_64 one Kit line was red (gh-52408778260), a check that took its picture while the time was fading in, since T2220. It waits for the time now, and the lock's parts are green there (gh-52412249147).
  - 24 faults put back, each seen red at its line (gh-52407841907, gh-52410531699, gh-52409908916, and ten in the plain tests).
  - The sign-in screen keeps the computer's layout for everyone. An account's own can be read there, but showing it would tell something of the person before the password. The coordinator decides.
  - Settings' page adds layouts: kit/t2485-settings, d50048bbc4, read by t1922-typing-build, for the 69th. It waits for the owner's look, with no checks written yet.
- 2026-12-29T00:21Z The check that waits for the time is proven (gh-52412233871, x86_64). With the fade slowed to a second it is green twice, and without the wait it is red at its line.
  - In one of those slowed runs another line was red once, lock.starts-restart: the lock's program had not answered for over a second, so the plain cover was shown, as it should be, and its menu did not open. The run after it was green. It has not been red in the 11 other runs that are kept here, so I take it for the runner and not for the lock, but it is not proven.
  - The coordinator has settled the sign-in screen: the computer's layout for everyone (D421, T1776). Settings' page says so now, 8314186f34 on kit/t2485-settings.
  - Both outside readings of kit/t2485-lock run.
- 2026-12-29T00:24Z Both outside readings of the lock's sign and menu are in and judged by the coordinator. Small repairs are with the agent; then it is joined.
- 2026-12-29T00:36Z At the lock, one round after both outside readings, on kit/t2485-lock 88fa1457a9 with kit/joint-68 merged:
  - Which layout is on is told from what the keyboard has.
  - It begins with the account's own at each new stretch of the lock.
  - Control-Space goes by the same rules as each other key there.
  - The step has nine lines more. The first build runs (gh-52417752569).
- 2026-12-29T01:09Z The locked screen's part is read by the coordinator against both outside readings, all points repaired, and joined into the desktop's 68th build (branch head 15cca12a9a).
  - The Settings page stays for the next build: it waits for the owner's look.
- 2026-12-29T01:40Z The lock half's own parts are green on both processors at 15cca12a9a: the compositor's steps (1278 lines) and the program's (250 lines), 0 failed. All 23 faults of the step lock_layouts were seen.
- 2026-12-29T01:40Z The parts of the locked screen's half are green on both processors (compositor gh-52420237199, gh-52420250858; framework gh-52421799460, gh-52421817531), and all 23 faults of its step were seen.
- 2026-12-29T04:18Z checked: A person with two or more layouts in the list goes from one to the next with the key and with the bar's item that typing methods have, and every app follows
- 2026-12-29T04:18Z checked: Layouts and typing methods stand in one list, in the person's order
- 2026-12-29T04:18Z checked: A password at the locked screen is typed in the account's own layout until the person changes it there, and the screen says which one is on
- 2026-12-29T04:18Z checked: What it costs an app of another maker, seen in one of each toolkit
- 2026-12-29T04:18Z The compositor's part, the bar's rows and the locked screen's sign and menu are on main with the desktop's 68th build (fbf812412d).
  - Ticked by what is seen there: going from one layout to the next by the key and in the bar, one list in the person's order (steps layouts, switching; typing-item.layouts), and the locked screen (step lock_layouts, lock.the-layout-that-is-on-is-said).
  - What it costs other makers' apps was measured in gh-52399328203: 1 to 11 ms for the next key, in GTK, Qt, Firefox and Chromium.
  - Still open: shortcuts. Each layout by itself is checked (T1797, T2376), but no check presses a shortcut after a switch between two layouts of one list. That line is to be written.
  - Settings' page to add a layout is a draft on kit/t2485-settings. It waits for the owner's look; then come its checks.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
- 2026-12-29T05:28Z The Keyboard page of Settings comes with the apps' own commit in the desktop's 70th build (a30cd54453, green on both processors). The draft on kit/t2485-settings is not used. The look stays open for the owner.
- 2026-12-29T07:08Z assigned: t2485-shortcuts
- 2026-12-29T07:08Z The open line is in work: shortcuts pressed after a switch between two layouts of one list.
- 2026-12-29T07:12Z Shortcuts after a switch: a new step layout_shortcuts (US, French, Russian), and translate_sync after a new keymap, so that another maker's app with Command held stays told Control (kit/t2485-shortcuts f99878feb4). Runs under way: gh-52470682517 (arm64, with faults), gh-52470695837 (x86_64).
- 2026-12-29T07:40Z Shortcuts after a switch hold, with one repair (kit/t2485-shortcuts d90198048c): another maker's app with Command held was told Command after a switch by the bar, until its next key.
  - Green on arm64 and x86_64: step layout_shortcuts 22/0, layouts, switching, lock_layouts, command_for_others and switcher 200/0 (gh-52472373294, gh-52472413901).
  - Faults seen red: the layout of before used for shortcuts (8 lines), the repair taken out (1 line). Clippy clean.
  - Unit tests 710 pass, 1 fails: way::tests::sent_elsewhere_it_goes_on_as_it_was, which fails the same on kit/joint-70 (gh-52474398846).
- 2026-12-29T07:42Z Shortcuts after a switch of the layout are checked with US, French and Russian, on both processors (222 checks each): they stay by the letter, and by the key's place where the layout has no such letter.
  - One case was wrong and is repaired: a switch made with the pointer while Command was held told an app of another maker Command instead of Control until its next key.
  - Not tried with real apps of other makers: the test program shows what is sent to them.
- 2026-12-29T07:42Z checked: Shortcuts stay where they are, by the letter or by the key's place, whichever layout is on
- 2026-12-29T07:42Z assigned: kit-coordinator
- 2026-12-29T09:52Z done

## Result

On main with the 70th build. Several keyboard layouts, the way from one to the next, and shortcuts that stay by their letter, checked with US, French and Russian.
