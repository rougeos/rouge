---
id: T2223
title: Menu bar: the battery's menu
status: in-progress
owner: t2223-battery-menu
area: kit
created: 2026-12-27
updated: 2026-12-28T14:39Z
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
