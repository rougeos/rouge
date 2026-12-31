---
id: T1543
title: Menus: one longer than its room scrolls
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-31T20:45Z
parent: T535
preview: canvas kit/t1543-arrow-blur: Menu: long
priority: high
---

## Goal

A menu that is longer than the room it has is shortened to that room, and the items past its end cannot be reached. The framework's page on overlays names it as not built yet. Read in the code and on that page on 2026-12-25, not run.

It matters more than it did. A select with many choices is short of room in any small window, and menus that may leave their window (T535) are only as good as the longest one.

The behavior follows the classic Mac's (D63): a menu that is too long shows at each end that has more that there is more, and scrolls there while the pointer rests on it. Two fingers or a wheel scroll it. The arrow keys bring each item into view.

## Choice

A menu that is longer than the room it has now scrolls. Before, the items past its end could not be reached with the pointer at all. Is this how it should look and move?

An end with more items has a small arrow in a strip as high as one item. Rest the pointer on it and the menu scrolls until you leave or it reaches the end, where the arrow goes away. This is the classic Mac's way.

Two fingers or the wheel scroll it too, without a bounce at the ends. The arrow keys, Home, End and typing bring their item into view.

A drop-down list opens with the chosen item over its button, where there is room for that.

To try it, press Open Preview. It shows a long menu with a long submenu, and a long drop-down list; a switch at the top goes between them. The menus there are ours, not the Mac's own.

What I would most like to hear: whether the arrow is visible enough (it has the size and color of a submenu's arrow), and whether the speed is right (400 points a second, about 17 items).

1. Yes, ship it
2. Not yet: I say what to change

Lean: 1

## Answer

- 2026-12-26T11:20Z option 2: Not yet: I say what to change

## Thread

- 2026-12-26T11:19Z owner: Feedback:
  - Let's make sure the arrow area takes the same space as one item. Also, the arrow should be more centered in that area.
  - Could we make it so that the scrollview always ends up exactly at an item at the start and end? Pretty much only allow the overflow dropdown to still be a multiple of item height + arrow area. We might need a new flag on the base scrollview to support that.
- 2026-12-26T11:20Z agent, state: read; looking at how to do both
- 2026-12-26T11:20Z agent: both can be done: the renderer already has scroll snapping, so no new renderer work
  - the arrow gets one item's height, centered, and the menu shows whole items only
  - one limit to show you: separators and headings are shorter than an item, so in a menu that has them the two ends cannot both be exact at every position
  - it needs a rebuild of the preview; I will post here when there is something to look at
- 2026-12-26T13:48Z agent, iteration 1: Both of your remarks are in. Close the preview if it is open, then open it again (Menu: long).
  - Rows are always whole at both ends.
  - The arrow has one row's height and sits in the middle of it.
  - While scrolling past a separator or a heading, the arrow's area is a little taller.
  - A row appears whole and does not slide in.
  - Context menus and selects with separators can still open with a taller arrow area.
- 2026-12-26T13:57Z agent: One correction to my note above. In a menu with separators or headings, the arrow area is taller not only while scrolling: it also stays taller at the top when the menu rests at its very end. Menus open with exactly one row.
- 2026-12-27T04:01Z owner: The arrow area size is better. The rest is not at all what I asked.
  - I want the list to still scroll normally, BUT:
  - We size the dropdown so that the scrolling part is a multiple of the items.
  - We cheat the deceleration curve so that the list always ends up on a full item. Apple does something similar in their apps like the app store for example.
  - The height of the arrow areas should be fixed.
- 2026-12-27T05:04Z agent, iteration 2: Scrolling is normal again. Close the preview if it is open, then open it again (Menu: long).
  - A throw glides and comes to rest on a whole row. The glide is aimed from its start, so there is no second movement. Rows are not held while your fingers are down.
  - The menu is sized so that the room between the arrows is whole rows.
  - The arrow areas have one fixed height: 28 pt where it was 24. It is one row plus the menu's own 4 pt edge; with 24, one end of the list would always cut a row by 4 pt.
  - Not in yet: menus with separators or headings, which are shorter than a row. The long menu here has none; you will get two ways to choose from next.
  - Does the glide feel right?
- 2026-12-30T03:08Z owner: Ok behavior is good. Just two more things:
  - Can we use progressing blur behind the arrows instead of opaque.
  - Can we fade the arrow (and the blur) in as the scroll progresses (over a single item height).
- 2026-12-30T03:18Z agent: Read: a progressive blur behind the arrows instead of the opaque strip, and the arrow and its blur fade in over one item's height as the list moves. Being built now; I post here when there is something to look at.
- 2026-12-30T04:36Z agent, iteration 3: The rows now go on under the arrows, blurred more toward the menu's end, and the arrow and blur come in as you scroll the first item's height. Close the preview if it is open, then press Open Preview again (Menu: long, Select: long); it may build for several minutes first.
  - your turn: is the blur strong enough, or should the arrow stand out more?
  - the canvas around it is older than main's
- 2026-12-30T06:49Z owner: Perfect, you've nailed it. Can I see a quick side by side with a scrollfade insteaed of the progressive blur to compare?
- 2026-12-30T07:01Z agent, state: Putting the two side by side; I post here when it is ready
- 2026-12-30T07:33Z agent, state: Built; being looked over before I post it
- 2026-12-30T07:34Z agent, iteration 4: Blur and scroll fade side by side.
  - Close the preview if it is open, then press Open Preview: "Menu: long, blur or fade".
  - Scroll each menu. Only the row under the arrow differs; size, arrow and movement are the same.
  - We would keep the blur: the arrow stands on a soft ground, while with the fade the row beside it can still be read, and the arrow looks like a part of it.
  - Your turn: keep the blur, or take the fade?
  - the canvas around it is older than main's
- 2026-12-30T10:52Z owner: - We need longer text so that we can see how it interacts when under the chevron.
  - We need scrollfade to be darker so that it actually hide the first element almost entirely (don't change core component for that).
- 2026-12-30T10:53Z agent, state: Longer row texts, and a darker fade that nearly hides the row under the arrow. I post here when it is ready.
- 2026-12-30T10:55Z agent, iteration 5: Both menus have long names now, so text passes under the arrow. The fade nearly hides the row under it.
  - Close the preview if it is open, then press Open Preview again: "Menu: long, blur or fade".
  - Scroll each menu a few rows and look at the arrow.
  - With long names I would now take the fade: the arrow stands alone, while with the blur it stands on smeared letters.
  - Your turn: the blur or the fade?
  - the canvas around it is older than main's
- 2026-12-30T11:29Z owner: One more try, side by side: fade in the chevron with an opaque background, no fade no blur.
  - Also there's a bug when scrolling slowly and keeping the scroll even when not moving. After a while the list scrolls by itself.
- 2026-12-30T11:30Z agent, state: On it: an opaque ground that fades in with the arrow, beside the other two. I'm also finding out why the list moves by itself when you hold still.
- 2026-12-30T11:32Z agent, iteration 6: A third menu, Opaque, stands beside the other two: no blur and no fade, and its ground comes in with the arrow over one row.
  - Close the preview if it is open, then press Open Preview: "Menu: long, three ways".
  - Scroll each menu a few rows and look at the arrow.
  - Opaque is the cleanest here. Its one weakness: menus are slightly see-through, so in dark a faint edge shows above and below, and over a colorful wallpaper it would show more. The fade has no edge.
  - The list that scrolls by itself while you hold still is being fixed separately; it can still happen in this preview.
  - Your turn: Opaque, Scroll fade or Progressive blur?
  - the canvas around it is older than main's
- 2026-12-30T11:43Z owner: The opaque option should be more like a mask, because we need to retain the transparency of the background material. Also, it could just fade, without blur.
- 2026-12-30T11:44Z agent, state: Yes: a mask, so the menu's own material stays, and it only fades in. Building it now, about 15 minutes.
- 2026-12-30T11:51Z agent, iteration 7: It is a mask now: the rows go away under the arrow and the menu's own see-through background stays. The arrow and the mask fade in together over one row of scrolling. No blur anywhere.
  - Press Open Preview. Two menus: "Mask" cuts the rows cleanly. "Mask with a soft edge" lets the nearest row fade out.
  - I would take Mask: with the soft edge, cut-off bits of letters stay visible beside the arrow.
  - The list that scrolls by itself while you hold still is being fixed separately and can still happen here.
  - Your turn: Mask or soft edge? If it is Mask, I finish it and it ships.
  - the canvas around it is older than main's
- 2026-12-30T22:15Z owner: Yes, mask without soft edge is better. But the version here is buggy, it starts by displaying a larger mask (2x item size) before taking the right size.
- 2026-12-30T22:16Z agent, state: Mask it is, without the soft edge. Finding out why it starts at twice an item's height
- 2026-12-31T01:11Z agent: The mask is one row high from the first frame now, and only its strength follows the scrolling. You were right: it hid about 42 points at any strength before, where one arrow's row is 28.
  - Measured in every frame while a menu opens and scrolls, in a window and on the desktop, on both processors.
  - It goes into the 83rd build, together with the repair for the list that scrolled by itself while you held still.
  - If you want to look first: Open Preview, "Menu: long". It has to build on your Mac first, some minutes. No answer is needed.
- 2026-12-31T03:59Z agent: It comes with the 84th build, not the 83rd as I told you.
  - Its new checks found two more faults, both repaired: an arrow key at the end of a very long menu could jump a whole page, and a long list of choices did not open with the chosen one over its button.
  - The mask is as you chose it, one row high from the first frame.
  - No answer is needed.

## Done when

- [x] A menu, a submenu, a context menu, a menu bar's menu and a select's list that are longer than their room can be scrolled to every item: with two fingers or a wheel, with the arrow keys, and by resting the pointer at an end that has more
- [x] A select's list opens with its chosen row in view, and nothing changes for a menu that fits
- [x] It is the same for a menu inside its window and one in a surface of its own (T535), and a screen reader hears every item
- [x] Each new check was seen to fail with its fault put back, and the whole kit run is read
- [ ] The owner has seen how an end with more items looks

## Log

- 2026-12-25T09:54Z assigned: t1543-long-menus
- 2026-12-25T09:55Z started
- 2026-12-25T09:56Z Read the code. A trial (kit/t1543-trial, from joint-r; never lands) with a 60-row menu and select in a 400x300 window is set to run on a hosted runner once joint-r's module is built.
- 2026-12-25T10:03Z Today's behavior was run (hosted gh-51767076347): past the room, rows cannot be reached by pointer or wheel; the arrows and End highlight them unseen. A select, submenu and context menu get no height limit at all. Plan sent to kit-coordinator; waiting for the answer.
- 2026-12-25T10:04Z The agent showed what happens today (hosted job gh-51767076347, a trial branch that never lands), with 60 rows in a window of 400 by 300, and the coordinator looked at the pictures.
  - The pointer reaches rows 1 to 5 of a menu in the window, 1 to 15 in a surface of its own, 1 to 12 of a select's list in the window and 1 to 33 in a surface of its own.
  - The wheel moves nothing. The arrow keys highlight rows that cannot be seen, and Return picks them blind.
  - Only a menu below or above its trigger is held to its room. A select's list, a submenu and a context menu are not.
  - The plan is accepted: the rows become the scroll area, every menu is held to its room, an end with more has a strip of its own that scrolls while the pointer rests on it, and the keys keep the highlighted row in view.
- 2026-12-25T10:06Z Coordinator accepted the plan with nine points (no bounce, constant speed per frame, 8 points from the edges, popup places before first frame). Running the three unknowns on the trial branch (gh-51767725020).
- 2026-12-25T10:15Z Three unknowns run (gh-51767725020): width unchanged and no patch; strips can be right in the window's first frame; a popup's first frame is drawn before the kit hears the held height, so that needs holding in its layout. Waiting for the next build on main.
- 2026-12-25T10:51Z Implemented (991e34eee): rows scroll, end strips, resting scroll, keys reveal, select start position, popup scroll requests; no renderer patch. First hosted compile and check run gh-51773393790.
- 2026-12-25T11:09Z Run gh-51774171303: builds; window path scrolls by keys and shows strips. Popup path did not scroll on keys, and strips faded rows instead of cutting them; fixed, rerun gh-51775616808.
- 2026-12-25T11:31Z The coordinator read the branch while its fifth trial runs. The way is right; seven points went to the agent.
  - The older check that failed once (a press outside closes a menu and presses nothing) never failed in 446 earlier logs, so it is this change and not chance.
  - A screen reader's press must choose a row also while the pointer rests at an end of the menu.
  - What an ordinary, short menu now costs from the press to its first frame is to be measured.
- 2026-12-25T11:42Z Held press in a surface of its own is T1550 (coordinator); checked in the window only. Next job runs overlay_surfaces ten times for os.surface.outside.
- 2026-12-25T11:52Z Found by the check: keys scrolling rows under a resting pointer let hover take the highlight back; fixed. Waiting for gh-51779563282 (overlay ten times).
- 2026-12-25T11:58Z os.surface.outside: 10 of 10 overlay_surfaces runs passed on the branch (gh-51779563282, 65/0 each), so the one failure did not come back; T1550 reports the likely cause on main.
- 2026-12-25T12:33Z The coordinator read hosted job gh-51781432334 (head 117c82e50), which had ended with nobody waiting for it.
  - Green: the wheel, resting at an end, the submenu, the select and a menu that fits, in the window and in a surface of its own.
  - Red: 9 lines, all of the highlighted row after keys. The right row is chosen each time; whether the picture was taken too early or the highlight is really missing is not known yet.
  - The time from the press to a short menu's first frame was not measured: the script printed nothing.
- 2026-12-25T12:46Z The coordinator's decision on the highlight after keys (hosted job gh-51785825731).
  - In a window every one of 118 keys shows its row at once, on both painters; the earlier red was a picture taken too soon.
  - In a menu's own surface it is a real fault: frames without a highlighted row, and once a key that showed none for 2 s.
  - Cause, as the agent reads it: a popup hears a scroll only from inside it, a frame late. So the renderer gets one small method that runs a request in a popup directly, and the way round it in popups.rs goes.
- 2026-12-25T12:47Z Coordinator: patch the renderer for popup scrolls. Proposed patch popup-tx.patch and popups.rs without the mark pushed; proving it in a hosted job with the patched clone.
- 2026-12-25T12:48Z Coordinator found by reading: asks replayed on the open menu while another popup was still to open. Split into what open popups run once and what waits for a popup still to open; a refused popup cannot be forced from a check, so left to the code. To compile in the next run.
- 2026-12-25T12:50Z Fault put back (reveal does nothing, gh-51785855556): long.window.arrows/end/typed and long.surface.arrows/typed red, also submenu and select-keys; surface end stayed green on a picture from before the key, so the check now asks the row's place too.
- 2026-12-25T12:57Z 8-row menu, press to first frame, median of 40, branch / main / main again, ms (gh-51787170729):
  - window cpu 32.64 / 32.61 / 32.55; window gpu 28.01 / 28.24 / 28.13
  - surface cpu 23.61 / 23.89 / 23.70; surface gpu 29.16 / 28.93 / 26.70
  - No cost past the run-to-run noise, so the strips stay drawn and hidden.
- 2026-12-25T13:04Z With popup-tx.patch (gh-51787449945): long_menus 40/40 on both painters, surface arrows ten times on gpu 6/6 each with 1 picture without highlight a run (was 18 to 101). overlay_surfaces 64/1: os.surface.outside failed once again (presses 0 to 1), trace not kept by that job; next job keeps it.
- 2026-12-25T13:06Z The renderer patch is proven (hosted job gh-51787449945): 40 of 40 menu checks on each painter, and pictures without a highlighted row fell from 18 to 101 a run to 1. A short menu opens as fast as on main (gh-51787170729).
  - It is in the next renderer version (d851b8a4a), on kit/joint-s with main and T1535.
  - Open: the older check of a press outside a menu failed a second time on this branch. Nothing lands before that is understood.
- 2026-12-25T13:26Z Two sets of ten repeats read (hosted jobs gh-51789470034 and gh-51789719882). The older check os.surface.outside, a press outside a menu that must not reach the button behind it, fails 1 time in 10 without T1550's line and 5 in 10 with it.
  - So the click that was canceled (T1550) does not explain it. Traces of the failures are kept and being read.
  - A control runs: the same check twenty times on kit/joint-s, without the long menus (gh-51792178073).
  - Also open: the stricter check of the Home key is red every time, and once a resting pointer did not bring the menu to its end.
- 2026-12-25T13:28Z Merged tree (gh-51789719882): os.surface.outside red 5 of 10 runs (1 of 10 without T1550's line), so T1550 is not the cause; long.*.home red every time was the check's own error (it left out the menu's 1 pt border; fixed, 04ac9c99a); long.surface.rest-bottom red once on cpu. Traced job gh-51792390746 running for the last two.
- 2026-12-25T13:28Z Merged tree (gh-51789719882): os.surface.outside red 5 of 10 runs (1 of 10 without T1550's line, gh-51789470034). long.*.home red every time was the check's own error (it left out the menu's 1 pt border; fixed, 04ac9c99a). long.surface.rest-bottom red once on cpu. Traced job gh-51792390746 running for the last two.
- 2026-12-25T13:51Z The control has ended (hosted job gh-51792178073): on kit/joint-s, with the new renderer version and T1550's line but without the long menus, a press outside a menu passed 20 of 20. So the fault is in this branch. (Another line was red in each of the twenty, os.surface.slide: the coordinator's script had not built that check's app.)
  - The Home key's check was wrong and is corrected (04ac9c99a): it had left out the menu's border.
  - A run with traces of every press the app gets is on its way (gh-51792390746).
- 2026-12-25T13:54Z os.surface.outside cause (gh-51792390746): the menu's rows listen to onScroll, so opening sent Scroll events to the app; a press is held while events are unanswered, and reached the button after the menu and its catcher were gone. Fixed in 5aceafaee (a menu's list tells onScroll only once it has moved). long-cpu 40/40 with the border fix, strips 10/10. Checking with gh-51795489348.
- 2026-12-25T13:55Z The cause of the press that reached the button behind a menu is found by a trace (hosted job gh-51792390746), and the coordinator read the repair (5aceafaee).
  - The rows of a long menu can scroll, so each menu told the app of a scroll as it opened. The framework keeps a press back while the app has an event to answer, and the menu had closed by the time the press went on.
  - A menu's list now says nothing before it moves. Thirty repeats are running (gh-51795489348).
  - The general case, any unanswered event at that moment, is older and is T1553.
  - The next desktop build goes on without the long menus; they follow when these repeats and their own whole run are green.
- 2026-12-25T14:35Z Thirty repeats with the scroll repair read (hosted job gh-51795489348): 40 of 40 menu checks on both painters, and a press outside a menu right 29 times of 30. The shared base without the long menus had 20 of 20.
  - One cause is gone, the general fault is the rest of it. T1553 is repaired first, on the same branch, and T1543 lands with it.
- 2026-12-25T16:02Z Open before the whole run: a menu that scrolls under a resting pointer can stop short of the end (long.surface.rest-bottom).
  - Red in two hosted jobs (gh-51789719882, gh-51805275311), in the second on both painters. Green in 22 repeats made to catch it, with traces on (gh-51807209074, gh-51808795318).
  - It was red only where other checks had run before it. That order is repeated now, with traces (gh-51811271951).
  - The press that closes a menu (T1553) is proven: main lets it through in 10 of 10 tries with a slow app, this branch in none (gh-51808805872).
- 2026-12-25T16:31Z Found why a menu that scrolls under a resting pointer sometimes keeps its arrow at the end (long.surface.rest-bottom).
  - It did reach the end, but for 0.1 to 0.3 pt: in the pictures of the three red runs the arrow is drawn at 28, 39 and 65 % of its strength, and the last row is hidden under it.
  - The menu stops the scroll once half a point or less is left, and the arrow goes only when nothing is left. A frame that lands in between, with a quick answer, rests there for good.
  - The repair: an arrow that is drawn at all works, and the end itself ends the scroll. A check that puts the list in that half point comes first, red without the repair.
- 2026-12-25T16:32Z rest-bottom cause (kit-coordinator, from the red runs' pictures): the list rested a fraction of a point short of its end, where stripAt read 'nothing more' (> 0.5) while the strip was still drawn, and stopped the fling. Repair 5117b17f7; check gh-51815056572.
- 2026-12-25T16:54Z The repair of the arrow that stayed at an end is proven (gh-51816306420): with the pointer resting on it, a list a fraction of a point short of an end stayed there in 24 of 24 cases before, and reached the end in 24 of 24 after, in the window and in a surface of its own, at three display scales, on both painters. The check's last bound was too strict for a ground that is not one flat color and is corrected; the whole run is next.
- 2026-12-25T17:13Z The two canvas entries (Menu: long, Select: long) looked at in light and dark, at 1x and 2x: the arrows at an end and the chosen row are right. The whole run is on, 51819934759, on the branch's head; the first one stopped at a unit test that lacked a new argument. The module for a preview on the Mac is made meanwhile.
- 2026-12-25T17:14Z kit-coordinator allowed one native module build on the Mac, so the owner's preview opens at once; build-mac runs in the worktree, then both long entries are drawn off-screen (no window). Whole kit run 51819934759 on 0702806fe is under way.
- 2026-12-25T17:17Z Mac module of the branch built (0702806fe) and both long entries drawn off-screen at 2x (build/t1543/mac-pictures in the agent's worktree): notes fit, marks right. No window opened.
- 2026-12-25T17:17Z preview: canvas kit/t1543-long-menus: Menu: long; Select: long
- 2026-12-25T17:17Z asked: - (1: Yes, ship it; 2: Not yet: I say what to change)
- 2026-12-25T17:18Z reworded: A menu that is longer than the room it has now scrolls. Before, the items past its end could not be reached with the pointer at all. Is this how it should look and move? An end with more items has a small arrow in a strip as high as one item. Rest the pointer on it and the menu scrolls until you leave or it reaches the end, where the arrow goes away. This is the classic Mac's way. Two fingers or the wheel scroll it too, without a bounce at the ends. The arrow keys, Home, End and typing bring their item into view. A drop-down list opens with the chosen item over its button, where there is room for that. To try it, press Open Preview. It shows a long menu with a long submenu, and a long drop-down list; a switch at the top goes between them. The menus there are ours, not the Mac's own. What I would most like to hear: whether the arrow is visible enough (it has the size and color of a submenu's arrow), and whether the speed is right (400 points a second, about 17 items). (1: Yes, ship it; 2: Not yet: I say what to change)
- 2026-12-25T17:35Z The whole run on the branch's head (51819934759) has two red jobs on arm64; the x86_64 half does not start after that.
  - The two new canvas entries: a layout check wants the note on the menu's center line. The entry changes, not the check.
  - A menu that fades out at twice the scale shows no blur behind it (popup-blur, 2 lines). It was green in eight earlier runs, so it is this branch or a race that the branch makes visible.
  - The likely cause is the check: it turns the blur on and opens the next menu while the last one is still fading. A guess until twenty rounds of the old and the new step, on this branch and on main, have shown it.
- 2026-12-25T17:35Z A third red job in 51819934759 (behaviour-1): the new check of a list a hair short of its end, at the top, in the window, at three scales. The repair works there: the arrow goes from 201 to 255 down to 0 to 3. The check compares with a picture taken as the wheel's scroll ends, which still reads 9 to 12. That picture is to be taken once the list rests.
- 2026-12-25T17:37Z Not judged in 51819934759: 752 picture checks. The pictures job stops at its first stage when an entry's layout check fails, so the comparisons after it did not run. They are to be seen green before the next whole run is read as one.
- 2026-12-25T17:46Z The missing blur is the check's fault, not a menu's: main shows it too, once in 40 (gh-51823002951).
  - The check holds fading menus at their start to look at one. The menu closed just before, nearly gone by then, is held as well and comes back whole, under the new one, which then blurs a plain panel.
  - The step takes about 268 ms and a fade 250, so a few milliseconds decide it. The coordinator's first guess, the wrong menu read, was wrong.
  - The check is to wait until the compositor says that nothing is fading. Read in the code; to be shown by a trial that makes the fault happen every time.
- 2026-12-25T17:48Z Trial gh-51822978351 read: the examples' note passes the layout check in its new place.
  - The blur check's old step fails in 35 of 40 rounds on this branch and in none of 40 on main; the repaired step is still to be proven.
  - At the top of a long menu in the window, a wheel seems to leave the list one or two hundredths of a point short, every time. Nobody sees that, but the first item may then lie under an arrow that is not drawn. Whether one click still chooses it is checked next.
- 2026-12-25T17:48Z The 12 at the top end is no scroll that stops short, as the agent sees in the picture: a submenu is open beside the menu there, and its shadow lies on the pixel that the check takes for the ground. The check now reads clear of it. If it still reads more than 2 %, the scroll is looked at. One job now proves the three repairs together, with all the pictures.
- 2026-12-25T18:09Z Proof job gh-51824430307 read.
  - Good: the pictures part runs through, with the examples' notes in their new place. The held older menu makes the blur check red in 20 of 20, so that cause is proven.
  - Not good: with that repaired, a menu closed right after it opened still leaves without its blur in 14 of 40 tries, the stripes behind it sharp. One menu is leaving then, so this is no fault of the check. It is taken for a real one until shown otherwise.
  - Open: which of the compositor's three reasons it is, and whether main has it too. The whole run waits for that.
  - At the bottom end of a list the check's pointer lay on the mark; moved.
- 2026-12-25T18:16Z Trial gh-51826878198 read: the check of a list a hair short of its end is green in 36 of 36, in the window and in a surface, at three scales, on both painters. The missing blur is seen pixel by pixel: every stripe behind the closing menu is sharp, in 11 of 20 tries. The cause is what the two running trials print.
- 2026-12-25T18:18Z The missing blur is not this branch's: main loses it as often (gh-51826979177: 20 of 40 when a menu is closed at once, 0 of 40 after 0.3 s). It has its own task, T1560.
  - Here the check lets the menu rest before it closes it, and says why. Then the whole run starts.
- 2026-12-25T18:42Z The whole run on the branch's head (51828046857, 30b150b4f) is green on arm64, no line failed.
  - All checks of main's last run are in it but the two of the macOS 27 job, which is still running; the 752 picture comparisons that were not judged before are there. 76 checks are new.
  - The x86_64 half has started.
- 2026-12-25T19:04Z The whole kit run is read, job by job (51828046857 on 30b150b4f): green on arm64, x86_64, macOS and macOS 27. 5,915 checks by name, 76 of them new, and none of main's list missing.
  - Not shown yet, though this task asks for it: a long context menu, a long menu of a menu bar, and that a screen reader hears every item. These get their checks next.
- 2026-12-25T19:04Z Whole run 51828046857 on 30b150b4f: green on both processors and both macOS jobs; read by kit-coordinator (5,915 check names, none of main's missing). Still to show (tests only): a long context menu near the window's bottom, a long menu-bar menu (MenuBar and the desktop's bar), and what a screen reader has of a long menu, window and surface.
- 2026-12-25T19:13Z Tests written for the three proofs (long context menu near the bottom, long menu-bar menu in the window and in the desktop's bar, what an assistive client has), with faults put back, the old menu among them: gh-51834689032.
- 2026-12-25T19:51Z gh-51836098812: long_menus 76 of 76 and shell_menus 30 of 30 with the new proofs (context and menu-bar menus reached by wheel, resting and End in window and surface; the desktop's bar too; an assistive client gets all 60 items in order and its focus follows the arrows and End; no menu, short or long, gives it a position or count). With main's menu back every reach check is red (56 in long_menus, 3 in shell_menus). Room, reader and fits-wheel faults: gh-51839228685.
- 2026-12-25T19:51Z Three of the kinds this task names are now shown: a long context menu, a long menu of a menu bar and one of the desktop's own bar (hosted job gh-51836098812).
  - Each is scrolled to its last item by the wheel, by resting the pointer at its end and by the End key, in the window and in a surface of its own. With the old menu put back the same checks fail.
  - An assistive client has all 60 items, in order and by name, and its focus follows to items out of sight. This passed, but the two faults meant to turn it red did not build, so it is not proven yet.
  - Left: those two faults, and a submenu and a select's list by the wheel and by resting, which so far are shown with the keys only.
- 2026-12-25T20:18Z A submenu and a select's list are scrolled to their last item by the wheel, by resting the pointer at the end and by the End key too, in the window and in a surface of their own; with the old menu put back all of it fails (hosted jobs gh-51839312307, gh-51841422843).
  - An assistive client's checks were seen to fail: with the rows' names or the focus taken away.
  - A select's list seemed to open without its lower arrow in a surface of its own. The coordinator looked at the picture: it opens scrolled to its end, so there is nothing below. The check expected the wrong thing.
  - Left for the agent: that line, and one that could not fail (a short menu turned by the wheel both ways).
- 2026-12-25T20:19Z Rows seen red with their fault, by hosted job:
  - Keys (arrows, End, typed), submenu and select keys: reveal doing nothing (gh-51785855556).
  - List a fraction of a point short of its end (rest-short): gh-51816306420.
  - Old menu put back (gh-51836098812, gh-51841422843): marks, wheel, resting, held press, submenu leaving, select opening; context, menu bar, desktop bar, submenu and select list by wheel, rest and End, window and surface.
  - strip-press and reader-press (gh-51836098812); home (same job).
  - reader.items and reader.focus (gh-51839228685; focus in the window, its surface half cut off).
  - fits (same jobs, with a menu padded or cut short).
  - select.room and context.room: main's whole kit, 1450 points tall (gh-51839228685).
  - Green on main too, a menu from a trigger being limited there already: menu.room. Never run against a fault: menubar.room.
- 2026-12-25T20:30Z gh-51842477612: long_menus 94 pass, 2 fail (surface only: a resting pointer did not scroll the menu at all, once; passed in two earlier runs), shell_menus 30 of 30. Repeating with a trace: gh-51843766093.
- 2026-12-25T20:30Z Read by the coordinator, hosted job gh-51842477612: not clean, and not put down to the check. Once, in a menu in a surface of its own, a pointer resting on the lower arrow for 12 s scrolled nothing; the saved picture shows the pointer on the arrow and the list at its top. The same step passed in the earlier clean runs, and the other menus' in this one.
  - To be told apart by the trace of 30 repeats (gh-51843766093): the menu never judged the pointer to be on the arrow; or it asked for the scroll and the request was lost; or the scroll was stopped at once.
  - If the request was lost, moving the pointer within the arrow does not ask again (menuList.tsx, scrollOn returns when the direction is unchanged), so a person would meet it too.
- 2026-12-25T20:51Z The resting red in a surface, traced (gh-51845060954, 1 of 30): the menu asks to scroll on and the list never moves; nothing stops it afterwards. So the ask is lost between the menu and the popup, and the menu does not ask again. Tracing where: gh-51846304381. No component change yet.
- 2026-12-25T20:51Z Shown, by 30 traced rounds (hosted job gh-51845060954, 29 pass, 1 red): in a menu in a surface of its own the scroll that a resting pointer asks for is now and then lost after the menu has asked for it. The menu's own trace is the same as in the good rounds, and nothing scrolls. Moving on the arrow does not ask again; leaving it and coming back does.
  - So it is a fault a person can meet, not the check's. Menus drawn in their window are not concerned as far as seen.
  - Next: where the request is lost, traced in 60 rounds. No repair before that is shown.
- 2026-12-25T21:11Z Cause of the resting red, shown (gh-51846423229): the scroll asked of a menu in a surface is handed to the popup after it was stepped, and nothing wakes the window, so it waits for the next event (12 s in the traced round, 3 ms in good ones). Repair proposed to kit-coordinator: wake the window there. Not written.
- 2026-12-25T21:12Z Cause shown (hosted job gh-51846423229, 60 traced rounds) and the repair accepted: the scroll request reaches the menu's surface right after that surface was stepped, and nothing wakes the app to step it again. A resting pointer makes no event, so the request waits; in the red round 12 s, until the pointer moved, in good rounds 3 ms.
  - The repair is one line in popups.rs: the app is woken once more after such a request.
  - To come with it: a check that makes the case on purpose, in a window's list and in the bar's menu, red before the repair; the resting step 100 and 50 times; a count that shows nothing runs at rest.
- 2026-12-25T21:15Z Repair written as agreed: popups.wake() after the asks in poll() (f040ccc33, pushed from a second worktree). Checks made on purpose (83a6ecede): an app timer scrolls a list in a window's popup (long.surface.late) and in the bar's (shell-menus.late). Jobs gh-51849022690 (red before, green after, poll counts) and gh-51849034592 (two files whole, types, resting 100 rounds in the window and 50 in the bar) running.
- 2026-12-25T21:16Z The repair of the lost scroll is written (f040ccc33, one line) with its checks before it (83a6ecede): a list in a surface of its own that the app scrolls from a timer, no pointer moving, in a window and in the bar. Two hosted jobs run: red before and green after, a count of what runs at rest, the two files whole, the resting step 100 times in the window and 50 in the bar.
- 2026-12-25T21:30Z The two checks made to show the lost scroll on purpose are green without the repair too, 20 of 20 (hosted job gh-51849022690): they do not make the case, so they prove nothing of it. What the job does show: one extra step for each request, none while a menu is closed or lies still.
  - Asked: what wakes the menu in the checks' case and not in the lost one. If no check can make the case, the proof is the resting step 100 times without the line and 100 with it on one runner.
- 2026-12-25T21:32Z With the repair the resting step passes 100 of 100 in a window's own surface and 50 of 50 in the bar (hosted job gh-51849034592); without it the window's failed in 8 of 160 rounds of three earlier jobs. The two files are whole: long menus 97 of 97, the bar's menus 31 of 31, types clean.
  - Still open: what makes the case each time. A traced job runs (gh-51851038927).
- 2026-12-25T22:06Z Why one wake more is needed (trace gh-51853424572, without the line): in a lost round the poll that takes the ask is the one the ask's own wake brought, so no wake is left; in the other rounds and the timer's case the ask is taken by a poll already due, and its own wake then steps the popup. No suite check can choose where the ask lands, so none is made; the timer checks, green without the repair too, are taken out (283e3a007, 726a7af54). Control running: gh-51855020324.
- 2026-12-25T22:33Z Control on one runner (gh-51855020324), resting at a long list's end in a popup, 100 rounds each: without the wake 17 red (the list never moved in 12 s), with it 0. The two files whole at 726a7af54: long menus 96/0, bar 30/0.
- 2026-12-25T22:35Z checked: A menu, a submenu, a context menu, a menu bar's menu and a select's list that are longer than their room can be scrolled to every item: with two fingers or a wheel, with the arrow keys, and by resting the pointer at an end that has more
- 2026-12-25T22:35Z checked: A select's list opens with its chosen row in view, and nothing changes for a menu that fits
- 2026-12-25T22:35Z checked: It is the same for a menu inside its window and one in a surface of its own (T535), and a screen reader hears every item
- 2026-12-25T22:35Z The lost scroll is settled and accepted, read by the coordinator (726a7af54, hosted job gh-51855020324, one runner): a pointer resting at the end of a long list in a surface of its own scrolled nothing in 17 of 100 rounds without the added wake, in none of 100 with it. No check in the suite makes that case, and the code says so.
  - Items 1 to 3 ticked: shown by the whole run 51828046857 and the later jobs, each reach check seen red with the old menu back.
  - Item 4 stays open: menubar.room was never run against a fault, and the whole run on the branch joined with main's newest build is to come.
  - The look is with the owner.
- 2026-12-25T22:36Z Main (b7b9d52fb, with T1560) merged into the branch: 73e666336. Running: faults for menubar.room and menu.room, the reader's focus fault in a surface and clippy (gh-51858434147), and the whole kit run on the merged head.
- 2026-12-25T23:26Z Whole kit run on the merged head 73e666336 (51858445194, arm64, x86_64, macOS 14 and 27): every job passed, every stage passed, no FAIL; none of main's 5,851 names lost (8 are UNJUDGED or KNOWN lines here), 123 new. menubar.room is red with fit taken off its menu, green under main's rule; said in the file (2c0dfbd22, a comment only). reader.focus red in a surface with its fault. Clippy passes.
- 2026-12-25T23:26Z checked: Each new check was seen to fail with its fault put back, and the whole kit run is read
- 2026-12-25T23:26Z Accepted at 2c0dfbd22 (73e666336 and one comment). The whole kit run 51858445194 read by me too: 0 FAIL on both processor types and on both macOS versions, none of main's 5,851 checks missing, 123 new. Every new check was seen red with its fault put back. What is left is the owner's look; T1553 and T1550 land with it.
- 2026-12-25T23:26Z assigned: kit-coordinator
- 2026-12-26T11:20Z answered: option 2 (Not yet: I say what to change)
- 2026-12-26T11:20Z Owner in the thread, 2026-12-26T11:19Z, on the look (their words):
  - "Let's make sure the arrow area takes the same space as one item. Also, the arrow should be more centered in that area."
  - "Could we make it so that the scrollview always ends up exactly at an item at the start and end? Pretty much only allow the overflow dropdown to still be a multiple of item height + arrow area. We might need a new flag on the base scrollview to support that."
- 2026-12-26T11:20Z Plan for the owner's two remarks, sent to kit-coordinator, nothing changed yet: the renderer's own scroll snapping (no fork commit), menu height rounded to whole rows plus arrow areas, the arrow area one row high with its mark centered. Open: separators and group labels are not a row high. Waiting for the coordinator: the preview's worktree has to be moved and rebuilt.
- 2026-12-26T12:18Z Iteration 2 built on the Mac with the proposed renderer patch; pictures taken, pushed kit/t1543-long-menus eb7c6735b.
  - Submenu and select end on whole rows; a menu with a separator still cuts the row by its bottom arrow at rest.
  - Scrolling behaviour not checked yet. Waiting for kit-coordinator on how to handle the separator case.
- 2026-12-26T12:38Z Coordinator chose B (#11069): the renderer's end clip stops at the last whole row. Written as ScrollFade::whole and ScrollPos::past, a second patch against the same pin; arrow moved to the middle of what is clear. Building on the Mac now.
- 2026-12-26T12:55Z Built and pictured: Arrange shows only whole rows as it opens, the arrow in the middle of what is clear.
  - Pushed kit/t1543-long-menus befb1aa8f (both renderer patches in kit/patches/rune/proposed).
  - Live checks (wheel, fling, keys, resting, headings, scale 1.5) running as hosted job gh-51950692690.
- 2026-12-26T13:03Z Hosted job gh-51950692690: rows stay whole after wheel, fling, End, Home, arrows and typing.
  - Found: after a resting pointer scrolled the menu, leaving it jumped back to the top (window, scales 1 and 1.5). Repaired in ca55fa8ea; job gh-51951580219 checks it and shows group headings.
- 2026-12-26T13:26Z Both of the owner's remarks are built on kit/t1543-long-menus 259223c60 and pictured; sent to kit-coordinator before iteration 2.
  - Rows stay whole after wheel, fling, keys, type-ahead and resting (hosted job gh-51952861592 and gh-51950692690).
  - Repaired: leaving after a resting scroll jumped back to the top.
  - Open: a menu with a separator opens with a taller bottom area; resting scroll speed not measured; checks not yet updated.
- 2026-12-26T13:48Z Iteration posted in the thread: kit/t1543-long-menus 36f6cfbf4, Arrange and Font open with an arrow area one row high. Waiting for the owner's look; checks not yet updated to the new geometry.
- 2026-12-26T13:57Z Job gh-51956641096 passed. Menus with separators open at one row, but rest with a taller top area at the very end; said in the thread and to kit-coordinator.
- 2026-12-27T04:01Z The owner answered in the thread, in their words:
  - The arrow area size is better. The rest is not at all what I asked.
  - I want the list to still scroll normally, BUT:
  - We size the dropdown so that the scrolling part is a multiple of the items.
  - We cheat the deceleration curve so that the list always ends up on a full item. Apple does something similar in their apps like the app store for example.
  - The height of the arrow areas should be fixed.
  - Reading how the renderer handles momentum before changing anything.
- 2026-12-27T04:04Z Building the owner's answer at 9cf85e0b8: the whole-row clip and its renderer patch are gone, the menu keeps the step to whole rows, and a new proposed renderer patch (snap-on-glide) lets a flick land on a row on the physics' own curve. A Mac module build and hosted job gh-52054362152 are running.
  - Known limit, to be put to the owner: a separator is 8.5 pt, so once it has scrolled out of view the far end cuts a row by that much.
- 2026-12-27T04:26Z Read gh-52054362152: all 34 pictures passed and the run was red only for a missing tool in my own job script. Its pictures showed rows still cut at rest, and a resting pointer's scroll stopping between two rows.
  - Fixed at 9fce1d102: the strip inside the list is a whole row (the arrow area is that row plus the menu's own 4 pt), and a resting pointer's scroll keeps its speed onto the next row.
  - Checking in hosted job gh-52056576505, with a trace of every glide.
- 2026-12-27T04:51Z Hosted job gh-52058487770 read (at ffd8f59a4): 40 passes, 0 failures, in the window and in a popup surface.
  - Every throw is one glide from its first frame onto a row (or the list's end). A lift without a throw makes a short move to the nearest row.
  - A resting pointer's scroll stops on the next row. In a popup surface it had gone straight to the far end; fixed.
  - Not checked: a real trackpad, the Mac, menus with separators (next iteration). The behavior checks are not updated yet.
- 2026-12-27T05:04Z Iteration 2 posted in the thread, on 9a976d7dd (the canvas's task pages taken from main, which the post asked for). The Mac module was built from 4a6318fd4, and Menu: long and Select: long were drawn off-screen and looked at: whole rows, arrow areas 28 pt. The scrolling itself was not tried on the Mac. Waiting for the owner.
- 2026-12-30T00:54Z priority: high
- 2026-12-30T03:18Z The owner in the thread, 2026-12-30: "Ok behavior is good. Just two more things: Can we use progressing blur behind the arrows instead of opaque. Can we fade the arrow (and the blur) in as the scroll progresses (over a single item height)."
  - Settled by it: the way the list scrolls and rests on whole rows.
- 2026-12-30T03:20Z Iteration 3 started on branch kit/t1543-arrow-blur: progressive blur behind the arrows from the renderer's own scroll-fade blur (no change to the renderer), fading in over one row of scroll.
- 2026-12-30T04:25Z Iteration 3 built: kit/t1543-arrow-blur bd9e3cc8c. The renderer's scroll-fade blur, sigma 8 at the menu's end, over one row of scroll; reduced transparency, increased contrast or no blur: the hard cut as before, faded the same way. No renderer change. A row's press goes to the row until its arrow is half there. Seen off-screen at scales 1, 1.5 and 2 in light and dark.
- 2026-12-30T04:25Z preview: canvas kit/t1543-arrow-blur: Menu: long; Select: long
- 2026-12-30T04:37Z Iteration 3 posted on kit/t1543-arrow-blur d459eedca; the merge onto kit/joint-79 is not made. Handoff note in build/handoff-kit/T1543.md.
- 2026-12-30T07:01Z started
- 2026-12-30T07:01Z The owner, 2026-12-30T06:49Z, settles the progressive blur, and the arrow and blur coming in over a row of scroll:
  - "Perfect, you've nailed it. Can I see a quick side by side with a scrollfade insteaed of the progressive blur to compare?"
  - Now: a throwaway comparison entry on the branch.
- 2026-12-30T07:14Z preview: canvas kit/t1543-arrow-blur: Menu: long, blur or fade
- 2026-12-30T07:33Z Comparison built: canvas entry "Menu: long, blur or fade" (41da63c607, pushed to kit/t1543-arrow-blur; no workflow run, no checks).
  - The fade is the library's scroll fade, over the arrow's row, coming in over a row of scroll. The blur side is unchanged.
  - Looked at off-screen in light and dark: at rest, half a row, the middle and the end. The preview is set to the entry and its native module is current.
  - Not posted to the owner yet.
- 2026-12-30T10:55Z The owner, 2026-12-30T10:52Z, of the comparison:
  - "We need longer text so that we can see how it interacts when under the chevron."
  - "We need scrollfade to be darker so that it actually hide the first element almost entirely (don't change core component for that)."
  - Done in the comparison alone; the library's fade is as it was.
- 2026-12-30T11:32Z preview: canvas kit/t1543-arrow-blur: Menu: long, three ways
- 2026-12-30T11:32Z The owner, 2026-12-30T11:29Z, of the comparison:
  - "One more try, side by side: fade in the chevron with an opaque background, no fade no blur."
  - "Also there's a bug when scrolling slowly and keeping the scroll even when not moving. After a while the list scrolls by itself."
  - The third side is posted (iteration 6). The bug has an agent of its own, on kit/t1543-held-scroll.
- 2026-12-30T11:35Z Held-scroll bug: reproducing it with a check in long_menus.py on a hosted runner (branch kit/t1543-held-scroll).
- 2026-12-30T11:51Z preview: canvas kit/t1543-arrow-blur: Menu: long, two ways
- 2026-12-30T11:51Z The owner, 2026-12-30T11:43Z: "The opaque option should be more like a mask, because we need to retain the transparency of the background material. Also, it could just fade, without blur."
  - Iteration 7 (d588f66622): the renderer masks the rows in the arrow's room, no blur; beside it one with a soft edge. Looked at off screen, light and dark, at rest and in mid-list. The fading itself was not watched moving.
- 2026-12-30T11:53Z Held-scroll bug: cause found. The menu asks a resting pointer's scroll as soon as a finger scroll brings an arrow under a pointer that has not moved, and it runs under fingers that hold still.
  - Repair on kit/t1543-held-scroll 0013cb45bc (a proposed renderer patch, fling-after-lift, not pushed to the fork). Hosted runs for the check without and with it are going.
- 2026-12-30T14:10Z Held-scroll repair done on kit/t1543-held-scroll c9151da630.
  - The check is red without it (run 52763877008, 8 fails) and green with it (run 52763906283, all 24 held results pass).
  - The whole long-menus suite has the same 41 other failures with and without the repair (run 52763891754): the branch's older checks, not yet updated.
- 2026-12-30T14:11Z The list that scrolled by itself: repaired on kit/t1543-held-scroll at c9151da630.
  - Cause: when a finger scroll brought the arrow under a pointer that had not moved, the menu began its own scroll at once, under fingers that held still. It now waits for the fingers to lift.
  - The check for it is red without the repair and green with it (22 of 22), on hosted Linux with the look of iteration 7. Not tried on a real trackpad, nor on macOS.
  - 41 older checks of long menus are red with and without the repair. They are gone through after the owner's choice of look, and before this lands.
  - It needs a change in the renderer, so this task goes into desktop 82, not 81.
- 2026-12-30T22:16Z The owner, in the thread, 2026-12-30T22:15Z: "Yes, mask without soft edge is better. But the version here is buggy, it starts by displaying a larger mask (2x item size) before taking the right size."
  - The look is settled: Mask, no soft edge, no blur, the arrow and the mask fading in together over one item's height. The mask's size at the start is repaired first and shown again.
- 2026-12-30T22:16Z assigned: Kit agent (long menus)
- 2026-12-30T22:19Z Mask's wrong size at the start: cause found by reading the sources. The renderer's scroll fade has no partial opacity for a hard-edged mask: while the arrow is coming in it draws the ramp 200 times wider and places it with a 1/127 offset, which hides 1.57 rows' worth instead of one. Next: a check that reads each frame's pixels, red on iteration 7, then the repair.
- 2026-12-30T22:21Z Repair written and pushed (kit/t1543-arrow-blur 409afdfb61), no renderer change: each end's rows are erased by a mask one row high (4 pt under the menu's edge, 28 pt in all) whose opacity follows the scroll, as the arrow's does. The preview entry is now 'Menu: long' alone, long names and the long list beside it. Runs going: the frame check without the repair (52851781600), with it on arm64 (52851984643) and x86_64 (52852015867).
- 2026-12-30T22:36Z Seen off screen on the Mac and repaired: the first form of the mask let the list grow past the menu (ecc9cef2c8). The entry now draws with the list in its panel, both arrows' rooms clear. Frame check running: arm64 52854360843, x86_64 52854379498, and without the repair 52853931460. tsc in kit is clean.
- 2026-12-30T22:57Z Still working: the mask is right in the window in every finger-scroll frame looked at, but in a popup surface in the check's taller window the first row is missing while the menu rests at the top. Cause not yet known; a traced hosted run (52857486740) is looking at it. Not ready to show.
- 2026-12-30T23:28Z Found more: in a popup surface the masks are not given their strength until the first scroll, so a menu opens with the first row erased. Tracing why (run 52862065834).
  - The older long-menu checks on the same commit (run 52858942553): many fail, some of them about resting the pointer on an arrow. A run with the old backend (52861813475) will say which of them the mask caused.
- 2026-12-30T23:45Z Cause of the erased first row in a popup: the renderer draws a new live binding at the element's static value until its source next changes, and the top mask's value (0 at rest at the top) never changes. Repaired by giving each mask that value as its static opacity (6ecf79d85d).
  - The mask also broke things the old backend does not (resting on an arrow, a select opening at its chosen row, keys): a run is narrowing down which part (wrapper or masks). Not ready to show.
- 2026-12-31T00:04Z Masks now right in the pictures looked at from a popup surface: strength rises by about 1/28 a point of scroll (old backend: 0.95 at the first point). Also fixed: the masked list lost its own key, so resting on an arrow, keys and a select's opening row stopped scrolling (a140c2b1b7). Final runs on both processors and one with the old backend are going. Not ready to show.
- 2026-12-31T00:35Z Old backend run (52869226300) is red on every mask check in window and popup; the repaired one was green on all but one opening, which read the list where an earlier opening had put it (check fixed). It also showed the mask's wrapper coming between the menu and its items for a screen reader: fixed (c9518ab904). Last full runs on both processors going.
- 2026-12-31T00:57Z Full runs on both processors (c9518ab9: 52871766051, 52871663902): every mask check green but one surface opening, and nothing fails that does not also fail with the old backend (52869226300).
  - The one: a select's list in a popup opens 800 points tall and shrinks to 776 a moment later, with the old backend too, while its rect still says 800; the check now reads the drawn height (a472eda476). Mask-only runs going.
- 2026-12-31T01:11Z Masks right in every frame of the check, window and popup, both processors (a472eda476: runs 52874640926 and 52874666494, 18 of 18). Branch head dcd9c94f08 only puts the lock file back.
  - Waiting for the coordinator to look before the owner does. Other long-menu checks still failing also fail with the old backend (52869226300).
- 2026-12-31T01:11Z preview: canvas kit/t1543-arrow-blur: Menu: long
- 2026-12-31T01:11Z The mask's repair is accepted (kit/t1543-arrow-blur dcd9c94f08): the pictures of the first frames and of the resting menus were looked at, light and dark. Next: one branch of it, of kit/t1543-held-scroll c9151da630 and of T2801, on the 83rd build, with one renderer pin; and the 33 older checks of long_menus.py that are red with and without it, each explained.
- 2026-12-31T01:13Z started
- 2026-12-31T01:17Z Join: the pin df36ae95 does not hold anchored-fit-snap-areas, which the long-menus code calls (menus under or over their trigger, and submenus, are cut to whole rows by it). Asked kit-coordinator to add it as a fourth renderer commit; proofs run meanwhile on a patched copy of the pin.
- 2026-12-31T01:25Z Join done on kit/t1543-join: the mask repair, the held-scroll repair and T2801 merged over the 83rd build; a popup's scrolls now go by the framework's one route (route/run_asked), not the branch's own queue. Pin at eace46eb (four renderer commits). Hosted runs on 098a7c17a3: static checks, long-menus and the other menu parts, arm64 and x86_64.
- 2026-12-31T01:48Z Joined branch 4e6e76ba31: hosted static run 52879828098 is green (kit-core and backend-rune tests, clippy, typecheck, component and plan checks). Behaviour runs on both processors are going.
- 2026-12-31T02:44Z Moved to the 84th build: menus open from a submenu still fail in the new checks, and the 83rd has waited for this long enough
- 2026-12-31T02:45Z Causes of the long menus' red checks on the joined branch, so far.
  - Menus in a surface of their own: the popup is as tall as the screen allows, the list in it ends on a whole row, and the checks placed the strips by the popup's height. They now read the list as drawn.
  - Short-of-the-end checks: since the arrow fades in over a row, its strip is there only from half a row short of the end (the row showing is the pointer's before that), and the list rests on whole rows. The check moved it 0.3 pt. It now moves it past half a row, a second check holds the other side of the rule, and docs/overlays.md says it.
- 2026-12-31T02:57Z A cause in the renderer, not yet repaired: when a key moves past the end of a long menu's view, the snap of the reveal can fall short of the row, and the renderer then takes the snap point nearest the far end of the allowed range (runtime/scroll/snap.rs, resolve_snap_reveal_hit): the list jumps a page and the row lands at the other end. Seen in a menu in a surface of its own, by the arrows and by typing a name. Measuring what makes the list's height miss the rows by a point.
- 2026-12-31T03:14Z Found it: a menu in a surface of its own was held 1 pt short of whole rows at scale 1 (its half-point edge is laid out as a whole pixel), so a key that passed the view's end fell short of the snap point and the renderer threw the list to the other end. view.rs list_step counts the edge as laid out; a new check holds the row at the end it left by. Runs on both processors started.
- 2026-12-31T03:49Z State for whoever picks this up: branch kit/t1543-join at c6b31f92d7, pushed.
  - Repaired: the reveal that threw a long menu a page (list height a point short of whole rows at scale 1); a long select's chosen row over its trigger; six wrong assumptions in the long menus' checks.
  - Checked: on 54bb566716 shell-menus, slow-press, overlay-surfaces and assistive green on both processors; faults put in turn the checks red (mask height, held scroll, list height, select, resting scroll, wheel, T2801's view.rs check).
  - Left: read long-menus runs gh-52895140083 (arm64), gh-52895152118 (x86_64) and the near-end red proof gh-52895163780; then merge origin/kit/joint-84 and run long-menus and its neighbours again; take the pictures from the long runs' files.
- 2026-12-31T03:59Z Long menus' part green on both processors before the new base: gh-52895140083 (arm64) and gh-52895152118 (x86_64), 150 passed, none red, none unjudged, on c6b31f92d7. kit/joint-84 is merged in: head d2b25dc4ac, pushed (typecheck and component unit tests green here).
  - Still to read on d2b25dc4ac: gh-52897743861 (static, arm64), gh-52897753861 and gh-52897764301 (long menus, arm64 and x86_64), gh-52897774287 and gh-52897784434 (slow press, overlay surfaces, shell menus, assistive).
- 2026-12-31T03:59Z Looked at by the coordinator, light and dark, in a window and in a surface of its own; accepted for the 84th build at d2b25dc4ac once its five runs on the new base are read
- 2026-12-31T04:26Z Joined in kit/joint-84 (the 84th build). Five runs on the new base read: four green; on x86_64 one check red (gh-52897764301), whose two pictures show the same rows in the same places and only the row under the pointer lit later. The check now tells a late highlight from a list that moves (58e183f294)
- 2026-12-31T05:22Z Found by the whole app run of the 84th build: a short select near a window's top, with its last value chosen, opened a row too low (gesture.select.click-stays and two more, run 52903415949). It took itself as longer than its room without knowing the window's height.
  - The host now says a window's size, and the list scrolls only when it is longer than that. The final app run judges it
- 2026-12-31T05:32Z assigned: kit-coordinator
- 2026-12-31T17:04Z The long menus' check failed once in a new way on x86_64 (run 52987322341): the screen's picture still changed 0.8 to 1.3 s after the pointer had left the strip. Not seen again in six repeats (52998240779), nor in build 86's whole run on both processors. The cause is not known.
  - The check now keeps both pictures and says where they differ (in build 87).
- 2026-12-31T19:58Z On main with the desktop's 87th build (8c1d063d72), green on both processors.
  - Left: the owner's look at the end of a long menu.
- 2026-12-31T20:45Z The check of a long menu that is left at its arrow failed once more on main (x86_64). What changes is one row under the pointer, not the rows' place: it is looked into in T2975.
