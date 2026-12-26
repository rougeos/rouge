---
id: T1373
title: Apps — Verify the next Files and Preview changes together with Kit window restoration
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T13:25Z
parent: T118
---

## Goal

Review the five changes after the tenth build. Check Trash and Put Back, browser actions that compete for a source name, app removal from two browsers and picture sizing with the new desktop placement rules.

Check for changes to the tested sources as Kit brings them together. Keep the results separate from a desktop restart and the owner’s design rounds.

## Done when

- [x] Compare each signed change with the Kit candidate. Exercise the affected controllers on Linux arm64 in combination and confirm that the picture placement and launch records remain intact.
- [x] Read the joint jobs on both targets for the final revision. Check the individual cases, record failures or omissions and compare the accepted tree with main before closing the five tasks.

## Log

- 2026-12-24T09:47Z started
- 2026-12-24T09:48Z Applied all five reviewed changes to de37be97c in a separate index. The result matches Apps in 63d4df3ed exactly, tree 2bac50db2. The candidate has not yet taken the launcher repair in its test setup. Sent the difference to Kit.
- 2026-12-24T09:53Z The combined Linux arm64 run passed strict types and structural checks on all five apps. Of 655 checks, 654 passed and one skipped. The 46 mounted Store records matched the prior run. The Settings comparison read the wrong output stream. Its ten records from the combined log match. Repeating with separate capture and the browser window IDs.
- 2026-12-24T09:54Z Repeated the Linux arm64 run with separate capture for Settings. All ten recordings matched T1366, including the diagnostic. All 23 cross-window app removal cases and 46 Store cases matched. The 654 checks passed again. The no-decoder check skips on Linux.
  - All nine Preview frames opted out of saved placement and retained their content sizes. In 20 mounted browser scenarios and two filter controls, all 18 final IDs matched the first frame. The recorded host does not prove native desktop restart.
- 2026-12-24T09:54Z checked: Compare each signed change with the Kit candidate. Exercise the affected controllers on Linux arm64 in combination and confirm that the picture placement and launch records remain intact.
- 2026-12-24T09:54Z blocked: Waiting for Kit’s next joint build on both Linux targets and comparison with main. The combined local candidate is 63d4df3ed.
- 2026-12-24T10:08Z Compared the next Kit draft a10c4fee7 with the reviewed 63d4df3ed. Apps is unchanged, and the launcher setup now matches main at 076c9059f. The Kit changes in packages are new text checks and the T1371 unit name correction.
- 2026-12-24T10:11Z The joint build is running on 1bd7fb761, from 10:09 UTC. Apps matches the first candidate. The latest change only corrects how a Kit window test treats a requested size.
  - Desktop 51562476324 is due for a check at 10:26 UTC and framework 51562471688 at 11:04 UTC. These allow seven and 45 minutes respectively, each with ten extra minutes.
- 2026-12-24T10:11Z blocked: Awaiting Kit jobs on 1bd7fb761 and comparison with main. Desktop check 10:26 UTC, framework check 11:04 UTC.
- 2026-12-24T10:26Z At 10:26 UTC the shared result for desktop 51562476324 was still in progress, 17 minutes after dispatch. Asked Kit once about the delay. The framework follow-up remains 11:04 UTC.
- 2026-12-24T10:27Z Desktop run 51562476324 finished successfully on 1bd7fb761. The framework run is still in progress.
- 2026-12-24T10:29Z I read all eleven successful desktop jobs and compared the eight most recent complete sets of compositor logs. The slowest part took a median 831 seconds end to end and 999 seconds today. Running its checks took 677 seconds today.
  - The longest x86_64 job began 13 seconds after dispatch and spent 138 seconds installing packages. The extra time was inside the job. Use 14 minutes plus ten for the next desktop follow-up. Kit has the timings.
- 2026-12-24T10:30Z Kit accepted the timing evidence for the next weekly review. The revised estimate is fourteen minutes before the ten-minute allowance.
- 2026-12-24T10:32Z Read arm64 unit job 159365726283 at 1bd7fb761. All 808 applicable app tests passed including 21 new ones and the prior 51. Two checks that need a missing decoder skipped. The final name in a directory of 69,579 entries arrived after 2.2 seconds. Waiting for the window checks and x86_64.
- 2026-12-24T10:45Z The Files guide changed in 0ff6925d3 after the build started. Compare that exact documentation change separately if main includes it. No application code changed in it.
- 2026-12-24T10:48Z The shared status at 10:45 UTC reported all arm64 and macOS checks complete. The x86_64 build passed in 10 minutes 32 seconds. Its unit and behavior checks were running. No change to the 11:04 follow-up.
- 2026-12-24T10:49Z Read arm64 behavior job 159365726432 at 1bd7fb761. All 65 Files Home and lifetime cases passed. Twenty rows were visible. The three competing first frames each showed the right folder, with no empty or previous listing. No skipped or unjudged Files cases.
- 2026-12-24T10:59Z The Kit workflow 51562471688 finished successfully on 1bd7fb761. Read both unit logs and both Files window logs. Each architecture passed 808 app tests, including all 72 additions from these two builds, with only the two no-helper examples skipped. Each passed the same 65 window checks.
  - All three competing first-folder requests per target showed the correct listing, with none empty or from the previous folder. Desktop 51562476324 passed as well. The main checkout does not yet contain the five code changes.
- 2026-12-24T10:59Z blocked: Both builds passed. Awaiting the Kit landing of 1bd7fb761 and comparison with main.
- 2026-12-24T11:32Z I compared all five original patches with the copies in the shared branch. All matched and there were no subsequent Apps changes through 1bd7fb761. The ten independent changes in T1388 are already running against it.
- 2026-12-24T12:21Z T1388 has now passed with all five changes on 59361cc84. T1426 can deliver the four Files changes on the existing framework pending its x86_64 result. Only Preview needs Kit T426.
- 2026-12-24T12:38Z unblocked
- 2026-12-24T12:38Z blocked: All four Files changes landed on main in 6f1f9640f through T1426. Only T1367 remains. Preview needs the T426 window interface that Kit tested with us.
- 2026-12-26T13:25Z The remaining Preview change matched the reviewed request in 604d05e9f. I compared it with the two-target run 51946648963 and current main. The four independent Files changes landed in T1426. Both targets passed 65 Files checks and each showed three correct first frames.
- 2026-12-26T13:25Z checked: Read the joint jobs on both targets for the final revision. Check the individual cases, record failures or omissions and compare the accepted tree with main before closing the five tasks.
- 2026-12-26T13:25Z done

## Result

All five changes are on main. Kit’s window interface is present and Preview opts out of saved placement for a new picture. No full desktop restart was tested here.
