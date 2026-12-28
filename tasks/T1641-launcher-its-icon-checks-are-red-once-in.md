---
id: T1641
title: Launcher: its icon checks are red once in a hundred runs
status: in-progress
owner: t2386-drawn-icons
area: kit
created: 2026-12-26
updated: 2026-12-28T17:13Z
---

## Goal

Two lines of the launcher's check about icons are red now and then on hosted runners, on branches that do not touch the launcher.

- launcher.icons.in-the-first-picture-of-the-results: once in 131 readings since 24 December. After typing p, none of the eight rows had its icon in the first picture, and nothing was being read at that moment.
- launcher.icons.two-frames-a-letter: once in 79. The letter c took three frames instead of two.

Either the check is too strict for a slow machine, or a person now and then sees rows without icons for a moment. The first is a repair of the check, the second of the launcher.

## Done when

- [ ] The cause of each is known, shown by a trial in which it can be made to happen
- [ ] The launcher or the check is repaired, and the line still fails when the icons are not read ahead

## Log

- 2026-12-28T17:06Z assigned: t2386-drawn-icons
- 2026-12-28T17:06Z Seen on the private build machine in 9 of 12 runs of the one step (t2414-reader-press): the reading ahead stops after the first page's icons and goes on only when the panel is opened or a letter is typed. So it is the launcher and not the check. Given to t2386-drawn-icons, the cause first.
- 2026-12-28T17:06Z started
- 2026-12-28T17:08Z A candidate for the cause, read from the code and not proven yet: the launcher and the row of open apps (shell-switcher, T2208, on main since this morning) are parts of one program and read ahead through one store (appIcons). It holds one list: a call takes the place of the one before, whoever made it.
  - The launcher calls about 1 s after its panel is made, for 48 points; the switcher 2 s after its start, for 96. If the switcher comes second, the launcher's reading ends where it is, until a "closed" starts it again. The check counts 48 points alone, so it sees nothing being read.
  - That would be no lost wake-up: each reading's end begins the next, with no frame and no timer.
  - A job on the private machine is to show it: as it is; the switcher a second later (always red?); never (never red?); and first, where its own icons would be cut short.
  - It cannot explain the one red of 24 to 26 December, which is older than the switcher.
- 2026-12-28T17:08Z A candidate for the cause: the launcher and the row of open apps read ahead through one list, and the later call takes the earlier one's place. It is tried in both orders on a hosted runner.
- 2026-12-28T17:13Z The repair is written, not committed and not proven in the running program: each reader has a list of its own in the one store, by its name; the same picture at the same size is still read once; one that stops ends its own list alone.
  - Found on the way: a later call did more than stop the earlier one, it also let go of the pictures that one had. So after the switcher's call the launcher lost the icons it had already read as well, and the other way round at each closing of the launcher.
  - Since when: T2208 came to main at 1ffd554bc on 28 December, with the desktop's 56th version.
  - Other places: only these two read ahead. The dock shows its icons and reads none ahead. Files' pictures have a queue for each view and do not use this store.
  - Plain tests: components and the two parts 277 of 277; each of five faults is caught, the old single list among them.
  - Trials on hosted runners: gh-52344177183 (the cause, both orders) and gh-52344790629 (the repair, both orders, and four faults).
  - The two reds of 24 to 26 December are older than the switcher and need causes of their own: a sweep of the check's two fixed waits is next.
