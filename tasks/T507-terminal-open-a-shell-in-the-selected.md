---
id: T507
title: Terminal — Open a shell in the selected development environment
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-22
updated: 2026-12-30T10:09Z
parent: T118
priority: high
---

## Goal

Open a shell in the selected development environment and restore the same session after its window closes (D502, T458, T826). Show when the environment is missing or stopped. A host shell is never a fallback.

Use Kit’s terminal control (T2721) and two-way stream (T2723). The owner chose Ghostty’s text engine in T2721. The remaining multiplexer questions are in Q150.

## Done when

- [ ] Show the chosen environment and handle its disappearance without falling back to a host shell. Keep system terminal access exclusive to development images.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-23T11:03Z T607 on 2026-12-23 raised a quick way to open a new terminal. Coordinate with Kit T742 when work starts. Consider a temporary console and a new window in the current development environment. The key, presentation and session reuse are open. D502 still applies.
- 2026-12-27T02:14Z The owner chose D435 in T1031. Check direct paste into Terminal and copying from a program. Reply immediately to an OSC 52 read with empty text so an editor can continue. No prompt or preference.
  - Check graphical apps separately under D247. An app with its own window can paste after interaction there. This records the requirement for implementation.
- 2026-12-28T09:55Z The owner in T1796, 28 December 2026 UTC
  - “For our own terminal, even if CTRL was chosen, I still want CTRL+C and CTRL+V to work directly to copy and paste. The trick will be to only handle as COPY when text is selected.”
  - Control-C without selected text still reaches the foreground program. Check both cases and Control-V alongside the D435 clipboard rules. Kit is tracking the desktop choice in D257.
- 2026-12-28T09:55Z Agreed the Apps side of the revised T826 design with OS. Confirmed the draft now keeps the session id, name and reason for sessions ended by a network restart, an explicit stop or an engine failure until sign-out. Reconcile the list after reconnecting. A lost connection by itself does not mean a program exited. Check a real environment with the per-account network in T2143.
- 2026-12-28T10:13Z T2349 tracks the owner’s Terminal exception in both desktop keyboard configurations. Include Command shortcuts in the checks when Command is selected.
- 2026-12-30T04:21Z priority: high
- 2026-12-30T04:21Z started: The lead coordinator put Terminal alongside Cosmos first for development on an M1 Air. Check how an installed app selects a real environment, attaches to OS sessions in T2354 and connects the stream and window size to Kit’s T2721. The choice of engine stays open in Q150.
- 2026-12-30T04:25Z Confirmed the image 31 service accepts only clients outside the sandbox. OS has T2722 for the signed Terminal package in image 32. Kit accepted T2723 for package metadata and the two-way connection, alongside T2721 for the control.
  - Apps can work on the session frames against the actual OS format now. Draw history without side effects until the end marker. Refresh the list after a dropped connection and attach the same pair if present. Never repeat an uncertain request to start a shell.
- 2026-12-30T04:28Z The frame reader and writer are on the local kit/t507-terminal branch at fa4ca3104e. Strict TypeScript and all six focused checks passed with Node 26.15.1. A partial exit status counts as a lost connection. The control can distinguish replay from live output.
  - Compared both directions with the actual Rust frame module from image 31 candidate 2891fff53d. Terminal read 5 MiB of history, a new size, live output and the exit status in one chunk, in 71-byte chunks and in 64 KiB chunks. The OS reader accepted 1,048,587 input bytes, a resize and a detach.
  - This covers the wire format only. A real running shell, selection and clipboard use still need the control and connection.
- 2026-12-30T04:28Z blocked: Waiting for the Kit control and two-way connection in T2721 and T2723. Connect the local frame code to the image 31 service when those interfaces arrive. Installed sandbox access needs OS T2722, planned for image 32. No host shell fallback.
- 2026-12-30T04:37Z OS confirmed the image 32 target in T2722. The image’s own com.rougeos.Terminal will request just xdg-run/rouge-environments/sessions.sock:ro. No personal files are required. Kit has the declaration in T2723.
  - Read any refusal even if the first write fails. A client outside the sandbox on image 31 can check the protocol, but the installed trial must use the image’s own Terminal.
- 2026-12-30T05:28Z unblocked: Kit’s two-way stream and Terminal package declaration are available for integration on kit/t2723-stream at 44c3ed93cc. Work on session attachment can proceed while Kit tries the controls.
- 2026-12-30T05:29Z Checked Kit 44c3ed93cc against the OS interface at 2891fff53d. List includes running and detached sessions plus any recorded endings. Reconnect can use that single call to check both ids. Kit keeps unread bytes after a failed write.
- 2026-12-30T05:30Z The typed client now checks List, separates uncertain shell creation from attachment, and reads through a failed write. Strict TypeScript passed against Kit’s stream worktree. Next check the lifecycle over a local socket.
- 2026-12-30T05:31Z Sixteen checks passed over frames and a Unix socket. They cover detached sessions, replay before live output, a new size on reconnect, partial exit status, missing environments, OS refusals and ambiguous creation.
- 2026-12-30T05:31Z Signed local commit 08357d4949 on kit/t507-terminal adds the session client. All 19 Terminal checks and strict TypeScript passed against Kit 44c3ed93cc, plus Kit’s early refusal check. After a second drop Terminal refreshes the list and leaves further retries to the caller.
  - The branch still needs Kit T2723 for the stream and package declaration. No installed app trial here. Wiring the control, selection and shortcuts needs T2721, and sandbox access needs T2722.
- 2026-12-30T05:37Z Reviewed the client against the image 31 service and Kit stream. Bundled it in one 24,845-byte Node file and gave it to OS for T2722. The no-service case exits with a failure.
  - The installed trial should compare 120 lines after reattaching, verify a resize from 24 × 80 to 33 × 96, read a shell variable and check that exit removes the session. No window in this trial.
- 2026-12-30T05:42Z blocked: OS has the Apps runner for the T2722 image trial. Waiting for its output and for Kit’s T2721 control interface and T2723 stream before wiring the window and checking T2349.
- 2026-12-30T05:44Z unblocked: Kit sent the T2721 control proposal at 2549886bed. Terminal must wait for each write to finish before reading more output or sending the end-of-replay marker to the control. Continuing that part while OS runs the existing image client.
- 2026-12-30T05:44Z T2721 can delay a write while its output buffer is full. The reader currently delivers every frame of a socket read synchronously. Changing it to wait inside the read, including before the replay marker.
- 2026-12-30T05:45Z The reader now waits for the control before consuming the rest of a read. Added checks for two pending writes, replay, cancellation and rejection. The local test lock declined to start twice under memory pressure. Waiting for it to clear.
- 2026-12-30T05:47Z Signed a5681fae90 on kit/t507-terminal. Strict TypeScript and 25 Terminal tests passed under the local lock against Kit 44c3ed93cc. A synchronous JavaScript callback returned an array length on the first run, so the reader now checks for an actual promise.
  - The six new checks cover ordering within one read and across reads, abort, detach, rejection and cancellation before reconnect. The OS trial still has the original client. The real control remains to be wired.
- 2026-12-30T05:47Z blocked: Waiting for the image trial from OS T2722 using the original runner at 08357d4949. The window and shortcut checks need Kit T2721 and the T2723 stream on main. The newer client at a5681fae90 waits for the control on every write.
- 2026-12-30T05:50Z I reran the OS frame check with the updated client. A 5 MiB replay delivered all 80 output frames one by one before enabling live input, even with a pause on every write. That held for one read, 71-byte reads and 64 KiB reads.
  - The OS reader accepted 1,048,587 input bytes, a resize and a detach. This checks the frame format at 2891fff53d independently of the image trial.
- 2026-12-30T06:06Z OS included the standalone client in T2722 job 52689651044 on x86_64. The job was still running after 17 minutes. Its script calls the client outside the sandbox and inside the test Terminal package. Waiting for the output and exit status before claiming either result.
- 2026-12-30T06:07Z I read job 52689651044 on x86_64. In the stand-in Terminal sandbox, the test client exited 0 after listing, starting a session, typing, resizing to 33 × 96, detaching, reading back 120 lines and confirming the same shell. It ended the session successfully.
  - Outside the sandbox Node exited 1 before loading the client. It could not find the file. The wrapper reported success overall despite that failure. Asked OS to confirm the image and coordinate a repeat of that leg. This used 08357d4949, without a window.
- 2026-12-30T06:08Z OS confirmed the sandbox result used a test image with T2722’s files laid over it. The runner matched the one Apps supplied. OS is repeating only the outside test with the file visible to the disposable account and the exit code checked.
  - Kit reports that T2723 at 44c3ed93cc passed workflow 52684731250 on arm64, x86_64 and macOS. This is the stream revision used by the Apps runner. The package will use usesEnvironmentSessions in Kit build 80.
- 2026-12-30T06:08Z blocked: The client passed in a stand-in Terminal sandbox. The real Terminal window and shortcuts need the T2721 control and the T2723 package support in Kit build 80. OS is repeating the outside test after correcting its setup.
- 2026-12-30T06:10Z Kit confirmed the control takes columns first, while the session takes rows first. Pass resize events as resize(rows, columns) to the session and setSize(columns, rows) to the control. Check an asymmetric grid in both directions.
  - Reset the control on each attachment. Call goLive only after the replay marker. Resetting or removing the control settles pending writes, discarding any remaining unparsed text. A write submitted during replay stays part of replay even if parsed later.
- 2026-12-30T06:20Z The owner chose Ghostty’s engine in T2721. Kit confirmed that the control interface stays the same. OS is asked to build on arm64 first. Terminal still needs a working control for the window and shortcut tests.
- 2026-12-30T06:22Z OS is building the engine in T2734. I compared Kit’s Rust control at 20c90ab9b2 with the client. The control offers up to 64 KiB of input at once, within the client’s 1 MiB frame. A full write took no bytes and can be repeated. A closed stream ends input.
  - The client at a5681fae90 passed strict TypeScript and all 25 tests in a separate Yarn install with Kit’s 44c3ed93cc stream. The client has no app manifest yet. Add the workspace entry when wiring the first window.
- 2026-12-30T06:23Z reworded the goal; it was: Follow D502 and T458. Confirm how Terminal enters the chosen environment with OS. The engine and multiplexer remain open (Q150).
- 2026-12-30T06:27Z I verified the x86_64 repeat in run 52692129895. The client matched the supplied 08357d4949 runner byte for byte. It exited 0 outside the sandbox and inside the stand-in Terminal. Both runs selected an environment, started a shell, typed, resized to 33 × 96, detached and recovered 120 lines and the same shell.
  - OS used test image run 52665600751 with the Terminal changes from 2d25e9ea1f overlaid. With the account service masked, Flatpak reported that it could not read saved permissions or reserve the app folder. No window was open. This leaves the installed app, real control and keyboard checks outstanding.
- 2026-12-30T06:27Z blocked: The x86_64 client passed inside and outside the test sandbox. The installed window needs Kit’s control (T2721), engine build (T2734), package support (T2723) and OS grant (T2722). Check both architectures and T2349 with the real app.
- 2026-12-30T06:54Z unblocked: Kit published its first Terminal handle and view at c9d95738a7. Connect these to the session client while the engine and keyboard work continue.
- 2026-12-30T06:56Z At c9d95738a7 the view has input and resize callbacks. Kit still needs keys, selection and scrolling. We’re connecting the handle to the session client. I asked Kit to check if an old callback queued before reset can reach a new listener. Each window will keep the handle specific to the shell.
- 2026-12-30T06:57Z Kit confirmed it will identify queued events by the reset that produced them and discard stale events before delivery, including after close. Keep the conversion between column-first and row-first size arguments in one place.
- 2026-12-30T06:58Z I ran the first connection against Kit c9d95738a7. Strict TypeScript passed. The 28 Terminal client tests and five Kit handle tests passed in 690 ms. The client waits for the last replayed write, drops input during reconnection and remembers its own grid even when another window resizes the remote session.
  - Kit is changing both directions to a named size and adding a check on queued events. I’ll repeat the checks against that interface before handing it over.
- 2026-12-30T07:00Z The revised client uses TerminalSize with named columns and rows. I ran Kit’s local changes over c9d95738a7 with our client, a local socket and a substitute native host. The real Kit handle ignored the stale input and copy after reset. Only the 33 × 96 resize, fresh input and detach reached the socket.
  - Strict typing, 28 Apps tests, seven Kit tests and this combined check passed. Confirm the published revision before the window uses it. OS is investigating a Zig failure on arm64 in T2734.
- 2026-12-30T07:00Z Local commit 5c6b65a426 on kit/t507-terminal connects TerminalView’s input and resize callbacks and TerminalHandle to the client. No manifest or installed window yet. Kit’s package and the OS grant must be present for that check.
- 2026-12-30T07:00Z blocked: Waiting for Kit T2721’s published reset fix and interactive view, and the engine build in T2734. Verify a real shell, reconnect and T2349 shortcuts inside the installed Terminal on both architectures.
- 2026-12-30T07:09Z Repeated against Kit commit 935ad07676 with the new TerminalSize and event checks. Strict TypeScript and all 36 checks passed. The additional check used Kit’s handle and real service stream framing with a substitute native host. It did not open a window.
- 2026-12-30T07:09Z blocked: The client now matches Kit 935ad07676. The window and shortcuts need T2721’s input and selection work and T2734’s engine. Verify a shell and reconnect in the actual package on both architectures.
- 2026-12-30T07:29Z OS built the terminal engine from source on arm64 in T2734. It passed 77 of 79 Kit cases, the same count as the release build. Still to check are the x86_64 build, 16 KiB pages and an interactive terminal with the packaged engine.
- 2026-12-30T07:48Z I read the Terminal control run 52701665339 at 935ad07676. At 07:47 UTC there were 24 successful arm64 jobs. The box image job was skipped. The x86_64 checks were running. This does not establish typing or selection in a window.
- 2026-12-30T07:57Z I checked the session tests that OS moved out of the image build in c4a7643989. Run 52700542451 passed on x86_64 and arm64 in two minutes. The separate image 31 build and the Terminal window checks are still outstanding.
- 2026-12-30T08:11Z I read the final Terminal control run 52701665339 at 935ad07676. All 43 jobs that ran passed, including the arm64 and x86_64 checks, the macOS job and the final judgment. The box image was skipped. The installed shell still needs input, selection, reattachment and the engine on 16 KiB pages.
- 2026-12-30T08:24Z unblocked: The OS accepts a window before writing the Attach reply. If that reply is lost, the client currently skips the session list. Check this boundary against the same service protocol while the interactive control is pending.
- 2026-12-30T08:25Z Two checks failed against 5c6b65a426. After either half a reply or none at all, Attach returned unknown without a List. The first missed the running shell. The second left the window unaware that a different shell had the same name.
- 2026-12-30T08:26Z Local 685fc0386c on kit/t507-terminal now lists sessions after a lost Attach reply. It reconnects once, only to the confirmed environment and session IDs. A second loss refreshes the list and stops. A refusal returns its reason immediately. Starting a shell remains a separate action.
  - Strict TypeScript and all 41 checks passed against Kit 935ad07676. I checked partial and missing replies, a different session with the same name, NotKnown twice and closing during recovery. The checks used Kit’s stream over a local socket. Keyboard and installed checks are still open.
- 2026-12-30T08:26Z blocked: The installed window still needs Kit T2721 for input and selection and OS T2734 for the packaged engine, including 16 KiB pages. Check a real shell, reconnect after closing the window and both shortcut modes with T2349.
- 2026-12-30T08:27Z I read the arm64 build in T2734, gh-52703219515. Zig built in 11m25s and the library compiled, but compiling its tests failed. Both test targets call a helper that requires Debug. The element uses ReleaseSafe for both the library and its own tests.
  - I verified this in the pinned archive and sent OS the file locations and a proposed split. Keep the library and the Kit trial on ReleaseSafe. Run the library’s own tests in Debug. That split has not been built yet.
- 2026-12-30T09:31Z I reviewed T2734 at 3ba9b30b12. It keeps the library in ReleaseSafe and lets its tests run in Debug. Both test targets now compile on x86_64. The build in 52716809437 took 1,594 s. I read the complete log after the summary cut off.
  - 6,791 tests passed and 261 were skipped. Both failures are the same path test in tinyio at test.zig line 649. The test expected NameTooLong and read 8. Sent OS the full result. The arm64 build was still running at 09:29 UTC.
- 2026-12-30T09:32Z The successful arm64 job 52717084673 was a separate LLVM experiment. Its script printed the failure status of a trial build and never ran the engine tests. I flagged this for OS. The matching arm64 job 52716803687 was still running at 09:31 UTC. Wait for its own results before comparing processors.
- 2026-12-30T09:36Z The matching arm64 run 52716803687 has finished. I read the full build artifact. The same path test failed in the same two targets as on x86_64, with 6,791 passed and 261 skipped on each processor. The arm64 build took 2,045 s. I sent OS and Kit the comparison. Neither run reached the installed engine check.
- 2026-12-30T09:37Z OS started a repeat on both processors. At d3f505b4d3 only the small-buffer assertion in the path test is conditional on linking libc. The other assertions still run. The arm64 job 52722102813 is in progress. OS will notify Apps when the library is available for the engine check.
- 2026-12-30T09:59Z unblocked: Kit’s control now has input, pointer selection and menu actions on kit/t2721-ghostty. Checking the latest app connection and preparing the first window for design review while OS builds the library.
- 2026-12-30T10:01Z Joined the local client with Kit’s control at 51b9cae9b8 in a7eb7d5433. Kit confirmed the current key, selection, link and menu interfaces. The hosted macOS module with Ghostty is building in 52726408162. Preparing the chooser and terminal view for the owner’s design round.
- 2026-12-30T10:04Z The first window on the branch uses Kit’s session grant and the existing Terminal icon. Strict typing passed for the session picker, shell view and two canvas examples. Each start needs a press. The picker uses a refreshed list after an uncertain start. There is no host terminal.
  - Open Preview needs a change to Kit’s native module selection. Today the same source can build a stand-in or a working engine. Kit is separating their stamps. Until then, check the engine only in an isolated offscreen render.
- 2026-12-30T10:08Z At d3f505b4d3 the x86_64 build log for 52722109412 shows all 51 steps of the engine tests completed. 6,793 passed and 261 were skipped. Installation then failed copying license files from a missing uucode directory. Sent OS the failure. The arm64 job was still running at 10:07 UTC.
- 2026-12-30T10:09Z Kit’s service stream and Terminal package declaration landed at 4f73ead19c in desktop 80. The window trial follows the key table in Kit’s current proposal with Shift on Control-W and Control-Q for window commands. These keys are still open to review. The picker and shell views passed strict typing again.
