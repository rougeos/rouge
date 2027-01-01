---
id: T3016
title: Settings: restart an environment from its page to apply new folders
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T21:36Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2726
preview: canvas kit/t3016-restart: Apps/Settings/Folder changes waiting; Apps/Settings/Question before stopping; Apps/Settings/Stopping; Apps/Settings/Environment stopped; Apps/Settings/Stopping failed; Apps/Settings/List with folder changes waiting
priority: high
---

## Goal

On image 38 Settings asks the person to restart an environment after its folders were changed, and nothing in the system offers a restart. The note also disappears when the page is left, while the old folders are still in force.

The note stays as long as it is true (T3015) and has a button that restarts. Restarting ends what runs in the environment, so it says what will end and asks first when something does.

A design for the owner, with the present page as the base.

## Choice

Is it clear how to make changed folders take effect? In Open Preview, open “Folder changes waiting” and press Stop…, then Stop Environment. The system can stop an environment, and it starts again when you next use it. So the button says Stop.

1. Yes, with Stop
2. I want a Restart button that starts it again at once

Lean: 1

## Thread

- 2027-01-01T08:58Z agent, iteration 1: Changed folders of an environment that is running, in Settings.
  - A row under Folders says that the changes are not applied yet, and has Stop…. It stays until they are.
  - Before it stops anything it says what will end: open shells, and the commands of linked apps. Your files are kept.
  - It says Stop, not Restart. The environment starts again by itself when you next open a shell or a linked app runs a command.
  - The list of environments says Folder changes not applied too.
  - In Question before stopping, set runs to backgroundOnly for the case where only something in the background runs.
- 2027-01-01T21:34Z owner: Preview can't open.
- 2027-01-01T21:36Z agent, iteration 2: Open Preview works again, please press it once more. It was our fault: your press was taken for an agent’s, and agents may not open windows on your Mac.
  - Is it clear how to make changed folders take effect?
  - Open “Folder changes waiting” and press Stop…, then Stop Environment.
  - The button says Stop and not Restart: the environment starts again by itself when you next open a shell or a linked app runs a command.

## Done when

- [ ] The owner has seen the note, the button and the question
- [ ] The note is there whenever it is true, also after Settings was opened again
- [ ] Restart ends what runs, and the next shell has the new folders, on an installed image

## Log

- 2027-01-01T08:44Z started: A design for the owner begins on kit/t3016-restart, on top of T2987's page. It lands after T3015.
- 2027-01-01T08:46Z Reading done. Plan: a note as the first row under Folders, a question only when shells or open linked apps would end, and stopping, stopped and failed rows. The service can only stop, so the wording says stop.
- 2027-01-01T08:46Z started
- 2027-01-01T08:52Z Design pushed to kit/t3016-restart at 2716bc3474: six canvas entries. Settings tests 168 of 168, types and structure checks pass. Having the macOS module made (run 53115321261) for the stills.
- 2027-01-01T08:56Z Design ready for the coordinator at 5374da55ea on kit/t3016-restart.
  - Six entries, looked at in light and dark; a press on Stop… and then on the question was filmed off screen.
  - The button says Stop, not Restart: the service can only stop, and the next use starts it again.
  - Settings tests 168 of 168, types and structure checks pass. The macOS module is in the worktree, so Open Preview has nothing to build.
- 2027-01-01T08:56Z A first design is on kit/t3016-restart at 5374da55ea, seen by me in pictures. Changed folders that are not in force yet have a row of their own under Folders, with Stop…, and a word in the list of environments.
  - It says Stop, not Restart: the system can stop an environment, and the next shell or command starts it again.
  - One change before the owner sees it: Stop always asks, since the note is there only while something runs, a background server too.
- 2027-01-01T08:58Z At the coordinator's word: Stop and Try Again always ask; where no shell or open app can be named the question says that programs still running there will stop. Pushed; 168 Settings tests and types pass; both cases looked at in light and dark.
- 2027-01-01T08:58Z preview: canvas kit/t3016-restart: Apps/Settings/Folder changes waiting; Apps/Settings/Question before stopping; Apps/Settings/Stopping; Apps/Settings/Environment stopped; Apps/Settings/Stopping failed; Apps/Settings/List with folder changes waiting
- 2027-01-01T08:58Z asked: Is it clear how to make changed folders take effect? In Open Preview, open “Folder changes waiting” and press Stop…, then Stop Environment. The system can stop an environment, and it starts again when you next use it. So the button says Stop. (1: Yes, with Stop; 2: I want a Restart button that starts it again at once)
- 2027-01-01T10:28Z Image 39 shows the other half of the fault: the note stays after the new folders are in force. Both halves need T3015.
- 2027-01-01T11:37Z From image 41 the system says for each environment whether something runs there with other folders than are set (T3015, being built). So Settings can show the note about reopening from that alone, and it goes away by itself. Apps uses it once Kit’s reader has the field.
- 2027-01-01T17:28Z Made ready, nothing landed: kit/t3016-restart-on93 (903904d1f9) is this design alone on desktop 93, without T2987 which waits for its own answer; it includes the list's restart note of T3040. Hosted runs and pictures follow.
- 2027-01-01T18:21Z kit/t3016-restart-on93 (903904d1f9): types, tests and window checks pass on both processors (53173154467, 53173176918, 53176102943, 53176113803). Stills match the preview but for spinner positions. Nothing landed.
- 2027-01-01T18:23Z Ready to land the day it is answered: kit/t3016-restart-on93 (903904d1f9), on desktop 93, the same as the preview. Tests pass on both processors. With T3041 or T2987 answered too, the joins are prepared.
- 2027-01-01T19:30Z priority: high
- 2027-01-01T21:36Z Open Preview failed for the owner for the same reason as in T2985, a moment before the repair was on main (85199e2de9). Asked again.
