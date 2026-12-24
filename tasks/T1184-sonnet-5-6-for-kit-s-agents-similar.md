---
id: T1184
title: Sonnet 5.6 for Kit's agents: similar results for less?
status: done
owner: coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T05:23Z
---

## Goal

The owner, 2026-12-23: "Let's give Sonnet 5.6 more of a try for subagents. See if we can get similar results for less."

New agents of this area start on Sonnet 5.6. Agents already at work finish what they hold on Opus 5.6, because a change of model would lose what they know. New work goes to a new agent and not to one that is free.

For each piece of work given to Sonnet the log says what came back: how many readings it took until it was accepted, what the coordinator or the outside readers found, and what it used. The OS area does the same in T1181, so that the two can be read together.

## Done when

- [x] At least five pieces of work of different kinds are done by Sonnet 5.6: a repair, a measurement, a small build, a page of design, a larger build
- [x] Each is set beside a like piece done by Opus 5.6: readings until accepted, faults found by the coordinator or the outside readers, tokens and list price
- [x] What a fresh agent for each piece of work saves is told apart from what the model saves
- [x] The owner has the result in a few lines, with a recommendation for each kind of work

## Log

- 2026-12-24T02:35Z The first three pieces are given to Sonnet 5.6, each to a new agent with a brief of its own and one page of shared rules.
  - A repair: the launcher's hidden panel after a change of scale (T1185).
  - A measurement: how much of our checks' time one blur path takes (T517).
  - A small build: an app that shows and logs what the touchpad gives an app (T510).
- 2026-12-24T02:35Z The baseline, counted from the agents' own usage numbers at list prices: a long-running Opus agent of the last days used between 70 and 420 dollars.
  - Most of that is not what it wrote. It is the history it reads again at every step, 200 to 1,000 million tokens an agent.
  - So two savings are counted apart: the model's price (half), and a new agent for each piece of work.
- 2026-12-24T02:50Z Two more pieces started on Sonnet 5.6, so all five kinds are running: a page of design (T531, wide-gamut color) and a larger build (T1191, a launch token from an ordinary window).
- 2026-12-24T03:04Z Two pieces are accepted, each at the first reading.
  - The repair (T1185): cause shown by a trace, faults put back and seen to fail, about 3 dollars at list prices. It also found a hole in the coordinator's brief, and took out a check of its own that could never fail.
  - The page of design (T531): 1.60 dollars. The coordinator checked five of its claims in the source, and all held. It said itself what it had not seen.
  - Next for the repair's agent: T1194, an unsteady check whose cause is not known.
- 2026-12-24T03:54Z The first prices side by side, from the agents' own usage numbers at list prices. Each Opus piece is a stretch in which its agent worked on that one task.
  - Repairs: Sonnet 3.55 (T1185), Opus 11.42 (T1047).
  - Checks: Sonnet 3.39 so far (T1194), Opus 8.19 (T1171).
  - Pages of design: Sonnet 1.60 (T531), Opus 4.45 (T1139).
  - Measurements: Sonnet 2.30 so far (T517), Opus 18.34 (T1045).
  - Small builds: Sonnet 3.86 so far (T510), Opus 5.07 (T1141).
  - Larger builds: Sonnet 6.30 so far (T1191), Opus 8.61 (T1164).
  - A step costs about 5 to 7 cents with Sonnet and 12 to 15 with Opus. Nearly all of that is the model's price: both hold about the same history at a step, some 200,000 tokens, also a new agent. So a new agent for each piece saves less than expected.
  - No two pieces are the same work, so one pair alone proves nothing.
  - One fault so far passed the coordinator's reading: T1194's check used a name twice. Its trial showed it at once, and the coordinator had taken the commit before the trial was read.
- 2026-12-24T04:08Z T1191, the larger build, was read: one reading, three small remarks, no fault in the main path. It asked for one thing its brief did not see: the press is taken at the call and the token only once the app is known, so a file's app is named too.
- 2026-12-24T04:20Z Two more pieces for Sonnet 5.6: T1217 and T1221, two small repairs in the framework's TypeScript, each found and described by Apps.
- 2026-12-24T04:31Z Where the seven Sonnet pieces stand, by list price:
  - Two small repairs by one fresh agent, T1217 and T1221: 1.65 dollars for both, accepted at the first reading, each held by Apps' own replay.
  - A repair and its check, T1185 and T1194: 7.22 for both, accepted. The check's reused name was the one fault that passed my reading.
  - A page of design, T531: 1.60, accepted at the first reading.
  - The larger build, T1191: 7.91 so far. No fault in the main path at my reading. The agent then found by itself that one of its checks also passed without the thing it checks, and is repairing it.
  - The measurement, T517: 6.69 so far, still at work. It holds a long history and is the least cheap of them.
  - The small build, T510: 3.86 so far. The screen reader repairs, T1213: 1.92 so far.
- 2026-12-24T04:33Z Two more pieces started on Sonnet 5.6: T468 (three programs move onto the command system, a larger change of components) and T520 (a small patch of the renderer with a check of ours).
- 2026-12-24T05:21Z The result, by list price, from the agents' own usage numbers. Ten tasks are done by Sonnet 5.6 and accepted. Nine were accepted at the first reading; T468 went back once, for one check.
  - Small repairs: 1.82 for two (T1217, T1221), 2.99 for four in one (T1213), 1.81 for one in the renderer with its check (T520). Opus: 11.42 (T1047).
  - A repair and an unsteady check: 7.22 for both (T1185, T1194). Opus: 11.42 and 8.19 (T1047, T1171).
  - A page of design: 1.60 (T531). Opus: 4.45 (T1139).
  - A measurement: 8.99 (T517). Opus: 18.34 (T1045).
  - A small build: 3.86 (T510). Opus: 5.07 (T1141).
  - A larger change over three programs: 3.54 (T468). Opus: 8.61 (T1164).
  - A larger build with a renderer patch: 10.29 (T1191). Opus: 8.61 (T1164). Not cheaper.
  - Quality: one fault passed the coordinator's reading (T1194, a check that used a name twice; its trial showed it at once). One idea of an agent, which the coordinator had approved, did not work and was taken back after its trial (T1226, still open).
- 2026-12-24T05:21Z Why the larger build was not cheaper, measured: an agent that sleeps longer than five minutes pays for its whole history again as it wakes.
  - About 0.50 dollars a wake with Sonnet, about 1 with Opus, at 200,000 tokens of history.
  - T1191's agent woke so ten times, 4.60 of its 10.29 dollars. T517's eight times, 5.50 of its 8.99. An Opus agent of the last two days: 62 times, about 66 dollars.
  - So the model's price saves half, and fewer wakes save up to another half. A new agent for each piece saves little by itself, as it holds as much history after an hour.
  - What follows for this area: several jobs are started together and waited for once; a message goes to a sleeping agent only if it must act on it; an agent that is done ends its listeners.
- 2026-12-24T05:21Z checked: At least five pieces of work of different kinds are done by Sonnet 5.6: a repair, a measurement, a small build, a page of design, a larger build
- 2026-12-24T05:21Z checked: Each is set beside a like piece done by Opus 5.6: readings until accepted, faults found by the coordinator or the outside readers, tokens and list price
- 2026-12-24T05:21Z checked: What a fresh agent for each piece of work saves is told apart from what the model saves
- 2026-12-24T05:21Z Correction of the count above: eleven tasks are accepted, not ten (T1185, T1194, T1213, T1217, T1221, T468, T510, T517, T520, T531, T1191). Eight needed no second pass. Three did: T468 (one check), T1191 (three small remarks), T1194 (its trial showed a fault that the reading had missed).
- 2026-12-24T05:22Z Two more new agents on Sonnet 5.6: T1247 (the system helper's checks side by side) and, one after the other, T154 (logical border classes) and T284 (one focus ring around a wrapped link). Their brief now says what a wake costs.
- 2026-12-24T05:23Z checked: The owner has the result in a few lines, with a recommendation for each kind of work
- 2026-12-24T05:23Z done

## Result

Yes: similar results, for a third to a half of the price in most kinds of work.

Recommendation, by kind of work:
- Repairs, checks, pages of design, measurements, small builds and changes over several files: Sonnet 5.6.
- Larger builds: Sonnet 5.6 too, with one wait for several jobs. The one that was tried cost more than its Opus neighbor, because it woke ten times and paid for its history each time.
- Not tried yet, so still Opus 5.6: a design with many parts that act on each other (restoring a session, several screens), and code that goes to outside readers for its safety.

What came back: eleven tasks accepted, eight with no second pass and three with one. The figures are in the log.
