---
id: T2872
title: Terminal — Follow the first environment download and open the requested shell
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T11:38Z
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
- [ ] On both processors, open the requested shell once after preparation. Check failure, retry, closing, removal and a lost reply without creating an extra shell.
- [ ] On a clean installation, turn on Developer Mode in Settings and reach the first shell in Projects. Confirm reattachment and no second download on reopen.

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
