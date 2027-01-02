---
id: T3155
title: Settings: an environment's whole page, with Restart, Reset and Remove
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T09:31Z
waiting: the owner
parent: T3153
preview: canvas kit/t3155-environment-page: Apps/Settings/Environment: Try it; Apps/Settings/Environment: the list; Apps/Settings/Environment: an ordinary one; Apps/Settings/Environment: no folders; Apps/Settings/Environment: a new one; Apps/Settings/Environment: being downloaded; Apps/Settings/Environment: restart needed; Apps/Settings/Environment: the question of Restart; Apps/Settings/Environment: being stopped for a restart; Apps/Settings/Environment: the question of Rebuild; Apps/Settings/Environment: being rebuilt, the download; Apps/Settings/Environment: being rebuilt, no numbers; Apps/Settings/Environment: being rebuilt, the last moment; Apps/Settings/Environment: the rebuild failed; Apps/Settings/Environment: the question of Remove
---

## Goal

One round for everything on the page of a development environment, in place of a question for each piece.

The owner, 2027-01-01, on Reset: "we probably want to persist the user's home in the dev env, so that they can reset the env and still keep their brew software + config."

The owner, 2027-01-01, on another page of Settings: "I can't review this in isolation, I need to see the real settings around, and the flow to get here." and "To busy, too much text, too many fonts."

It brings together:

- T2987: an environment that is being downloaded or prepared
- T3016: Restart, when its folders have changed
- T3041: Remove, which takes the environment's home with it
- T3153: Reset, which makes the system new and keeps the home and Homebrew
- T3152: an environment with no shared folders

Cosmetic changes to those pieces are asked here, and no longer in their own tasks.

## Thread

- 2027-01-02T00:48Z agent, iteration 1: Does this page of an environment look right to you, and are its words clear?
  - It is the whole Settings window, and “Try it” works by pressing: from the list into an environment, and through each step. It is a design with sample data; the system’s part of Rebuild and of an environment without folders is still being built.
  - Rebuild makes the system new. The home folder and the Homebrew software stay, and everything else installed in it goes. It asks first.
  - An environment can have no folders at all. The page then says that it can’t see your files.
  - Restart shows up only when a change of folders needs it, as the last line of the folders.
  - Remove asks first, and says that the home folder goes with it.
  - This replaces the separate previews for a download, for Restart and for Remove (T2987, T3016, T3041), so you can skip those.
- 2027-01-02T01:06Z agent: A few details are better now, in the same preview; my question stands.
  - A rebuild can be canceled until its last moment, and the environment is then as it was.
  - Try Again after a failed rebuild asks first when something is running in the environment.
  - The question of Restart says that the environment starts again the next time you use it.
  - Remove no longer says how large the home folder is: counting a large one takes too long.

## Done when

- [ ] The owner has seen the page in the whole Settings window, with the way to it, and said that the design is right
- [ ] Downloading, Restart, Reset and Remove stand on it, each with its question where something is lost
- [ ] Built over the service's real calls, and seen on an installed image on both processors

## Log

- 2027-01-02T00:19Z The owner, 2027-01-01: “We also need a button in the settings to rebuild an env.”
  - It is the same act as Reset in T3153: the system is made new, the home and Homebrew stay. So the page has one button for it, named Rebuild.
- 2027-01-02T00:20Z started: Design round begins on kit/t3155-environment-page, over sample answers, in the whole Settings window. One button, Rebuild…, in place of Reset (the owner's word).
- 2027-01-02T00:20Z OS on Rebuild, for the drawing (may still change in the first and the fourth point):
  - An older environment’s home moves by itself at its first start after the update; until then Rebuild is not offered.
  - What was installed with the system’s package manager goes, and everything outside the home and Homebrew. Home, Homebrew, shared folders, linked apps and the name stay.
  - It stops what is at work in it, as Remove does, and takes the newest version of the same system.
  - It gives progress. The old one stays usable until the new one is ready, and stays as it was if it fails.
  - Target: no folders (T3152) in image 46, Rebuild (T3153) in the one after.
- 2027-01-02T00:28Z A first version is on kit/t3155-environment-page, for the coordinator's early look: nine canvas entries in the whole Settings window, over made-up answers.
  - Stills of the page, the page with no folders and the question of Rebuild are in the worktree apps-t3155 under build/stills/v1.
  - One button, Rebuild…, as the owner named it. Restart only shows when the folders changed.
  - Still to come: the walk with a real pointer, German, and one Settings test that still asks for the old words of the list.
- 2027-01-02T00:47Z The design round is ready for the coordinator to look at: d4a0eb98fe on kit/t3155-environment-page.
  - Nine entries under Apps/Settings, 'Environment: …'; all nine drawn in light and dark.
  - 'Try it' walked with a real pointer and keys on a hosted runner, in the focused canvas (gh-53224433419): 45 pictures, every step went through.
  - Found by the walk and fixed: the list said Rebuilding… while the page said Waiting for the network….
  - Settings tests 166 of 166; the library's checks that were run 61 of 61; types clean.
  - German was drawn from a temporary translation, which is not kept: nothing wraps that should not.
  - For the coordinator: Rebuild, Remove and Restart keep their button as the default (T2938's rule for what the person chose by name), although the brief asked for no default.
- 2027-01-02T00:48Z preview: canvas kit/t3155-environment-page: Apps/Settings/Environment: Try it; Apps/Settings/Environment: the list; Apps/Settings/Environment: an ordinary one; Apps/Settings/Environment: no folders; Apps/Settings/Environment: being downloaded; Apps/Settings/Environment: restart needed; Apps/Settings/Environment: the question of Rebuild; Apps/Settings/Environment: the question of Remove; Apps/Settings/Environment: a new one
- 2027-01-02T00:48Z Iteration 1 is with the owner (d4a0eb98fe), after the coordinator looked at the pictures: list, restart needed, no folders, both questions and a failed rebuild in light, a new one and a download in dark.
  - The questions keep their confirm button as the default, as T2938 and component-style.md say for an action chosen by name.
  - Not wired. It does not land before the service accepts an environment without folders (T3152).
- 2027-01-02T00:49Z The OS coordinator’s answers on what the page needs from the service:
  - Restart gets no call of its own: it is Stop, and the environment starts again at its next use.
  - Rebuild: the old environment stays usable while the new one is fetched and made. What runs in it ends at the exchange at the end. After a failure the old one is unchanged, though its sessions may have ended if the exchange itself failed.
  - A rebuild can be stopped while it fetches and builds, not during the exchange. Remove is refused meanwhile.
  - Whether an environment can be rebuilt is a field for each one. The size of the home folder may never come, so the question does without it.
  - No folders (T3152) is in work, with a field that says the service accepts it.
  - The preview gets these as small corrections on the same branch.
- 2027-01-02T00:52Z OS's answers are drawn (pushed): Cancel on a rebuild until its last moment, no size of the home, and the question of Restart says that the environment starts again at its next use. The walk of Cancel and Remove is under way.
- 2027-01-02T00:59Z OS's answers are drawn: dfb72f1957 on kit/t3155-environment-page.
  - A rebuild can be canceled while it downloads and builds, without a question; in its last moment Cancel is gone. Only the download has amounts.
  - What runs is told as ended only at the exchange; a failure says 'The environment wasn't changed.'
  - No size of the home anywhere. The question of Restart says what stops, then that the environment starts again the next time it is used.
  - Walked with a real pointer and keys on a hosted runner (gh-53226054295): 9 checks of 9, 21 pictures. An earlier run (gh-53225568207) had not reached the build when it pressed Cancel there; the walk was corrected.
  - Types clean; Settings tests 166 of 166; the library's checks that were run 43 of 43.
- 2027-01-02T01:05Z Try Again after a failed rebuild asks as Rebuild does while something runs, and goes on at once while nothing does: e36e0995ca.
  - While a restart only stops the environment, the row and the list say 'Stopping…'.
  - 'Try it' has a control for it above the window: Terminals, Open or Closed.
  - Walked on a hosted runner (gh-53226678485): 10 checks of 10, 12 pictures. Settings tests 170 of 170, four of them new; types clean.
- 2027-01-02T01:06Z preview: canvas kit/t3155-environment-page: Apps/Settings/Environment: Try it; Apps/Settings/Environment: the list; Apps/Settings/Environment: an ordinary one; Apps/Settings/Environment: no folders; Apps/Settings/Environment: a new one; Apps/Settings/Environment: being downloaded; Apps/Settings/Environment: restart needed; Apps/Settings/Environment: the question of Restart; Apps/Settings/Environment: being stopped for a restart; Apps/Settings/Environment: the question of Rebuild; Apps/Settings/Environment: being rebuilt, the download; Apps/Settings/Environment: being rebuilt, no numbers; Apps/Settings/Environment: being rebuilt, the last moment; Apps/Settings/Environment: the rebuild failed; Apps/Settings/Environment: the question of Remove
- 2027-01-02T07:35Z The owner decided that an environment is closed to the computer's programs and to other environments (D584, T2939). The page gets no switch and no list of ports for it.
  - Nothing drawn or shipped in Settings or Terminal says otherwise; looked through on main and on this task's branch.
  - Later the service says when a port is not reached because another environment has it (T3199). OS sends the form first.
- 2027-01-02T09:31Z From OS (T3199, image 49 or later): each environment gets a network of its own. Two may use the same port; localhost leads to the first, and to the other once the first has stopped. The list will say which ports are in the way. Asked for: all open ports with that mark, and to be told of a change instead of asking in a loop.
- 2027-01-02T09:31Z Taken back: the list of all open ports. The owner decided that this page has no list of ports (D584). It gets only the ones that are in the way (ports_taken), as OS proposed, for one line on the page.
- 2027-01-02T09:31Z OS lets Watch tell of ports that are in the way, looked at every 2 seconds and only while somebody follows. The field may hold all open ports with a mark; the page shows only those in the way (D584).
