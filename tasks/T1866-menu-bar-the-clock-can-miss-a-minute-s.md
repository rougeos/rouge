---
id: T1866
title: Menu bar: the clock can miss a minute's turn while the bar starts
status: done
owner: t061-frost
area: kit
created: 2026-12-27
updated: 2026-12-29T03:19Z
parent: T430
---

## Goal

The whole run of the joint tree 34 (52027175067) had one red line on x86_64: `menubar.clock-follows-the-zone`. The second bar still said 12:02 three seconds after 12:03 had begun.

Two things met.

- The clock reads the minute at its first drawing and begins to listen for the next one only afterwards. A minute that turns in between was missed, and the bar was a minute late until the next turn.
- The check runs two of the desktop's programs on one home folder. Since the notices have a database (T1781), the second one stands still for five seconds at its start, waiting for a file that is one program's alone. On a real desktop there is one program, so this wait does not happen there.

Known beside it, and written in `minute.ts`: after a sleep the clock may show the minute of the sleep for up to a minute. The compositor now says when the computer wakes, so that can end too.

## Done when

- [x] A minute that turns between the bar's first drawing and its listening is not missed: seen red with the old code and green with the repair, on both processor types
- [x] The check's second bar has a home folder of its own, so that it does not wait for the first one's database
- [x] After a wake from sleep the clock is right at once, not up to a minute later

## Log

- 2026-12-27T00:45Z checked: A minute that turns between the bar's first drawing and its listening is not missed: seen red with the old code and green with the repair, on both processor types
- 2026-12-27T00:45Z checked: The check's second bar has a home folder of its own, so that it does not wait for the first one's database
- 2026-12-27T00:45Z Read red without the repair and green with it, twice each, on arm64 (52030758610) and x86_64 (52030765202); the clock's change alone is enough, the second home folder takes away the five seconds' wait. On main in c2607f420. What is left is the clock right after a wake.
- 2026-12-28T22:32Z assigned: t061-frost
- 2026-12-28T22:34Z started
- 2026-12-28T22:39Z The compositor's word of a wake reached no program of the desktop: it is now a count in the state line of the piece that has the bar ("wakes"), as the coordinator agreed.
  - The menu bar's clock looks again at each, and its timer for the next minute is set anew. On kit/t1866-wake, 8202a8d401. Its checks run on hosted runners now.
- 2026-12-28T23:00Z Two faults of the new checks themselves, repaired in 3b3a4a8779: the compositor's step had no login service to hear, and the bar's read the clock's name where it opens the column, not its words.
  - Green on arm64 since. The compositor: a sleep is no wake, the wake is told while the screen is locked, two in a row are both counted, and no other piece is told (gh-52403224385).
  - The bar: right 0.03 s after a wake that changed the minute, the next minute 0.08 s after its start, right after two wakes within a second, and nothing drawn at a wake in the same minute (gh-52403303449).
  - Still running: x86_64, and the faults put back.
- 2026-12-28T23:03Z The compositor's half is proven on both processor types, with the repaired checks (3b3a4a8779).
  - Clean: gh-52403224385 (arm64) and gh-52403266544 (x86_64), 629 unit tests and 86 checks each.
  - Faults, gh-52403286808: a wake that is not heard, a wake that is not told, and a count told to every piece; each turns its own checks red.
  - The bar's faults and its x86_64 run are still going (gh-52403365719, gh-52403345508).
- 2026-12-28T23:11Z The bar's half is proven too: 78 checks of its part on arm64 (gh-52403303449) and x86_64 (gh-52403345508); right 0.03 s after a wake, the next minute 0.08 s after its start.
  - Faults, gh-52403365719, each red by the check that is meant for it:
  - a wake the bar does not hear: right at a wake, the minute after it, two wakes within a second
  - the timer left as it was: the minute after a wake
  - the first count taken for a wake: the first count is no wake
  - a wake that always draws: a wake in the same minute draws nothing
  - With the compositor's three (gh-52403286808) all seven were caught after the repair of the checks. The branch is in the 68th's tree (d28fd957b0).
- 2026-12-28T23:11Z checked: After a wake from sleep the clock is right at once, not up to a minute later
- 2026-12-28T23:24Z Read by the coordinator and in the 68th's joint tree (kit/joint-68).
- 2026-12-29T01:04Z Nothing left on my side: `kit/t1866-wake` d28fd957b0 is in kit/joint-68, and the task waits for that tree's landing.
- 2026-12-29T01:47Z blocked: Done; waits for the landing of the desktop's 68th build alone.
- 2026-12-29T03:19Z done

## Result

The menu bar's clock is right as soon as the computer wakes.
On main with the desktop's 68th build (fbf812412d), whose whole run was read on arm64, x86_64 and macOS.
