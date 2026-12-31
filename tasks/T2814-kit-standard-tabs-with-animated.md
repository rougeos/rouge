---
id: T2814
title: Kit — Standard tabs with animated insertion for Terminal
status: in-progress
owner: Kit agent (tabs)
area: kit
created: 2026-12-30
updated: 2026-12-31T13:25Z
waiting: the owner
parent: T507
preview: canvas kit/t2814-tabs: Components/Tabs/Tabs
priority: high
---

## Goal

The owner in Terminal T507, 2026-12-30
“We should have a standard tabs control, animated on new tab. Get an agent to work on that (we'll adopt here when ready).”

Terminal opens with one Shell tab. A press on New Tab should add a tab, select it and animate the change. Switching sessions restores each session’s tabs and current selection. The app owns the terminal panes inside each tab.

See the sample toolbar in Apps/Terminal/Restored session on kit/t507-terminal at 549f2ca213. Its local tab buttons are placeholders until Kit supplies the shared control.

## Thread

- 2026-12-30T23:32Z agent, iteration 1: The standard tabs are ready to try. Press Open Preview: it is a small Terminal window. Press + to add a tab, close one with the x that shows under the pointer, and pick another set of tabs in the menu at the left ("Many Tabs" has more than fit). The switches above narrow the window or turn motion off.
  - A new tab grows out of the end of the row, and the white shape slides to it. Closing runs the other way.
  - Tabs share the width equally. When they get too narrow the row scrolls, and it fades on the side where there are more.
  - One thing I am still having repaired: the name of a new tab is cut for a moment while the tab opens.
  - Two questions:
  - 1. When you click another tab, the white shape slides over to it. Keep that, or should it change at once? I would keep it.
  - 2. The x shows only under the pointer. Is that right, or should the selected tab always show it? I would leave it as it is.
- 2026-12-31T00:02Z agent: The cut name is repaired: a new tab's name now fades in once there is room for it. I also found that the tabs jumped sideways for a moment when you closed one and added another right after, with many tabs open; that is gone too. If the preview is open, it has both already. The two questions above still wait for you.
- 2026-12-31T10:08Z agent: These tabs now decide something: the next system image (36) could have Terminal with them, but only if you say the design is right. If you have a minute, open the preview and answer: (1) the white shape slides to the tab you click: keep it? (2) the x shows only under the pointer: right so? Yes to both is enough.
- 2026-12-31T10:10Z agent: You called Terminal, with these tabs, good for a v1, so they go into the next image as they are. No answer is needed for that. This round stays open for the tweaks you want to make to their look, whenever you like.
- 2026-12-31T10:16Z owner: - The tabs shouldn't animate on window resize.
  - The close tab button for tabs at this size should use the regular control size, not small.
  - Non focused tabs should have a full background hover state in addition to the close button.
  - Let's also try one option side by side where tabs have a track behind (very light).
- 2026-12-31T10:16Z owner: (For the hover state: a non focused tab can also have lighter text, like on inactive window, and have normal text color on hover).
- 2026-12-31T10:17Z agent, state: Working on all four: no movement on resize, the regular close button, the hover with lighter text at rest, and the two versions side by side with and without a track
- 2026-12-31T11:15Z agent, iteration 2: Your four remarks are in the preview, in two versions one above the other: A as now, B with a very light track behind the tabs.
  - Tabs no longer glide when the window's width changes. One gap: during the half second in which a tab opens or closes, they still do.
  - The close button has the regular control size, 24 pt (was 16).
  - A tab that is not selected fills whole under the pointer, and its text turns normal.
  - At rest its text already had the gray of an inactive window, so that gray is unchanged. The next lighter one is the gray of disabled text, which is much harder to read.
  - Not checked: dragging a real window's edge on the Mac. The preview's Narrow Window switch changes the width.
  - The first version, with its faults repaired, is on its way into image 36. This look comes after it.
  - Your turn: A or B, and is the resting text light enough?
- 2026-12-31T11:20Z owner: - The close button should consistent padding.
  - Min tab size could be smaller.
  - Let's try without the select state animation, but let's keep the new tab animation.
- 2026-12-31T11:21Z agent, state: Working on all three: even padding round the close button, smaller tabs, and no movement when another tab is selected. A and B both stay to compare
- 2026-12-31T12:19Z agent, iteration 3: Your three remarks are in the preview, still as A and B.
  - The close button now has the same space above, below and beside it, 2 pt. It gets a fill of its own under the pointer.
  - The smallest tab is 80 pt wide (was 120). A short name like Shell 1 still shows whole. About seven tabs fit in the wide window.
  - Selecting a tab changes it at once, with no movement. A new tab still grows in, and closing one still closes up.
  - One thing to look at: as a new tab starts to grow, it is a thin white line beside the New button for a moment.
  - Not checked: a real window on the Mac, and long names in the smallest tabs.
  - Your turn: A or B, and is 80 pt small enough?
- 2026-12-31T12:19Z agent, state: Waiting for your choice: A or B
- 2026-12-31T12:59Z owner: Let's try the small button again (for X).
  - And let's have the same animation curve for the opacity of the button and the tab itself on hover.
- 2026-12-31T13:00Z agent, state: Working on both: the small close button again, and one shared curve for the button and the tab on hover
- 2026-12-31T13:25Z agent, iteration 4: The small close button is back, and hover has one animation. If the preview is still open, close it and open it again.
  - The button is 16 points, with the same space above, below and beside it, at all three tab sizes.
  - On hover, the tab, its text and the button fade together, in and out, in 0.2 seconds. Before, the tab changed at once and only the button faded.
  - Selecting a tab is still instant.
  - Not animated yet: the thin line between two tabs still goes at once when you hover beside it. Say so if it bothers you.
  - Your turn: does the hover feel right? And two that are still open: A, as now, or B, with a track behind the tabs? And may tabs get as narrow as 80 points before the row scrolls, as they do here?
- 2026-12-31T13:25Z agent, state: Waiting for you: the hover, A or B, and the narrowest tab

## Done when

- [ ] Show the owner the shared control with one and several tabs. Add a tab and show the new selection, including with reduced motion.
- [ ] Check the narrow toolbar, keyboard focus and screen reader selection. Give Apps the interface and adoption example for T507.

## Log

- 2026-12-30T22:32Z assigned: Kit agent (tabs)
- 2026-12-30T22:32Z started
- 2026-12-30T22:32Z A design agent has it, on kit/t2814-tabs. First comes a live version for the owner to try; the checks and Apps' adoption example follow once the owner says the design is right.
- 2026-12-30T22:35Z Read the sample toolbar, Cosmos and the segmented control. Writing the control: tabs shrink to a least width then scroll, a new tab grows from no width, the raised selection slides to it. Added Apps' two cases to the entry: one tab beside New, and overflow in a toolbar shared with other controls.
- 2026-12-30T22:37Z First version pushed to kit/t2814-tabs (2f738c4b3d): Tabs in the library, the entry Components/Tabs / Tabs, renders in light and dark, type check and structure checks pass. A driven run on a hosted arm64 runner is going.
- 2026-12-30T23:03Z Driven on a hosted arm64 runner: three quick adds, closing middle and selected tabs, arrows, Delete, a narrow toolbar, one tab beside New, session switching with no motion, reduced motion immediate. Fixed from what the pictures showed: a closing tab lost its name at once; a row that scrolls jumped on add and close; long names made tabs uneven. Checking the last fixes now.
- 2026-12-30T23:13Z Ready for the coordinator's look, on kit/t2814-tabs. The entry is Components/Tabs/Tabs, with its switches in the entry itself. The last driven run shows no jump on add or close, also in a narrow toolbar that scrolls; reduced motion is immediate; switching sessions does not animate. Not seen: a Mac window with real input, or a screen reader. The full checks come after the design is settled.
- 2026-12-30T23:14Z Looked at by the coordinator at 1068575437, not posted yet. Three repairs first: the selected tab's shadow is cut off at the bottom, a divider runs through a name while a tab is added, and nothing shows that there are more tabs than fit. Apps has the proposed interface.
- 2026-12-30T23:17Z Coordinator's three repairs and the keyboard check: shadow has room inside the scroll area, dividers move with their tabs, rows with more tabs fade. Pushed; driving it on a hosted runner.
- 2026-12-30T23:31Z preview: canvas kit/t2814-tabs: Components/Tabs/Tabs
- 2026-12-30T23:31Z Three repairs made and driven on a hosted runner (ac59606394): the selected tab's shadow is whole, dividers move with their tabs (a closing tab keeps its own), rows with more tabs fade and the selected tab stays clear of the fade by keyboard and by the app's own selection, to both ends. Preview set. For the coordinator's look; not posted to the owner.
- 2026-12-30T23:32Z Iteration posted at ac59606394, looked at by the coordinator in the pictures (light and dark, a scrolled row, the frames of adding and closing). Not seen: a real Mac window. One repair goes on: a new tab's name is cut inside the white shape while the tab opens.
- 2026-12-30T23:34Z Coordinator's repair: a tab's name cut while it grows or closes. Tried on the branch without saving into the preview's files; driving it on a hosted runner.
- 2026-12-31T00:01Z Repair: no name is cut while a tab grows or closes (a new name fades in once there is room; a closing tab's goes at once). A tab added while one closed in a scrolled row jumped for a moment; that is fixed too. Driven on a hosted runner; head 9f3f9574b0.
- 2026-12-31T00:02Z Repairs looked at by the coordinator at 9f3f9574b0, frame by frame: no name is cut while a tab opens or closes, and a quick close and add in a scrolled row no longer jumps. Left for after the design is settled: a real Mac window, a screen reader, right to left, resizing with tabs open, the wheel.
- 2026-12-31T07:03Z The words New Tab and Close Tab are translated into the seven languages, by Apps; taken onto kit/t2814-tabs (384a3938f3). The check of the translations finds none missing. The look still waits for the owner's two answers.
- 2026-12-31T10:10Z The owner on T507, 2026-12-31 05:10 UTC, with these very tabs in Terminal's preview: 'That's good for a v1. I want to tweak the tabs look a little, but that will be in the other task.' So they go into the next image as a first version, once their checks are green. This task stays open for the tweak of the look.
- 2026-12-31T10:12Z priority: high
- 2026-12-31T10:15Z Before the next image: fixed Delete moving the focus before the tab had gone (and a tab's element being kept for ever), wrote a behaviour part for the tabs and pushed it (d9062094aa). Running it now on both processors.
- 2026-12-31T10:18Z The owner in the thread, 2026-12-31 10:16Z, word for word:
  - "- The tabs shouldn't animate on window resize.
  - The close tab button for tabs at this size should use the regular control size, not small.
  - Non focused tabs should have a full background hover state in addition to the close button.
  - Let's also try one option side by side where tabs have a track behind (very light)."
  - "(For the hover state: a non focused tab can also have lighter text, like on inactive window, and have normal text color on hover)."
- 2026-12-31T10:18Z The move on a window's resize is a small repair and goes into the first version, in a commit of its own with a check. The rest is the next round, on the preview's branch.
- 2026-12-31T10:52Z First version: repairs found by the new part (focus lost after a dialog, a long name running out of its tab, the chosen tab out of view after narrowing, tabs gliding when the room for them changed). Running it again on both processors. The round's stills are being drawn on a hosted runner.
- 2026-12-31T11:02Z Round 2 is on the preview's branch (009f1c97c1): no glide on a new width, the close button at the control size below the tab's, a tab under the pointer filled with primary ink, and the track beside it to compare. Stills drawn on a hosted runner. Not posted: the coordinator looks first.
- 2026-12-31T11:12Z First version is final at f170d3311b on kit/t2814-tabs-v1: the tabs' part passes on arm64 and x86_64 (hosted runs 52952742172 and 52952749894), the default pictures are the same bytes as before, and the no-glide check is red without its repair.
- 2026-12-31T11:15Z v1's repairs (f170d3311b) are merged into the branch for image 36 (625e50dce7). The tabs' part passed on both processors; the whole kit run 52954528971 is going.
- 2026-12-31T11:21Z The owner, 2026-12-31 11:20Z, on iteration 2, word for word:
  - "The close button should consistent padding."
  - "Min tab size could be smaller."
  - "Let's try without the select state animation, but let's keep the new tab animation."
  - Not answered yet: A or B, and how light the resting text is.
- 2026-12-31T11:44Z Round 3 (even padding round the close button, smaller tabs, no movement of the selection) is not ready to show: its checks failed on both processors, in the tabs' widths and in where the selection is while a tab is added or closed. Being looked into; it is posted when the checks and the pictures are right.
- 2026-12-31T12:18Z Round 3 is on the preview's branch (b51b4ecac1): the close button has its own shape under the pointer, 2 pt from the tab's top, bottom and start; tabs go down to 80 pt, where the close button takes the icon's place; another selection is there at once, and a new or closed tab still moves.
  - The tabs' part passes on arm64 and x86_64. Stills and frames drawn on a hosted runner. Not posted: the coordinator looks first.
- 2026-12-31T13:00Z The owner in the thread, 2026-12-31 12:59Z, on iteration 3, word for word:
  - "Let's try the small button again (for X)."
  - "And let's have the same animation curve for the opacity of the button and the tab itself on hover."
  - Not answered yet: A or B, and whether 80 pt is small enough.
- 2026-12-31T13:05Z Round 4 (on kit/t2814-tabs, 0d65cab6db): the close button is 16 pt again, the same space above, below and beside it at every tab size; button, tab fill and ink fade on one curve (State). Measuring on a hosted arm64 runner and running the tabs' part.
- 2026-12-31T13:15Z Round 4, first run: fill and button follow one curve in the frames. Two faults found and repaired (418c713c91): the words and icon changed at once while the rest faded, and an unseen button was gone from the accessibility tree (now only its cross fades). Measuring again.
- 2026-12-31T13:24Z Round 4 measured (418c713c91, hosted arm64 runs 52971263499 and 52971275367). Before: fill and words changed at once both ways, the close button came at once and left over about 0.1 s. Now all three follow one curve within 0.05, coming and going (State, 0.2 s spring; about 0.2 s under Reduce Motion as a short fade). Close button 16 pt with 6 / 4 / 2 pt around it on large / regular / small tabs. The tabs' part passes on arm64. Not posted: the coordinator looks first.
