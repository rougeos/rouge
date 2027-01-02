---
id: T3159
title: Terminal: show active/busy indicator under close button on tabs
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T01:47Z
waiting: the owner
parent: T507
preview: canvas kit/t3159-busy-tab: Apps/Terminal/Busy tabs: Try it; Apps/Terminal/Busy tabs: every case; Apps/Terminal/Busy tabs: many narrow tabs; Apps/Terminal/Busy tabs: one tab
---

## Goal

Show an activity indicator on the right side of a Terminal tab (under the close button — shown at rest when busy, revealing the close button on hover) whenever a command is running or an agent is actively thinking/working in that tab.

The owner, 2027-01-01: "Also: let's have an indicator in the right side of a tab (under close button) for when a tab is active (command in progress or agent thinking/working)."

Coordinate Apps + Kit + OS:
- Signal detection: investigate the cleanest accurate busy/working signal across (1) OSC 133 shell integration (command start/end) and OSC 9;4 progress/indeterminate state (already emitted by modern CLIs/agents, check libghostty-vt exposure in Kit), (2) PTY foreground process group check (tcgetpgrp != shell pgid in os/services/environments session keeper), and/or (3) recent output/spinner activity for interactive CLIs/agents.
- UI & Tabs integration (coordinate with Kit if Tabs needs an accessory/indicator slot under the close button): show the indicator cleanly on the right side of the tab at rest when busy, swapping to the close button on hover; respect reduced-motion; show the indicator look in Open Preview before landing.

## Thread

- 2027-01-02T00:56Z agent, iteration 1: Is this dot the right mark for a tab that is at work?
  - It sits under the close button, which takes its place when the pointer is on the tab. It is the same for a command and for an agent, and it dims softly every few seconds. It comes after a second of work, so that quick commands show nothing.
  - In “Try it”, the controls above the window set what each tab does. There you can also switch to the other look, a turning ring. I prefer the dot: it is calmer with several tabs at work, and it costs less power.
  - Two questions of taste:
  - A server that you leave running would keep its dot until you stop it. Is that right for you?
  - An agent that waits for your answer shows nothing. The last line of “every case” shows an idea for it, a small open circle. Would you like that?
  - The text in the shells is made up. Nothing ships before your yes.

## Done when

- [ ] Reliable busy/active detection wired for Terminal tabs (detecting running commands and active/thinking CLI agents with zero idle wake-ups)
- [ ] Right-side tab indicator (under the close button, swapping to close on hover, reduced-motion safe) approved by the owner in Open Preview
- [ ] Verified end-to-end on both architectures with running commands, idle prompts, and tab hover/close

## Log

- 2027-01-02T00:26Z The library’s tabs have the place for it: `trailing` at a tab’s end, which gives way to the close button under the pointer. The look can be drawn at once; how to know that a tab is busy is being looked into.
- 2027-01-02T00:26Z How a tab is known to be busy, agreed with OS; the first that applies counts, all read from what Terminal receives anyway, with no polling:
  - What the program says of itself (OSC 9;4).
  - That a command runs, from the shell (OSC 133). OS adds it to the shells in environments, in a task of its own, without changing anyone’s own files.
  - For a program that stays open, as an agent or an editor does: output that no key press caused, on after about half a second and off about two seconds after the last.
  - To be tried on recorded output before it is built.
- 2027-01-02T00:26Z started: Started: the look on branch kit/t3159-busy-tab first, then the signal proposal tested on recorded output.
- 2027-01-02T00:30Z The look, first version on branch kit/t3159-busy-tab, entry "Busy tabs: Try it" (Apps/Terminal): an accent dot at the tab's end, which gives way to the close button under the pointer.
  - It comes after 1 s of work and stays at least 1 s. It dims and comes back once every 4 s, then rests; with Reduce Motion it is a still dot.
  - The library's ring is there to compare. What each costs in drawn frames is measured next. Nothing tells Terminal yet that a shell works: the entries set it by hand.
- 2027-01-02T00:33Z For Kit (T3161): what Terminal wants to be told, first version. The constants of the last rule are still being tried on recordings; the rest stands.
  - PROGRAM_STATUS is OSC 7501, the program status protocol (revision 0.4, 2026-10-10). A program says of itself: idle, working, done, blocked (kind: permission, question, auth), error; clear takes a record away. One record an id; no id is the program itself.
  - Codex CLI 0.180.0 sends it unasked. Claude Code 2.1.358 asks first and sends it only when answered. Both seen in a container with no network, against a stand-in server, without an account. Others (Pi, Devin) are said to send it: read, not tried. Cursor's does not yet: read.
  - So it comes first in the order of trust, and our terminal has to answer the question. The library answers by itself once the callback is set.
  - One news, 'activity', told only when it changes:
  - idle: a shell at its prompt, a program that waits for the person, a shell that ended.
  - running: a plain command runs.
  - working: a program says that it works, or a program that stays open prints by itself.
  - Terminal draws one mark for running and working. Blocked and done are idle for it.
  - The first that applies counts:
  - 1. Status records. Any record working: working. Records, but none working: idle. ESC ]7501;state=working:app=codex BEL, then ESC ]7501;state=blocked:app=codex:kind=permission BEL, then ESC ]7501;state=done:app=codex BEL.
  - 2. Progress. ESC ]9;4;3; BEL or ESC ]9;4;1;40 BEL: working. 0, 2 (error) and 4 (paused): this rule says nothing, and the next one counts.
  - 3. A command between ESC ]133;C BEL and ESC ]133;D;0 BEL (or the next 133;A): running, unless the program stays open (the alternate screen, or bracketed paste, mouse or Kitty keys switched on since C).
  - 4. A program that stays open: working while it prints without a key press, else idle.
  - What takes a record or a progress away: its own clear or 0, 133;A, 133;D, a full reset, leaving the alternate screen it was said on, the end of the session, and reset() of the control.
  - Leaving the alternate screen matters while shells send no 133: an agent that was killed would otherwise leave 'idle' or 'working' standing for ever.
  - While the history is replayed, nothing is told; at goLive() the state as it stands is told once. The question ESC ]7501;? ESC \ is not answered from the history, as with the other questions.
  - Without a view it is told as with one: the tabs behind are the ones that matter.
  - Being tried now: whether bracketed paste alone (ESC [?2004h at a prompt, ESC [?2004l when a command starts), which bash, zsh and fish send by themselves, can stand in for 133 today and inside ssh.
- 2027-01-02T00:39Z Design review required (owner, 2027-01-01): 'For the busy tab shell mark, let's have me review the design before we ship.' Show the busy-tab indicator options/look (at rest, busy, hovered over close button, light & dark, reduced motion) in Open Preview for owner sign-off before landing.
- 2027-01-02T00:41Z The busy tabs: the dot stays the recommendation, the library's ring is there to compare. The shells now show ordinary sample lines.
  - Drawn off screen at 60 Hz, one busy tab: the dot draws about 18 frames a second on average and nothing between its movements; the ring draws every frame (60). At rest and with Reduce Motion both draw none.
  - A walk of "Try it" with a real pointer runs on a hosted runner now.
- 2027-01-02T00:44Z For OS: no marks needed. bash, zsh and fish, as the three images ship them, say by themselves when a command starts and ends (ESC [?2004l and ESC [?2004h; fish sends OSC 133 as well), also in a second shell, after su and through ssh.
  - Without marks these stay wrong, and only these: a shell where the person turned bracketed paste off, and sh (dash). A silent command there shows nothing: a wrong idle, never a running that does not end.
  - OS has another piece instead: the session keeper leaves OSC 7501 and OSC 9;4 out of the history it replays, and an agent says 'working' once a turn. A window that attaches in the middle of a turn would not know. The last status records and the last progress have to be said again at the end of a replay, as the modes are.
  - For Kit (T3161), second version, after 60 recordings replayed through the rule. Rules 1 and 2 stand as logged. Rules 3 and 4 as follows.
  - 3. running: from ESC [?2004l (when it was on before) or ESC ]133;C BEL, to ESC [?2004h, ESC ]133;D, ESC ]133;A or the end of the session.
  - What a program switches on after that start makes it one that stays open (rule 4): the alternate screen, mouse, application cursor keys (ESC [?1h; top sets nothing else), Kitty keys, bracketed paste. Forget these at each start of a command: an agent that was killed leaves them on.
  - ESC [?2004l also takes status records and progress away. That is what clears after an agent that was killed.
  - Once the person has pressed Return in a running command (sh, node, python's basic prompt, a password for sudo), it is running only while the last output or key is less than 10 s old. It comes back with the next output.
  - 4. working: output that is not within 0.5 s after a key, a paste, a mouse report, a focus report or a new size, that goes on for 1.0 s with no gap over 0.5 s. Idle 2.0 s after the last such output, and at once when a command ends. The terminal's own answers are no keys.
  - Why 0.5 s for the gap: agents at work never paused longer than 0.45 s. What ticks while it waits has longer gaps: 0.62 s (Claude Code's blinking mark at a question), 1.0 s (Codex's, clocks, watch), 1.5 s (htop), 3 s (top).
  - Timers: one a terminal, and only while rule 4 says working or a command was typed into. None at rest, and none for top or a clock.
  - Left as it is: top, htop, watch, a pager and an editor show nothing. A server or tail -f shows running until it ends. sh, node or cat that nobody has typed into shows running until the first Return and 10 s.
- 2027-01-02T00:48Z "Busy tabs: Try it" walked on a hosted runner with a real pointer (gh-53224390142), all passed:
  - the pointer puts the close button in the dot's place and takes it away again, on both busy tabs;
  - runs of 0.3 and 0.9 s show no mark, one of 1.2 s shows it for 1 s, one of 4 s from 1 s to its end;
  - an agent that waits has none; one busy pane marks its tab, in front too;
  - with Reduce Motion the dot stands still and no frame is drawn in 6 s; dark, the ring, closing a busy tab and a new tab looked at.
  - The walk's script is not kept on the branch. The sample text in the shells needs the module with the terminal engine (run 53223865107, still building); it is not seen yet.
- 2027-01-02T00:55Z The look is ready for the coordinator: kit/t3159-busy-tab at b77ae55862. The module with the terminal engine is kept now, and the shells' sample text shows in every entry.
  - Measured again with the engine, off screen at 60 Hz: the dot about 17 frames a second on average, the ring about 57, none at rest and none with Reduce Motion.
  - Left for after the owner's yes: take out the look that was not chosen, list the dot's own fade with the motion checks (they refuse it now), translate "Busy", write the checks.
- 2027-01-02T00:56Z preview: canvas kit/t3159-busy-tab: Apps/Terminal/Busy tabs: Try it; Apps/Terminal/Busy tabs: every case; Apps/Terminal/Busy tabs: many narrow tabs; Apps/Terminal/Busy tabs: one tab
- 2027-01-02T01:47Z The session keeper’s half is built and waits for image 47 (T3160). A window opened later then shows the same mark as one that was there all along. Kit’s engine and the keeper take one list of what ends a program’s own word.
