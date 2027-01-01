---
id: T2916
title: Terminal — Keep prompts and lines in place after resizing and reopening a shell
status: done
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2027-01-01T08:32Z
parent: T507
---

## Goal

Reopen a session at a new width without splitting prompts or adding blank rows. Preserve the running shell and its history.

In the installed x86_64 trial of image 36 (52937945187), shrink Terminal from 30 rows by 110 columns to 22 by 87. The shell answers after reopening. The first prompt starts near the right edge and breaks across rows. Several empty rows precede the second size command.

Compare the pictures before resizing, after resizing and after reopening. Identify what the app, editor and environment service each retain.

## Done when

- [x] Reproduce the misplaced output with generated text. Separate a live resize from replay of the same session. Identify where the first difference enters.
- [x] Keep prior prompts, line breaks and new input in the expected positions after reopening wider or narrower. Preserve session identity and avoid replaying input.
- [x] Check both Linux targets and compare the installed pictures and session behavior after the fix.

## Log

- 2026-12-31T09:50Z started
- 2026-12-31T09:50Z I checked the original pictures in run 52937945187. The prompt starts normally in G7-terminal-answer. After the resize, both size commands are left aligned in G7-terminal. On reopening, G7-terminal-reopened-before already shows split prompts and blank lines before the test asks for the saved variable.
- 2026-12-31T09:52Z At 23b9fabd6d, useShell starts each fresh Attach at 24 rows by 80 columns. In 619ddc093a, Keeper adopts that size for a lone window and replays filtered output after one size. Screen keeps no resize history.
  - The Apps frame reader rejects any second size during replay. Kit orders sizes with output and reports the measured window after replay.
  - Both reopened pictures put the first prompt 80 cells from the left. The seven blank rows and 31 cells before the second size command span 640 cells at 87 columns, exactly eight rows at 80. Compare the same generated redraw bytes at their live widths and at 80 then 87 to verify the mechanism.
- 2026-12-31T09:55Z Preparing a comparison using the pinned Terminal engine and its control. Feed the same generated redraws at the live sizes, replay them at 80 or 87 columns and repeat with the original sizes in order. Measure the column of each prompt and count the blank rows.
- 2026-12-31T09:55Z OS tracks the recorded sizes in T2917 for image 37. A window will request sizes along with replay. Older windows keep their current stream.
  - Kit confirmed the engine can apply sizes in order during replay and stay silent. I requested a way to learn the measured pane size before Attach. A lone attachment today also changes the running shell to 24 rows by 80 columns before the real size arrives.
  - Apps needs to request the sizes, accept the additional size frames and defer attaching until the pane is measured. New Shell asks the service to create a session before that pane exists. Check both paths.
- 2026-12-31T09:56Z Prepared eight measurements with the pinned engine and the Kit control. One redraw fits both real widths. A longer one fits only the original 110 columns, so it can distinguish using the final width throughout from replaying changes in order.
  - The shell and embedded Rust parsed. No hosted result yet. The redraws are generated and the installed shell’s exact output remains unknown.
- 2026-12-31T09:56Z Started x86_64 trial 52943608071 with the pinned engine and the Terminal control. Kit tracks the measured size before connecting in T2918.
- 2026-12-31T09:59Z I read all eight comparisons from x86_64 run 52943608071. The linked engine and the actual Kit control agreed on every row and wrap flag. With 86 spaces between two carriage returns, once at 110 columns and eight times after shrinking to 87, both live prompts started at the left. Replaying everything at 80 and widening to 87 moved them by 80 and 640 cells, with exactly seven blank rows, as in the installed pictures.
  - Changing the first redraw to 109 spaces showed why using only the final width is insufficient. A fixed 87 added a row above the first prompt. Replaying the original widths matched live output in both cases. The text was generated. The installed shell’s actual bytes were not recorded.
- 2026-12-31T09:59Z checked: Reproduce the misplaced output with generated text. Separate a live resize from replay of the same session. Identify where the first difference enters.
- 2026-12-31T10:03Z I paired the Terminal trial from image 36 with Kit’s measured pane size from T2918 in d7d3466e02. The app tree is unchanged. OS is testing an optional sizes argument to Attach. This branch is for integration only.
- 2026-12-31T10:05Z Kit now reports pane size before a session connects. I will wait for it on first attach and recovery, and accept sizes in order with the replayed text.
  - Desktop 85 also requires the paste confirmation handler. This trial declines a paste that needs confirmation until T507 settles the warning.
- 2026-12-31T10:07Z The earlier hosted trial used a single replay size and attached hidden tabs immediately. The revised trial will compare the Attach size with the visible pane, check for silence before the replay ends and compare the prompt positions before and after reconnecting.
- 2026-12-31T10:08Z The first attach and recovery now use the measured view. A restored tab waits for layout while a connected tab keeps reading when hidden. The frame reader accepts each size in order with output.
  - Type checking passed. Memory pressure delayed local checks by about three minutes. The test suite still needs a turn under the shared lock.
- 2026-12-31T10:09Z All 49 Terminal tests and type checking passed on the Mac. These include late layout after close, an unseen restored tab, recovery at the latest measured size, malformed size frames and replay with no input or resize sent.
  - The workspace tests supplied layout events. The stream tests used a local test service. The running Linux pane still needs verification.
  - NewSession still starts at 24 rows and 80 columns before it has a pane to measure. Measuring it first would need an unsaved pending pane for a new workspace, tab or split. This trial changes attachment only.
- 2026-12-31T10:09Z The revised hosted check compares the two prompt positions in pixels before and after the 110 to 87 column replay. It checks the size of each newly attached view, the old single-size response, silence before live input and a hidden tab’s first attachment after reopening.
  - The shell and embedded Python parsed. No new hosted result yet.
- 2026-12-31T10:11Z The app-only changes at 24c8eb9336 passed all 49 tests and type checking. I started arm64 52945683890 and x86_64 52945683914 with Kit’s T2918 and a test environment service.
  - Attach and recovery use the measured view. An unvisited tab waits for its first layout. Creating a session still sends 24 rows by 80 columns before there is a pane. The new service applies later replay sizes. This branch is separate from the Terminal pin for image 36.
- 2026-12-31T10:19Z I checked both hosted runs at 24c8eb9336, arm64 52945683890 and x86_64 52945683914. Type checking and all 49 tests passed on each. I compared the running Terminal pictures. The two markers stayed at (6, 51) and (6, 81) after narrowing from 110 to 87 columns and reconnecting. Both stayed at the left on reopening at 110.
  - Eight attachments used the measured grid, including split panes and a restored tab first visited later. The test service received exactly the six intended inputs and nothing during replay. The old single-size response also worked.
  - OS reports the real service passed on both processors in 52945775265. The combined app and service still need an installed trial.
- 2026-12-31T10:19Z checked: Keep prior prompts, line breaks and new input in the expected positions after reopening wider or narrower. Preserve session identity and avoid replaying input.
- 2026-12-31T10:19Z blocked: Waiting for the app to join Kit T2918 after image 36 and OS T2917 in image 37. Repeat the installed resize and reopen trial with the running shell, including both Linux architectures.
- 2026-12-31T10:28Z The Kit coordinator accepted 24c8eb9336 over T2918 for desktop 86. Leave the image 36 app on 3db52b5605.
- 2026-12-31T10:30Z I compared T2918 at b9a6ba3168 against decb0bef62. Only tests and documentation changed. Kit measured 200 to 360 ms for 256 changes in 10,000 lines, compared with 5 ms for a single size. Kit asked OS to bound the count at 64. The app accepts any count in sequence. When dropping older sizes check the first retained text and the final grid.
- 2026-12-31T10:31Z OS confirmed 999b873e37 limits each screen to 64 changes, up to 128 across both screens. It joins changes with no intervening output and keeps the sizes of the first retained byte and the current grid. At the limit an intermediate change with the least output is dropped. Check real redraws at that boundary in image 37.
- 2026-12-31T10:47Z I checked the three-way merge of the new session menu in e4659d5dac with the resize work in 24c8eb9336. It is clean. Keep resize replay for desktop 86 after image 36.
- 2026-12-31T11:01Z unblocked: The new paste approval changes the same shell and mounted test as the resize branch. Supply Kit with one clean resize change on top of the approved paste code.
- 2026-12-31T11:01Z A trial merge of 24c8eb9336 onto ccb26e2734 found two conflicts. The old branch adds the interim paste refusal, which would override the new dialog. Each branch also registers terminal events separately in the mounted test. Keep the approved shell and share one event listener per terminal. Asked Kit to hold the old revision.
- 2026-12-31T11:02Z I paired the approved paste change with Kit’s measurement support at b9a6ba3168. The six resize paths include the merged test listener. The live dialog and menu match ccb26e2734. The size and replay sources match 24c8eb9336. All 52 local tests, the type check and bundle passed.
- 2026-12-31T11:03Z Hosted runs 52952885619 and 52952890762 are checking 9a0688740d on kit/t2916-paste. Check both prompt coordinates before and after reconnect. In a split, cancel a multiline paste with Return, then after reconnect confirm a new one-line paste and require the input only in the selected pane.
- 2026-12-31T11:07Z The combined runs are still active after four minutes. The last pair took just over four minutes on arm64 and five minutes on x86_64. This revision needs the native Terminal module built on the runner.
- 2026-12-31T11:08Z I read arm64 52952885619 and x86_64 52952890762. Both passed 52 tests, type checking and the bundle build. Both markers kept the same coordinates after narrowing and replay. At 87 columns they were at (6, 51) and (6, 81) before and after. The two builds and the three pictures I compared matched.
  - In the running split, Return canceled the warning without sending anything to either pane. After reconnect, Paste sent one line to the chosen pane only. All eight attachments and the restored hidden tab passed against the test service. Sent Kit only 9a0688740d after the warning and T2918 for desktop 86.
- 2026-12-31T11:08Z blocked: Waiting for desktop 86 and image 37 with the session service in T2917. Test live resize and restore with an installed shell, including 64 size changes per screen and the first retained line on both processors.
- 2026-12-31T11:10Z OS reproduced misplaced prompts on arm64 after resizing and reopening, as on x86_64. The trial included the earlier Terminal and session service. Kit confirmed that the only resize commit for desktop 86 is 9a0688740d after the paste warning and T2918.
- 2026-12-31T12:09Z Kit reports that all unit groups passed for desktop 86. I checked the Terminal tree at 2ed25bb569 against 9a0688740d. They match. The full runs and installed check remain open.
- 2026-12-31T16:49Z I verified the Terminal tree on main at 77bfc5ef59 matches the tested 9a0688740d. The complete framework and desktop runs passed on both processors. The remaining check needs the installed session service.
- 2026-12-31T16:49Z blocked: Waiting for image 37 with the session service in T2917. Test live resize and restore with an installed shell, including 64 size changes per screen and the first retained line on both processors.
- 2027-01-01T01:21Z TEST image 37, x86_64 and arm64 (4 KiB pages): the fault is still there. After about 30 corner resizes (under 64 size changes), close and reopen: numbered lines stay, but prompts come back indented and split, where before closing they started at the left. Also with over 64 changes. Smallest case still being measured.
- 2027-01-01T01:46Z Smallest case on x86_64: 1 shrink, 1 grow, 4 drags and up to 16 drags kept every line; 20 drags (about 40 size changes, a command every 4) did not: a line at the left came back indented about 76 columns after reopen. Not fixed; the Done when item stays open.
- 2027-01-01T01:47Z On TEST image 37 the repair holds for one resize but not for many. After about 20 drags of the corner with commands between, a reopened session shows prompts in pieces and lines indented by 75 to 90 columns, on both processors. Up to 16 drags pass, and no line is lost. I looked at the pictures.
  - An agent reproduces it outside the image and finds where the first difference enters. The repair is for desktop 89.
- 2027-01-01T02:23Z Reproduced off the image: the real session holder, bash and the linked engine. Cause: the holder keeps 64 size changes (screen.rs, MARKS); 28 drags are 114, and the dropped ones make the replay differ. The trial counted 57-61 by polling every 0.1 s, which undercounted. With all sizes kept the replay matches live cell for cell.
  - The fix belongs to the session service (area os), not to Terminal. Test on kit/t2916-sizes, apps/terminal/storm; hosted runs started on both processors.
- 2027-01-01T02:41Z Hosted runs of the storm at 5d5330ab3d: arm64 53076002829 and x86_64 53076008062. Each: Terminal types and 73 tests pass; holder as it is, 20 of 20 replays differ; with 1024 sizes kept, 0 of 20, and the holder's 38 tests pass.
  - Copying joins rows partly for another reason: a shell with no terminfo leaves a wrapped mark live too (4 rows live and replayed); the dropped sizes raised it to 8 in the replay.
  - For os-coordinator (through apps-coordinator): raise MARKS; the cost is about 1 to 1.4 ms a size with a full history (T2918). No change made in os/ or kit/.
- 2027-01-01T02:41Z Cause found: the session service keeps 64 changes of size for a screen. 28 drags of a corner make about 114, so it drops some, and that output is replayed at the wrong width. This corrects the trial’s count of 57 to 61, which polled too slowly.
  - With the real session holder, real bash and the linked engine, 20 of 20 replays differ at 64 and none of 20 at 1024, on arm64 (53076002829) and x86_64 (53076008062). I read both outputs.
  - Nothing to change in Terminal. Sent to OS with the test, kit/t2916-sizes 5d5330ab3d.
  - Joined rows on copying have this cause in part. The rest comes from a shell without terminfo, as in the trial’s small environment, and shows live too.
  - Left: the installed check after the service’s change.
- 2027-01-01T02:43Z OS took the proposal: 512 sizes are kept, about 120 drags, and past that the oldest goes first. Reopening takes at most about 0.7 s longer. It is base/terminal-sizes 236281909e. Our test runs on it on both processors, also with 160 drags. If green it goes into image 38, where the installed check follows.
- 2027-01-01T03:04Z OS ran the storm test on its 512 sizes: 0 of 20 replays differ on each processor at 28 drags, and 0 on x86_64 at 120 and 128. At 160 drags the oldest prompts far up are broken. It is in image 38, whose first full run is 53078466078. Check it installed there.
- 2027-01-01T06:42Z Image 38 is on main (dc24ddc4fa), with the 512 sizes. The installed check has begun, with the drags that failed on image 37.
- 2027-01-01T06:46Z i38-terminal: started the installed check on TEST image 38 (20, 28, 70 and 120 drags) on both processors.
- 2027-01-01T07:57Z i38-terminal, TEST image 38, x86_64: 20, 28, 70 and 120 drags, close and reopen, every line in place and the picture unchanged (run 53104073894). arm64 not run yet: the Mac's machine room was given to OS.
- 2027-01-01T07:58Z Image 38, installed, x86_64: after 20, 28, 70 and 120 drags with close and reopen, every line is where it was, with no pixel different (53104073894). On image 37 this failed from 20 drags on. arm64 is still to run; it waits for room on the Mac.
- 2027-01-01T08:11Z OS's checks are through and the Mac has room again: the arm64 drags run now.
- 2027-01-01T08:32Z i38-terminal, TEST image 38, arm64: 20, 28, 70 and 120 drags, close and reopen, every line in place and the picture unchanged. With x86_64 (run 53104073894) both processors pass on the installed system up to 120 drags. The third Done-when item is met; closing is the coordinator's. Past 160 drags the oldest prompts are known to break.
- 2027-01-01T08:32Z checked: Check both Linux targets and compare the installed pictures and session behavior after the fix.
- 2027-01-01T08:32Z done

## Result

Lines and prompts stay where they are after a window is resized, closed and opened again, on an installed system and on both processors. On image 38, 20, 28, 70 and 120 drags with a command every 4 left no pixel different. On image 37 this failed from 20 drags on.
  - The session service keeps 512 sizes. From about 160 drags in one session the oldest prompts, far up, can still break.
  - Not tried on the M1 Air’s 16 KiB pages.
