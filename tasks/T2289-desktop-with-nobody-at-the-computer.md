---
id: T2289
title: Desktop: at rest, its own program leaves the graphics driver asleep
status: in-progress
owner: t2289-idle-program
area: kit
created: 2026-12-28
updated: 2026-12-28T12:48Z
blocked: Waiting for the measuring program to be run on the test computer.
parent: T2274
---

## Goal

A computer that nobody uses should rest. That is what decides how long a battery lasts in standby and in light use.

T416 already brought an app at rest to no wake-ups by the framework itself. A reading on a real computer on 2026-12-28 shows that the menu bar's clock, our compositor and our apps are quiet too: what wakes in an app beside them is the graphics driver's own, and as much in any other program with a window.

One thing is left and is ours: in the program that draws the desktop, a thread of the graphics driver wakes far oftener than in any other program, with nothing drawn. Something of ours keeps it waiting for a picture that nobody shows; which one is not known yet.

## Done when

- [ ] It is known what in the desktop's program keeps the driver's thread awake with nothing drawn, shown by a reading with and without it
- [ ] With the repair that thread wakes no oftener than in an app with one window, read on a real computer
- [ ] The same with the screen dark, and after the launcher, a notice and the Control Center were opened and closed
- [ ] A check without a graphics card counts what the desktop's program hands over or asks for at rest, and is red when something is added

## Log

- 2026-12-28T03:25Z Before anything is repaired: the menu bar's clock already wakes only at the turn of the minute (one timer, minute.ts), and the renderer's warm-up threads have no timer. A thread takes the name of the one that made it, so what the reading names after them may be the graphics driver's own. The base's next reading says whose they are.
- 2026-12-28T03:28Z reworded the goal; it was:
  - A computer that nobody uses should rest. On a real computer the base's readings found programs of ours that go on waking with nothing drawn: the compositor at the display's own rate, the menu bar once a second, and in every app with a window a timer of the renderer every two seconds.
  - Each is small, and together they keep the processor from its deep rest, which is what decides how long a battery lasts in standby and in light use.
  - T416 already brought an app at rest to no wake-ups by the framework itself. This is the rest of it.
- 2026-12-28T03:28Z reworded item 1 of 'Done when'; it was: With nobody at the computer and nothing drawn, the compositor asks for no refresh of the display and nothing of it wakes at the display's rate
- 2026-12-28T03:28Z reworded item 2 of 'Done when'; it was: The menu bar wakes at the turn of the minute, after a wake from sleep and after a change of the time, not every second
- 2026-12-28T03:28Z reworded item 3 of 'Done when'; it was: The renderer's timer in every app with a window stops after a time without input and while the screen is dark, and starts again with the next frame
- 2026-12-28T03:28Z reworded item 4 of 'Done when'; it was: A check counts the wake-ups of the desktop's programs at rest and is red when one is added
- 2026-12-28T03:28Z reworded the title; it was: Desktop: with nobody at the computer, nothing of ours wakes it
- 2026-12-28T03:28Z The base's second reading: whose threads those are is known. The clock and the renderer's threads are innocent; the desktop's own program is the one to look at. The base reads it again on its next images, step by step.
- 2026-12-28T03:40Z The base read the four moments on a real computer already: the thread is as busy straight after the session's start as with the launcher or the column open or closed. So it is something that the desktop's program arms at its start, not a surface put away after use. Next: what that program makes at its start that a program with one plain bar does not (the surfaces it makes hidden, the overlay).
- 2026-12-28T03:44Z assigned: t2289-idle-program
- 2026-12-28T03:44Z started
- 2026-12-28T03:46Z Plan sent to the coordinator; a counting job (surfaces, renderer objects, thread wake-ups per variant of the desktop program) runs on a hosted runner: gh-52219321400.
- 2026-12-28T04:12Z Counted on a hosted runner (gh-52220845260): the desktop's program makes one surface more for the launcher and one for the column than a single bar, and asks for nothing at rest. The cause is not shown yet; proposed a with-and-without reading on a real computer. Report sent to the coordinator; no repair built.
- 2026-12-28T04:28Z A measuring pack for the test computer is built and tried in a hosted job (gh-52223670877): it runs, stopped in the middle it puts back. Handed to the coordinator. Waiting for its result; no repair built.
- 2026-12-28T04:40Z The reading came back; the repair is being planned.
- 2026-12-28T04:49Z Branch kit/t2289-column: the column has a surface only while it is open. A hosted check of it, with and without the change, is running.
- 2026-12-28T04:56Z kit/t2289-column 1a728b9fc checked on a hosted runner: the column's own check passes with the change, and without it only the two new checks fail. It waits for the reading that says the thread goes quiet.
- 2026-12-28T05:02Z kit/t2289-column 5fc58ca2a: an ask for the desktop's edge now outlives the surface it was made with (a press could be lost); the hosted checks of it and the further readings' pack are running. Nothing of them verified yet.
- 2026-12-28T05:23Z The second measuring pack (further readings, the launcher's and the column's opening times) passed its trial under a compositor with no screen, whole and stopped in the middle, and is handed to kit-coordinator for the test computer.
- 2026-12-28T05:27Z kit/t2289-column c13d1fe92: the column's check and the compositor's edge step pass with the change on arm64 and x86_64, and the new checks are red without it. The full desktop and kit workflows were not run. It waits for the test computer's readings.
- 2026-12-28T05:33Z The column's change is seen on both types of processor (gh-52230523455, gh-52230516708): 39 of 39 checks pass, and with the surface gone at once only the check for the same surface is red.
  - The second measuring program was not run: four calls it makes were missing in it. The base's coordinator saw it before starting it. A third is being made, and it is rehearsed out of its own archive.
- 2026-12-28T05:47Z Pack 3 (the earlier one lacked four methods of its own, found by the base's coordinator by reading it) is rehearsed from the unpacked archive, its own code on the steps, and handed to kit-coordinator.
- 2026-12-28T05:47Z The third measuring program is with the base's coordinator. It was rehearsed out of its own archive: every step, a stop and a kill in the middle, and the way back after each (gh-52232624930).
- 2026-12-28T07:27Z Waiting: pack 3 is with kit-coordinator for the test computer's readings; kit/t2289-column is checked and held until they say the thread goes quiet. Nothing of mine is running.
- 2026-12-28T09:07Z blocked: Waiting for the test computer's readings from pack 3, held by kit-coordinator for the base's coordinator to run.
- 2026-12-28T09:52Z started
- 2026-12-28T09:52Z The test computer's run of pack 3 is back; reading it.
- 2026-12-28T09:52Z The test computer's reading: destroying a surface nobody sees does not let the graphics driver sleep again, so neither planned repair helps and the column's branch should not land. What is left is a question on the driver's side; it is with kit-coordinator.
- 2026-12-28T09:52Z blocked: Waiting for kit-coordinator: whether to try the question on the driver's side with a further small probe.
- 2026-12-28T09:54Z Decided by kit-coordinator: the column's branch does not land, and neither planned repair goes ahead. Next: a small measuring program to find what keeps the thread busy, and whether some order of steps lets it rest again.
- 2026-12-28T10:14Z A small measuring program for the test computer is ready and rehearsed on a hosted runner: it makes and destroys surfaces in turn and reads how often the threads wake after each step. It goes with the next pack.
- 2026-12-28T10:14Z blocked: Waiting for the measuring program to be run on the test computer.
- 2026-12-28T12:48Z The reading on a real computer is in and settles it: the wake-ups come from the graphics driver as soon as anything is shown, with one surface as with two. Nothing in the desktop's program is to be rebuilt for it. Left: this closed, and T1046 (first draws on empty caches) taken up.
