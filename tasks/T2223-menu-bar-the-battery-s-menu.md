---
id: T2223
title: Menu bar: the battery's menu
status: in-progress
owner: t2223-battery-menu
area: kit
created: 2026-12-27
updated: 2026-12-28T15:43Z
parent: T193
---

## Goal

The battery stands in the bar, and pressing it does nothing. D210 gives it a menu: how much is left, whether it charges, for how long.

The page is `kit/design/status-items.md`, section 4.3. Power modes and the apps that use most are later parts: the base has neither yet.

## Done when

- [ ] Pressing the battery opens a menu: the charge, the power source, the time left or until full
- [ ] Nothing is shown that the computer does not know: no power modes before the base has them, no list of apps before it is measured
- [ ] The look is right by the owner's word; checks against a stand-in, then tried on an image

## Log

- 2026-12-27T23:38Z From T1864: the battery's value moves into the desktop's database with this task. The power service is its one source, for the bar's item too, which today reads the kernel's files once a minute by itself.
  - Where there is no power service the battery is not known, and the bar shows none: no second reading of its own.
- 2026-12-28T14:33Z assigned: t2223-battery-menu
- 2026-12-28T14:34Z started
- 2026-12-28T14:34Z Started on kit/t2223-battery-menu from kit/joint-62-main. Reading how the network and Bluetooth menus and the sound database value are built.
- 2026-12-28T14:39Z Built on kit/t2223-battery-menu (not yet run): the bar's battery opens a menu; the value is in the desktop's database with the power service as its one source; the lock screen reads the same service; the kernel-file reader is deleted.
  - Waiting for t2222's Settings page commit and t2200's 'is installed, open it' so that Settings opens on the battery page.
- 2026-12-28T14:41Z Job gh-52317707938 (clean build: typecheck, npm test, translations, parts menubar, lock, column, bluetooth-tile, notices) started for 377edb7a2. Faults follow in a second job once it is green.
  - For the owner to look at later (canvas group Desktop/Battery): the menu's first row is 'Battery' with the percentage at its end, in the faded form of the other info rows; no level bar (the design's M7 does not exist); the wording 'About 5 h 10 min Left', '2 h Until Full', 'Fully Charged', 'Not Charging'; 'Charging' alone where no time is given.
- 2026-12-28T15:02Z Job gh-52317707938: typecheck green; npm test 3169 pass, 1 fail (my new shell-db test lacked an import); column 21/0 (1 unjudged: no probe-client), bluetooth-tile 4/0, notices 44/0; menubar 60/2 (the check looked for the wrong id); lock 17/1 (the battery check saw no change: not yet known whether the lock shows the battery there). Second job gh-52321418971 runs menubar, lock and the database test.
- 2026-12-28T15:43Z Merged the 63rd's content (8f2aa4d65) into kit/t2223-battery-menu. One function now cleans names from outside: sound uses the player's clean(), so U+061C goes there too; the battery shows no device name. Head 0114cbac7, checked in hosted job gh-52328838904 (result to follow).
