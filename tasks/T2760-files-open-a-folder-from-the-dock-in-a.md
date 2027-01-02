---
id: T2760
title: Files — Open a folder from the dock in a new window
status: done
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2027-01-01T19:20Z
parent: T1709
---

## Goal

Follow Open Folder from the dock to Files. A person working in an existing window should keep their place when they open a folder from the dock.

## Done when

- [x] Identify the request and agree with Kit how to distinguish it from ordinary launches and other folder requests.
- [x] Check the first window, a second one with the original selection intact, and an unavailable folder. Check launching Files normally still works.

## Log

- 2026-12-30T07:25Z started
- 2026-12-30T07:25Z Mac reported that Open Folder in the dock should open a new window on the Air. Kit’s open request supplies only paths. There is no way for Files to tell the dock from other requesters on that path.
- 2026-12-30T07:25Z blocked: Kit is checking how the dock can request a new folder window. Today an open request contains only paths. Keep other callers’ behavior until the scope is settled.
- 2026-12-30T07:26Z Lead coordinator, December 29, 2026
  - “confirmed — keep it scoped to Dock "Open folder" opening a new Files window (via a dedicated new-window action/flag from the dock), without changing unrelated external folder requests.”
- 2026-12-30T07:26Z blocked: Waiting for the dedicated request from Kit. The lead confirmed that only Open Folder from the dock should open a new window.
- 2026-12-30T07:27Z Kit's half is agreed: the dock's Open Folder sends the ordinary opening with one more optional field, isInNewWindow, and Files shows the folder in a new window when it is there. No other folder request changes, and the base needs no change. Being built with T2754.
- 2026-12-30T07:28Z checked: Identify the request and agree with Kit how to distinguish it from ordinary launches and other folder requests.
- 2026-12-30T07:28Z unblocked: Kit confirmed isInNewWindow on folder open requests. Handle the flag in Files and return the new window’s ID. Await Kit T2754 for the published launch type.
- 2026-12-30T07:30Z The launch handler always picks the focused browser before it checks the request. I’ll route a flagged Open to a separate browser and keep the same folder checks and reply path.
- 2026-12-30T07:31Z All three dock tests failed against the existing code. The second request returned the first window in both startup modes. Closing it also canceled a separate request for another folder.
- 2026-12-30T07:32Z The three cases now pass, along with 98 other launch tests and the Files type check. Ten Linux cases were skipped on the Mac. Checking two requests arriving while the first window is still loading.
- 2026-12-30T07:32Z I held the first read open and asked for another folder. When Files had a last closed window, both openings claimed its placement ID. Reserve that place only for the first window and check it again at the database write.
- 2026-12-30T07:35Z The first window now keeps its place if the second finishes opening first. Both launches return the right IDs. The dock request also finishes when the person closes the original window.
  - Files type checking and all four new cases passed. The launch and window tests passed 154 cases and skipped 19 on the Mac. The installed dock and Linux checks still need Kit T2754.
  - One earlier run timed out while checking a pending selection at Quit. This also occurred in two of three repeats on untouched 801ca31cba. All three repeats with these changes passed.
- 2026-12-30T07:38Z I checked the window reservation and the four regressions against Kit’s published launch interface at e03cf878d3. The Files change uses the new field directly. It is 9e22721e09 on kit/t2760-dock-folder, ready to join Kit’s build 81 group.
  - Files type checking and 184 tests passed with Kit’s branch, including the transfer request cases. The Mac skipped 20 platform cases. Linux and the installed dock still need checks.
- 2026-12-30T07:38Z blocked: Waiting for the Kit build 81 group with T2754. Verify the dock command on Linux and the Air, including a second window with the first window’s selection intact.
- 2026-12-30T08:21Z Kit has been asked to include a7f6a3ffd7 (T2769) after 9e22721e09 in desktop 81. The dock request keeps the front window’s size even if that window closes while Files reads the folder.
- 2026-12-30T09:05Z unblocked: Kit requested the published Files pair for build 81. Verify the same commits on the new Yarn base c1ffffbc48 with T2754.
- 2026-12-30T09:08Z Published kit/t2760-dock-folder at a7f6a3ffd7 for Kit and merged the same commits locally with c1ffffbc48 at f38dc50502. The offline immutable Yarn install and Files type check passed. The combined tests took 62 s beside the arm64 VM. The chooser test hit its 10 s limit at 10.74 s. The other 200 ran successfully and the Mac skipped 20. Repeat without the VM.
- 2026-12-30T09:15Z After the VM shut down, the full Files, dock and launch path repeat on f38dc50502 took 6.70 s. It passed 201 cases and skipped 20 platform cases on the Mac. The chooser case finished in 1.80 s with the same 10 s limit. Sent Kit the result for both published commits.
- 2026-12-30T09:15Z blocked: Waiting for desktop 81 with T2754. Verify the dock command on installed Linux and the Air, including a second window with the first window’s selection intact.
- 2026-12-30T09:23Z I checked Kit’s updated T2754 with the Files browser and chooser shortcut table and menus. At e03cf878d3 the registry ignored Command-Q. At e93133d028 it sent Quit once and Command-W still sent Close. Both Kit shortcut conventions passed in a local Mac check. Sent Kit the comparison.
  - This covers command dispatch only. On desktop 81, close the Files windows and check the dock indicator before opening a folder from the dock again.
- 2026-12-30T09:46Z Both halves are in Build 81: the dock asks for a new window (1e07ae92b3), and Files opens one (9e22721e09).
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
- 2026-12-30T16:36Z I compared startFiles.tsx, windowState.ts and the launch tests from 94093cef32 with the image 33 pin f148979be1. They match. On both processors, behavior shard 7 passed all 108 Files Home checks. The real dock and an unavailable folder still need an installed session.
- 2026-12-30T16:36Z blocked: Waiting for image 33 with desktop 81 installed. Open a folder from the dock with zero windows and with one. Verify the first selection, unavailable folder, ordinary launch and dock indicator on both architectures, including the Air.
- 2026-12-31T01:48Z unblocked: Image 33 is available as a TEST guest. OS confirmed the artifact remains available after the work branch was removed.
- 2026-12-31T01:48Z started: Check whether the installed x86_64 guest exposes enough of the real dock to verify Open Folder and the original selection. Keep the separate Air check.
- 2026-12-31T01:50Z The installed guest can expose the real dock. G38 reads its button positions and presses the guest’s USB tablet. G7 and G8 read mapped windows and a copy of the saved selection.
  - The helper code needed for these steps matches the earlier image 33 trial on the proposed joint 34 test branch.
- 2026-12-31T01:50Z The TEST guest exposes the dock’s actual controls and window bounds. The installed check can press Open Folder with the guest’s pointer and compare the original Files window and saved selection.
  - OS confirmed that the image 34 branch can run the guest tools with TEST image 33 from run 52833758607. No change to the installed image is needed.
- 2026-12-31T01:53Z Prepared an installed guest trial that reads the dock and Files, uses the guest’s pointer and keyboard, and compares the original selection both on screen and in saved state.
  - A missing folder has no tile. The trial also presses Open Folder on an unreadable replacement and checks what the dock reports.
  - Shell, both Python scripts, the read-only database query script and the hosted command’s local public-input checks passed. No guest results yet.
- 2026-12-31T01:54Z Hosted trial 52882159896 started with the x86_64 TEST image 33 from 52833758607. The installed dock and Files run in a disposable account. The guest tools come from e38ed988ab.
  - The previous guest took 9 minutes and 38 seconds. The wait ends after 20 minutes. Check the pictures as well as the saved rows and window sizes.
- 2026-12-31T01:58Z The guest job is four minutes into a typical ten-minute run. The installed result and dock pictures are still pending.
- 2026-12-31T02:05Z Run 52882159896 installed Files f148979be1. I checked the guest pictures, window list and saved selection. Open Folder brought up Downloads from zero windows. With Downloads selected in Home it opened a second focused Downloads window, leaving the selection and saved row intact.
  - Both windows measured 980 by 600. The second was offset by 32 points on each axis. The dot appeared with the first window, remained with one and disappeared after the last Close. A press on Files then opened Home with no selection.
  - The missing folder lost its tile. With an unreadable replacement, the dock said “This folder cannot be read”. A press opened no second window. The Home row kept its key and placement. Focus needs another look after the refusal.
  - The run failed at the final comparison. It compared the selection marker for a missing row with an unselected visible row. That stopped the check before it recorded the dock’s refusal result.
- 2026-12-31T02:07Z In frames 10–13 the Home window kept its saved row. Only frame 10 lacks the Downloads row. Frame 12 shows dimmed controls and no keyboard focus on Files. The repeat will record focus before folder recovery.
- 2026-12-31T02:09Z The repeat now checks for Held before accepting an absent Downloads row. It saves the dock’s reply before comparing Home and samples focus and notices while Downloads remains unreadable.
  - Kit opens the directory for reading before delivery, so this test expects fileUnreadable and the dock’s exact warning. Shell, both Python scripts, the read-only Node reader and local public-input checks passed.
- 2026-12-31T02:09Z The compositor can hold the keyboard for five seconds while an app opens. I’m adding one observation after that interval with Downloads still unreadable, to distinguish a natural focus return from folder recovery.
- 2026-12-31T02:11Z The repeat passed a local replay of the first run with a simulated refusal, focus return, Quit and reopen. Fifteen failure cases stopped as expected, including a wrong refusal and a changed placement.
  - The added Ctrl-Q check follows folder recovery. It measures mapped windows and the dock dot and keeps any remaining saved rows for review. No repeat guest has run yet.
- 2026-12-31T02:11Z Started the corrected comparison on the same x86_64 image in 52884300267. The first guest took 8 minutes and 34 seconds. The wait ends at 19 minutes.
  - Check focus before restoring access and again after the five seconds the desktop can reserve while opening an app. Afterward, try Ctrl-Q with two Files windows and open Files again from its icon (T2754).
- 2026-12-31T02:15Z The repeat has been running for about five minutes. The guest pictures and refusal are available only when it ends. The earlier run took just under nine minutes.
- 2026-12-31T02:20Z Run 52884300267 passed on x86_64 TEST image 33 in 7 minutes and 41 seconds. I checked the pictures, window list and saved rows. Open Folder opened Downloads alone and again beside Home. The original Downloads selection stayed in Home. Removing the folder removed the tile.
  - The unreadable folder showed “This folder cannot be read”. Open Folder returned fileUnreadable with no new window or change to Home. Home still lacked focus at 4.62 seconds. It had focus at 6.55 seconds while access was still denied. T2848 is with Kit.
  - After access returned, Ctrl-Q closed both windows and cleared their rows and the dock dot. Clicking Files restored the dot and opened one focused Home window. I sent Kit the pictures for T2754 and requested the Air check.
- 2026-12-31T02:20Z blocked: The x86_64 checks passed. Waiting for the same dock and selection check on the Air with desktop 81 or newer. Kit tracks the delay after a refusal in T2848.
- 2026-12-31T02:20Z Mac confirmed the check is on the next regular M1 laptop visit after the image 34 build is published for the Air.
- 2026-12-31T03:28Z Kit accepted 41a5315ed3 for desktop 84 in T2848 after both Linux checks. On the first image with that fix, refuse Open Folder and type immediately in Home. If the person chose another window, that window should keep the keyboard.
- 2026-12-31T03:28Z blocked: Waiting for the Air check on image 34. Repeat the unreadable folder check when a test image carries desktop 84 with T2848.
- 2026-12-31T06:03Z OS published 7ce0fed8bb. Mac has the request to check Downloads and Home during the next Air visit. The fix for a rejected folder still needs an image carrying desktop 84.
- 2026-12-31T06:04Z Mac confirmed the Air visit after build 52912880619 passes and the owner approves updating the laptop. This includes T2769’s window sizes.
- 2026-12-31T08:20Z Mac confirmed the physical Air now runs image 34 with desktop 82. The next Air update with desktop 84 or later will cover the dock and the repaired focus after a refused folder together.
- 2026-12-31T08:20Z blocked: On the next Air update with desktop 84 or later, open Downloads from the dock while Home has a selection. Check keyboard focus immediately after a refused folder, including a switch to another window.
- 2026-12-31T10:52Z The released image 35 uses c21330eeac, desktop 83. I checked the compositor. The unopened message is absent there and present in desktop 84 on main at fe5e9bc3b7 and image 36 candidate a5f51c6c77. The fix was written in e84a0bf2b0. The earlier reference 41a5315ed3 is the final test change.
  - Keep the next Air visit for the real check. Type immediately in Home after an unreadable folder fails. Separately, switch to another window and check that typing goes there.
- 2027-01-01T01:57Z i37-files: TEST image 37 on x86_64 (run 53071312429): Open Folder opens a new window and the first keeps its selection; after an unreadable folder, typing at once reaches the window in use, also after switching windows. arm64 checked only the new window and kept selection.
- 2027-01-01T01:58Z I read both logs of TEST image 37. Open Folder in the dock opened a new window on both processors, and the first window kept its folder and selection. On x86_64 (53071312429) an unreadable folder opened no window, and typing reached the window in use, also after switching windows.
  - On arm64 the unreadable folder was not checked, because the script stopped on an old folder name.
  - Left: that case on arm64, on the first image with desktop 88, and the Air.
- 2027-01-01T08:38Z i38-files: TEST image 38: dock Open Folder opens a new window, the first keeps its selection, and after an unreadable folder typing reaches the window in use, on arm64 (local VM) and x86_64 (run 53102511466). Not repeated on 38: Open Folder with no window open, a missing folder; the M1 Air.
- 2027-01-01T08:39Z The cases that are left on a test machine are on the list for image 39 (build/apps/image39-plan.md). The M1 Air steps stay with the Mac team.
- 2027-01-01T10:35Z i39-files, TEST image 39 x86_64 (run 53123342089): Open Folder with no window (Files running unseen, and not running) opens one Downloads window; with one open, a second one, the first keeping folder and selection. A folder gone while the card is up: its tile leaves the dock at once, nothing opens, nothing is said (twice, both cases). arm64 not run yet.
- 2027-01-01T12:12Z On the M1 Air, image 39: the card opens and offers Open Folder. Return on it does nothing, in virtual machines too; the pointer works. With Kit: T3048.
- 2027-01-01T12:16Z i39-files, TEST image 39 arm64: Open Folder with no window, with one and with the folder gone behaves as on x86_64 (9 of 9).
- 2027-01-01T15:19Z Line 2 is true on both processors by what was already seen: TEST image 38 (run 53102511466 and an arm64 VM) for the first and second window, kept selection and an unreadable folder; image 39 both for a gone folder; image 40 x86_64 (53135060070) for Open Folder with the renamed folders. What is left, the Air and Return (T3048), is not a Done when line.
- 2027-01-01T15:19Z checked: Check the first window, a second one with the original selection intact, and an unavailable folder. Check launching Files normally still works.
- 2027-01-01T19:20Z M1 Air, image 42: Open Folder opens Downloads in front with Return and with the pointer, each time with the keyboard in the new window; after Quit too, with the windows from before behind it.
- 2027-01-01T19:20Z done

## Result

A folder opens from the dock in a window of its own, in front and with the keyboard, by pointer and by Return, also when Files was quit before. Seen on the M1 Air with image 42, and on x86_64.
