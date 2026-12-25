---
id: T1543
title: Menus: one longer than its room scrolls
status: in-progress
owner: t1543-long-menus
area: kit
created: 2026-12-25
updated: 2026-12-25T14:35Z
parent: T535
---

## Goal

A menu that is longer than the room it has is shortened to that room, and the items past its end cannot be reached. The framework's page on overlays names it as not built yet. Read in the code and on that page on 2026-12-25, not run.

It matters more than it did. A select with many choices is short of room in any small window, and menus that may leave their window (T535) are only as good as the longest one.

The behavior follows the classic Mac's (D63): a menu that is too long shows at each end that has more that there is more, and scrolls there while the pointer rests on it. Two fingers or a wheel scroll it. The arrow keys bring each item into view.

## Done when

- [ ] A menu, a submenu, a context menu, a menu bar's menu and a select's list that are longer than their room can be scrolled to every item: with two fingers or a wheel, with the arrow keys, and by resting the pointer at an end that has more
- [ ] A select's list opens with its chosen row in view, and nothing changes for a menu that fits
- [ ] It is the same for a menu inside its window and one in a surface of its own (T535), and a screen reader hears every item
- [ ] Each new check was seen to fail with its fault put back, and the whole kit run is read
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
