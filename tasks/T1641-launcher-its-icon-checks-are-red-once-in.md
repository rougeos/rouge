---
id: T1641
title: Launcher: its icon checks are red once in a hundred runs
status: in-progress
owner: t2386-drawn-icons
area: kit
created: 2026-12-26
updated: 2026-12-28T17:31Z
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
- 2026-12-28T17:24Z gh-52344177183 (c1ff2dc00, before the repair, Linux arm64), the switcher's call moved in time: as it is, green 4 of 4 on this runner; never, green 4 of 4; a second later, red 4 of 4 in one line; before the launcher's, red 3 of 3 in two lines.
  - So the switcher's reading does turn the check red, and without it nothing does. It is not the whole proof: in all 15 runs the launcher had read its own 60 in time, so this is not yet the stop seen on the private machine, and my script did not name the red lines.
  - Next: the switcher's call made straight after the launcher's, by order and not by time, with every red line named. The branch stands on the 64th (642944739).
- 2026-12-28T17:30Z The repair, tried on a hosted runner (gh-52344790629, arm64, the repair as a patch on c1ff2dc00): green in both orders.
  - The switcher's call first: 4 of 4. The launcher's first, the switcher's 3 s after its start: 4 of 4. As it is: 4 of 4. Each run 7 passed, 0 failed, with 61 icons read at 48 px and 61 at 96 px.
  - With a fault put in, the check is red each time (one run a fault):
  - one list for all, the switcher first: its icons end at 40 of 60 (`the-row-of-apps-has-its-own-too`), and the launcher's are read anew;
  - one list for all, the launcher first: 0 of 60 at 96 px;
  - the launcher reads none ahead: 5 lines red (17 of 60 read);
  - the switcher reads none ahead: 2 lines red.
  - Still running: the cause without the repair, both orders, with every red line named (gh-52347947767), and the check's own waits (gh-52346894295).
- 2026-12-28T17:31Z Kit coordinator: the repair is read and accepted for the 65th build. The cause: two parts of one program read icons ahead through one list, and each call let go of the other's.
