---
id: T1485
title: Compositor and shell: apps that are paused when memory runs out, and the person's choice
status: in-progress
owner: t2411-drag-stop
area: kit
created: 2026-12-24
updated: 2026-12-29T04:31Z
parent: T1308
---

## Goal

When memory runs out, the system pauses the apps and the desktop asks the person what to quit (D173, D197).

The base system's half is a service that pauses, says what is paused and takes two orders: end this one, go on. This task is the desktop's half: the dialog, and a compositor that does not lose a paused app.

Today an app that does not read is disconnected once a small buffer is full, and it exits when it goes on. In the trial that took between 400 and 1500 movements of the pointer over its window.

## Done when

- [x] At once, and useful without the rest: the buffer for each app is larger, so that an app which hangs for a moment is not lost
- [x] While apps are paused the compositor sends them nothing, waits for none of them, keeps their last picture, and does not call them hung
- [x] The dialog takes pointer and keyboard in the frame in which the pause is told; it lists apps and environments by name with their memory, another person's as one line, with End and Go On, and never answers for the person
- [x] After going on every app gets the present state (size, focus, screens) and is still there

## Log

- 2026-12-25T10:25Z From the OS side, tried three times on the test PC with Chromium: an app is ended by stopping its unit or scope through the person's service manager, not with `flatpak kill`. After `flatpak kill` a helper process and its scope stay (about 25 MB, no window, not listed by `flatpak ps`), which would look like an app that still runs. An app can have more than one scope.
- 2026-12-28T21:53Z assigned: t2411-drag-stop
- 2026-12-28T21:53Z Begins with the compositor's half (items 1, 2 and 4): an app that hangs or is paused is not lost, and has the present state when it goes on. The question to the person comes after it, and its look is settled with the owner.
- 2026-12-28T21:56Z started
- 2026-12-28T22:15Z Measured on the 67th's tree (hosted job gh-52395541207, arm64, pixman; the client stopped by SIGSTOP). Each act was first seen to reach a client that reads.
  - Never cut off: 60,000 movements (a minute at 1,000 a second), 20,000 scrolls, 150 times lock and unlock.
  - Cut off by: 960 keys, 730 crossings of the pointer, 660 changes of the keyboard's focus, 430 screens that come and go, 755 changes of scale and back.
  - As it goes on after 120 such acts and 2,000 movements it is sent 1,700 events at once.
  - The first run (gh-52394079286) is void but for the scale: a client that was cut off keeps its window until another client speaks, and the script did not have one speak.
- 2026-12-28T22:15Z The goal's figures (lost after 400 to 1,500 movements) are from before T1486, which is on main since 2026-12-24 and keeps 32 KiB for each app.
  - The base's side is agreed with os-coordinator: the compositor asks the memory guard itself, as the session's leader. The plan is with the kit coordinator.
- 2026-12-28T22:15Z checked: At once, and useful without the rest: the buffer for each app is larger, so that an app which hangs for a moment is not lost
- 2026-12-28T22:15Z The plan for a paused app is agreed with the coordinator: nothing is sent to it by the desktop itself, what it asks for is answered, and as it goes on it gets its present state once.
  - Item 1 is ticked: T1486 did it on 2026-12-24, measured again today.
- 2026-12-28T22:33Z The compositor's half is written on kit/t1485-paused (52fb0c48f6, e211e75786), not yet built green.
  - What a paused app would be sent waits and goes once; the lines for the question's program are agreed with T2487 (desktop/compositor/docs/memory-line.md).
  - Next: the check (step paused) with its faults, and one trial of X11 apps.
- 2026-12-28T22:51Z What an X11 app that reads nothing does, tried once (gh-52401589645, arm64, Xwayland 24.1.15, the image's bridge):
  - With its own server running it is not cut off. After 60,000 movements and 5,000 keys its server had grown by 2 MiB, 32 bytes an event. As it read again it was still connected.
  - Other X11 apps are not held up, as each has a server of its own (D196): neither by a grab of the keyboard nor by one of the server.
  - Two apps on one server, which the image never has: a grab of the keyboard stops the other's keys.
  - Nothing to build for it. An app and its server that both stand still are tried next, with the guard's word and without.
- 2026-12-28T22:55Z An X11 app and its server that both stand still (gh-52402778852, on 1f1a0aceec, which has kit/joint-67 merged and compiles):
  - With the guard's word: after 3,000 keys and 60 turns to its window it is still there and is not called hung. The other app gets keys meanwhile, and as both go on the first gets keys again.
  - Without it: cut off within 1,000 keys, as any other app. So the pause covers X11 apps by their server's unit, with nothing more to build.
- 2026-12-28T23:08Z The step `paused` on e07d4f89ab (gh-52401262875): 27 of its 31 lines are green on both renderers.
  - As an app goes on after some 600 acts of the person's, it is sent 11 events in all.
  - The four red lines were the check's own: two read the picture where the black pointer is, one asked twice within a ping's second, one had not read its lines. Repaired in f287de10b7, running as gh-52405394775.
  - 9 of the first 12 faults are red on the line that is about them; the other three (called hung) need the repaired line and run again.
- 2026-12-28T23:08Z Two numbers of the entry before this one were wrong: it is 30 of 34 lines that were green on both renderers, and 10 of the first 12 faults that were red on their line. The other two are marked and pong_forgotten, both about an app that is called hung; they run again.
- 2026-12-28T23:21Z kit-coordinator read src/ of 22151d1226 (kit/joint-68 merged) and joins it for the 68th once the step is green on both renderers (gh-52406453216).
  - Asked for on top of it, before T2487's switch-on: a question whose program hangs, as nothing else takes a press while it is seen. Written in f198a33d51, not compiled yet:
  - The program says which state it has drawn. After 20 s with one that it has not, it is ended and started again; one that has just started has 60 s.
  - 20 s, because the program ends itself after 10 to 20 s where a thread hangs (T2211), and because a new one costs about 115 MB just when there is none.
  - Open, for T2487: how long a slow draw takes on a computer that is really short of memory. The hosted machines cannot show it.
- 2026-12-28T23:22Z The step is green on both renderers on 22151d1226, merged with the 68th's tree (gh-52406453216, arm64: 0 failed, 19 s and 20 s, clippy clean). kit-coordinator joins that head.
  - One of its lines proved too little: the dimming to the last corner at 1.25 was looked at in the exact way, where the picture is as large as the screen, so its fault stayed green. The line now takes the shrink way (a69566b409); step and fault run again in gh-52407515556.
  - On top of the joined head: a program that does not draw the question is ended and started again, after 20 s, or 60 s when it has just started (f198a33d51). Its check and six faults run in gh-52407386133; no result yet.
- 2026-12-28T23:24Z Read by the coordinator and in the 68th's joint tree (kit/joint-68).
- 2026-12-28T23:28Z The whole desktop run on 2421ce1c92 is green (52405534762), read by its lines: no FAIL and no UNJUDGED in the 16 compositor parts.
  - The step paused ran there on both renderers and on both processors, 0 failed, about 20 s each. It was its first run on x86_64.
- 2026-12-28T23:29Z The compositor's half (22151d1226) is in the 68th's joint tree. Its whole desktop run on the head before is green on both processors (52405534762).
- 2026-12-28T23:32Z The dimming line and its fault are proven: at 1.25 in the shrink way the last corner is dimmed on both renderers, and small_scrim is now red on that line (gh-52407515556 on a69566b409, arm64, step 0 failed).
  - clipboard is red on its two lines, not_dimmed on both of its own (same run).
  - The faults that waited for a repaired line are each red on their own line and on no other: input_kept, pinged, marked, pong_forgotten, keeps_on, at_rest, not_dimmed (gh-52405394775 on f287de10b7; 634 unit tests pass, the step twice green on both renderers).
  - With the hang cases the step takes 31 s on each renderer; its share in the plan is set to 33 and 34 s.
  - Left: the six faults of the rule for a program that does not draw (gh-52407386133).
- 2026-12-28T23:42Z The rule for a program that does not draw the question: the step is green twice on both renderers, clippy clean, 643 unit tests (gh-52407386133 on f198a33d51, arm64).
  - Five of its six faults are red on their line: never_ended, press_not_asked, word_not_heard, no_start_time, waits_locked.
  - next_not_waited stayed green: the check took the number of the press before for the next program's own. The line is sharper now (0c5e22a314) and runs with that fault in gh-52410557196.
- 2026-12-28T23:48Z next_not_waited is red on its line now, and the step is green on both renderers (gh-52410557196 on 0c5e22a314, arm64). All six faults of the rule for a program that does not draw are proven.
  - Handed in on top of the head that is joined: 22151d1226..0c5e22a314. The hang cases have not run on x86_64 yet; the joint tree's run does that.
- 2026-12-28T23:48Z checked: While apps are paused the compositor sends them nothing, waits for none of them, keeps their last picture, and does not call them hung
- 2026-12-28T23:48Z checked: After going on every app gets the present state (size, focus, screens) and is still there
- 2026-12-28T23:48Z Items 2 and 4 are checked on what the step shows: real apps that are really stopped, and a stand-in for the base's guard. With the real guard on a computer that runs out of memory it has not been tried; that waits for the guard's own trial on the test PC.
  - Item 3 is the question itself (T2487).
- 2026-12-29T00:06Z The guard's line held through 1,500 quick rounds of pauses and their end, on both renderers, pictures asked all the time (gh-52412527323, x86_64, 0c5e22a314).
  - Asked by T2487's agent, whose check saw it closed once in six runs, with no log kept. Not reproduced.
- 2026-12-29T01:26Z The step paused no longer depends on when the desktop looks at the bar (kit/t1485-paused-check, db782167e3). It was red under load, by the check's own setting.
  - Run 20261229-012215-e878: 18 of 18 green with pixman, six at a time, and once with gles. With a paused app that keeps the screen on, 6 of 6 red.
- 2026-12-29T01:27Z The step `paused` was red under load on both processors, and the fault was the check's: its stand-in bar reads only when asked, and the desktop looked whether it had read after twice the time each time. It looks each second now: 18 of 18 with six at a time, and with the fault put back (a paused app keeps the screen on) 6 of 6 red. In the desktop's 68th build.
- 2026-12-29T03:07Z Nothing is being done here now. The repair of the step paused is in the sixty-eighth joint branch (49efcaaa60, the same file as db782167e3), and waits for its landing. What is left is the trial with the real guard on the test PC.
- 2026-12-29T03:08Z checked: At once, and useful without the rest: the buffer for each app is larger, so that an app which hangs for a moment is not lost
- 2026-12-29T03:19Z checked: The dialog takes pointer and keyboard in the frame in which the pause is told; it lists apps and environments by name with their memory, another person's as one line, with End and Go On, and never answers for the person
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
