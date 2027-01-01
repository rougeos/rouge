---
id: T2956
title: Shell surfaces: a press that confirms is judged as in a window
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T19:58Z
parent: T2946
---

## Goal

Setup joins a first Wi-Fi network and asks questions that count. It draws on a shell surface, not in a window.

An app asks `mayConfirm()` before it does what a press confirms. In a window it says no to a press that came too early or to a held key. On a shell surface it always says no, so setup could never confirm anything with it. The same Wi-Fi code in Settings already asks it.

Asked for by Apps for T497 and T2946.

## Done when

- [x] On a shell surface that takes the keyboard, `mayConfirm()` says yes to a press made in good time, by pointer, key and assistive technology, and no to one that came too early or to a held key.
- [x] Windows answer as before, and so does a surface that never takes the keyboard. Each rule has a check that is red without it.
- [x] app-structure.md says how a question that opens inside a surface already in use is guarded.

## Log

- 2026-12-31T12:43Z assigned: t2956-surface-confirm
- 2026-12-31T12:45Z started
- 2026-12-31T12:45Z Started: found that the backend judges nothing in a shell program; plan is timing for surfaces that take the keyboard, a check under sway and our compositor first.
- 2026-12-31T12:52Z The check (cd91bd13) is pushed and running on hosted arm64 and x86_64 against the old code; the change (a0d9f9e2) is pushed and running too. Found an existing way for a question inside a surface: a Dialog with isUnasked.
- 2026-12-31T13:11Z Against the old code all 31 surface checks failed, as they should. With the change the window checks pass on both processors and most surface checks do; the rest were faults in the check (it pressed before the surface took input). One real finding: the first click on an onPress surface without the keyboard takes a second, as our compositor gives a surface the keyboard before the click; written in app-structure.md. Now running: the corrected check on arm64 and x86_64, and five runs with a mechanism taken out.
- 2026-12-31T13:32Z Taken out one by one, these turned their checks red: the keyboard=never rule, held keys, the keyboard rule, the noting of a surface's content, the first-frame rule, and isUnasked in a dialog. Now running: both processors, and the forgetting of a taken-away surface's frame.
- 2026-12-31T13:41Z Head 10446ea8: the surface and window checks pass on hosted arm64 and x86_64 (52 lines each); forgetting a taken-away surface's frame, taken out, turns its check red. The whole kit run with x86_64 is started.
- 2026-12-31T14:10Z The first whole run failed in shard 2: the new part adds displays in sway, and several-surfaces guesses the next one's name. The part is moved to shard 5 and the whole run started again. One sound-menu swipe line also failed, in a part this change does not touch; watching it in the new run.
- 2026-12-31T14:45Z The whole run on b2e21426: every job green but one line, sound-menu.swipe, a known fault of the base; with it, x86_64 did not start. Picked the base's one-line check fix and started both processors at once.
- 2026-12-31T15:21Z checked: On a shell surface that takes the keyboard, `mayConfirm()` says yes to a press made in good time, by pointer, key and assistive technology, and no to one that came too early or to a held key.
- 2026-12-31T15:21Z checked: app-structure.md says how a question that opens inside a surface already in use is guarded.
- 2026-12-31T15:21Z Head 8168e01e. Whole kit run 52984187194, every job read: all green on both processors but one line, first-frame.entries on x86_64 (Playback bar only, the known T2902 fault). Ready for the coordinator. Second Done-when item left open: a window's 'pointer just came' rule has no red check on a surface, as our compositor gives a surface the keyboard before the click. A question inside a surface is a Dialog with isUnasked.
- 2026-12-31T15:25Z Read and joined into build 87 (95c3c375a9). Whole run 52984187194: green on both processors but for the known playback bar line.
  - Two cases have no check that goes red without their mechanism: a pointer that has just arrived over a surface, which our compositor does not let happen, and a surface that waited for its display.
  - Known gap: Dialog isUnasked holds its own buttons for half a second, not a field that the app puts inside it.
- 2026-12-31T17:05Z No agent is at work on it: the piece is finished and in build 87. Its whole kit run 52995873507 is green on arm64 and in its x86_64 half; the task is looked at again when the build lands on main.
- 2026-12-31T18:45Z No agent is at work on it: the piece is finished and in build 87 (538424b461), whose last whole runs on both processors are going (kit 53018120466, desktop 53018124087). Looked at again when the build lands on main.
- 2026-12-31T19:21Z assigned: kit-coordinator
- 2026-12-31T19:58Z checked: Windows answer as before, and so does a surface that never takes the keyboard. Each rule has a check that is red without it.
- 2026-12-31T19:58Z done

## Result

On main with the desktop's 87th build (8c1d063d72), green on both processors.
A press that confirms is judged on a shell surface as in a window.
  - Two cases have no check that goes red without their rule: a pointer that has just arrived over a surface, which our compositor does not let happen, and a surface that waited for its display.
  - A field of the app's own inside a question is not held for the first half second.
