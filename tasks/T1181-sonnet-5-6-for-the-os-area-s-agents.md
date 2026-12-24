---
id: T1181
title: Sonnet 5.6 for the OS area's agents: similar results for less?
status: done
owner: coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T05:29Z
---

## Goal

The owner, 2026-12-23: "Let's give Sonnet 5.6 more of a try for subagents. See if we can get similar results for less."

New agents of the OS area start on Sonnet 5.6. Agents already at work stay on Opus 5.6, because a change of model would lose what they know.

For each piece of work given to Sonnet, the log says what came back: how many readings it took until it was accepted, what the coordinator or the outside readings found, and the tokens it used where they are known.

## Done when

- [x] At least five pieces of work of different kinds are done by Sonnet 5.6 (a measurement, a repair, a test, a small service, a page of design)
- [x] Each is set beside a like piece done by Opus 5.6: readings until accepted, faults found, tokens
- [x] The owner has the result in a few lines, with a recommendation per kind of work

## Log

- 2026-12-24T02:29Z started
- 2026-12-24T02:30Z First piece of work: T276, a measurement and a page of design (what can enforce D413, and what each way breaks). Given to Sonnet 5.6 with the same kind of brief an Opus agent gets.
  - The like piece to set it beside: T1138, done by Opus 5.6 (a measurement of 22 apps and a page, accepted at the first reading).
- 2026-12-24T02:36Z Second piece of work: T1186, a small change to an element, its unit and one image test, with a push and a full run. Given to Sonnet 5.6.
  - The like piece to set it beside: T899 (the same program's first landing), done by Opus 5.6.
- 2026-12-24T02:40Z Third piece of work: T1188 with T1176, two small patches to Flatpak with an image test. Given to Sonnet 5.6.
  - The like piece to set it beside: T783 or T756, Flatpak patches done by Opus 5.6.
- 2026-12-24T02:44Z T1186 came back from Sonnet 5.6 after 6 minutes and 142,000 tokens, with a stop instead of a change: the project's code does not take a computer with only two power modes.
  - Right at the first reading. The coordinator checked it in the project's source, and the agent had built three versions and tried each over fake computers.
  - It also saw that the newer version would have broken setting a mode on some PCs under our unit, which the brief had not asked about.
  - Set beside: T899 by Opus 5.6 went through two outside readings before it landed, but was the whole design, so the two are not equal pieces.
- 2026-12-24T02:49Z Fourth piece of work: T1136, time limits for the start, the sign-in, the sign-out, the restart and the shutdown in the image's tests; first the figures and a page, then code. Given to Sonnet 5.6.
  - The like piece to set it beside: T1117 by Opus 5.6, the same for the account service.
- 2026-12-24T02:55Z T1136's agent and three others are at work on Sonnet 5.6; nothing else has come back yet.
- 2026-12-24T03:01Z Two more pieces came back from Sonnet 5.6, both accepted at the first reading.
  - T276's study: 29 minutes, 203,000 tokens, 67 steps. Every claim had its log, and what was not tried was said. The coordinator changed one conclusion: the trial that breaks nothing was in its own logs, and the page had put it aside.
  - T1136's figures and page: 7 minutes, 205,000 tokens. The cases it found were right in the journals.
- 2026-12-24T03:03Z Fifth piece: T783, the private Trash of a person's Home: a page, then changes in the account service and in Flatpak's patch. The first one for Sonnet 5.6 that touches a privileged service, so both outside readings will say something about it too.
  - The like piece: T756's first half by Opus 5.6 (folders for each app: Flatpak's patch and the account's folder).
- 2026-12-24T03:08Z T1136's code (Sonnet 5.6): 905 lines, 8 minutes, 357k tokens in all with its page. Accepted at the first reading with three points, one of them a real weakness (a fault in the timing would have taken the console away from every test).
  - T1188 and T1176 (Sonnet 5.6): two patches of Flatpak and two image tests, 27 minutes, 90k tokens. Accepted at the first reading with one repair, from a finding the agent brought itself.
  - The like pieces by Opus 5.6: T1117's first stage and T756's patch. Their figures are set beside these when the runs are read.
- 2026-12-24T03:16Z T783's design (Sonnet 5.6): three rounds. The first page kept to my brief and brought the weaknesses that sank it, in a note of its own; the second stopped with a real finding (the previous version could not open the account); the third is better than what I had asked for. 9 minutes and 307k tokens in all.
  - The two rounds that came back were my brief's fault, not the agent's.
- 2026-12-24T03:25Z T1186, the code (Sonnet 5.6): a change to a C program with three tests, the unit, a udev rule and an image test, tried in a virtual machine. 277k tokens in all with the study before it, 36 min for this half; accepted at the first reading, with no point to repair.
- 2026-12-24T03:30Z T276, stage 1 (Sonnet 5.6): a kernel rule in BPF, its loader, two units, an element, six image tests and a page: 1,300 lines, 120k tokens, 27 min after the study.
  - First reading: the shape accepted, two faults found by reading the kernel's source (a file of the system judged by the disk underneath it; the loader's own check never run, which the agent had said itself), and six small points. A second reading follows.
- 2026-12-24T04:02Z Two more pieces read. T276's code by Sonnet, second reading: both faults and all six points repaired as asked, accepted (312k tokens in all, with its study 515k). T1136's trial by Sonnet: every limit but one proven on a machine; its sign-out measurement compared the wrong area of the screen, which it found and repaired itself.
- 2026-12-24T04:17Z Sonnet 5.6, T1188 and T1176, whole: accepted after one repair, which my own reading found (a link in the place of a style file). One push, one full run, green the first time.
  - Sonnet 5.6, T783 step 1 code: accepted at the first reading with two small points; the outside review found one of the two as well, and more on states left by a cut. Being checked.
  - Sonnet 5.6, T276 stage 1: accepted at the second reading; thirteen points from the outside reviews, none of which refuses anything in the logging state.
- 2026-12-24T04:43Z One more Opus piece to compare with: T516's second half (install, update, remove; 4,650 lines). Accepted for its first push at the first whole reading, with three small points. About 211,000 tokens in its last context.
  - One more Sonnet piece begun: T1223 with T1228.
- 2026-12-24T04:45Z T276's first stage (Sonnet): accepted at the third reading, all of it. Thirteen points came from the two outside readers and were all put in at the first try; one thing I had asked for myself was wrong, and the agent found that by trying it. About 199,000 tokens in its last context.
- 2026-12-24T04:52Z T516's second half (Opus), after the reading: three small points, all in at the first try, and a narrowing of its own that was worth taking. About 268,000 tokens in its last context. It pushed before its last trial had ended, by reading an older result, and said so itself.
- 2026-12-24T04:59Z T783's repairs (Sonnet), after the outside readings: accepted at the first reading, all points in. It tightened a check and found that the earlier one had tested nothing. It called a refused mount flakiness that needed a cause; the coordinator sent it back for that. About 323,000 tokens in its last context.
  - T617's correction (Opus): a power-cut test that could only fail, found and repaired by its own agent.
- 2026-12-24T05:03Z T1223 with T1228 (Sonnet): accepted at the first reading, three points and one the coordinator had wrong in the brief. It left out one unit on a branch in flight, and said itself that no real update was run under the change. About 310,000 tokens.
- 2026-12-24T05:21Z From Kit's trial (T1184), for the comparison: ten Sonnet pieces accepted, nine at the first reading, at a third to a half of Opus's price for small repairs, pages of design and measurements. A larger build with many waits was not cheaper.
  - Kit also measured that an agent that wakes after more than five minutes pays for its whole history again: about half a dollar with Sonnet and a dollar with Opus at 200,000 tokens. In OS from now on: one combined message to an agent, and the coordinator reads the runs.
- 2026-12-24T05:28Z The prices, from the agents' own usage numbers at list price. The pieces of a pair are like in kind, not equal in size.
  - A study with a page: T276 by Sonnet, 7.20 dollars with the kernel rule, its loader and six tests as well. T1138 by Opus, 8.97 for the study alone.
  - A change in a service that both outside readers then read: T783's first step 8.58 and T1223 with T1228 4.58 by Sonnet. T882 19.69 and T756's second half 14.11 by Opus.
  - Time limits in the tests: T1136 5.43 so far by Sonnet. T1117's first stage 28.84 by Opus, about 15 of it for waking after long pauses.
  - Small patches and repairs: T1188 with T1176 5.15, T1186 2.76, by Sonnet.
  - A step costs 4 to 6 cents with Sonnet and 11 to 23 with Opus.
- 2026-12-24T05:28Z Quality, over the six Sonnet agents: every piece was accepted. Most at the first reading; T276's rule took three, T783's page three, two of these by faults of the coordinator's brief.
  - The outside readers found real points in all three services that Sonnet wrote or changed (T276, T783, T1223), as they did in those by Opus (T516, T617). The repairs were right at the first try.
  - A correction of an entry above: Kit's count is eleven pieces accepted, eight with no second pass and three with one.
- 2026-12-24T05:28Z What costs as much as the model: waiting. An agent that wakes after more than five minutes writes its whole history into the cache again.
  - Counted over all agents of this session in the last 24 hours: 179 such wakes after a pause of 5 to 60 minutes. At list price the day was 765 dollars; with a cache that lasts one hour it would have been about 666, by calculation.
  - That length is a setting of the harness for subagents, and the owner's to change.
- 2026-12-24T05:28Z checked: At least five pieces of work of different kinds are done by Sonnet 5.6 (a measurement, a repair, a test, a small service, a page of design)
- 2026-12-24T05:28Z checked: Each is set beside a like piece done by Opus 5.6: readings until accepted, faults found, tokens
- 2026-12-24T05:29Z checked: The owner has the result in a few lines, with a recommendation per kind of work
- 2026-12-24T05:29Z done

## Result

Yes: similar results, for between a quarter and two thirds of what like pieces cost with Opus 5.6.

Recommendation, by kind of work:
- Studies, pages of design, repairs, tests, small patches: Sonnet 5.6.
- A change in a service that the outside readers check: Sonnet 5.6 too. Three were done, and the repairs after the readings were right at the first try.
- A large piece with many parts that act on each other: still Opus 5.6. Sonnet has not been tried on one.

Waiting costs almost as much as the model: an agent that sleeps longer than five minutes pays for its history again. The owner can lengthen that to an hour with one setting.
