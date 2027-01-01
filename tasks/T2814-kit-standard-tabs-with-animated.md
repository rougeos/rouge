---
id: T2814
title: Kit — Standard tabs with animated insertion for Terminal
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2027-01-01T02:46Z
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
- 2026-12-31T22:36Z owner: I think the logic that hides the tab icon on hover when it's narrow is too aggressive (it hides it even when there's enough space next to the button).
  - Also: quick check. Can you tell me the tab height, the sidebar row height, the X button height, and the height of buttons we use in sidebar rows?
- 2026-12-31T22:36Z agent, state: Looking at both: the icon that hides too early, and the four heights
- 2026-12-31T22:36Z owner: Let's also introduce another option (side by side) where the tab icon is always all the way to the left.
- 2026-12-31T22:37Z agent: The heights, from the code, in points:
  - Tab: 28 in a window's toolbar, as in Terminal. (20 small, 24 regular elsewhere.)
  - Sidebar row: 28, the same.
  - The tab's X button: 16, so 6 of space above and below it.
  - A button in a sidebar row: 22, so 3 of space above and below it.
  - So the X is 6 smaller than the button a sidebar row has at the same height. If you want them alike, say so: I would then try 22 or something between.
  - The icon: you are right. Today it hides in every tab under 136 points wide, whether or not the X touches it. It will hide only where the X would really be on top of it. Coming in the preview.
- 2026-12-31T22:37Z agent: A correction: today the icon hides in every tab under 128 points wide, not 136. The four heights are right.
- 2026-12-31T22:46Z owner: Yeah can we try the same size icon that we have in the sidebar for the X?
- 2026-12-31T22:47Z agent, state: Working on three things: the icon that stays when there is room, the X at the size of a sidebar row's button (22, with a 14 cross), and an option C with the icon always at the left
- 2026-12-31T22:49Z owner: Also, let's try side by side having the icon on the left, and the close button on the right.
- 2026-12-31T22:50Z owner: (Side by side, or give me toggles)
- 2026-12-31T22:50Z agent, state: Adding it: three windows one under the other, icon centered, icon at the left, and icon at the left with the X at the right. The track becomes a toggle for all three
- 2026-12-31T22:54Z agent, iteration 5: Three versions, one under the other. If the preview is still open, close it and open it again.
  - A: the icon beside the name, as now, and the X at the left. The icon now goes only where the X would be on top of it. Try the short and the long name with Narrow Window on.
  - B: the icon always at the left. The X takes its place while you hover.
  - C: the icon always at the left, and it stays. The X comes at the right.
  - The letters are new: the track, which was B, is now a switch for all three.
  - The X is as a sidebar row's button in all three: 22 points, with a 14 point cross, and 3 points of space around it.
  - In B and C a tab of 80 points has about 24 points left for its name, some three or four letters. If you take one of them, I would make the narrowest tab wider, perhaps 100.
  - I have looked at all three at rest, not yet with the pointer on them.
  - Your turn: A, B or C, and with the track or without?
- 2026-12-31T23:00Z agent: I have now looked at all three with the pointer on them, in light and dark. Nothing moves, and the X touches neither the icon nor the name.
  - A correction about B and C: in a tab of 80 points only one letter and the dots are left of the name, not three or four. "Shell" becomes "S…". At 100 points "Shell" would fit whole. In A it fits at 80.
  - Narrow Window is a little wider since a few minutes ago, so that in A you see both cases: the short name keeps its icon, the long one gives it up.
- 2026-12-31T23:35Z owner: Let's try one more version:
  - Button on the right + No hover state on the tab + no hover state on the icon.
- 2026-12-31T23:36Z agent, state: Adding version D: the X at the right, and the tab and its icon do not change under the pointer; only the X comes and goes
- 2026-12-31T23:37Z agent, iteration 6: Version D is there, under the other three. If the preview is still open, close it and open it again.
  - D: the icon always at the left, the X at the right, as in C. With the pointer on a tab, the tab, its name and its icon stay as they are. Only the X fades in and out.
  - I read "icon" as the tab's icon. So the X still gets its small background when you point at it. If you meant the X, turn on Plain Close Button: then it has none, in D only.
  - As in C, a tab of 80 points has room for one letter of the name, so I would make 100 the narrowest.
  - I have looked at it at rest, in light and dark. The pictures with the pointer on it are still being made; I say so here if they show something wrong.
  - Your turn: A, B, C or D, and with the track or without?
- 2026-12-31T23:38Z owner: Oh sorry, yeah for D, no hover on the button.
- 2026-12-31T23:39Z agent: Understood: no hover on the X in D. You can see it now by turning on Plain Close Button. In a few minutes D is always so, and the switch is gone.
- 2026-12-31T23:39Z agent, state: Making it D's own look: nothing changes under the pointer but the X coming and going
- 2026-12-31T23:40Z agent, iteration 7: D is changed: the X has no hover look any more, and the switch Plain Close Button is gone. A, B and C are as before.
  - Pointing at a tab brings in the X, and nothing else changes. While you press the X it still shows a small background, as an answer to the click. Say so if that should go too.
  - I have looked at D with the pointer on the tab, wide and narrow. The picture with the pointer on the X itself is still being made.
  - Your turn: A, B, C or D, with the track or without, and is 100 points right for the narrowest tab?
- 2026-12-31T23:40Z agent, state: Waiting for you: A, B, C or D, the track, and the narrowest tab
- 2026-12-31T23:42Z owner: Let's go with D + Track behind the tabs.
  - Let's make sure as part of the standard control that apps can draw UI at the left (icon) and at the right (other icon, replaced by button on hover).
- 2026-12-31T23:42Z owner: Oh and let's try one more tweak: on hover for D, let's brighten the text.
- 2026-12-31T23:42Z owner: (And icon).
- 2026-12-31T23:52Z agent, state: D with the track it is. Doing both: the name and the icon brighten under the pointer, and an app can draw its own at the left and at the right of a tab, where the X takes its place
- 2026-12-31T23:54Z agent, iteration 8: D with the track is now the only version in the preview. If it is still open, close it and open it again.
  - Pointing at a tab brightens its name and its icon, in 0.2 seconds, together with the X.
  - I took 100 points for the narrowest tab.
  - Still coming, in this same preview: an app's own icon or picture at the left, and at the right one that gives its place to the X while you point at the tab. The preview may change while you have it open.
  - I have looked at it at rest, not yet with the pointer on it.
  - Your turn: is the brighter text right?
- 2026-12-31T23:54Z agent, state: Building the places at the left and the right of a tab for an app's own icon
- 2026-12-31T23:56Z agent, iteration 9: The places for an app's own are in the preview now. If it is still open, close it and open it again, and look at Several Tabs.
  - Left: an icon, or anything small the app draws. Build has a spinner, Radio a colored picture.
  - Right: something small too. The server's log has a bell, Radio a speaker. Point at the tab and it gives its place to the X. Leave, and it comes back.
  - Both are part of the standard control. The name keeps the same room with or without them, so nothing moves.
  - The app also says in words what they show, for a screen reader.
  - I have looked at it at rest, in light and dark. The pictures with the pointer on the tabs are being made.
  - Your turn: is the design right, with the brighter text? If so, I have it tested in full and it goes into the next desktop build.
- 2026-12-31T23:56Z agent, state: Waiting for your word: is the design right?
- 2026-12-31T23:56Z owner: Let's try the same, but with no transition on text/button. Instant.
- 2026-12-31T23:59Z owner: (Actually: make it a toggle)
- 2027-01-01T00:00Z agent, state: Adding a switch, Instant Hover: with it on, the text, the icons and the X change at once
- 2027-01-01T00:00Z agent, iteration 10: There is a switch for it now: Instant Hover, off at first. If the preview is still open, close it and open it again.
  - On: the name, the icons and the X change at once when you point at a tab, and when you leave. Off: the 0.2 second fade, as before.
  - Tabs still move as before when one opens or closes.
  - I have looked at it at rest only.
  - Your turn: instant or with the fade? And is the design right otherwise?
- 2027-01-01T00:00Z agent, state: Waiting for your word: instant or the fade, and is the rest right?
- 2027-01-01T00:08Z agent: I have now looked at the tabs with the pointer on them, in light and dark, wide and narrow. The name and the icon brighten, the bell and the speaker give their place to the X, and nothing moves.
  - Terminal takes this look by itself. Its tabs start to scroll a little sooner, since the narrowest is now 100 points and not 80.
  - Still yours to say: instant or the fade, and whether the rest is right.
- 2027-01-01T00:17Z owner: Alright. Let's go with this, with instant hover.
- 2027-01-01T00:18Z agent: Good, settled: this design, with instant hover. It gets its full tests now, and goes into tonight's desktop build if they are green in time.
- 2027-01-01T00:18Z agent, state: Design settled. Being finished and tested for the desktop build
- 2027-01-01T00:23Z agent: A correction about Terminal: its narrowest tab is 120 points today, not 80. 80 was only in our previews. So with 100 more tabs fit before the row starts to scroll, not fewer.

## Done when

- [x] Show the owner the shared control with one and several tabs. Add a tab and show the new selection, including with reduced motion.
- [x] Check the narrow toolbar, keyboard focus and screen reader selection. Give Apps the interface and adoption example for T507.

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
- 2026-12-31T22:36Z assigned: kit-coordinator
- 2026-12-31T22:37Z The owner, 2026-12-31 22:36Z: "I think the logic that hides the tab icon on hover when it's narrow is too aggressive (it hides it even when there's enough space next to the button)." And: "Also: quick check. Can you tell me the tab height, the sidebar row height, the X button height, and the height of buttons we use in sidebar rows?"
  - The heights are answered in the thread: 28, 28, 16, 22. The icon's rule is changed as round 5.
- 2026-12-31T22:41Z Round 5 pushed (77e434859f, on the preview's branch): the icon is unseen on hover only where the close button would be over it or within 2 pt, from the laid-out widths of the tab and its words; words with no icon move only then. In Narrow Window the second tab has a long name now, beside the short one. Types and unit tests pass. The tabs' part and pictures running on a hosted arm64 runner (gh-53050142831).
- 2026-12-31T22:47Z The owner, 2026-12-31 22:36Z: "Let's also introduce another option (side by side) where the tab icon is always all the way to the left." 22:46Z: "Yeah can we try the same size icon that we have in the sidebar for the X?"
  - Read as: the X becomes 22 points with a 14 point cross, as a sidebar row's button; and an option C beside A and B. Both go into round 5.
- 2026-12-31T22:49Z Round 5, pushed a0fc499035 (preview branch): the close button is as a sidebar row's (22 pt box, 14 pt cross in a 28 pt tab; 3 pt round it in every size), and option C, the icon at the tab's left, under A and B (preview only, default unchanged). Types and unit tests pass. Pictures and the tabs' part running on hosted arm64 runners; the earlier run was stopped.
- 2026-12-31T22:50Z The owner, 2026-12-31 22:49Z: "Also, let's try side by side having the icon on the left, and the close button on the right." 22:50Z: "(Side by side, or give me toggles)"
  - The preview gets three windows: A icon centered, B icon at the left, C icon at the left and the close button at the right. The track (B until now) becomes a switch.
- 2026-12-31T22:57Z Round 5 on the preview's branch (78549a1bf9): the entry shows A Icon Centered, B Icon at the Left, C Icon at the Left and Close at the Right, one under the other, the track a switch over all, off at first; the narrow window is 560 pt so that A shows both cases. Pictures made and looked at (gh-53051206988, narrow at 520 pt). In an 80 pt large tab the words have 24 pt in B and C and 42 pt in A; icon, words and X do not touch in C. The tabs' part and new narrow pictures running.
- 2026-12-31T23:03Z Round 5 checked at 78549a1bf9: the tabs' part passes on a hosted arm64 runner (gh-53051868592). Narrow Window pictures at 560 pt (gh-53051860686), looked at: in A the short name keeps its icon beside the X and the long one gives it up. Not posted: the coordinator looks first.
- 2026-12-31T23:03Z assigned: kit-coordinator
- 2026-12-31T23:03Z Round 5 is with the owner (78549a1bf9). The tabs' check is green on hosted arm64 (gh-53051868592).
  - Left for after the choice: the check seen red with the old icon rule, new tabs and right-to-left in the chosen version, the narrowest width, the preview switches removed, and the whole run on both processors.
- 2026-12-31T23:36Z Owner in the thread, 2026-12-31 23:35Z: "Let's try one more version:
  - Button on the right + No hover state on the tab + no hover state on the icon."
  - Being added as version D, under A, B and C.
- 2026-12-31T23:37Z Option D (icon left, close right, no hover on the tab; a switch Plain Close Button) is on the preview's branch. Types and component tests pass, rest still looked at. Hovered stills running on a hosted runner.
- 2026-12-31T23:39Z Owner in the thread, 2026-12-31 23:38Z: "Oh sorry, yeah for D, no hover on the button."
  - D is always so now; the switch Plain Close Button goes.
- 2026-12-31T23:41Z D checked at 45451fc452: hovered stills on a hosted runner (gh-53056765408), light and dark, wide and narrow. With the pointer on the unselected tab or on its X, only the cross's pixels differ from rest.
- 2026-12-31T23:41Z assigned: kit-coordinator
- 2026-12-31T23:41Z Version D (45451fc452) checked in pictures: with the pointer on a tab or on its X, only the cross differs from rest, wide and narrow, light and dark (gh-53056765408).
  - Still to do after the choice: the tabs' check for the chosen version, the fade in motion, x86_64.
- 2026-12-31T23:52Z Owner in the thread, 2026-12-31 23:42Z: "Let's go with D + Track behind the tabs.
  - Let's make sure as part of the standard control that apps can draw UI at the left (icon) and at the right (other icon, replaced by button on hover)."
  - "Oh and let's try one more tweak: on hover for D, let's brighten the text."
  - "(And icon)."
  - So D with the track becomes the control's look; A, B, C and the preview's switches for them go. The narrowest tab is 100 points unless they say otherwise: asked, not answered.
- 2026-12-31T23:53Z The chosen look (the owner, 23:42Z: D with the track, words and icon brighter on hover) is now Tabs itself on the preview's branch; 100 pt least width. Types and component tests pass, rest stills looked at. The places for an app's own UI come next.
- 2026-12-31T23:55Z Round 6 piece 2 pushed (ed21de717f): a tab takes the app's own UI at its start (leading, or icon) and end (trailing, which gives way to the close button), and a description of it for a screen reader. Types and 310 component tests pass. Hovered stills, the tabs' part and a run with two faults put in on purpose are running on hosted runners.
- 2027-01-01T00:00Z Owner in the thread, 2026-12-31 23:56Z: "Let's try the same, but with no transition on text/button. Instant."
  - 23:59Z: "(Actually: make it a toggle)"
  - A switch in the preview, Instant Hover, off at first.
- 2027-01-01T00:00Z The entry has a preview switch Instant Hover (the owner, 23:59Z: make it a toggle), off at first; pushed. Types and component tests pass.
- 2027-01-01T00:07Z Round 6 checked at b1f87c267f: the tabs' part passes on a hosted arm64 runner (gh-53059218771), the focus after a dialog with Reduce Motion repaired; hovered and rest stills (gh-53059210173) looked at. The two planted faults were seen red (gh-53058533295). Not posted: the coordinator looks first.
- 2027-01-01T00:08Z assigned: kit-coordinator
- 2027-01-01T00:08Z b1f87c267f checked: the tabs' part is green on hosted arm64 (gh-53059218771), the new checks were red with the faults put in (gh-53058533295), ten hovered states looked at by the coordinator in light and dark (gh-53059210173).
  - Found and repaired on the way: with Reduce Motion the focus was lost after a close that a dialog asked about.
  - Left for after the owner's word: remove the switch Instant Hover, the entry in kit/docs/changes, right-to-left, the join with the build, the whole run on both processors.
- 2027-01-01T00:18Z The design is settled. Owner in the thread, 2027-01-01 00:17Z: "Alright. Let's go with this, with instant hover."
  - Next: the fade and the switch go, the entry in kit/docs/changes, right-to-left, the join with build 88, the whole run on both processors.
- 2027-01-01T00:21Z Finished on kit/t2814-tabs-88 (48deb72122): hover lands at once, the preview switch and the fade gone, change entry written. Types, component tests, notices and stills (light, dark) pass. Right to left: nothing to mirror, the framework does not mirror a layout yet. Starting the whole kit run on both processors.
- 2027-01-01T00:23Z The finished control is read by the coordinator: 48deb72122 on kit/t2814-tabs-88, one commit on build 88. Its whole run on both processors is going (53061669439).
  - Right-to-left: nothing to do yet, the framework mirrors no layout so far (Q86); the tabs use start and end throughout.
- 2027-01-01T00:29Z At 48deb72122 the tabs' part passes on a hosted arm64 runner (gh-53061752413). With a fade put back on the title and the cross, the two new at-once checks are red and nothing else is (gh-53061744631). Whole run 53061669439 still going.
- 2027-01-01T00:34Z Joined to build 88 (204c81e541). Its own run is cancelled: two checks of the Tasks app fail in every run since January 1 in UTC, because a date of last year is written with its year. The checks are repaired in the build, whose whole run covers the tabs too.
- 2027-01-01T00:35Z assigned: kit-coordinator
- 2027-01-01T00:35Z The tabs' part passes on hosted arm64, with the two new checks that hover lands at once (gh-53061752413); with the fade put back exactly those two fail (gh-53061744631). Not seen: a real window on a Mac, a screen reader there. x86_64 is in the build's run.
- 2027-01-01T01:22Z Build 88's run on 204c81e541: the tabs' checks pass on arm64. Red: the example in the canvas never came to rest, because of the spinner added to it as a sample, so its first frame could not be judged. The control itself is not touched.
  - The sample's spinner stands still now (9e7abe5edf). The whole run is started again (53068307703), and the tabs on x86_64 are tried apart meanwhile (gh-53068560445).
- 2027-01-01T02:46Z checked: Show the owner the shared control with one and several tabs. Add a tab and show the new selection, including with reduced motion.
- 2027-01-01T02:46Z checked: Check the narrow toolbar, keyboard focus and screen reader selection. Give Apps the interface and adoption example for T507.
- 2027-01-01T02:46Z done

## Result

On main with the 88th desktop build (ab0611d25c), green on both processors. The tabs have the look that the owner chose, and an app can draw its own at both ends of a tab. Terminal has them with no change of its own. To be seen on a real computer with image 38.
