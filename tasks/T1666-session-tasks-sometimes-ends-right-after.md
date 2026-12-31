---
id: T1666
title: Session: Tasks sometimes ends right after its window opens
status: in-progress
owner: t1584-lost-key
area: kit
created: 2026-12-26
updated: 2026-12-27T21:40Z
blocked: Left until it is seen again: 260 rounds on the test PC showed nothing. The unit's exit and last lines are kept in the journal.
---

## Goal

An app that opens at the start of the session must stay open.

Seen twice in the image's test G7, with the desktop's twenty-fifth and twenty-sixth builds: Tasks ends by itself right after its window has a title and before its first picture. The Demo, started just after it, is fine.

Its service is gone by then, and the unit that started both says success. No earlier stored run of the test shows it.

## Done when

- [ ] It is known why Tasks ends, from its own journal or a repeat
- [ ] A test starts the two apps together many times and none ends

## Log

- 2026-12-26T13:23Z What the coordinator of the system tried: 25 starts of Tasks alone, one after the other, in a running session on the test PC: none ended. So it is likely the first start of a session, or two apps starting at once, on drawing by the processor.
  - The test now keeps the apps' own journal and the list of crashes when a window is missing (base/desktop-26).
- 2026-12-26T13:24Z A correction: the service that starts both ignores the result of the first (`ExecStart=-` for Tasks), so its "success" says nothing about Tasks.
  - Both apps started together 14 times through that service on the test PC, in a running session: none ended. So not reproduced there yet; what is left is the first start of a fresh session, and drawing by the processor.
- 2026-12-26T13:27Z Older than written in the goal: it was seen with the desktop's twenty-third build too, once, in run 51929058946 (T863's branch). So three times in all, with builds 23, 25 and 26.
  - The test's new reading of the app's journal comes to main with T863's branch, not with base/desktop-26.
- 2026-12-26T13:30Z assigned: t1584-lost-key
- 2026-12-26T13:30Z Read the three sightings (desktop builds 23, 25 and 26): the window has its name and no picture yet, and the app is gone a moment later, while three other programs start beside it, all drawing by the processor. No kill for memory, and Tasks has no code that ends it. Next: the same starts repeated many times on a fresh desktop, with each app's own output kept.
- 2026-12-26T13:30Z The desktop's coordinator read all three cases: Tasks ends between its first commit and its first picture, while four programs start at once on four processors that also draw. Not killed for memory, and nothing in the app ends it. So a crash or an ended loop in the framework's first moments.
  - It is being repeated on a fresh compositor, many times.
- 2026-12-26T13:31Z started
- 2026-12-26T14:01Z The repeat harness works on a hosted x86_64 runner and draws as the image does: our compositor anew each round, the shell's three pieces (painter, shell, dev-strip), Files without a window, then Tasks and the demo, a new home each round, the cache empty and filled in turn; the pieces move to llvmpipe, Tasks and the demo stay on the processor ('the GPU is software or deferred').
  - A runner has no graphics card, so a small preload answers that one is there; without it nothing moves to the software GPU.
  - Started five long runs: three on 4 processors, two on 2.
  - No stacks are taken: a hosted run's output is public.
- 2026-12-26T14:30Z Read the play set's report of run 51947674118, first attempt (G7 red, 13:10Z start).
  - Same end as the other sightings by what it shows: the control socket has Tasks' window with its title and no size or picture, Demo's is drawn, no unit of Tasks is left, and the dev apps' unit says success.
  - The report holds no journal of Tasks: its only app line from the journal is one first-frame (pid 2228), and nothing says why the other ended. So it cannot be held against the repeats beyond that.
  - That machine has a card (/dev/dri/card0) and its shell pieces draw on llvmpipe, as the repeats' do.
- 2026-12-26T14:38Z Five long runs (gh-51958092133, -101426, -111801, -121409, -131894): no app ended, none missed its picture, no shell piece ended.
  - 4 processors: 1,221 rounds. 2 processors: 743 rounds. Cache empty and filled in equal halves.
  - What differs from the image, so far: the apps are plain children, not units of the user's manager; the compositor is headless, with no real card; the files read at start are warm; Tasks' sample folder can be written.
  - Now trying two of these one at a time: the sample folder read-only as under /usr, and the files put out of the page cache before each round.
- 2026-12-26T15:15Z Two variants, each 4 processors: sample folder read-only as under /usr (gh-51962400293), 415 rounds, and files put out of the page cache before each round (gh-51962406647), 383 rounds. Nothing ended.
  - In all 2,762 rounds no app ended. Not reproduced, and no cause known.
  - Still untried: apps as transient units of a user's manager, a machine with a real card, and whatever else the image's session starts.
  - The next thing that can say why is the Tasks unit's own journal and exit status from an image run.
- 2026-12-26T15:15Z blocked: Waits for the Tasks unit's own journal and exit status from an image run that loses the window (asked of the coordinator): 2,762 repeats on hosted runners showed nothing.
- 2026-12-26T15:55Z The coordinator of the base ran 260 rounds on the test PC, with both windows there each time. So it is left until it is seen again: the unit's exit and its last lines are kept in the journal for that.
- 2026-12-27T21:40Z blocked: Left until it is seen again: 260 rounds on the test PC showed nothing. The unit's exit and last lines are kept in the journal.
