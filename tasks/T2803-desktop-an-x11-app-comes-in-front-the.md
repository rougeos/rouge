---
id: T2803
title: Desktop: an X11 app comes in front the first time it is opened, also after the question whether to open it
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T03:47Z
---

## Goal

On the test computer, image 31, an X11 app's window came up behind the front window at its first start, after the question Open New App was answered with Open. The menu bar's strip said that it asked for attention.

A Wayland app after the same question, and the same X11 app's second start without the question, came in front.

## Done when

- [x] The cause is shown by a check that fails without the repair
- [x] An X11 app that a person opened, and allowed in the question Open New App, comes in front with the keyboard
- [x] An app that nobody asked for still does not take the front

## Log

- 2026-12-30T19:12Z started
- 2026-12-30T19:12Z Worktree on kit/x11-front; reading how a start is matched to a client
- 2026-12-30T19:21Z Tried on an OrbStack machine with the real X bridge at the base's pin and Fedora's VLC 3.0.24, a stand-in sandbox and the compositor's own question flow. No change to the code.
  - The app came in front when its first window came at once and 7 s after the yes, also through the splash, remap and first-run-window sequences (bridge only, hand-made windows).
  - With the first window 11 s after the yes it opens behind and asks for attention, as seen on the test computer. That is the 10 s rule for a press, not an X11 fault. Whether the slow first start is what happened there is not established.
- 2026-12-30T19:21Z blocked: Cause not established: the only way found to get the symptom is a first window more than 10 s after Open. Needed: the time from the answer to the app's first window on the test computer; then the coordinator or owner decides whether the 10 s rule changes.
- 2026-12-30T19:21Z unblocked
- 2026-12-30T19:21Z The framework's coordinator decided on the value, which is the coordinator's to tune (activation.md, "The values"): a start that a person made from the desktop counts for 60 s for that app's first window, as long as nothing else was pressed since.
  - Everything else stays at 10 s, tokens that apps ask for among them. The next press still ends it at once.
  - Whether the start on the test computer took longer than 10 s is asked of the base system's coordinator.
- 2026-12-30T19:21Z started
- 2026-12-30T19:21Z The coordinator decided: a start made from the desktop counts 60 s for the app's first window, while still the last press. Building it on kit/x11-front.
- 2026-12-30T19:21Z The journal of the test computer: the question was answered 27 s after the start, and the first window came 6.5 s after that answer, so the window was not late. The app also replaced itself by a new process before its first window. Both are tried now.
- 2026-12-30T19:38Z Real times point elsewhere than the 10 s alone: an app that starts itself anew was refused because its first instance had used the press. Built the 60 s start and the replacement rule (5f13fc458e); red without it on arm64 locally. Hosted runs on both processors under way.
- 2026-12-30T21:17Z Head bf6e7a8037 on kit/x11-front. Short runs gh-52836828179 (arm64) and gh-52836839581 (x86_64): green with, red without; only held_pictures fails, the same without the repair.
  - Full headless runs still going: gh-52836850687 (arm64), gh-52836862040 (x86_64). Left: read them, then the coordinator's workflow and landing; the test computer's case is not confirmed.
- 2026-12-30T21:17Z assigned: kit-coordinator
- 2026-12-30T21:17Z Handed in at bf6e7a8037 (kit/x11-front). Short runs pass on both processors, red without the repair. It is read by the coordinator first and goes into the build after the 82nd. Two full runs of the compositor's checks are still to be read: gh-52836850687, gh-52836862040.
- 2026-12-30T21:47Z Read whole by the coordinator at bf6e7a8037: accepted for the 83rd build.
  - A start counts 60 s for that app only, and the next press or any typing ends it at once.
  - The two full hosted runs were red in the pictures step and in one step that ran out of file handles in a single long process. The first is red without this change too; both steps pass in the workflow, which cuts the checks into parts. The workflow's run with the 83rd build decides.
- 2026-12-31T03:47Z checked: The cause is shown by a check that fails without the repair
- 2026-12-31T03:47Z checked: An X11 app that a person opened, and allowed in the question Open New App, comes in front with the keyboard
- 2026-12-31T03:47Z checked: An app that nobody asked for still does not take the front
- 2026-12-31T03:47Z done

## Result

On main with the 83rd build of the desktop (6d5310e686): an X11 app comes in front with the keyboard the first time a person opens it, also after the question whether to open it. One that nobody asked for still does not.

The workflow's checks pass on both processors, and the new one was red without the repair.
