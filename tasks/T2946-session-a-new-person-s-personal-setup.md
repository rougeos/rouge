---
id: T2946
title: Session: a new person's Personal setup opens before the desktop
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T19:58Z
parent: T497
---

## Goal

After the first sign-in, the person finishes setup with their look: theme, wallpaper and accent (D551). That part runs in their own session. Today nothing starts it, so the approved screens (T497) have no way onto a computer.

The desktop has to start it before the desktop itself shows, once for each new account, and go on where the person left off after a restart.

The owner, T497, 2026-12-31: as Personal setup opens, the wallpaper fades with the blur used when switching profiles on the lock screen.

For desktop 87. The privacy answers' place is T2945, the installed program T2944.

## Done when

- [ ] A page says who starts Personal setup, where "finished" is kept, what a power cut or a crash leaves, and OS and Apps agree
- [ ] A new account's first session shows Personal setup before the desktop can be seen or used, on every display
- [ ] An account that exists already never sees it
- [ ] The wallpaper fades across from the setup of the computer with no black or empty picture between
- [ ] If the program fails, the person gets their desktop
- [ ] Checks for all of it, red without it

## Log

- 2026-12-31T12:04Z started
- 2026-12-31T12:07Z Read the compositor, account service, lock-look and the approved screens. Writing the design page on kit/t2946-personal-setup, with OS's and Apps' answers taken in.
- 2026-12-31T12:07Z Design page pushed on kit/t2946-personal-setup: desktop/compositor/docs/proposals/personal-setup.md. No product code.
  - Due is the account field; a piece covers every display while the compositor takes the desktop's keys away; the program draws the gold and the fade.
  - Open: what Command-Escape does there; the gold's color and the cut for a later person; wallpaper pictures for Apps; the sign-out call for OS.
- 2026-12-31T12:08Z The page is read and stands (dc200ad710 on its branch). The setup's program draws everything that is seen; the compositor covers the desktop until the account says that setup is finished. Command-Escape puts it away until the next sign-in, as D575 has it.
  - With OS and Apps for their yes; then the compositor's part begins, for desktop 87.
- 2026-12-31T12:10Z Compositor part begins: kit/joint-86 merged into kit/t2946-personal-setup; a stand-in program and headless steps first.
- 2026-12-31T12:18Z Compositor part written and pushed to kit/t2946-personal-setup (bd19d08699); first build and its headless step are running on a hosted runner.
- 2026-12-31T12:35Z A new agent takes over piece 2 from the stopped one (session rotation), at 6dfb9ee37a: read the two hosted runs, then see each check red without its code.
- 2026-12-31T12:38Z First hosted runs read (6dfb9ee37a): an ordinary sign-in waited 2 s more for READY=1 (24.5 ms before, 2004 ms after): the piece was waited for before it was known not to start. Fixed (fb05588015), with the step's own faults. Running now: tests, clippy and the step on both renderers; each mechanism taken out in turn; the sign-in figures again.
- 2026-12-31T12:48Z Ordinary sign-in, hosted arm64, ten starts each, after the repair: READY=1 before this work median 24.3 ms (23.8 to 25.0), with it 24.3 ms (23.5 to 24.9), and no program of setup is started. Running now: the whole step again, and each mechanism taken out in turn.
- 2026-12-31T13:02Z The step passes on both renderers (145 lines, hosted arm64; 24 s a renderer); 823 unit tests and clippy pass. With each mechanism taken out in turn, its check turned red, but for one that nothing looked at (the program is told a held button went up): a check added, being seen red now. A whole desktop workflow run with x86_64: run 52969361824.
- 2026-12-31T13:28Z The step on 8bbedc86fc: 151 lines pass, none fails, 26 s a renderer (hosted arm64). Seen red without its code: every mechanism, the button's release among them. An ordinary sign-in as before. Notices pass. A whole desktop workflow run with x86_64 on the last head (41a60b2d23): run 52973144977.
- 2026-12-31T13:58Z Whole desktop run 52973144977 (41a60b2d23): every job passes on both processors but compositor arm64 part 8, one screen reader row (screens speak row 1, T2709: ['tock']). The same failed once on 57d6bd480f, arm64. That step alone on arm64, four at once: 20 of 20 pass before this work and 20 of 20 with it. The failed job is being run again.
- 2026-12-31T13:59Z The screen reader row (screens speak row 1, T2709): the check types, then presses Command-F5 without waiting for the first mark, and a newer order replaces one that has not left, so the tick is never said. That reading is being tested: the whole part that holds the step, eight times on this work and eight on its base, and the step with a voice that answers late, on both.
- 2026-12-31T14:27Z The screen reader row (T2709), settled. Whole part holding the step, pixman and gles as the workflow runs it, on hosted arm64: red 1 time in 8 on this work, 0 in 8 on its base; it has since been red once on kit/joint-86 itself. With a voice that answers late it is red 3 of 3 on both, and 3 of 3 green on both once the check waits for the first mark: the check's timing, not this work. That one line is repaired in 29c441112f on kit/t2946-speaks-mark, on kit/joint-86's head. The desktop run 52973144977 is green after its failed job was run again.
- 2026-12-31T14:29Z The coordinator read the whole of piece 2 and accepts it. One addition: the volume and brightness level is drawn over setup, as on the locked screen. The missing sound in the screen reader's check was the check's own timing, not this work; its repair goes into build 86.
- 2026-12-31T14:29Z kit/joint-87 (856353551b) merged: head 1163dc45d0. One whole desktop run with x86_64 at it: run 52981962843. Processes left after a part of the check: T2963. The level overlay over setup is not drawn: it is part of the bar's own surface, and the lock shows its own from figures, so it is more than letting one surface through; told to the coordinator.
- 2026-12-31T14:44Z In build 87 (72733f3c11). Whole desktop run 52981962843: every job green on both processors. Left: the setup program (Apps), its line for displays and levels (T2964), the base's half in image 38, and a look on a real screen.
- 2026-12-31T16:17Z No agent is at work on it: the library's part is finished and in build 87 (pushed, e61c9b154a). Its whole run on both processors is 52995873507; the task is looked at again when the build lands on main.
- 2026-12-31T19:58Z On main with the desktop's 87th build (8c1d063d72), green on both processors.
  - Left: setup's program on a real screen, image 38.
