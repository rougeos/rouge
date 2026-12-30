---
id: T507
title: Terminal — Open a shell in the selected development environment
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-22
updated: 2026-12-30T05:50Z
blocked: Waiting for the image trial from OS T2722 using the original runner at 08357d4949. The window and shortcut checks need Kit T2721 and the T2723 stream on main. The newer client at a5681fae90 waits for the control on every write.
parent: T118
priority: high
---

## Goal

Follow D502 and T458. Confirm how Terminal enters the chosen environment with OS. The engine and multiplexer remain open (Q150).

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
