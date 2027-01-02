---
id: T2103
title: Hacker News: read once a day for what helps us
status: in-progress
owner: t-daily-news
area: os
created: 2026-12-27
updated: 2027-01-02T09:56Z
blocked: The next reading is on 2026-12-31.
---

## Goal

Hacker News is read once a day for projects and information that help our work, in every area.

Owner, 2026-12-27, in chat: "Also, let's make sure to check hacker news daily for projects/info that could be useful to what we do."

The rule stands in `agents/coordinators.md`. One agent reads for all areas; the OS coordinator starts it and passes on what it found.

- What helps goes into the task it helps, or becomes a task, or goes to the area's coordinator.
- The day's report names it in a line or two.
- Nothing is posted there, and nothing about us goes into a request.

## Done when

- [x] The rule is in agents/coordinators.md and in AGENTS.md
- [x] The first reading, of the last three days, is judged and passed on to the areas
- [x] A second day's reading was done from the written rule alone

## Log

- 2026-12-27T15:08Z started
- 2026-12-27T15:08Z checked: The rule is in agents/coordinators.md and in AGENTS.md
- 2026-12-27T15:09Z First reading done: 179 stories of the last three days.
  - Five finds: user systemd units as a place to persist (for the sign-in list, T108), small local models' measured gap (T2096), Asahi 7.4 trackpad, speaker and scaler work (Mac), a model read of third-party diffs at each pin move (from the Debian anacron backdoor), dav1d 1.6.0 (T1693).
  - Nothing for the security notes.
- 2026-12-27T15:11Z checked: The first reading, of the last three days, is judged and passed on to the areas
- 2026-12-27T15:11Z The first reading is judged and passed on: T114, T1693, T2096 and, for the Mac, the three points of Asahi's report on Linux 7.4.
- 2026-12-27T16:58Z blocked: The next reading is tomorrow's, from the written rule alone (item 3).
- 2026-12-27T21:06Z unblocked
- 2026-12-27T21:06Z blocked: The next reading is on 2026-12-28.
- 2026-12-28T07:57Z unblocked
- 2026-12-28T07:57Z Daily reading of 28 December started.
- 2026-12-28T07:59Z Reading of 28 December done: 40 unseen stories, 9 articles read. Two finds: a third-party report on what a vendor's desktop app and command-line tool report about the computer (T082), and Apple M4 Max power figures that need longer measurements (T2274). One further item went to the OS coordinator directly.
- 2026-12-28T08:00Z checked: A second day's reading was done from the written rule alone
- 2026-12-28T08:00Z The second reading was done from the written rule. Passed on:
  - Networking over a Thunderbolt cable is not something we offer: it leaves the kernel with the next change (T1917). Docks get a task of their own.
  - What a desktop assistant may look at on the computer: noted for its package (T082).
  - Power measurements on Apple's M4: for the Mac's coordinator, with the doubts of the discussion (T2274).
  - The rule itself is made clearer in four points.
- 2026-12-28T08:00Z blocked: The next reading is on 2026-12-29.
- 2026-12-29T10:34Z 2026-12-29: six items read. To act on: OpenSSH 10.7 (written in T1693). To keep in mind: the registry of Ansible was broken into, and our build takes nothing from a registry without a pinned sum (AGENTS.md's rule; not checked again today); the Linux manual pages have lost their paid maintainer. The rest changes nothing for us.
- 2026-12-31T04:29Z 2026-12-30: daily reading started.
- 2026-12-31T04:32Z Reading of 30 December done: 336 stories fetched, 237 unseen, 3 finds. Passed to the OS coordinator.
- 2026-12-31T04:34Z Coordinator: the reading of 30 December is in and passed on. 237 new stories, three finds.
  - niri 26.12 changed what it tells covered windows, since a browser lowered its video quality: to Kit, with a test to try.
  - New dates from NIST for signature methods: Ed25519 and RSA are to be replaced in the coming years for US federal use. Noted in T2182; our formats should be able to carry a second method before they are fixed.
  - A vendor's desktop app collected facts about the computer and its security chip, and has taken that out again: noted in T082.
- 2026-12-31T04:34Z blocked: The next reading is on 2026-12-31.
- 2027-01-01T02:41Z Coordinator: the reading of 31 December is in and passed on. 73 new stories looked at, four finds.
  - To Kit: a cheaper way to draw blur, in niri 26.12, and a form for performance reviews.
  - To Apps: a search through local pictures, as an example.
  - For us: a newsletter says that browsers stop taking web certificates made with one common kind of key (P-256) from March 2027. Our servers' certificates come from our providers, so nothing is to do now; not checked at its source.
- 2027-01-01T17:31Z Daily Hacker News reading for 2027-01-01 started (agent-news): reading the stories of the last two days at 40 points or more.
- 2027-01-01T17:32Z Daily reading for 2027-01-01 done: 162 stories fetched, 43 unseen, 4 finds (branding, mac, os) and 3 read-and-dropped; file build/news/2027-01-01.md, seen list updated.
- 2027-01-01T17:32Z Correction to the end entry: the reading for 2027-01-01 has 3 finds, not 4 (branding, mac, os).
- 2027-01-01T17:33Z Coordinator: the reading of 1 January is in and passed on. 43 new stories, three finds: a statement of American agencies on kinds of keys (T3084, being read at its source), a small virtual machine program for Apple computers (to the Mac coordinator), and a report about another maker's desktop app (to the lead and to branding).
- 2027-01-02T09:56Z Coordinator: the reading of 2 January is in and passed on. 52 new stories, no find that changes our work. Two notes went to the lead: coding agents that add tracking to a program without being asked, and a service that went down since its domain was held by the registrar.
- 2027-01-02T09:56Z Correction: in the test about tracking the program had been asked to collect data; newer models did it more often. Nothing for us to change.
