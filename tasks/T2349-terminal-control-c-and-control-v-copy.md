---
id: T2349
title: Terminal: Control-C and Control-V copy and paste
status: done
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2027-01-01T01:47Z
priority: high
---

## Goal

In our own Terminal, Control-C and Control-V copy and paste, whether the person's shortcuts are with Command or with Control.

The owner, 2026-12-28, in T1796: "For our own terminal, even if CTRL was chosen, I still want CTRL+C and CTRL+V to work directly to copy and paste. The trick will be to only handle as COPY when text is selected."

So Control-C copies when text is selected. With nothing selected it stops the running program, as in every terminal.

Worth settling on the way: whether a copy takes the selection away, so that the next Control-C stops the program again; and how a program that wants Control-V itself still gets it.

## Done when

- [x] Control-C with a selection copies it, and without one ends the running program, whichever key the person chose for shortcuts
- [x] Control-V pastes, whichever key the person chose
- [x] With Command chosen, Command-C and Command-V work as they do today

## Log

- 2026-12-28T10:13Z started: Reviewed the owner’s answer in T1796 and the Terminal section in spec 17. Control-C without a selection goes to the foreground program, which decides how to respond.
- 2026-12-28T10:13Z blocked: Requires the Terminal shell and text selection in T507. Check both shortcut configurations with a running foreground program. The behavior after copying a selection and forwarding a literal Control-V remain open.
- 2026-12-30T04:21Z priority: high
- 2026-12-30T04:21Z Kit owns selection and keyboard handling in T2721. Check both shortcut settings with the first installed shell in T507. This is part of the M1 Air trial requested by the lead coordinator.
- 2026-12-30T05:39Z T507 now marks replay and suppresses input until live output. Asked Kit for the T2721 control interface, including selection and keyboard handling. The service trial has no window, so it cannot prove either shortcut setting.
- 2026-12-30T05:44Z Reviewed the T2721 proposal at 2549886bed. The selection and paste rules in T1796 apply in both settings. Four choices remain open in Kit, including what happens after a copy, alternate Command shortcuts, Control-W and Control-Q and a literal Control-V. No keys were tested in a window.
- 2026-12-30T07:00Z Kit c9d95738a7 supplies output and replay. Typed text, selection and the shortcut table are still pending in T2721. The T507 check for stale clipboard events across a reset does not exercise a keyboard.
- 2026-12-30T08:11Z T2721’s reset and named dimensions passed on both architectures at 935ad07676. I checked the run against T507. The installed keyboard and selection cases remain open in both shortcut settings.
- 2026-12-30T09:59Z Read the shortcut table and key tests in Kit’s 51b9cae9b8. Both settings send Control-C without a selection to the program, copy if selected and paste on Control-V. The proposal clears the selection after a copy and reserves Control-V for paste. These last two choices are still open. The real keyboard check needs the packaged control.
- 2026-12-30T10:24Z Read Kit arm64 run 52727929156 at 60ae05d2de. The 14 engine cases passed. The control failed three of four cases. A drag over “hello” produced no selection, so the copy, clear, interrupt and paste checks in that case were never reached. The two other failures waited ten seconds for input. Sent the results to Kit.
- 2026-12-30T12:08Z unblocked: Include selection, paste and an interrupt in the installed Terminal check. The first control and its preview are still under review.
- 2026-12-30T12:09Z The installed check now uses a foreground process that requires the exact selected line. I checked the commands with lines 060 and 061. A different line and trailing space both failed as intended. Record the process ID during copy and paste. With nothing selected, check that Control-C stops a second process and the parent shell survives.
- 2026-12-30T12:09Z blocked: Waiting for T507 with working keyboard and selection. Repeat with both shortcut settings and check Command-C and Command-V. Selection clearing and passing a literal Control-V remain open.
- 2026-12-30T14:06Z Kit reports four passing view checks on arm64 in 52764042289. The test window now has keyboard focus and draws between presses. The installed checks with both shortcut settings remain open.
- 2026-12-30T14:14Z Read f9dbcf616b and the arm64 output from 52764042289. The control copied exactly “hello” into its in-memory clipboard, cleared the selection, sent byte 3 on the next Control-C and pasted “hello” on Control-V. The test runs in one configuration and reads bytes. A foreground program and both desktop shortcut settings are still needed.
- 2026-12-30T14:31Z The first T507 preview draws sample output. It has no live shell to check foreground interruption or paste. Keep the real-program check on the installed app with each shortcut setting.
- 2026-12-30T20:29Z Kit included the terminal engine in the desktop 82 branch. The image 33 framework still omits it. T2811 now tracks the packaged engine. Test the keyboard and Edit menu against the same foreground program when the installed Terminal can send keys.
- 2026-12-31T11:06Z In the live Terminal trials 52952546721 and 52952553666, Control-V read the test clipboard on both processors. The test service received plain text and a bracketed multiline paste directly. It received unmarked lines only after an explicit Paste click, in the chosen pane.
  - Those runs stopped at a later reconnect check. The second desktop shortcut configuration and the installed foreground child are still pending.
- 2026-12-31T11:13Z The repeated runs 52953324531 and 52953330473 passed on arm64 and x86_64. Control-V read fresh clipboard text after reconnecting and sent nothing from the abandoned paste. This covered one shortcut setting with a test session service. Check both settings and a foreground program after installation.
- 2027-01-01T01:46Z checked: Control-C with a selection copies it, and without one ends the running program, whichever key the person chose for shortcuts
- 2027-01-01T01:46Z checked: Control-V pastes, whichever key the person chose
- 2027-01-01T01:46Z checked: With Command chosen, Command-C and Command-V work as they do today
- 2027-01-01T01:46Z TEST image 37, x86_64 and arm64: Control-C with a selection copies and the program goes on; without one it ends it (status 130); Control-V pastes, under both shortcut settings. Command-C and Command-V work with Command chosen and do nothing with Control chosen. Literal Control-V and what happens to a selection after copy were not judged.
- 2027-01-01T01:47Z I read the output of both installed trials on TEST image 37 (53066234940 on x86_64 and the arm64 machine). With each of the two shortcut settings, Control-C copies a selection and the program goes on, and without a selection it ends the program. Control-V pastes, and the two-line warning appears. Command-C and Command-V work with Command chosen and do nothing with Control chosen. The code is on main.
- 2027-01-01T01:47Z done
