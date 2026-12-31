---
id: T2946
title: Session: a new person's Personal setup opens before the desktop
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T12:18Z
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
