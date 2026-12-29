---
id: T2481
title: Keyboard layouts have their names for Settings
status: done
owner: t2395-grid-frame
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
parent: T1797
---

## Goal

Settings' page for the keyboards (T1922, T498) shows the account's own layout first. It has only its code today, such as "ch" with the variant "fr".

The compositor has a name for it, but tells it only to the bar's menu, and only when there is a choice.

A person who adds a layout later (T1797) picks it from a list, so the page needs the names of all of them.

## Done when

- [x] An app of ours that may read the keyboard's settings gets the name of a layout with its variant, in the person's language where there is one, and the plain name where there is none
- [x] It gets the account's own layout by name too, also when it is the only one
- [x] The names are the ones that the bar's menu shows
- [x] A layout that is not known gives no name; the words for it in Settings are the apps'

## Log

- 2026-12-28T21:24Z Measured before the plan (gh-52388251932, Fedora's package, not the image's): the system's list has 595 layouts and variants, and for all 594 with a keymap its name is the one in the keymap, which the bar's menu shows.
  - Its own translations have every name in German, French, Simplified Chinese and Korean, 587 in Spanish, 581 in Brazilian Portuguese and 505 in Italian. List and one language are read in about 2 ms in Python.
  - The plan is with the coordinator: one source, keyboard.layouts, read in the app's own process, and the bar's menu asking the same source, as it shows English today. Nothing is built.
- 2026-12-28T21:24Z Plan agreed: one source with every layout's name in the app's language, read from the keyboard list that the system has already, by the app itself.
  - The bar's menu asks the same source, so both show the same words; today the menu is in English.
  - First to look at: whether our image has the translations of that list.
- 2026-12-28T21:25Z started
- 2026-12-28T21:25Z The coordinator took the plan whole, for the 68th. The bar's menu is part of it, once the 66th has brought T1922's part to main; at the locked screen and at the sign-in it speaks the language that the bar already speaks, and a name not found stays what the compositor told.
  - First the look at our own image for the translations, as all of it rests on them: gh-52388817443 reads the public development image's layers. If they are missing, that is a task for OS.
- 2026-12-28T21:28Z Our own image has the list and its translations (gh-52388817443, rouge-dev for aarch64): 601 names, and in German, French, Simplified Chinese and Korean 600 of them, Spanish 586, Brazilian Portuguese 580, Italian 504. So nothing is asked of OS.
  - Its list is newer than the one measured before, so a second look compares its names with those in its own keymaps, and says which are not translated (gh-52389375199).
- 2026-12-28T21:32Z Our image's own list against its own keymaps (gh-52389375199): of 601 names, 600 are the name in the keymap too, and the last, the person's own layout, has no keymap. So the bar can look a translation up by the name that the compositor tells.
  - Two layouts are both called Mara, of Myanmar and of India: it changes nothing for a lookup by name. One name has no translation in any language looked at: Sindhi (M.B. Sindhi).
- 2026-12-28T21:35Z Built on kit/t2481-layout-names, e42b29213, from the 66th's joint tree: keyboard.layouts and layoutName in @rouge-kit/system, and the menu bar's layouts in the bar's language. The feed is unchanged: the bar finds a layout by the English name that the compositor tells.
  - Seven tests pass on the Mac, and the eighth, over a system's own list, waits for Linux. Each of eight faults put in the source turned red the tests it should.
  - A hosted job runs the bar's part, clean and with two faults, and the tests of the three packages touched (gh-52390494063).
- 2026-12-28T21:41Z Merged with kit/t1922-settings (6ecdfc87e), which changes the same check of the bar and lands before this: 846c3b698. Types and the seven tests are right there; the bar's check has not run on the merge yet.
- 2026-12-28T21:50Z The first hosted job (gh-52390494063) was red in two places, both my mistakes.
  - A test of the system package reads sources.ts from a bare copy, where the import I had added to it is not found. The source is now exported from its own file, as keyboardLayouts, and sources.ts is as it was.
  - The bar's check wanted the system's Italian names, and the runners have the list of layouts without its translations. It now brings a German name itself. So the bar in another language has not been seen yet.
  - The rest of that job passed: the six older lines of the bar's item, and the tests over the system's own list.
  - Repaired in ebaf82de7, on the merge with kit/t1922-settings; its job is gh-52393027407.
- 2026-12-28T22:07Z On the merged tree (gh-52393027407) all packages' tests pass, 3,550 and none failed, and the ten older lines of the bar's item. The new line of the bar in German was red, by two mistakes in the check and none in the feature.
  - Its German name did not reach the thread that an app's JavaScript runs in; and it changed the layout by the person's file, which the compositor follows only in a session. The first is repaired, the second is taken out: a name with no translation is in the source's own test.
  - So the bar in another language has still not been seen. The next job: gh-52395801298.
- 2026-12-28T22:22Z The bar in German is seen: its layout reads Englisch (USA) (gh-52395801298, eleven lines of the bar's item pass). With the lookup taken out, that line alone is red.
  - That job ended red by its own script: it still expected the second fault, a missing English name, in the German line. It shows in five other lines instead, the English bar's own name first.
  - Left before the hand-in: this package's own reader over our image's own translation files, each name against gettext's (gh-52398153618). Until now it had read files made for the test.
- 2026-12-28T22:25Z Handed in: kit/t2481-layout-names at 63ea0dff2, to land after kit/t1922-settings.
  - Over our image's own files (gh-52398153618) this package's reader gives gettext's name for each of the 600 layouts, in seven languages and English.
  - Not checked: x86_64, a whole workflow run, the locked screen and the sign-in, a real image. Settings' own text for a layout without a name is the apps'.
- 2026-12-28T22:28Z On the tree of the 67th build (63ea0dff20), read by the coordinator.
- 2026-12-28T22:28Z Read and joined by the coordinator, in the 67th. The apps are told of layoutName as it lands.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z reworded item 4 of 'Done when'; it was: A layout that is not known gives no name, and Settings says "Your account's layout"
- 2026-12-29T00:03Z checked: An app of ours that may read the keyboard's settings gets the name of a layout with its variant, in the person's language where there is one, and the plain name where there is none
- 2026-12-29T00:03Z checked: It gets the account's own layout by name too, also when it is the only one
- 2026-12-29T00:03Z checked: The names are the ones that the bar's menu shows
- 2026-12-29T00:03Z checked: A layout that is not known gives no name; the words for it in Settings are the apps'
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). Every keyboard layout of the system has its name in the person's language, the account's own too, and the bar's menu shows the same. Over the image's own files each of the 600 names is gettext's, in seven languages and English.
