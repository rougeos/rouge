---
id: T3001
title: Web engine, step 5: where our changes to Chromium are built, and the first of them
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T22:41Z
parent: T1656
priority: high
---

## Goal

The fifth step of the web engine's plan (kit/docs/proposals/web-view-engine.md, section 7): a tab of our own Chromium in a window of ours. Step 4 is done (T2736).

It needs many small tries of changes to Chromium. Today each try is a build from nothing, because nothing is kept between two jobs: 52 minutes and $8.42 for x86_64.

**Measured in step 4:** what a finished build leaves, and the next one needs, is small: 11 GB for x86_64 and 14 GB for arm64. With it there, one changed source file takes 2 to 4 minutes and a header that much includes 7 to 11.

**The ways**, prices read 2027-01-01, without tax:

- **Keep the finished build online, on the machine we have.** About 4 minutes to get ready and then the change: 6 to 15 minutes and $1 to $2.50 a try, by calculation. Storing it costs under $1 a month. Nothing is rented and no account is new. It has not been tried: a trial costs about $10.
- **A large machine by the hour** (64 cores at Amazon): $3.45 an hour at the list price, and about $24 a month for its disk. Cheaper than the first from about three tries an hour. It needs an account with that provider.
- **A small machine by the month** (16 cores at Hetzner): 259 euros a month and 129 once. It costs the same used or not; a build from nothing would take about 1.5 to 2 hours, by calculation.
- **A large machine by the month** (48 cores at Hetzner): 614 euros a month and 304 once. These machines cost about a third of that in 2024.

A release is always built from nothing, whichever is chosen.

## Choice

Where do we build our changes to Chromium while we try them out?

Today every try is a whole build: 52 minutes and $8.42. What a build leaves behind turned out to be small, 11 to 14 GB, so it can be kept and used again.

I lean to the first. It rents nothing, and the trial shows within a day whether it works. If it does not, or if we come to more than about three tries an hour, the machine by the hour is next.

1. Keep the finished build online and go on with the machine we have: a trial of about $10, then about $1 to $2.50 a try, at most $100 in the first month
2. Rent a large machine by the hour: $3.45 an hour while it runs, about $24 a month for its disk, a new account
3. Rent a small machine by the month: 259 euros a month and 129 once, slower

Lean: 1

## Answer

- 2027-01-01T21:35Z option 1: Keep the finished build online and go on with the machine we have: a trial of about $10, then about $1 to $2.50 a try, at most $100 in the first month

## Done when

- [x] The owner has said where the tries are built, and what they may cost
- [ ] A changed line is built in a later job in minutes, not from nothing, or that is shown not to work
- [ ] One tab in a window of ours, with our own window class and picture path, on Linux
- [ ] One extension works in it
- [ ] Its pages run shut in as decided (D255), or it is known why not

## Log

- 2027-01-01T06:09Z asked: Where do we build our changes to Chromium while we try them out? Today every try is a whole build: 52 minutes and $8.42. What a build leaves behind turned out to be small, 11 to 14 GB, so it can be kept and used again. I lean to the first. It rents nothing, and the trial shows within a day whether it works. If it does not, or if we come to more than about three tries an hour, the machine by the hour is next. (1: Keep the finished build online and go on with the machine we have: a trial of about $10, then about $1 to $2.50 a try, at most $100 in the first month; 2: Rent a large machine by the hour: $3.45 an hour while it runs, about $24 a month for its disk, a new account; 3: Rent a small machine by the month: 259 euros a month and 129 once, slower)
- 2027-01-01T06:10Z A correction to the last item: how the pages are shut in is the plan's own proposal (A+, section 3 of the web engine's plan), not yet a decision of its own. D255 is the one that says web pages run in a program beside the app.
- 2027-01-01T06:10Z priority: high
- 2027-01-01T07:14Z A hard requirement from the owner (T3006): over a page of our own Chromium every cursor is one of ours, at the right size and point, and a page's own picture is shown truly.
- 2027-01-01T21:35Z answered: option 1 (Keep the finished build online and go on with the machine we have: a trial of about $10, then about $1 to $2.50 a try, at most $100 in the first month)
- 2027-01-01T21:36Z checked: The owner has said where the tries are built, and what they may cost
- 2027-01-01T21:36Z The owner's answer: keep the finished build and go on with the machine we have. A trial of about 10 dollars, then 1 to 2.50 a try, at most 100 in the first month.
  - Everything is tried on free machines first. Each paid run has the coordinator's word, and the jobs refuse to start once the 100 could be passed
- 2027-01-01T21:36Z started
- 2027-01-01T21:36Z Agent for the first half (the build that a later job goes on from) started: branch kit/t2736-chromium-build, origin/main merged in. No paid run yet; $0 spent on this task.
- 2027-01-01T21:40Z Free trials started on the build branch (3870db32f3): keep the build folder of d8, the speed of an 11 GB artifact up and down, and the usual free check with the new tests (the month's limit among them). No paid run.
- 2027-01-01T21:52Z Measured on free runners, made-up 11 GB that does not compress (run 53203673927): up as an artifact in 1 min 40 s, down in 1 min 26 s, unpacked in 46 s. $0.
- 2027-01-01T22:05Z 14 GB of the same (run 53204897337): up in 1 min 33 s, down in 2 min 26 s, unpacked in 32 s. The free check (53203677036) failed on a fault in one of my own new tests; repaired and started again. $0.
- 2027-01-01T22:29Z The build folder of d8 was kept (run 53203670818, free): 3,933 steps, 37.7 min; 1.9 GB on disk, 400 MB packed, a second look found nothing to do. Started three later jobs that go on from it: no change, one source file, one header. The free check passes (53206671198). $0.
- 2027-01-01T22:41Z A later job goes on from the kept d8 build (free): with no change ninja ran 0 steps (run 53209567526); with one line in d8.cc 2 steps, 38 s of building, and the new state was kept again (run 53209570281). Now: the same going on from that state with the line taken away, which should compile that one file again. $0.
