---
id: T507
title: Terminal — Open a shell in the selected development environment
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-22
updated: 2026-12-30T04:37Z
blocked: Waiting for the Kit control and two-way connection in T2721 and T2723. Connect the local frame code to the image 31 service when those interfaces arrive. Installed sandbox access needs OS T2722, planned for image 32. No host shell fallback.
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
