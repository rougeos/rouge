---
id: T3023
title: System question: the first press on Link does nothing, the second works
status: in-progress
owner: t3023-first-press
area: kit
created: 2027-01-01
updated: 2027-01-01T11:05Z
parent: T2726
---

## Goal

Seen on image 38, installed, x86_64, in three runs of three. An app whose link to an environment was taken away runs a command, and the system asks “Link to an Environment?”. The first press on Link changes nothing. The same press again links the app.

What is known:

- The card had been in sight for about 8 seconds, and the pointer had rested on the button for 2 seconds. So it is not only the half second in which a new question takes no press.
- Nothing was said on the card, and the shell’s log had no line of the link question.
- The presses came from a virtual machine’s pointer, with no graphics card. Nobody has tried it by hand yet.

What is not known: whether the shell dropped the press (isArmed in linkFlow.ts), or the compositor judged that it does not count. Neither writes a line. Other questions of the system have rules of the same form (questionFlow.ts and others), so the same may hold for them.

The steps are in i38s/editors.py, function b5, on the branch kit/i38-settings.

## Done when

- [ ] The cause is known: which side drops the first press, and why
- [ ] One press on Link links the app, on both processors; a check holds it
- [ ] The system’s other questions are looked at for the same fault

## Log

- 2027-01-01T10:13Z started
- 2027-01-01T10:13Z Started on branch kit/t3023-first-press. First step: make it happen under our compositor, with the shell saying why it drops a press.
- 2027-01-01T10:16Z Read so far: each question of the shell numbers its presses from 1 on its own, the compositor keeps its last word on a press by that number, and shell-feed tells a change of that word by the number alone (the question about a web link already starts at a random number for this reason). So the link question's first press can carry the number of another question's last one, and the word on it is never heard. Being proved on a hosted runner: a press on another question, then one on Link.
- 2027-01-01T10:17Z Wrote the repair while the proof runs (not pushed): one count of press numbers for all the shell's questions, starting at a number of its own at each run; a press that is not taken or does not count writes a line with the reason in every flow. Flow tests pass here. A check for the link question was added: another question's press first, then one press on Link.
- 2027-01-01T10:28Z i38-settings: no journal of the x86_64 runs on 38 was kept, so the compositor's reason is not known from them. The arm64 pass was paused before the link card; it reads the compositor's line at the first press when it goes on.
- 2027-01-01T10:52Z First hosted trials did not reach the press (a missing part of the run's own build: no card was drawn). Fourth trial running, with the code as it was and the new check.
- 2027-01-01T11:05Z The link question's own check with the card of a stalled window could not be brought up in that desktop; the new check uses the question whether an app may open (the one an installed system asks when an app is first opened), then presses Link once. Running over the code as it was, expected red.
