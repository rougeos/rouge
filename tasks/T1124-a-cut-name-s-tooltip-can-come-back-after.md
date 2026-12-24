---
id: T1124
title: A cut name's tooltip can come back after the pointer has left, and stays
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-24
updated: 2026-12-24T05:05Z
parent: T861
---

## Goal

A long name that is cut shows whole in a tooltip after 200 ms under the pointer (T861). When the pointer leaves at just that moment, the tooltip can come up again and then stays on the screen.

The timer is cleared only when React cleans up, a moment after the tooltip was hidden. If it fires in between, it shows the name again at the old place.

Shown on a hosted machine: with the timer made very short, it stayed in 34 of 40 rounds, and in none of 40 with the timer cleared on leaving. As shipped it is rare: none of 160 rounds. One full run met it on 2026-12-23.

## Done when

- [x] The timer is cleared as the pointer leaves, and a check fails without it
- [x] The other timers of tooltips and hover popovers are read for the same gap

## Log

- 2026-12-24T00:07Z started
- 2026-12-24T00:10Z Repaired in f862ddbc9 on kit/t1124-tooltip-stays, from kit/joint-f0: the timer is cleared as the pointer leaves. It is the timer that looks again every 200 ms while the tooltip shows, not the one it opens by (700 ms).
  - A plain check with a mocked clock ends the timer in that gap: 2 of its 3 cases fail each time without the line, all pass with it. The package's plain tests: 163 pass. No type error.
  - The other hover timers, read, and the two controls with a timer of their own tried in the same way:
  - Tooltip: no such gap, in either order.
  - The submenu has its mirror: if its timer opens it and the pointer goes to another row before that is drawn, it stays open beside the other row's highlight until the pointer enters a third.
  - The now-playing panel sets itself right at the next render. The notification banner's timer runs once. The others do not depend on the pointer.
  - In a real window: gh-51470404187.
- 2026-12-24T00:12Z checked: The timer is cleared as the pointer leaves, and a check fails without it
- 2026-12-24T00:12Z checked: The other timers of tooltips and hover popovers are read for the same gap
- 2026-12-24T00:12Z In a real window (gh-51470404187, arm64): truncate-middle and cut-text-layout, 40 pass, 0 fail.
- 2026-12-24T00:12Z blocked: finished, waits for the landing (kit/t1124-tooltip-stays, f862ddbc9)
- 2026-12-24T00:15Z started
- 2026-12-24T00:18Z The submenu's repair, a second commit as the coordinator asked: 907ef7734 on kit/t1124-submenu, on top of 5eb6dc32d (T760 and T769 change the same file).
  - The handlers read which submenu is open from the last render. They read it now from a ref that is set together with the state.
  - The check, menuList.test.mjs, is of the same kind. 3 of its 4 cases fail each time without the repair, and one of them is new to me: the pointer comes back to a row as its submenu closes, and the row stayed dark.
  - The package's plain tests: 164 pass. No type error. The menus' parts in a real window: gh-51471697484, which has to build the module first.
- 2026-12-24T00:31Z The submenu's repair in a real window (gh-51471697484, arm64): 238 pass, 0 fail, over main, menus, menu-ring, menu-exit and settled.
  - Not judged: overlay-surfaces and shell-menus. They need the compositor, which this job did not have. The joint tree's full run has it.
- 2026-12-24T00:31Z blocked: finished, waits for the landing: the second commit is 907ef7734 on kit/t1124-submenu
- 2026-12-24T05:05Z done

## Result

On main in 2e5e0c6ee; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS).
