---
id: T275
title: The first click on a window that is not active: does it act, or only bring the window forward?
status: done
owner: first-click research agent
area: kit
created: 2026-12-21
updated: 2026-12-22T00:15Z
---

## Goal

Owner, 2026-12-21: 'One thing to explore: whether windows that are unfocused accept the first click right away, or is the first click only to focus, and doesn't actually perform an action.

I have a feeling macOS is a little all over the place for this. Can you have an agent do some research of different systems/OSes/Apps, and then present me with a choice?'

## Choice

The first click in an inactive window: tried on macOS in the VM, as you asked. Which rule do we take for our apps?

What Apple's own apps do today (macOS 27, each case tried three times):

(1) Almost everything acts on the first click and the window comes forward: toolbars, tabs, sidebars, list rows and icons, checkboxes, push buttons, Cancel and Done in a sheet.

(2) Four things only bring the window forward: placing the caret in text (TextEdit, Notes), anything in a web page (Safari), mouse input to a terminal program, and a destructive button (Delete in a save sheet waits, Cancel beside it acts).

(3) Close and minimize act and the window stays behind. Scrolling works under the pointer. With Command held, a click acts and the window stays behind.

So the old reports were wrong for today's macOS, and the option I had recommended (only the toolbar acts) is not what macOS does. One odd case: a click on selected text in TextEdit or Notes collapses the selection.

The side rules I proposed (scrolling, close and minimize, Command-drag, drags out of a background window) match what macOS does, except that macOS brings the source window forward when a drag is dropped;

I would keep ours stricter and leave it behind.

Other toolkits' apps (GTK, Qt, Electron) cannot be told to wait: there, every click acts, whatever we choose.

The full table: desktop/compositor/docs/proposals/first-click.md, section 10.

1. As macOS does today (recommended): everything acts, except placing the caret in text, web content, terminals and destructive buttons, which only bring the window forward
2. Every click acts, in every app (Windows, GNOME, and what we have today)
3. Only the window's buttons and toolbar act; a click in the content only brings the window forward (my earlier recommendation)
4. The first click never acts, it only brings the window forward (classic Mac OS)

Lean: 1

## Answer

- 2026-12-21T05:20Z option 1: As macOS does today (recommended): everything acts, except placing the caret in text, web content, terminals and destructive buttons, which only bring the window forward; Ok for this. But I guess then that means some of it will be in framework (text and destructive button) and some will be up to the apps (terminal/browser).

## Done when

- [x] What other systems and apps do with a click on a window that is not the active one, from their documentation and guidelines, with where they are inconsistent
- [x] What our compositor and our framework do today, and what each option would take in each
- [x] Options with pros and cons, and a recommendation
- [x] The choice put to the owner
- [ ] The choice recorded as a decision and placed in the plan as the work it implies

## Log

- 2026-12-21T02:32Z started
- 2026-12-21T02:33Z Research started: two web-research passes (macOS and toolkits; Windows, Linux and others) in parallel; reading the compositor and the framework meanwhile
- 2026-12-21T02:34Z Code read: the compositor raises and focuses a window at the press, then delivers that press to the app (state.rs button_input); its own frame buttons raise at the press and act at the release;
  - scroll goes to the window under the pointer without raising;
  - the framework follows activation only for inactive: styles, and its renderer's windowing library accepts the first click on macOS by default
- 2026-12-21T02:41Z Research back: macOS decides per view (acceptsFirstMouse, default no; buttons and sliders yes), its guidelines list what may and may not act, and Apple's own apps differ;
  - Windows, GNOME, KDE (default), sway, Xfce and ChromeOS all pass the first click; KDE alone offers swallowing it as a setting.
  - Writing the proposal
- 2026-12-21T02:43Z Proposal committed on kit/t275-first-click (b8de51bc): desktop/compositor/docs/proposals/first-click.md.
  - Options A (every click acts, today), B (first click only brings forward, every app), C (our apps: frame and toolbar act, content waits; other apps: every click acts), D (our apps: everything acts except selection, caret, links, destructive).
  - Recommended C, with side answers and a draft question in section 9. Not marked done: for the coordinator
- 2026-12-21T02:43Z checked: What other systems and apps do with a click on a window that is not the active one, from their documentation and guidelines, with where they are inconsistent
- 2026-12-21T02:43Z checked: What our compositor and our framework do today, and what each option would take in each
- 2026-12-21T02:43Z checked: Options with pros and cons, and a recommendation
- 2026-12-21T02:44Z asked: When you click in a window that is not the active one, should that click also act? Today every click acts, as on Windows and GNOME.
  - Classic Mac OS never acted. macOS leaves it to each control, which is why its apps disagree (your feeling is right: Safari's toolbar acts and its page does not; Mail's Reply acts and Delete does not; the Finder's toolbar does not act but its icons select).
  - The research and the options in full: desktop/compositor/docs/proposals/first-click.md on main.
  - Recommended with any option, unless you say otherwise in a note: (a) Scrolling works in the window under the pointer without bringing it forward, as today. (b) A window's close and minimize buttons act on the first click without bringing the window forward;
  - zoom brings it forward. (c) Command held while dragging a window moves it without raising it. (d) A drag of a file or of text out of a background window leaves that window where it is;
  - otherwise a background window comes forward when the button is released. Not verified: how today's macOS apps behave in detail (the reports found are old, and nothing was tried on a Mac).
  - (1: C (recommended): in our apps, the window's buttons and toolbar act; a click in the content only brings the window forward. Other toolkits' apps: every click acts;
  - 2: A: every click acts, in every app (as today, Windows and GNOME);
  - 3: B: the first click only brings the window forward, in every app (classic Mac OS);
  - 4: D: in our apps, everything acts except selecting, placing the caret, links and destructive buttons. Other toolkits' apps: every click acts)
- 2026-12-21T02:44Z checked: The choice put to the owner
- 2026-12-21T02:44Z The proposal is on main (desktop/compositor/docs/proposals/first-click.md), read by the coordinator;
  - the choice is in the owner's inbox with the agent's recommendation (C) and four side answers proposed with any option.
  - The coordinator's note on C: it gives two behaviors on one desktop (our apps and other toolkits'), and a plain button in a window's content takes two clicks;
  - B is the alternative if one rule for every app matters more.
- 2026-12-21T03:36Z answered: Can you do some macOS research in the vm before I make a call?
- 2026-12-21T03:38Z started
- 2026-12-21T03:38Z Trial on the macOS test VM started: reaching it with rex, checking for a logged-in desktop and the permissions the input tool needs.
- 2026-12-21T03:42Z VM reached (macOS 27.0.1, one 1472x920 display at 1x, desktop logged in and unlocked; the input tool's process already has Accessibility, Screen Recording and event posting).
  - Probe tool built under ~/rouge-test/first-click; detection checked against a click in the active window.
  - First result, TextEdit, 3 of 3: a click in the text of an inactive window brings it forward and does not move the caret;
  - a click on the selected text does act (the selection collapses to a caret there); Command-click does nothing and leaves it behind.
- 2026-12-21T03:45Z Note: a plain AppleScript call to TextEdit raised the system's Automation prompt for the terminal's server; it was not answered (killed the script, the prompt went away).
  - No AppleScript from here on: setup goes through open and the accessibility interface only.
- 2026-12-21T03:52Z Another agent's canvas window (T232's, on the same VM) came up over my scratch windows mid-run; one Command-click meant for my Finder window landed on its sidebar list.
  - Told the kit coordinator; the probe now refuses any click whose point is not over the target app's window.
- 2026-12-21T03:52Z Paused input on the VM at the request of T232's agent (measuring frame times in its canvas window for about 10 minutes).
  - Results so far, each 3 of 3: window close and minimize act on an inactive window and leave it behind; the green button (full screen) and Option-click (zoom) act and bring it forward;
  - the buttons show their symbols on hover in an inactive window.
  - Finder: list row and icon select, folder double-click opens, toolbar view switch and Back act, sidebar navigates: all on the first click, each bringing the window forward;
  - with Command held each acts and the window stays behind (Command-click on a sidebar item opens it in a new tab). TextEdit text: caret does not move; a click on the selection collapses it.
  - Notes sheets: Continue and Cancel act on the first click (1 run each, one-off sheets).
- 2026-12-21T04:21Z Safari 27.0.1 (page served from a local server of mine), 3 of 3 each, each checked against the same click in the active window:
  - in the page, the first click reaches nothing (no mousedown in the page's own event log) for a link, a button, a text field, a checkbox and plain text;
  - the window comes forward.
  - With Command held the page gets the click and the window stays behind: the button acts, the field takes focus, the checkbox toggles, a link opens in a new background tab.
  - Toolbar Back, Reload, the sidebar button and the tab bar act on the first click and bring the window forward; with Command, Reload and the sidebar act behind, Back opens a background tab, a tab click does nothing.
  - Finder tab bar: the same.
- 2026-12-21T04:32Z Notes 4.13: note list row selects, toolbar sidebar toggle acts, text: caret does not move (a click on the selection collapses it), 3 of 3; Command: list extends the selection, toolbar acts, text nothing, window behind.
  - System Settings:
  - sidebar, content navigation row, Back, a content push button that opens a sheet, and the sheet's default button Done all act on the first click and bring the window forward, 3 of 3;
  - with Command all act and the window stays behind.
  - TextEdit's keep-this-document sheet: Cancel acts on the first click (3 of 3), Delete does not (3 of 3: the window comes forward, the sheet stays); with Command both act behind.
  - No toggle in System Settings was clicked (each one changes a system setting).
- 2026-12-21T04:33Z Terminal 2.15 with a program that turned on mouse reporting (its input logged byte by byte; checked against a click in the active window, which sends a press and a release):
  - the first click sends nothing to the program and brings the window forward, 3 of 3;
  - with Command the program gets the press and release and the window stays behind, 3 of 3.
- 2026-12-21T04:36Z Reminders 7.0 (no list can be made without an account, so one scratch reminder in the empty local list, deleted after):
  - the checkbox toggles on the first click and the window comes forward, 3 of 3;
  - with Command it toggles behind.
  - Its welcome screen's Continue also acted on the first click (once). Scroll wheel over an inactive window: Safari's page, TextEdit's text and Finder's sidebar scroll, nothing comes forward, 3 of 3.
- 2026-12-21T04:45Z Drags, 3 of 3 each: an inactive window dragged by its title bar comes forward at the press; with Command it moves and stays behind, its app not activated.
  - A file dragged out of an inactive Finder window and dropped on another app's window (the path arrived there) leaves Finder behind during the drag, then Finder comes forward at the release and the file is selected;
  - with Command, nothing comes forward.
  - Selected text dragged out of an inactive TextEdit window (the text arrived in the drop target): the same, forward at the release, behind with Command.
  - A click that closes another app's open menu also reaches what is under it (a Finder icon gets selected and Finder comes forward), 3 of 3.
  - A window partly covered by the active one behaves as an uncovered one (Finder icon, Safari page button, TextEdit text). Pausing input 04:49-04:55 UTC for another agent's slot on the VM.
- 2026-12-21T04:56Z Tooltips: a toolbar button's tooltip shows in the active window and not in an inactive one (Safari, Finder; 3 of 3 each).
  - Trial written up as section 10 of desktop/compositor/docs/proposals/first-click.md, with corrections through the document marked (T); pushed on kit/t275-macos at 38a456ae.
  - VM cleaned:
  - scratch notes deleted (and emptied from Recently Deleted), the scratch reminder deleted, the apps the trial opened quit, scratch files removed;
  - only the probe tool is left in ~/rouge-test/first-click (168 KB).
  - Finished; result and the trial agent's view are in the report to the coordinator.
- 2026-12-21T05:01Z Tried on the macOS test VM (macOS 27.0.1), each case 3 of 3 with real presses at points checked against the window under them; the result is section 10 of the document, landed on main (6da65ece).
  - In Apple's own apps almost every first click on an inactive window acts and brings it forward: toolbars, tabs, sidebars, list rows and icons, checkboxes, push buttons, a sheet's Cancel and Done.
  - What only brings the window forward: placing the caret in text (TextEdit, Notes), everything in a web page (Safari), a terminal program's mouse reports, and a destructive button (Delete in a save sheet).
  - Close and minimize act without bringing the window forward; scrolling works under the pointer; Command held acts and leaves the window behind.
  - So option C is not what macOS does; macOS today is close to option D with fewer exclusions. Not tried: Mail (needs an account), third-party toolkits.
- 2026-12-21T05:01Z asked: The first click in an inactive window: tried on macOS in the VM, as you asked. Which rule do we take for our apps? What Apple's own apps do today (macOS 27, each case tried three times):
  - (1) Almost everything acts on the first click and the window comes forward: toolbars, tabs, sidebars, list rows and icons, checkboxes, push buttons, Cancel and Done in a sheet.
  - (2) Four things only bring the window forward: placing the caret in text (TextEdit, Notes), anything in a web page (Safari), mouse input to a terminal program, and a destructive button (Delete in a save sheet waits, Cancel beside it acts).
  - (3) Close and minimize act and the window stays behind. Scrolling works under the pointer. With Command held, a click acts and the window stays behind.
  - So the old reports were wrong for today's macOS, and the option I had recommended (only the toolbar acts) is not what macOS does.
  - One odd case: a click on selected text in TextEdit or Notes collapses the selection.
  - The side rules I proposed (scrolling, close and minimize, Command-drag, drags out of a background window) match what macOS does, except that macOS brings the source window forward when a drag is dropped;
  - I would keep ours stricter and leave it behind.
  - Other toolkits' apps (GTK, Qt, Electron) cannot be told to wait: there, every click acts, whatever we choose. The full table: desktop/compositor/docs/proposals/first-click.md, section 10.
  - (1: As macOS does today (recommended): everything acts, except placing the caret in text, web content, terminals and destructive buttons, which only bring the window forward; 2: Every click acts, in every app (Windows, GNOME, and what we have today); 3: Only the window's buttons and toolbar act; a click in the content only brings the window forward (my earlier recommendation); 4: The first click never acts, it only brings the window forward (classic Mac OS))
- 2026-12-21T05:20Z answered: option 1 (As macOS does today (recommended): everything acts, except placing the caret in text, web content, terminals and destructive buttons, which only bring the window forward); Ok for this. But I guess then that means some of it will be in framework (text and destructive button) and some will be up to the apps (terminal/browser).
- 2026-12-21T05:27Z D213 drafted and the build plan written; pushed on kit/t275-macos at df21ad96 (docs only, [skip ci], main merged).
  - D213 checked free on main and on t161-pressable (D212), t203-notifications (D207, D210) and kit-build-tools (D211).
  - The record: decisions/D213-the-first-click-acts-as-macos-does-today.md, with its rows in decisions/README.md and specs/open-questions.md.
  - The proposal's status line, sections 1, 8 and 9 now say what was chosen; section 11 is the plan, in stages.
  - Compositor: C1 the press before the activation, the window forward at the release (none for a drag); C2 close and minimize behind; C3 scrolling as today; C4 Command alone acts behind, Control-Command keeps the move and the way out of fullscreen; C5 later, Command's meaning for our apps behind a window.
  - Framework: F1 the activating mark on a press (waits on C1 on Linux; on macOS a patch to the fork's windowing layer); F2 text keeps caret, selection and focus, a selection is kept where macOS collapses it; F3 a destructive button waits (after T161).
  - Apps: A1 the web view drops the activating press; A2 a terminal of ours drops it in one line.
  - Spec lines for other specs are proposed in the report, not edited.
- 2026-12-21T05:28Z D213 and the staged build plan (section 11 of the proposal) are on main, read by the coordinator: the record gives the owner's words, says the owner gave no reason beyond choosing after the trial, and marks the side rules as the coordinator's proposal that the owner did not change.
  - The plan: the compositor sends the press before activating the window (C1), the framework marks that press as activating (F1), text ignores it (F2), a destructive button waits (F3), the web view drops it (A1); close and minimize behind (C2), Command behind (C4).
  - Placed in the desktop plan after the first image to play with (T299).
- 2026-12-21T09:15Z The compositor's part (C1, from section 11 of the proposal), as read in the code on main before writing anything:
  - Today a press on an inactive window's content is delivered, but after the activation: button_input raises it and gives it the keyboard (wl_keyboard.enter, then a configure with activated) and only then sends the press. So the app reads its window as active when the press arrives, and the framework cannot tell the activating press (F1). Delivering is already what we do; the order is not.
  - What C1 changes, and nothing else:
  - a press on an inactive window's own surface is sent first; the window is raised and activated at that button's release;
  - at once instead if the app takes a popup grab or asks for a move or resize with that press's serial (a menu opened by the first click; a client-drawn title bar dragged);
  - never if the app starts a drag with that serial (the source stays behind, through the drop);
  - unchanged: our bar, the app's drag region and the Control-Command chord raise at the press; scrolling; a press on the active window; layers.
  - Checks first, seen failing on main: the probe logs the order of its events (the press before its keyboard enter and its activated configure), and the popup, move and drag cases. Starting on kit/t275-first-click once T303's run is read.
- 2026-12-21T09:20Z C1 on kit/t275-c1, from main at c3a79f28.
  - Checks first (d614b650), a new step `first_click` with a probe that logs the order of its press, release, keyboard enter and leave, and activated changes. On main 3 of them fail: the press arrives after kenter and active, the window is raised while the press is held, and a drag out of an inactive window raises it. Two pass on main and are kept as guards: a popup grab and a move with the first press's serial raise at once.
  - The change in button_input, grab, move_request, resize_request and dnd_requested: all of the step passes on pixman, clippy clean. Full suites on both renderers running.
- 2026-12-21T09:34Z C1's change committed (ffed46a2); both full suites passed on it before the merge (pixman and GLES, 0 failed). Merged main with T303 (conflicts in the new fields and the list of steps, both kept); clippy and unit tests clean on the merged tree, full suites running again.
- 2026-12-21T09:48Z Pushed kit/t275-c1 at 2863b332 (checks d614b650, change ffed46a2, merge of main with T303). Desktop run 50773497790.
  - On the merged tree locally: pixman 0 failed; GLES 0 failed but for two frame-time checks (window_frames, server_frames: p95 17 and 21 ms against 16.7). Two reruns of those steps were worse (25 to 187 ms) while the Mac's load average was 44 from other agents' builds and VMs. Before the merge the same steps gave 4.9 and 5.4 ms, and T303's own GLES run gave 4.5 and 5.8 ms. So I read them as load, not as the change, and leave the timing to the workflow run.
- 2026-12-21T10:04Z Desktop run 50773497790 on 2863b332 passed: 897 checks, 0 failed, on pixman and GLES. The GLES frame times were 5.9 and 7.4 ms at p95, so the local failures were load. One timing was UNJUDGED (loaded runner), which is not a pass. All of the first_click checks passed on both renderers.
  - Ready for the coordinator to read and land. Not done in C1: C2 (close and minimize behind), C4 (Command), and the checks with one GTK app and one Chromium-based app in an image, which section 11 lists after C1.
- 2026-12-21T10:04Z C1 landed on main, bac858f4 (branch head 2863b332; desktop run 50773497790 success, 897 checks on both renderers; the coordinator read the change in state.rs). The compositor now delivers the press on an inactive window to its app before activating it: at the release the window comes forward; at once for a menu, a move or a resize; not for a drag. Next: the framework's part (a text field and a destructive button read 'the window was inactive at this press' and only bring the window forward), then C2, C4 and the check with a GTK and a Chromium-based app on the image.
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
D213 records the choice: the first click acts, as on macOS today. C1 is on main (bac858f4) and was checked by hand on the image.
Not built yet, and each needs a task:
  - the framework's mark, text and destructive buttons (F1 to F3)
  - close and minimize behind (C2)
  - Command (C4)
  - the web view (A1)
