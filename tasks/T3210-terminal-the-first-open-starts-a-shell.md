---
id: T3210
title: Terminal: the first open starts a shell instead of showing the list
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T08:27Z
parent: T507
---

## Goal

Opening Terminal for the first time gives a shell, not a list to choose from.

On installed images 46 and 47 the first open shows Development Environments with the button New Shell, every time. The code only chooses a session that exists already; with none it waits.

The owner, 2026-12-30, on T507: "When opening a new terminal, we just either start a new terminal in the first session, or we restore where you were last time."

- With an environment there and no session, a shell starts in it, also when the environment is stopped.
- A download is large, so it still needs a press.
- The list stays for choosing another environment, and for when something went wrong.

## Done when

- [ ] With no session yet, opening Terminal starts a shell in the first environment, with no press
- [ ] An environment that first has to be downloaded, and a start whose outcome is not known, still wait for a press, and nothing is started twice
- [ ] With sessions there, Terminal opens where it was, as today
- [ ] Tested on both processors, and seen on an installed image
