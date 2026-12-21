---
id: T267
title: Sidebars bounce when their rows fit, and the Tasks app's list too
status: done
owner: kit coordinator
area: kit
created: 2026-12-21
updated: 2026-12-21T01:41Z
---

## Goal

Owner, 2026-12-21: 'The sidebar of the tasks apps (and sidebars in general), should bounce scroll even when there's no overflow.' and 'Same for the tasks list.'

## Done when

- [x] Sidebar stretches under a drag and springs back when its rows fit, by default
- [x] The Tasks app's list does the same
- [x] On main with a green run

## Log

- 2026-12-21T01:16Z started
- 2026-12-21T01:16Z Sidebar's shouldBounce is now on by default (it existed, off); the Tasks app's list takes bounce-always-y; the two docs that stated the default are updated.
  - This is also AppKit's default (a scroll view whose content fits stretches under a two-finger drag; kit/docs/scrolling.md).
  - List and Table keep their default, off: the owner asked for sidebars and this list. Read from the reopened Tasks app's own tree: both tasks-sidebar-list and tasks-list-list carry bounce_y.
- 2026-12-21T01:16Z checked: Sidebar stretches under a drag and springs back when its rows fit, by default
- 2026-12-21T01:16Z checked: The Tasks app's list does the same
- 2026-12-21T01:41Z checked: On main with a green run
- 2026-12-21T01:41Z done

## Result

On main as c981ea5b (run 50706418023 green): Sidebar bounces when its rows fit, by default; the Tasks app's list too. Read from the running Tasks app's tree.
