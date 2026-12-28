---
id: T1866
title: Menu bar: the clock can miss a minute's turn while the bar starts
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-27
updated: 2026-12-28T22:39Z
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
- [ ] After a wake from sleep the clock is right at once, not up to a minute later

## Log

- 2026-12-27T00:45Z checked: A minute that turns between the bar's first drawing and its listening is not missed: seen red with the old code and green with the repair, on both processor types
- 2026-12-27T00:45Z checked: The check's second bar has a home folder of its own, so that it does not wait for the first one's database
- 2026-12-27T00:45Z Read red without the repair and green with it, twice each, on arm64 (52030758610) and x86_64 (52030765202); the clock's change alone is enough, the second home folder takes away the five seconds' wait. On main in c2607f420. What is left is the clock right after a wake.
- 2026-12-28T22:32Z assigned: t061-frost
- 2026-12-28T22:34Z started
- 2026-12-28T22:39Z The compositor's word of a wake reached no program of the desktop: it is now a count in the state line of the piece that has the bar ("wakes"), as the coordinator agreed.
  - The menu bar's clock looks again at each, and its timer for the next minute is set anew. On kit/t1866-wake, 8202a8d401. Its checks run on hosted runners now.
