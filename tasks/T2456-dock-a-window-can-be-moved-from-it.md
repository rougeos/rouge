---
id: T2456
title: Dock: a window can be moved from it
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-29T06:12Z
parent: T780
---

## Goal

A person can move a window from the dock, also one whose app has stopped answering.

This is decided (D202, 2026-12-21). The owner's words then: "I think we should at least do C (let dock + window overview move the window), and maybe let stuck windows be moved anywhere in the window."

Today the dock's menus have nothing for it. A window can be moved by its frame, and by a drag anywhere in it while its app does not answer.

To be proposed first: which line of the menu begins it, and how the window then follows the pointer or the arrow keys until a press.

## Done when

- [x] A window can be moved from the dock, also when its app has stopped answering
- [ ] How it looks and what the line is called is seen by the owner

## Log

- 2026-12-29T00:00Z The proposal is with the coordinator: a line "Move Window" in an app's menu in the dock, for the window used last.
  - The window comes to the front and the pointer goes to its top edge and holds it. A press or Return puts it down, Escape puts it back, the arrow keys move it.
  - The drag that exists does the rest and asks nothing of the app. It lacks a form without a held button, the keys, and the dock's word for it.
  - Nothing is built before the answer. The owner would settle the line's name and that the pointer goes to the window.
- 2026-12-29T00:05Z assigned: t2395-grid-frame
- 2026-12-29T00:05Z The proposal is taken: the line is called Move Window, and the pointer goes to the window. Both can be changed after the owner has seen it. It is built for the sixty-ninth.
- 2026-12-29T00:15Z started
- 2026-12-29T00:27Z Begun for the 69th by t2395-grid-frame, on kit/t2456-move-window (8f21cbd6f3, from kit/joint-68).
  - Both halves are written: the compositor's move with no button held (src/dock_move.rs), the dock's word "move", the line "Move Window" in an app's menu, and what a screen reader is told.
  - The first runs are going: gh-52416899698 (the compositor's tests and steps), gh-52416915023 (types, packages, the shipped dock).
- 2026-12-29T01:04Z The move works, in the compositor and from the shipped dock.
  - On x86_64, both renderers, merged with kit/joint-68 (177a58ad2f, gh-52419767162): 654 unit tests and 13 steps pass, none unjudged.
  - The shipped dock (bbf244cd40, gh-52419566671): 67 lines pass. The window of an app that does not answer is moved by the keys and put back, and a screen reader is told; with the dock left untold that line alone is red.
  - Faults (gh-52419547996): five of eight red as named. Three were not, as the checks were too weak: the full-screen window covered the dock, the keys came faster than a person's, and one fault broke the step off early. The step is repaired (f873e3eb76), and those three run again in gh-52422103898.
- 2026-12-29T01:12Z Handed in for the 69th: kit/t2456-move-window f873e3eb76 on kit/joint-68 b9cecfbb20.
  - The last faults are red in the lines named for them (gh-52422103898), and the repaired step is clean there.
  - Not tried: a session that goes behind, Escape after the window went to another screen, a real mouse, keyboard and screen reader.
  - For the owner: the line's name, "Move Window", and the pointer that goes to the window. The translations are drafts.
- 2026-12-29T01:14Z Read by the coordinator and joined into the desktop's 68th build (branch head f873e3eb76), one build earlier than planned.
  - The task stays open for the owner: the line's name, "Move Window", and the pointer that goes to the window's top edge.
- 2026-12-29T01:19Z In kit/joint-68 (e6cd0a29d6). Three checks on top, on kit/t2456-checks for the 69th: Escape from another screen and another scale, what the system asks meanwhile, the step with OpenGL.
  - Changed with them: a surface of the shell that takes the keyboard now ends the move.
- 2026-12-29T01:40Z The three checks on top, on kit/t2456-checks: the first whole run (gh-52425282348) had 4 red lines with each renderer, all of them the step's own mistakes, none the desktop's.
  - It looked for the window past the edge of the first screen, where only its larger half was.
  - It took 'no scale told yet' for another scale than 1.
  - It counted a press as one button event; it is two, with its release.
  - Put right in 80fe15bb06 and started again, with both faults: gh-52426895545.
- 2026-12-29T01:54Z The checks on top are green, and their faults were seen (gh-52426895545, 80fe15bb06, arm64: 235 lines with each renderer, 0 failed, 0 unjudged).
  - Escape brings a window back from another screen: of the same scale, of 1.5, and maximized.
  - A surface that takes the keyboard ends the move, and has what is typed. The system menu's key does nothing meanwhile.
  - A question that comes by itself stands beside the move, and the press that puts the window down is no answer to it.
  - The 68th joint branch has the question for an administrator by now (T2380). It ends the move by the lock's own way. That had no check: it has one line in question_stands, with the joint branch merged (b9e88e1527).
  - Going on that head: gh-52428759154 (x86_64, with the unit tests) and gh-52428778115 (arm64, with the faults).
- 2026-12-29T02:08Z On the merged head b9e88e1527, x86_64 (gh-52428759154): 666 unit tests and 630 lines green with both renderers, 1 red. The red one is my new line in question_stands: the dock's word began no move there, so it says nothing yet of the question. Why is being looked at in gh-52430649613.
- 2026-12-29T02:14Z Told to the coordinator: both repairs are seen, on kit/t2456-checks at 69a5a89c8b, which merges clean with the 68th joint branch.
  - On b9e88e1527 (the same but for one line of a check): 666 unit tests on x86_64, and 7 steps with both renderers on both processors, green but for that line (gh-52428759154, gh-52428778115).
  - That line, a window that is moved as a question for an administrator comes, judged nothing: the check's own dock had no zone, so it was hidden and no move began. Put right; it runs with its fault in gh-52431503898.
- 2026-12-29T02:15Z The two repairs of the move from the dock are read whole by the coordinator, right (branch head 69a5a89c8b). They go into the desktop's 68th build when the last line, the administrator's question during a move, is green.
- 2026-12-29T02:24Z The last line is judged (gh-52431503898, 69a5a89c8b, arm64): a window that is moved from the dock is put down as a question for an administrator comes, and neither a key nor the pointer moves it. 70 lines of question_stands, 0 failed, 0 unjudged; with its fault the line is red.
  - Said to the coordinator for the 68th. Clippy is still going, in gh-52431685649.
- 2026-12-29T02:25Z Both repairs of the move from the dock are in the desktop's 68th build (kit/joint-68 033a04f8a9). The administrator's question puts the window down: 70 lines green, and red with its fault.
- 2026-12-29T02:28Z In the 68th joint branch as 033a04f8a9. Clippy is clean for it, both ways that the workflow asks for (gh-52431685649, 69a5a89c8b). The first item is ticked once that build is on main; the second is the owner's.
- 2026-12-29T03:13Z checked: A window can be moved from the dock, also when its app has stopped answering
- 2026-12-29T03:13Z The first item is on main with the desktop's 68th build (fbf812412d). The second is the owner's look.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
- 2026-12-29T06:12Z assigned: kit-coordinator
- 2026-12-29T06:12Z Nobody works on it now: what is left waits for an image on the test computer. The coordinator holds it.
