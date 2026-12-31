---
id: T2883
title: Dock: cleanly closed app falsely re-appears with an exclamation mark
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T07:38Z
blocked: Parked by the owner's decision: wait and see how many apps crash as they close. Taken up again if an app that closed cleanly is marked, or if the owner wants such crashes hidden.
parent: T780
---

## Goal

After closing an app on M1 Air (Image 34, Desktop 82), the desktop still sometimes treats the app as having failed to exit cleanly and re-shows it in the dock with an exclamation mark.

Owner, 2026-12-30 (M1 Air on Image 34):

We're still having the bug where the desktop things that an app didn't exit properly, and therefore it re-appears in the dock with an exclamation mark.

Capture what exit status / systemd unit state / launch-tracker event triggers the false crash exclamation mark on Linux (including Flatpak apps and normal Quit), fix the root cause (coordinating with os-coordinator if systemd scope/Flatpak exit reporting is involved), and add a regression check that fails without the fix.

## Done when

- [ ] Reproduce and identify why cleanly closed apps trigger the failed-exit dock exclamation mark on Linux / M1 Air Image 34.
- [ ] Fix false failed-exit detection so cleanly closed apps disappear from the dock without an exclamation mark, while genuine crashes still report accurately.
- [ ] Verified on Linux with a red-before-fix regression check and landed on main.

## Log

- 2026-12-31T07:17Z assigned: t2883-false-fault
- 2026-12-31T07:23Z started
- 2026-12-31T07:23Z Ways found, by reading the code, in the shell's join of windows and unit ends:
  - A crash while an app quits, within 2 s of its last window, was marked as quit unexpectedly; later than that it still posted the notice.
  - Pressed again while it closes, then an end with a status that is not 0: marked as could not open.
  - A mark stayed stored if the app was next opened by a way with no start seen, and came back as its window closed.
  - A window that names another app than its unit was matched by a process id against the compositor's own counter, so it never matched.
  - Repair pushed on kit/t2883-false-fault (desktop only). Unit checks: 4 new or changed ones red without it. Hosted compositor runs next.
- 2026-12-31T07:24Z On the owner's laptop, one app's unit failed in this boot: a game from Flatpak that crashed while it was exiting (exit number 139). Likely the case the owner saw, not proven. It is one of the cases to repair and check: an app that crashes after its window was closed in the ordinary way gets no mark.
- 2026-12-31T07:25Z Laptop journal (from the coordinator): the Flatpak SuperTuxKart crashed while quitting (status 139) in the current boot; likely but not proven to be the app seen. It gets Wayland, not X11, by its permissions, so the repair applies if it takes its window away before it crashes.
  - Also found and closed: an X11 app's windows come from its X server, which takes them away on a crash too; there only a close the desktop asked for counts.
  - Dock check now has status 139 after: own quit, Quit in the Dock, and a crash with the window open, each in both orders. Running on hosted arm64 and x86_64.
- 2026-12-31T07:32Z Owner decided (2026-12-30): hold off on suppressing the Dock exclamation mark for real crashes after quit — keep surfacing real exit crashes so we fix them at the app/Flatpak level first, and revisit suppression only if too many third-party apps fail to close cleanly. Owner's words: "Let's wait to see how widespread it is. It's kind of a good idea, we just need apps to behave. We'll do it if too many apps can't be bothered to close properly." Still fix any true false positive (where a cleanly exited app with exit 0 is misread as crashed), if one exists.
- 2026-12-31T07:33Z The owner's decision, 2026-12-30, through the lead coordinator: a real crash while an app closes keeps its mark for now.
  - "Let's wait to see how widespread it is. It's kind of a good idea, we just need apps to behave. We'll do it if too many apps can't be bothered to close properly."
  - What is still repaired here: an app that ended cleanly and is marked all the same, if that is found to happen. The rule that would hide crashes on closing is parked on its branch, not landed.
- 2026-12-31T07:33Z Owner's decision, 2026-12-30, passed on by the coordinator: "Let's wait to see how widespread it is. It's kind of a good idea, we just need apps to behave. We'll do it if too many apps can't be bothered to close properly."
  - So an app that crashes or fails as it closes keeps its mark. The rule that hides it is parked, not to be landed.
  - Parked: branch kit/t2883-false-fault, commit 9c157bf9d5, pushed. Its hosted runs on both processors are still under way.
  - No false report (a clean end that is marked) has been shown to happen, so no new branch is made.
  - Read in the code and its unit checks: an exit of 0 is never marked; SIGTERM, SIGKILL, HUP, INT and PIPE, as a signal or as 128 and the number, are never marked; a stop by the service manager (Quit of the session, sign-out, shutdown) is never told.
  - Two weak spots seen but not shown to happen: a mark stored for an app that is later opened with no unit seen; a window that names another app than its unit, matched by a process id against the compositor's counter.
- 2026-12-31T07:36Z The parked commit 9c157bf9d5 is not finished: the compositor does not compile (a new method window_goes has the name of an existing one, in desktop/compositor/src/apps.rs), so its compositor steps and its Dock checks never ran (hosted arm64, run gh-52923315916). The x86_64 run was stopped. Its shell unit checks pass (161), and 4 of them fail with the old join. Whoever takes it up renames the method first.
  - Result of this task for now: no false report has been shown to happen, so nothing is built and nothing is to land. Parked, waiting for a case: an app's clean end that was still marked.
- 2026-12-31T07:36Z Correction: the x86_64 run (gh-52923323370) had already ended by itself and was not stopped by me. No run of this task is under way.
- 2026-12-31T07:36Z assigned: kit-coordinator
- 2026-12-31T07:36Z No false report was found that really happens. Read in the code and its unit checks, not tried in a running desktop: an app that ends with 0, that is closed by the desktop, or that ends as the person signs out gets no mark.
  - The one case known from the laptop is the game that crashed as it was quitting. Its mark is right by the owner's decision.
  - Parked: the rule that would hide such crashes, 9c157bf9d5 on kit/t2883-false-fault. It does not compile yet and is not landed.
  - Asked of the laptop's journal: which apps ended badly on earlier days. That shows how widespread it is, and whether one was marked without cause.
- 2026-12-31T07:36Z blocked: Parked by the owner's decision: wait and see how many apps crash as they close. Taken up again if an app that closed cleanly is marked, or if the owner wants such crashes hidden.
- 2026-12-31T07:38Z The laptop's journal over all ten starts it still holds, 30 and 31 December: exactly one app ended badly, the game that crashed as it was quitting. No other app failed. So if another app than that game is seen with the mark, it is a false report, and this task is taken up again.
