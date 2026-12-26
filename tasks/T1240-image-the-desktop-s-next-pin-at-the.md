---
id: T1240
title: Image: the desktop's next pin, at the seventh joint tree
status: done
owner: t245-app-delivery
area: os
created: 2026-12-24
updated: 2026-12-24T09:22Z
---

## Goal

The image takes the desktop's work since b6fe0bf4, at the commit of Kit's seventh joint tree, 3687a4105, which is on main.

With it go:

- T251: the files of ours for Thai and Korean, and Rouge System as one name for the interface font.
- T1159: the apps service answers to com.rougeos.Apps alone. Its former name goes.
- T1183: the framework's package says which steps it serves.
- T1238: Files, packaged under an account's trial id, beside the image's copy.

What stays out: the look of GTK apps (T761). Its service comes with the eighth tree.

## Done when

- [x] Every reference to the desktop's commit is at 3687a4105, and each vendored digest is worked out again there
- [x] Thai and Korean text is drawn with our files in a program that is not ours, read on the image
- [x] The apps service has one name, and the desktop's reader lists the image's apps under it
- [x] Files under an account's trial id and the image's Files run side by side, each with its own data, and the same after a restart of both
- [x] One full run on the branch is read job by job, and Files' first frame beside main's is told to the coordinator

## Log

- 2026-12-24T05:10Z started
- 2026-12-24T05:10Z Started: branch base/desktop-pin6, from main at 6272b7ff4. First everything is prepared locally; one push when the coordinator says so.
- 2026-12-24T05:13Z The references are at 3687a4105 and each vendored digest is worked out again from nothing: the framework's is new, the compositor's and the system helper's are as before. The portal service keeps its own pin; its lock file is unchanged.
  - The fetch, the three licence steps and the five script elements' steps pass on the new tree.
- 2026-12-24T05:16Z The apps service has one name now (T1159): the former one is out of the service, its tests and its page.
  - 33 of its 38 crate tests pass here; the other five need our patched Flatpak library and run in the image's build.
  - F14 also lists the image's stand-in app through the desktop's own reader, taken from its source.
- 2026-12-24T05:17Z Thai and Korean in our own files are in the pin (T251): the image's font folder, the framework's, both launchers and the preferences.
  - F1 asks for system-ui and Rouge System in Thai, Korean, Japanese and Chinese, and has Pango's own program draw three words: the files it drew with are compared with ours by sha256. Tried in the build machine; on the image it runs with the pin's run.
  - Nothing special was needed for the files' date: every file gets the image's one date when it is packed.
- 2026-12-24T05:18Z The framework's extension says which steps of its interface it serves (T1183), with Kit's command run on the commit it is built from.
  - DL1 reads that and what each app on it needs from the source's list, before any download. Tried on a small handmade source: it passes, and fails as soon as one app in it was packaged without the word.
  - The refusal itself is the apps service's, on the branch that installs.
- 2026-12-24T05:23Z Files under the trial's id is in the delivery test (DL5), after the apps side's recipe.
  - It is built by the framework's own command and kept in a repository of its own beside the one we would publish. The test opens, closes and opens again a window of each, and after each step reads that only that app's saved windows changed.
  - That a window shows the person's folder is read without an eye: a marker there is renamed, and the window's picture must change.
  - Tried here: the packaging, the repository's steps and the reader through all seven steps. The machine's part runs with the pin's run.
- 2026-12-24T05:24Z Prepared and not pushed: five commits on the local branch base/desktop-pin6, ready for the coordinator to read. It waits for the word to push.
- 2026-12-24T05:26Z The five commits are read by the coordinator and accepted: the pin at Kit's seventh joint tree, Thai and Korean in the interface font, the store service by its one name, the framework's word on which steps it serves, and Files as a trial beside the image's Files.
  - Checked beside the reading: the program that draws the font test is in the development image, and the desktop's reader asks for the service by its present name first.
  - Next: one push and one full run. The trial's test (DL5) runs there for the first time.
- 2026-12-24T05:27Z The coordinator read and accepted the five commits. Pushed once, with the trigger line in a commit of its own: full base run 51517767048 on 0d7203130.
- 2026-12-24T06:01Z The full run 51517767048 is red in the aarch64 image job: delivery/framework.bst stopped at my check of the word it serves, which uses grep, and that element's sandbox has none. The word itself was right (1.0-1.0). The x86_64 image job will stop at the same place; no test has run.
  - The check is now the shell's own, tried with only the core tools on the path. Committed locally, not pushed: the coordinator is asked first.
- 2026-12-24T06:02Z Full run 51517767048 stopped at the framework's extension: a check of ours used grep, which that element's sandbox does not have. No test has run. The correction is read by the coordinator (6a5cc2c16); a second full run follows, from what the first one compiled and saved.
- 2026-12-24T06:03Z Three corrections are pushed, and the full run is now 51523003288 on 4f9997b20, with no job words. The two runs before it were cancelled by the pushes; no test ran in either.
  - The framework's word is checked without grep. The repository's checks stop the build when grep is missing, so they cannot pass by themselves.
  - DL5's waiting helper asked again after it had succeeded, which the reader refuses, so the test could only be red: found by Apps, corrected. Windows that cannot be read no longer count as closed.
  - All seven steps of DL5 now pass here through the test's own code, with the machine, the apps and the pictures stood in for.
- 2026-12-24T06:04Z Second full run 51523003288 on 4f9997b20 is under way. In it beside the build's correction: the trial's test (DL5) asked twice after it had held and could only be red, found by the Apps coordinator; and an unreadable list of windows no longer counts as no window.
- 2026-12-24T06:38Z Run 51523003288: both images build, F1 and DL1 to DL4 pass, and DL5 is red by the test's own code. The other groups are still running, so nothing is pushed before they end.
  - What held in DL5: the trial installs, reaches the person's folder, and both apps say which step they need.
  - Why it is red: the test launched the image's Files with a command that ends as soon as it has asked, and Files refuses a caller whose process it can no longer read. The test now calls as its desktop entry does and waits for the answer.
  - A second fault would have come next: a window that nobody pressed for opens behind the one with the keyboard, here the demo's. The test closes the session's first windows before it starts.
- 2026-12-24T07:01Z The full run 51523003288 has ended: DL5 is its only red, everything else passes. Files' first frame is 1.02 of main's (150.4 ms beside 147.1), under the limit of 1.10.
  - DL5's correction is pushed, for the memory group alone: run 51531681500 on d788c08dd. The landing rests on both runs.
- 2026-12-24T07:30Z checked: Every reference to the desktop's commit is at 3687a4105, and each vendored digest is worked out again there
- 2026-12-24T07:30Z checked: Thai and Korean text is drawn with our files in a program that is not ours, read on the image
- 2026-12-24T07:30Z checked: The apps service has one name, and the desktop's reader lists the image's apps under it
- 2026-12-24T07:30Z checked: Files under an account's trial id and the image's Files run side by side, each with its own data, and the same after a restart of both
- 2026-12-24T07:30Z checked: One full run on the branch is read job by job, and Files' first frame beside main's is told to the coordinator
- 2026-12-24T07:30Z On main. DL5 passes in run 51531681500 with all seven steps: Files under a trial id and the image's Files each open, close and come back with their own data only. The full run 51523003288 passed otherwise; both are read by the coordinator.
  - Files' first frame, no graphics card: 150.4 ms beside main's 147.1. The product images do not change; the TEST image is 11.9 MB larger, unpacked.
- 2026-12-24T07:31Z DL5 passes in run 51531681500 on d788c08dd, all seven steps, and so does the rest of the memory group. It adds 49 s to the group.
  - With the full run 51523003288, red in DL5 alone, every test has passed. The branch is ready for the coordinator to land; main is not merged in, as asked.
- 2026-12-24T09:11Z Its work is on main; what is left is the reading of main's run 51541895231, which is testing now. Nobody works on it meanwhile.
- 2026-12-24T09:22Z done

## Result

The desktop's seventh joint tree is in the image; main's full run is green (51541895231).
