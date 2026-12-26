---
id: T1718
title: File dialogs: the framework's half of folders and of reading only
status: done
owner: t378-toolkit-look
area: kit
created: 2026-12-26
updated: 2026-12-26T18:01Z
parent: T935
---

## Goal

The service that answers other apps' file dialogs can give a folder, and can let the person choose between reading only and saving (T935). The framework cannot say either yet, so no app can draw it.

This is the framework's half: what Files is asked, and what it may answer. Drawing it in Files is T659.

It comes before an image offers the dialogs: today the framework refuses a request that holds a word it does not know, so every Open of an app in a sandbox would fail.

## Done when

- [x] The page section: what a request and an answer carry in @rouge-kit/apps for folders and for access, agreed with the apps coordinator before code
- [x] A request for folders and one with the choice reach the app that serves dialogs, and its answer goes back whole; an app that does not know the choice answers as the request asked
- [x] Checked with the real service, both halves from one tree, and with an app built before the change
- [x] The example dialog shows the choice and picks a folder, looked at in light and dark

## Log

- 2026-12-26T15:58Z started
- 2026-12-26T16:01Z The interface is written as a proposal, before any code: section 13 of desktop/portal/docs/file-dialogs.md, on kit/t1718-dialog-access.
  - A request can hold access (what the choice begins with; where it is there it may be changed), and a chosen answer holds what the person left it at. Files says in serves whether it draws the choice.
  - Folders are in the interface already. New: pinChoice refuses a folder that no app is given while the dialog is still open.
  - A key that the framework does not know is passed over with one log line; a kind or a value of picks is refused.
  - Sent to the apps and the kit coordinator, with two questions for Apps.
- 2026-12-26T16:01Z blocked: The apps and the kit coordinator's word on the interface, before any code
- 2026-12-26T16:02Z The kit coordinator agrees with the interface. The page now has the rule for new words as a rule, and says that Files shows nothing about reading only where a request has no choice.
  - Open: the two questions to the apps coordinator.
- 2026-12-26T16:02Z blocked: the apps coordinator's answer to two questions on the interface (message #11532); the code then starts from main, once the twenty-ninth build has landed
- 2026-12-26T16:04Z started
- 2026-12-26T16:04Z The apps coordinator agrees too: Files asks the disk itself whether a selected item can be written, for what it draws only; a refusal by pinChoice after the press on Open is enough; no choice in the request means no sentence.
  - Writing the code now on my branch. Checks run once the twenty-ninth build is on main and merged in.
- 2026-12-26T16:04Z checked: The page section: what a request and an answer carry in @rouge-kit/apps for folders and for access, agreed with the apps coordinator before code
- 2026-12-26T16:11Z The code is written and pushed as 5e5255b4a on kit/t1718-dialog-access: the choice in a request and an answer, unknown keys passed over, the list of folders in pinChoice, the example dialog, the pages.
  - The first compile and its checks run on a hosted runner (gh-51973269716).
- 2026-12-26T16:18Z The first hosted job (gh-51973269716, on 5e5255b4a): types clean, the native module builds, the package's 23 tests pass.
  - Both halves together: 9 checks of folders and 'before' pass, and 6 of the choice failed only in memory. The container starts no program from there, so the check's stand-in for Flatpak did not run. On the other disk all passed.
  - One core test did not compile (a field was missing), so the core's tests have not run yet; the linter was not installed.
  - Both repaired in fcb4c37bb. The second job (gh-51974135484) runs all of it again, with 13 deliberate faults.
- 2026-12-26T16:18Z Correction of the counts in the last entry: both halves together, in memory, had 28 checks that passed and 7 that failed, all 7 for the one reason given. On the other disk none failed.
- 2026-12-26T16:34Z The second hosted job (gh-51974135484, on fcb4c37bb): the core's whole tests, the linter and the package's 23 tests pass. Both halves together pass on both kinds of disk, and so do the portal's steps that use the stand-in for Flatpak.
  - The package as it was before this change, with the new native module and the real service: an Open works and may save, as the choice begins; a folder is refused.
  - 13 deliberate faults: 12 seen. Not seen: Home itself given, where it is on a mounted disk. The code was right and no check said so; f143a2925 adds one, and gh-51976062572 looks whether it sees the fault.
- 2026-12-26T16:34Z checked: A request for folders and one with the choice reach the app that serves dialogs, and its answer goes back whole; an app that does not know the choice answers as the request asked
- 2026-12-26T16:37Z The third hosted job (gh-51976062572, on f143a2925): the check now sees Home given where it is on a mounted disk. So all 13 deliberate faults are seen.
  - Running: the example dialog under our compositor, with real keys and its pictures in light and dark (gh-51976448188). The twenty-ninth build is not on main yet.
- 2026-12-26T16:45Z The example dialog ran under our compositor (gh-51976448188, on ff513553a): it lists real folders, says that Home cannot be given and stays open, and hands over a folder with the choice at reading only and at saving.
  - One check failed: the third folder dialog gave no answer. Probable reason: the check pressed keys within a second of each other, which is typing to the compositor, and a dialog that opens then does not take the keyboard. The check now waits and looks at the keyboard itself.
  - The pictures in light and dark are looked at and right. One thing changed after them: the refusal stayed on the screen after another folder was selected; it goes now.
  - Running again, four times over: gh-51977448449.
- 2026-12-26T16:54Z checked: Checked with the real service, both halves from one tree, and with an app built before the change
- 2026-12-26T16:54Z checked: The example dialog shows the choice and picks a folder, looked at in light and dark
- 2026-12-26T16:54Z The example dialog's checks pass, four times over (gh-51977448449, on c53331f38), and its pictures are looked at in light and dark.
  - The check that had failed passes since it waits a second between its keys and the next request.
  - Reported to the kit coordinator. What is left: main with the twenty-ninth build merged in, the framework's full run on that head, x86_64.
- 2026-12-26T16:54Z blocked: the twenty-ninth build on main; then the merge and the framework's full run
- 2026-12-26T16:56Z The twenty-ninth build is on main and merged in (f24721be5). T935 landed there as one commit with the same text as this branch's base, so what this branch changes is the same as before: 19 files.
  - A fault of mine that my own jobs did not look for: the framework keeps a list of the native functions that an installed app relies on (packages/cli/interface/shared.json), and settleFileRequest has one more argument now. The list has to be written again by its tool.
  - Nothing is published yet, so the interface's number stays 1.0. The new argument is optional and last.
  - A hosted job writes the list and runs all of npm test (gh-51978794759). The full run starts on the commit that has it.
- 2026-12-26T17:07Z The kit coordinator has read the change and accepts it, with one line to change: an app that does not know the choice and answers 'reading only' all the same now gets that, where the request began with saving. What such code says can only make it less.
  - The test has that case. The full run starts on the head with this and with the list, x86_64 beside arm64, as asked.
- 2026-12-26T17:34Z The change is on the thirtieth build's tree (kit/joint-hh-4), with its generated list and one line of a test app put right; its whole runs on both processor types and macOS are running.
- 2026-12-26T17:35Z The change is on the thirtieth build's tree (kit/joint-hh-4), and its whole runs are the coordinator's, on arm64, x86_64 and macOS (kit run 51983252306). No run of this branch's own.
  - The branch has the coordinator's two changes as well (57c35be96): the list of native functions, and the example dialog unpacks its props on its first line. The list's check and the structure test pass.
  - The hosted job gh-51978794759 is stopped: it wrote the list, then its npm test hung, for the job had built no native module. That says nothing about the change.
  - Not judged yet: the last changed line about reading only, and its test. The joint run is the first to compile them.
- 2026-12-26T17:35Z blocked: the thirtieth build: its whole runs, the portal's checks among them, and its landing
- 2026-12-26T17:59Z The two halves together on the thirtieth build's last tree: 35 of 35, six times on arm64 and six on x86_64 (gh-51985492543, gh-51985498249). The regular runs leave these steps out without saying so; that is a task of its own now.
- 2026-12-26T18:01Z done

## Result

On main with the thirtieth build (4f3325d13).

When another app opens a file or a folder, the dialog can show whether that app may save or only read, and the person's choice goes back with the answer. An app can also ask for a folder. The home folder as a whole and hidden folders are given to nobody.

The service and the framework's half were run together on the last tree: 35 of 35, six times on each processor type.

Nothing shows on the image yet. The line that offers these dialogs to apps is added when the base system's part is in (T935).

The regular runs leave those joint steps out without saying so: T1747.
