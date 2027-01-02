---
id: T2872
title: Terminal — Follow the first environment download and open the requested shell
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2027-01-01T19:30Z
blocked: Does Terminal explain why you have to wait the first time you open a shell in Development? Terminal needs to download about 400 MB of software. Check whether you can tell where the shell will open when the download finishes and what to do if it fails.
waiting: the owner
parent: T507
preview: canvas kit/t507-focus: Apps/Terminal/First download; Apps/Terminal/Retry download
---

## Goal

After turning on Developer Mode, an administrator can open Development in Terminal. The first shell needs a download. Show what is happening and open the requested shell when it finishes (T507, T2866, T2867, T2868).

Keep the selected environment through the wait. If the download fails, explain why and let the person try again. Never start another shell after an uncertain reply.

## Thread

- 2026-12-31T05:54Z agent, iteration 1: Is it clear that the first shell needs a download and will open in Projects when it finishes?
  - In First download, press Start and Open Shell. The preview takes six seconds. Use the controls above the window to compare an estimated size with an unknown size.
  - In Retry download, try a full disk or a lost connection, then press Retry. These are examples. Nothing downloads and no commands run.

## Done when

- [ ] Review the first download, unknown size and retry states in the Terminal preview with the owner.
- [x] On both processors, open the requested shell once after preparation. Check failure, retry, closing, removal and a lost reply without creating an extra shell.
- [x] On a clean installation, turn on Developer Mode in Settings and reach the first shell in Projects. Confirm reattachment and no second download on reopen.

## Log

- 2026-12-31T05:49Z started: I read the OS interface at 674a6b645f and Kit’s plan in T2871. First design the download, unknown total and failure states in the existing Terminal window. Keep the separate warning about pasting in T507.
- 2026-12-31T05:49Z Terminal uses only List, NewSession and Attach. The first start can need about 400 MB. A preparing refusal confirms no shell was created. Check List once a second while the person is waiting and continue only for the same environment when ready. A missing reply still means check the session list and let the person choose.
- 2026-12-31T05:50Z The picker in the live app uses one row per environment. I’ll keep that layout, show the first download size before starting and replace the button with Kit’s progress ring while waiting. This preview branch lacks the canvas controls for changing examples, so the failure example will put the reason selector outside the Terminal window.
- 2026-12-31T05:50Z The OS trial at 80a02e56ba includes the interface unchanged. It uses a prepared environment to check Terminal separately from creation of the first environment. Testing the actual first download still needs the new app logic.
- 2026-12-31T05:52Z Added two examples on the focused branch. Start and Open Shell and Retry use a six-second script that goes from an unknown size to a growing estimate, then opens a sample prompt in Projects. The menu is shared with the other six examples.
- 2026-12-31T05:52Z I reviewed the Kit calls in a55c15238c. Use developmentEnvironmentsService.read, newSession and waitForSetup for the download, including an abort signal on window close. Keep Attach and session frames in Terminal. A second preparing reply should return to an explicit choice, never loop on NewSession.
- 2026-12-31T05:53Z Kit is updating waitForSetup after review. About 15 seconds of unreadable replies will return unavailable. A readable response restarts that count. A download with no size estimate can still take as long as it needs. A retry should reconnect to the download.
- 2026-12-31T05:53Z The first offscreen comparison matched all 24 T507 pictures. I shortened the network message after it wrapped by one word and checked each failure, both progress states and the Projects prompt separately with the sample held still.
- 2026-12-31T05:54Z Signed local a045c8f49c on kit/t507-focus adds Apps/Terminal/First download and Apps/Terminal/Retry download. Use the controls above the window to hold a state or choose a failure.
  - Terminal types passed. All eight examples rendered in light and dark at 1× and 2× with the existing module. All 24 pictures of T507 still match.
  - This is a design preview with example data. No downloads, service calls, commands or interaction tests. The coordinator will review it before posting.
- 2026-12-31T05:54Z preview: canvas kit/t507-focus: Apps/Terminal/First download; Apps/Terminal/Retry download
- 2026-12-31T05:54Z I reviewed the first-use estimate, both progress displays, the network and disk messages and the Projects prompt. All 24 previous Terminal pictures are identical. The preview uses an older canvas with the same installed module as T507. No real account or environment is involved.
- 2026-12-31T05:54Z blocked: Waiting for owner review of the download and retry examples. Connect T2871 after review. The installed test needs the first environment from T2867, the switch in T2868 and the package in T2866.
- 2026-12-31T05:58Z Checked the fix at 1322b7e6d5. The service reader now distinguishes a long download from 15 seconds without a readable reply. Treat the latter as unavailable without displaying its internal reason. The first usable reply resets the timer.
- 2026-12-31T06:13Z Kit accepted 1322b7e6d5 for desktop 85. If a downloaded image has disappeared, the service may return preparing again after reporting ready. Stop after one repeat and offer a fresh press. Closing Terminal stops the wait and must not start a shell later. The preview does not promise to cancel a shared download.
- 2026-12-31T07:05Z blocked: Does Terminal explain why you have to wait the first time you open a shell in Development? Terminal needs to download about 400 MB of software. Check whether you can tell where the shell will open when the download finishes and what to do if it fails.
- 2026-12-31T11:37Z The example of about 400 MB describes the current test download. OS is evaluating a different default in T2939. Kit’s T2871 reader provides byte counts only during a download.
  - For live Terminal, omit a size when the service has no estimate. Keep the requested environment through the wait. Check the estimate and destination with the image chosen in Settings (T2726).
- 2026-12-31T11:38Z OS confirmed there is no estimate before the download begins. During the download, the estimated total can grow. The service can report progress even when that total is unknown.
- 2026-12-31T22:13Z On image 36 the first shell of a fresh account says it couldn’t start while the environment’s image is still downloading. The service answers “preparing” and Terminal has no case for it. Read in the code, not yet seen on a machine.
  - An agent is connecting the wait on kit/t2872-live, from desktop 88 at 68d3baf9c9. It uses the look of iteration 1. The question about that look stays open.
  - I asked the lead coordinator whether it may land before the owner’s answer.
- 2026-12-31T22:14Z The lead coordinator approved landing the wait and its progress display in desktop 88 with the look of iteration 1 (#21264). This is not the owner’s answer. The design question stays open and changes to the look follow after it.
- 2026-12-31T22:15Z t2872-live: started on kit/t2872-live. Connecting Kit's waitForSetup to Terminal's two ways of starting a shell.
- 2026-12-31T22:21Z t2872-live: pushed 77aaad6d85 on kit/t2872-live. Terminal now follows the download and asks for the shell once more when it is ready. Terminal's tests and types pass on the Mac. The download, unknown size and failed pictures rendered off screen in light and dark. Started hosted runs on both processors with a running window and a test environments service.
- 2026-12-31T22:27Z t2872-live: hosted runs passed on 77aaad6d85, arm64 53047738484 and x86_64 53047754383. Types and 70 Terminal tests passed on each, and I looked at the running window on x86_64.
  - With a test environments service, a failed download and Retry ended in exactly one shell. Closing during the wait started none. Removal and a lost reply are covered by the tests.
  - Not yet seen: a real download on an installed image. Terminal ships no translations yet, so the new text is English only.
- 2026-12-31T22:27Z checked: On both processors, open the requested shell once after preparation. Check failure, retry, closing, removal and a lost reply without creating an extra shell.
- 2026-12-31T22:28Z Reviewed 77aaad6d85 and read both hosted runs (53047738484 arm64, 53047754383 x86_64). Both passed at that commit, including the running window against a test service.
  - One fix before it goes to Kit. If the person moved to another shell during the download, its end switched the window while they typed. The new shell should wait in the menu instead.
  - Terminal has no translations yet, so the new text is in English like the rest of the app.
- 2026-12-31T22:29Z t2872-live: fixed a fault found in review. A download that ended after another shell was chosen switched the window to the new shell, or replaced the current one with the failure.
  - It now leaves the shell, tab and pane in use. The new shell waits in the menu, and Retry there shows the reason. The new tests fail on 77aaad6d85 and pass with the fix, 73 in all on the Mac. Hosted runs on both processors started.
- 2026-12-31T22:31Z priority: high
- 2026-12-31T22:34Z t2872-live: hosted runs passed on 3360833014, arm64 53048649848 and x86_64 53048660902. Types, all 73 Terminal tests and the running-window check passed on each.
- 2026-12-31T22:35Z Reviewed 3360833014 and sent it to Kit for desktop 88. A shell that arrives while the person is in another one now waits in the menu.
  - Both processors passed at that commit (53048649848 arm64, 53048660902 x86_64), with 73 tests and the running window. It joins kit/joint-88 without a conflict.
  - The case with another shell in front is covered by unit tests only. A real download on an installed image is still to be checked.
- 2026-12-31T22:35Z blocked: Waiting for desktop 88 to land and an installed image that carries it. On a fresh account, open the first shell during the real download on both processors. The owner’s answer on the look (iteration 1) is still open.
- 2026-12-31T22:35Z blocked: Does Terminal explain why you have to wait the first time you open a shell in Development? Terminal needs to download about 400 MB of software. Check whether you can tell where the shell will open when the download finishes and what to do if it fails.
- 2027-01-01T00:38Z Terminal named the wrong Settings page for Developer Mode: General instead of Account. Found while reading image 37’s log. Repaired on kit/t2872-live at d704879d53 and sent to Kit for desktop 88. Types and 73 tests pass on the Mac; no hosted run of its own.
- 2027-01-01T01:35Z OS saw the fault on the test PC with image 36: the first press says it couldn’t start a shell while the 388 MB download runs well, and a second press opens the shell in Projects. The repair is in desktop 88. OS looks at it again on image 38.
- 2027-01-01T02:33Z The owner asked that an environment is prepared as soon as it is created (T2986, OS). Terminal’s wait then follows a download that already runs. What Settings and Terminal show before the press is T2987.
- 2027-01-01T02:46Z On main with the 88th desktop build (ab0611d25c), green on both processors. It stays open until it is seen on image 38.
- 2027-01-01T02:47Z On main with desktop 88 (ab0611d25c). The Terminal sources match d704879d53. Check a real first download on image 38, on a fresh account. The question about the look stays open.
- 2027-01-01T06:42Z Image 38 is on main (dc24ddc4fa). The check of a real first download on a fresh account has begun, on both processors.
- 2027-01-01T06:46Z i38-terminal: started the installed check on TEST image 38, a real first download on a fresh account (x86_64 hosted, run 53102539062, and arm64 on the Mac).
- 2027-01-01T07:57Z i38-terminal, TEST image 38: on both processors a fresh account turned on Developer Mode in Settings, pressed once, and the real download ended in a shell in Projects with the keyboard. Reopening kept the shell, with no second download.
  - A network lost mid-download is not said: the window stays on Downloading and goes on when the network is back (both).
  - Closed and reopened while the download runs, the window shows no progress and does not open the shell (x86_64, run 53108322350; arm64 not checked).
- 2027-01-01T07:57Z checked: On a clean installation, turn on Developer Mode in Settings and reach the first shell in Projects. Confirm reattachment and no second download on reopen.
- 2027-01-01T07:58Z Checked on image 38 with the real download (363 and 380 MB), fresh accounts, both processors. One press shows the progress, and the shell opens by itself in Projects with the keyboard, after 14 to 23 seconds.
  - A lost network is not said; the download goes on when it is back. That is for the service (T3010).
  - Closing the window ends the wait. Reopened while the download runs, it says that the first shell needs a download and shows no progress. The repair is built in T2987.
  - Open on arm64: reopening while the download runs. The question about the look stays open.
- 2027-01-01T08:32Z i38-terminal, TEST image 38, arm64: closed and reopened while the download runs, the row says The first shell needs a download and New Shell, also after the download ended; a press then opens the shell. The same as x86_64 (T2987).
- 2027-01-01T08:32Z The last arm64 steps are in: reopening during the download shows the old sentence there too, and T2987 repairs it. The rest passes on both processors as logged.
- 2027-01-01T19:30Z priority: cleared
