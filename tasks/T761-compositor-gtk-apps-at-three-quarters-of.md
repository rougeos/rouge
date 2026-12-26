---
id: T761
title: Compositor: GTK apps at three quarters of their size, a first trial
status: done
owner: t378-toolkit-look
area: kit
created: 2026-12-23
updated: 2026-12-25T07:12Z
preview: page GTK apps at our size
---

## Goal

The owner, 2026-12-23, answering T481: "option 3: The compositor scales GTK apps to three quarters, with their font raised; Yes, I think a mix of font scaling + total window scaling works. That way the perceived font size remains consistent throughout the OS, but the UI controls in these apps are a little smaller than natively and match better with out style."

This is the first of three steps: a trial in our compositor on one GTK 4 app. The per-client scale of the library our compositor is built on covers surfaces, regions, outputs and pointer events; it does not cover window sizes, the placing of menus, the fractional scale, the input method's rectangle and pointer constraints.

The second step is to know which apps are GTK (shared with T755, which needs the same). The third is the raised font (T482), switched on only together with the first two.

## Choice

GTK apps at three quarters of their size work in our compositor. Do they look right, and may they read two small style files? Press Open Preview.

(a) The look. Each kind of GTK app is shown before and after, beside one of our windows.
- GTK 4 and libadwaita (today's GNOME apps) stay exactly as sharp as they are.
- GTK 3 (older apps) gets softer, more visibly on an ordinary display. The other choice for those is to stay sharp and about a third too large.
- Browsers keep their own size, because their pages would shrink too.

(b) The two files. To raise the font, every sandboxed app may read two small style files of the account, without being able to change them. We write them: a font size, and later our colors. They say nothing about the person. An app could learn those settings, and that it runs on Rouge.

Without the files, the larger font goes through a setting that every app reads, and the tabs of Firefox and Chromium become too large.

I recommend yes to both. One flaw is left: the text of Firefox's menus becomes too large until we give Firefox a setting of its own, which is not tried yet.

1. Yes to both, GTK 3 included
2. Yes to both, but leave GTK 3 apps sharp and large
3. The look yes, the two files no
4. Not yet: I say what looks wrong

Lean: 1

## Answer

- 2026-12-24T00:26Z option 1: Yes to both, GTK 3 included; One detail: both of the GTK4 examples have the text of their buttons slightly cut off at the top. Can you investigate why?

## Thread

- 2026-12-24T01:34Z agent: You were right about the cut-off text in the GTK 4 buttons. It is found and repaired, on the branch.
  - The cause is GTK 4 itself, not our scaling: it happens at an app's own size too. GTK stretches letters to whole rows of pixels, but keeps the space of the unstretched ones. At some sizes the top row falls outside and is lost.
  - The repair is ours: our settings now tell GTK to draw letters as the font has them, as our own apps do. Nothing of GTK's is changed.
  - Open Preview shows both buttons before and after, enlarged, at the top of the page.
  - One small rest: on a machine without OpenGL, at a display scale of 1.25, an unscaled GTK 4 button loses a third of a pixel at the top. Your scaled apps do not.
  - Browsers read one of the two settings as well. I have not looked at what it changes there.
- 2026-12-24T01:58Z agent: One effect of the repair that you did not see in the pictures. Firefox's letters get slightly softer top and bottom edges, as in our own apps. Chromium's pages do not change. The gain is that GTK 4 buttons no longer lose their top row.

## Done when

- [x] One GTK 4 app at three quarters under our compositor: resizing, its menus' places and the pointer, each with a check. Touch, text input and dragging between scales are converted by the change that brings each of them to the compositor, as its page says: it has no touch screen, no input methods and one screen today
- [x] Text sharpness at scales 1, 1.5 and 2 measured and pictured, GTK 3 at scale 1 included, for the owner to see before anything ships
- [x] What it costs in the compositor, in lines and in frame time, and whether it is ours or a change of the library
- [x] What happens to Firefox and other browsers, which read GTK's font but should not be shrunk
- [x] A report with a go or a no, and the next steps placed in the plan

## Log

- 2026-12-23T11:23Z started
- 2026-12-23T11:23Z Started, on kit/t761-gtk-scale from main. First the reading: how the compositor recognizes a client today, how it tells a scale, and every place where a size or a position crosses between it and a window.
- 2026-12-23T11:26Z The design, told to the coordinator before writing it:
  - Not the library's per-client scale: it rounds every surface to whole points, so at scale 2 half of all window sizes would be drawn a pixel off, and soft.
  - Instead a window keeps its own coordinates and our compositor converts at its edge: drawn at the output's scale times 0.75, one for one; sizes, menus and pointer positions converted where they cross. No patch to the library.
  - The trial names its app by a start option, off by default. Who is GTK is T755's rule, shared later; its agent is told what is needed and how scrolling is converted.
  - Found: our compositor offers neither touch nor a text-input protocol today, so those two items can only be described, not checked.
- 2026-12-23T11:34Z The first cut is written and pushed: a window's own points converted at its edge (src/app_scale.rs), and a step of the headless check, app_scaled, at 1, 1.25, 1.5 and 2. Nothing has compiled yet: the build machine's queue is full, so the hosted desktop run is the first build.
- 2026-12-23T11:52Z Waiting on the build machine: the trial's run is sixth in its line (two jobs at a time). The first compile showed one inference error, fixed.
  - The run builds, runs clippy, the check's new step, then real GTK 4, libadwaita and GTK 3 windows at 1, 1.25, 1.5 and 2, and Firefox and Chromium.
  - Added to it: the font raised by the account's stylesheet instead of the portal, which browsers do not read. If GTK looks the same that way, the browsers' question goes away for GTK 4.
- 2026-12-23T12:09Z The first run on the build machine: a real GTK 4 window at three quarters works.
  - GTK 4 and libadwaita at 1, 1.25, 1.5 and 2: every pixel of the window and its open menu is what the toolkit draws by itself at that scale. No softness is added.
  - Presses, the menu's items, typing, resizing by an edge, moving by the bar and a change of the screen's scale work in real GTK 4, libadwaita and GTK 3 windows.
  - Raising GTK's font by the account's stylesheet gives the same picture as raising it through the portal, so the portal could go on saying our own size to everything else.
  - Found and fixed: the software renderer shrank GTK 3 by dropping pixels (its one filter is set for enlarging). The GPU renderer was right.
  - Not yet explained: selecting text by a drag reported nothing, in all three toolkits. The next run has the same steps in a window that is not scaled, to tell the trial's script from the compositor.
  - The new check's step had 12 failures a renderer; those I read were its own rounding, fixed, and the next run is to show it.
  - Waiting: the next run is seventh in the build machine's line.
- 2026-12-23T12:16Z Waiting on the build machine: eighth of eight in its line, two jobs at a time, not moved in ten minutes.
  - What waits on it: the check's new step after its fixes, the seventeen steps beside it, the browsers, and the pictures. The first run's pictures were lost, cut out of its log because it was too long; the next run sends less.
  - Meanwhile: the README's section is on the branch, and the report is being written.
- 2026-12-23T12:19Z The coordinator started the hosted desktop run on the branch at 8c17d511b: it judges the checks. The build machine keeps only what the runner cannot do: browsers, the unscaled control for the selection, and the pictures.
- 2026-12-23T12:28Z The hosted desktop run on 8c17d511b is green, read whole: 3,059 checks pass, none failed, none unjudged, 186 unit tests.
  - The new step (app_scaled) passes on both renderers at 1, 1.25, 1.5 and 2: the scale told, sizes, one for one drawing, pointer, scroll, keys, menus' places, resizing by either edge, maximized, fullscreen and back, a change of scale, an app nobody named. 19 and 21 s.
  - A frame costs the same scaled or not: 3.64 and 3.62 ms on the software renderer, 16.12 and 16.07 ms on OpenGL on the runner's processors (four large windows).
  - Left on the build machine: browsers, the unscaled control for the text selection, the pictures.
- 2026-12-23T12:50Z The trial's second run: browsers, real apps and GTK 3 on the GPU renderer's path. The report is written, but for two results.
  - The selection by a drag fails the same in a window that is not scaled, so scaling is not the cause. A better test of it is queued.
  - Browsers: neither page changes with the raised font; Firefox's and Chromium's own tabs do. Scaled, their pages shrink to three quarters, so they are better not scaled.
  - Raised by GTK's stylesheet instead of the portal, Chromium does not change by one pixel. Firefox still does; a rule that names its window is queued to be tried.
  - GTK 3 at scale 1 and 2 is softer: the edges of its text are a fifth to a quarter less steep. The pictures are made; the owner is to judge.
  - Waiting: the last short run is thirteenth in the build machine's line.
- 2026-12-23T13:32Z checked: Text sharpness at scales 1, 1.5 and 2 measured and pictured, GTK 3 at scale 1 included, for the owner to see before anything ships
- 2026-12-23T13:32Z checked: What it costs in the compositor, in lines and in frame time, and whether it is ours or a change of the library
- 2026-12-23T13:32Z checked: What happens to Firefox and other browsers, which read GTK's font but should not be shrunk
- 2026-12-23T13:32Z The trial is done; the answer is go. The report is desktop/docs/proposals/gtk-three-quarters.md on kit/t761-gtk-scale at 89385d7c6, main merged in.
  - The pictures are in the main checkout's untracked build/t761 (index.html): GTK 4, libadwaita and GTK 3 beside ours, before and after, at 2 and 1; then real apps, 1.5, and the browsers.
  - Selecting text by a drag works and picks the same letters scaled or not, in all three toolkits. The earlier failures were the trial's script: it pressed in the field's padding, where a press does nothing at any scale.
  - Firefox: one rule for its window gives its tabs and address bar our size back; its menus stay too large. It has a setting of its own for them, read in its source, not tried. With GTK 3 left out, it needs nothing.
  - The sandbox needs two files, not two folders: one of the folders also holds the places saved in the file dialog. The earlier study said the folders and is corrected.
  - Not ticked: item 1, for touch and text input, which the compositor does not have yet (the report says what each needs); item 5, for the steps in the plan, which are the coordinator's.
  - Not checked: the merge with main (T511's activation came in) has not been compiled. It needs a hosted run.
- 2026-12-23T13:40Z preview: page GTK apps at our size
- 2026-12-23T13:40Z asked: GTK apps at three quarters of their size work in our compositor. Do they look right, and may they read two small style files? Press Open Preview. (a) The look. Each kind of GTK app is shown before and after, beside one of our windows. - GTK 4 and libadwaita (today's GNOME apps) stay exactly as sharp as they are. - GTK 3 (older apps) gets softer, more visibly on an ordinary display. The other choice for those is to stay sharp and about a third too large. - Browsers keep their own size, because their pages would shrink too. (b) The two files. To raise the font, every sandboxed app may read two small style files of the account, without being able to change them. We write them: a font size, and later our colors. They say nothing about the person. An app could learn those settings, and that it runs on Rouge. Without the files, the larger font goes through a setting that every app reads, and the tabs of Firefox and Chromium become too large. I recommend yes to both. One flaw is left: the text of Firefox's menus becomes too large until we give Firefox a setting of its own, which is not tried yet. (1: Yes to both, GTK 3 included; 2: Yes to both, but leave GTK 3 apps sharp and large; 3: The look yes, the two files no; 4: Not yet: I say what looks wrong)
- 2026-12-23T13:48Z The owner has the question and the pictures. The hosted run on the merge with main (51344875729, 89385d7c6) compiled and passed but for one line.
  - That line is T683's, not this task's: the event loop warns of an event for a source that is gone. Its fix (ea410c610) passed its own run and is not on main yet.
  - When it is on main: merge main, tell the coordinator, who starts the run again.
- 2026-12-23T14:13Z Main is merged again, with T683's fix (f79bc5280, pushed without a run). One conflict, the list of the check's steps, kept from both sides. Not compiled yet: the coordinator starts the hosted run.
- 2026-12-23T14:21Z For the merge with T755 (one scroll for every toolkit), whichever lands second:
  - GTK 3's scroll factor is worked out from the window's height, which GTK counts in its own points. For a window drawn at three quarters the height must be the app's own, or it scrolls about 20% too far.
  - The scale itself needs no change: it is applied below the call that both of T755's senders use.
  - The two branches conflict in README.md, state.rs and headless-check.py (tried in memory).
- 2026-12-23T14:31Z Read by the coordinator: desktop run 51354148838 on f79bc5280, 3,235 lines, 0 failed. It waits for the owner's answer alone.
- 2026-12-23T15:41Z Settled by reading for the merge with T755: the window height that GTK 3's scroll factor uses is still in the app's own points on this branch (only shape.rs turns it into ours), so nothing has to be converted there.
  - T755 is not on main yet. The branch conflicts with main in the compositor's README and three places of the code and check. That merge is done after the owner's answer, so that it is done once.
- 2026-12-24T00:26Z answered: option 1 (Yes to both, GTK 3 included); One detail: both of the GTK4 examples have the text of their buttons slightly cut off at the top. Can you investigate why?
- 2026-12-24T00:28Z started: The owner's answer is in: yes to both, GTK 3 included. First their question: why the text of the GTK 4 examples' buttons is slightly cut off at the top.
- 2026-12-24T00:57Z The cut button text: cause found, now proven in the owner's own scene
  - It is GTK's drawing, with or without our scale. GTK 4 draws letters stretched to whole pixel rows (its slight hinting) but reckons the text's box from the letters unstretched, up to a pixel shorter. The row outside that box can be lost.
  - Measured with GTK 4.22.5 alone, no compositor of ours: at 1.5 and 2, its GL renderer loses one of the B's 2.2 pixels at the top, in the plain button and in libadwaita's. Drawn without the stretching, nothing is lost.
  - The remedy is ours: two values of our settings service (font-rendering manual, font-hinting none). Our own apps draw their letters unstretched already.
  - Open: the owner's pictures came from GTK's other renderer (Cairo), which loses nothing in my small trial. So the same scene is run again with both.
  - Next: the sixth joint tree merged into the branch, once; hosted jobs need it.
- 2026-12-24T01:00Z The sixth joint tree is merged into the branch (192e788f6), once: eight files joined by hand
  - New code of the other side that took a window for drawn at its own size now goes by its app's factor too: the room a window is told, the quick test of which windows a pointer is near, a menu's presses ended by a dialog, a popup's fill and its way out.
  - Not compiled yet. A hosted job (gh-51478196116) builds it, runs the unit tests, clippy and six parts of the check, and the owner's scene with the letters drawn both ways.
- 2026-12-24T01:23Z The owner's question is answered: why the text of GTK 4's buttons was cut at the top, and it is repaired on the branch (bb6bff6d5)
  - GTK 4 does it by itself, with our scale and without. It stretches letters to whole rows of pixels but keeps the box of the unstretched ones; at some sizes the top row is outside and lost.
  - Measured in the owner's scene at scale 2, in pixels missing from the top of the B: GTK 4 1.0 to 1.25, libadwaita 1.0. Now 0 in both.
  - The repair is two values of our settings service (font-rendering manual, font-hinting none): GTK draws the letters as the font has them, as our own apps do. No change to the toolkit or its theme.
  - A check goes with it, desktop/portal/test/letters.py: it fails with the old values in 10 of 40 sizes, passes in all with the new.
  - Left: where GTK has no OpenGL, a third of a pixel at the top of the unscaled GTK 4 button at 1.25. GTK 3 was never cut and is not. Browsers were not measured.
  - The pictures before and after are at the top of the task's page.
  - The merge with the sixth joint tree builds: 307 unit tests, clippy, six parts of the check on both renderers. One line of the scaled app's check expected main's old rule for a window's room; it now goes by the new one. The full checks run (51480993541).
- 2026-12-24T01:34Z Checked at bb6bff6d5: the full desktop run 51480993541 on arm64, its log read
  - 5,425 checks pass, none failed, none unjudged. The scaled app's step ran on both renderers (19 and 21 s). x86_64 was not run.
  - With the real toolkits behind the real portal front end, GTK 4, libadwaita and GTK 3 each receive the two new values at their start and follow a change: 9 of 9. Qt was not tried this time.
  - The report desktop/docs/proposals/gtk-three-quarters.md has the cause and the repair. Ready for the coordinator to read.
- 2026-12-24T01:42Z The coordinator takes bb6bff6d5 into the next joint tree. Before the two values reach an image: one page of text in Firefox and in Chromium with the old and the new values, at 1 and 1.25, for browsers read them too. It runs now in a hosted job, with the store's browsers behind the real portal front end.
- 2026-12-24T01:55Z The two values in browsers, measured (Firefox 162 and Chromium 159 from the store, real portal front end, one page of text at 1, 1.25 and 2)
  - Chromium: page text identical to the pixel.
  - Firefox: all its text is slightly softer. The top and bottom edges of letters are 6 to 11 % less steep at every scale; nothing is cut. Plain when enlarged, faint at true size.
  - It is how our own apps draw text. The portal cannot give GTK 4 one value and Firefox another. Told to the coordinator, whose call it is before an image has it.
- 2026-12-24T02:39Z The two style files, tried in real Flatpak sandboxes (stock 1.18.6, arm64)
  - The two entries alone do nothing for a new app, and Flatpak does not say so. It mounts a single file only if the folder around it is already in the app's own data.
  - With those folders there it works: GTK 3 and GTK 4 take the raised font, Firefox's tabs keep 13 px, the app cannot write the files and sees nothing else of the account's folders.
  - With entries for the whole folders an app could read the places saved in the file dialog, so it stays with the two files.
  - What the base has to build is sent to its coordinator: the entries, the folders, and the session's settings folder wherever Flatpak is started from.
  - Next: the rule for which apps are scaled, as half a page.
- 2026-12-24T02:40Z Which apps are scaled: the rule is written as a proposal, with no code yet (gtk-three-quarters.md, b57ac14b8)
  - GTK 4 and GTK 3 apps, known by what their process has loaded (T755), with no list of names. Browsers, Qt, our own apps and unknown ones are left as they are.
  - The scale and the raised font have one switch, since each alone makes text the wrong size.
  - Open: whether GNOME Web, a browser that is a GTK app, is scaled like the rest.
  - The base's half of the two style files is T1188, started.
  - Waiting for: the coordinator's word on the rule.
- 2026-12-24T02:49Z The rule for which apps are scaled stands as written (the coordinator, 2026-12-24)
  - GTK apps that show web pages are scaled like the rest. Two pictures of GNOME Web, scaled and left out, are made before it is on, to see that its text and controls come out at our size and its pages at 75 %.
  - The code starts now: first the switch and what writes the two style files, then the scale. It stays off until the base's half (T1188) is on main and in an image.
- 2026-12-24T02:50Z GNOME Web's pictures are being made; the code waits for T1119's repairs, which go first
- 2026-12-24T02:56Z GNOME Web tried, scaled and left out, in its real sandbox at scale 1 and 2
  - Scaled: its bar's text is 13 px and its buttons are our size; a box of 200 px in its page is 149 to 149.5 points wide, so pages are at 75 %.
  - Left out: its text is 17 px and its buttons a third larger than ours; the page keeps its size.
  - So GTK apps that show web pages are scaled like the rest. The code starts after T1119's repairs.
- 2026-12-24T03:19Z The first version of the code is written, off, and pushed (kit/t761-gtk-on, 91edecef3)
  - A small program raises the text of GTK apps in the account's two style files at the session's start, and leaves a switch for the compositor. A person's own text in them stays and wins.
  - The compositor scales an app by the toolkit that T755 finds, if the switch names it. The trial's list of names is gone.
  - Its first compile and its checks run on a hosted machine. Nothing is turned on before T1188 is in an image.
- 2026-12-24T03:26Z First compile and checks on a hosted machine (91edecef3): all pass
  - 48 unit tests in the portal's crate and 308 in the compositor's, no warning from clippy.
  - Of the compositor's own check the steps app_scaled and toolkits, in both renderers: 301 pass.
  - Each kind of app in the rule's table is scaled or left as the table says; the switch counts as it was when an app connected; an app whose toolkit is known too late is not scaled.
  - 100 points of a finger move a scaled GTK app's content by 99.9 to 100 points of the screen.
  - Running: 26 faults put in one at a time. Not done yet: real GTK 4, GTK 3, Qt, Firefox and Chromium in Flatpak with this code, and the unit in an image.
- 2026-12-24T03:41Z The unit that raises the text is checked by a person's own service manager (68af5ca85), 7 of 7
  - As shipped it is off and makes nothing. On, both style files and the switch are there before a stand-in for the compositor starts.
  - It can write nowhere else in the home folder. One that hangs is ended after 5 s, and the compositor starts all the same.
  - Not tried: the unit in an image.
- 2026-12-24T03:54Z Seven real apps in their Flatpak sandboxes under the new rule, off and on, at scale 1 and 2 (arm64)
  - Three quarters with the switch on: a GTK 4 app, two libadwaita apps, a GTK 3 app. Their own size: a Qt app, Firefox, Chromium. With the switch off all seven keep their size.
  - gedit's title is as wide as before (128 and 130 px) with its controls at our size, so its text stays as large as it was.
  - 26 faults put in one at a time are all caught. One had been caught for the wrong reason, which showed a check that was missing: the switch changed between an app's connection and its first window. It is there now.
  - The branch stands on top of T1119's (8149b53fd). The full run 51504356041 is under way.
  - Not tried: a real screen, real apps on x86_64, the unit in an image, and the base's own way to give the two files (T1188).
- 2026-12-24T04:10Z Full run 51504356041 on 8149b53fd (T761 on top of T1119, switched off) is green.
  - 5,612 checks pass, 0 fail, 0 unjudged, on arm64. The workflow skips x86_64 on a branch.
  - `app_scaled` ran in both renderers, 0 failed.
- 2026-12-24T04:34Z A fault of mine found and repaired at 6bc34e55b: in an image the unit could not have written the two files, so turning the scale on would have done nothing.
  - The unit named its folder by what the service manager calls the settings folder. In the image that is another one than the session gives to programs. My check had made the two the same, so it passed.
  - The base would also have refused the unit for its name and its target. It is `rouge-portal-gtk-style.service` now and starts with `graphical-session.target`, before the session's apps. The compositor does not wait for it.
  - `test/style.py` now runs it between the units of the image, with the settings folder of an account: 7 of 7. With the old line put back 3 of them fail.
  - Full run 51507553460 on cf287d004, the commit before: 5,615 pass, 0 fail, 0 unjudged. Since then only the unit, its check by hand, a page and a comment changed.
  - Still not tried: the unit in an image, a real screen, real apps on x86_64. A touch screen, input methods and two screens cannot be checked: the compositor has none of them yet.
- 2026-12-24T04:36Z The OS coordinator adds the program, its unit and its link with the desktop pin that first holds T761.
  - The image test will look at the switch file after a sign-in: absent while it is off, two lines when it is on.
- 2026-12-24T04:42Z The code read whole by the coordinator at 6bc34e55b and accepted: the compositor's half, the program that writes the two style files, its unit, the checks and the pages. It is in the next tree, switched off.
  - The scale is turned on by one word in the unit, after one look in an image that has T1188: the switch file has to name both folders.
  - Of the first 'Done when' item, touch, text input and dragging between scales cannot be checked: the compositor has no touch screen, no input methods and one screen. Each gets its conversion in the change that adds it, as the page says.
- 2026-12-24T04:53Z reworded item 1 of 'Done when'; it was: One GTK 4 app at three quarters under our compositor: resizing, its menus' places, pointer, touch, text input and dragging it between scales, each with a check
- 2026-12-24T04:53Z checked: One GTK 4 app at three quarters under our compositor: resizing, its menus' places and the pointer, each with a check. Touch, text input and dragging between scales are converted by the change that brings each of them to the compositor, as its page says: it has no touch screen, no input methods and one screen today
- 2026-12-24T04:53Z checked: A report with a go or a no, and the next steps placed in the plan
- 2026-12-24T05:05Z The compositor's part is on main in c865ccf89, behind a start option. The writer of the two GTK files comes with the next tree.
- 2026-12-24T05:23Z The portal's font name, measured in real sandboxes (hosted job gh-51514729584, arm64): proposal is to keep "Inter Variable"
  - "Rouge System" is a fontconfig rule, which Flatpak does not pass on: GTK 4, GTK 3 and Qt draw it as a name that does not exist, Latin in DejaVu Sans
  - a list of our three names gives our Thai and Korean in GTK 4, GTK 3 and Qt, but Firefox takes it as an unknown name and loses Inter
  - Qt takes no font from the portal: KCalc is the same picture under all three names
- 2026-12-24T07:03Z blocked: The look at an image that has T1188 and this part. The base needs install lines for rouge-gtk-style and its unit, and the portal's pin moved: both are with the base system's coordinator (T1296's thread of messages). Nothing is being built here meanwhile.
- 2026-12-24T07:44Z The writer of the two files and its unit are on main in 58691c981, D243 with them; kit run 51534947132 and desktop run 51534951840, read job by job. Left: the look at an image, then one word turns it on.
- 2026-12-24T18:17Z Seen on a real machine by the OS side with the eighth build, the unit as it ships but for its one word: Calculator from Flathub is three quarters of its size, its text is as large as our own apps' and nothing is cut off; a click, typing and the menu work; Firefox keeps its size; switched off again, nothing stays behind. The coordinator looked at the pictures.
  - Turned on, for the twelfth build. Not run again: the unit is what the OS side tried, and the check of it is started by hand.
  - Two small things seen: the panel with the keys ends one pixel short of the window's right edge, and the desktop refused the menu's hold on the keyboard and pointer twice in its log (the menu worked). Both are looked at next.
- 2026-12-24T18:41Z On, on main in b44df5649; kit run 51640389189 on arm64 and macOS, desktop run 51640394019 on both processor types, and desktop run 51643588724 on the tree that landed, read job by job (the kit run's x86_64 jobs were still running then). It is in the image with the OS side's pin of this build.
- 2026-12-25T07:12Z done

## Result

GTK apps are drawn at three quarters of their size with their font raised, and the switch is on in the image.

- On main in b44df5649. Seen on a real machine by the OS side with the eighth build: Calculator from Flathub is three quarters of its size, its text is as large as our own apps', a click, typing and the menu work; Firefox keeps its size.
- The two small things seen there were followed in T1484, which is done.
- For later, each with its own task: a GTK app on the owner's laptop and one store app (T755).
