---
id: T481
title: Other toolkits' apps: controls about the same size as ours (GNOME looks gigantic beside macOS)
status: done
owner: t378-toolkit-look
area: kit
created: 2026-12-22
updated: 2026-12-23T11:23Z
preview: page Other toolkits' controls beside ours
---

## Goal

The owner, 2026-12-22, answering T378 on how far other toolkits' apps should look like ours:

"The most important thing is not the exact look of controls, it's the scale. I want to make sure buttons and other components looks roughly the same size. Gnome by default looks gigantic compared to macOS."

T378's study found that our shapes cannot be held in libadwaita apps by a stylesheet: its buttons are 34 px high against our 24 pt, its header bar is taller than ours, and its layouts assume those sizes. It did not look for other ways to bring sizes close. This task does.

The aim is rough parity of size, not our look: a button, a text field, a header bar, a list row and a menu item in a GTK or Qt app about as large as ours on the same display.

## Choice

GTK and GNOME apps at about our size: the pictures are now behind Open Preview on this task (a private page; each picture at its true size on a Retina screen, with the table of heights). Which way?

In each row of the page, from left to right: the toolkit's defaults; our font only (option 4); the font plus a stylesheet of heights (options 1 and 2); the app shown at three quarters with its font raised (option 3).

What the pictures show: the stylesheet brings GNOME's buttons, fields, header bar and menus to ours, sharp, and its boxed lists stay 1.2 times ours; the three-quarters scale shrinks everything in the app, pictures and icons too, and GTK 3 turns soft.

The second point is unchanged: for the stylesheet and the colors (D223) to reach Flatpak apps, every sandboxed app must be allowed to read the account's two GTK stylesheet folders, read-only. My lean: allowed. Say otherwise in your answer if you want it narrower or refused.

1. The stylesheet of heights, on by default, with the check against each GNOME release
2. The same stylesheet, behind the switch with the colors, off at first
3. The compositor scales GTK apps to three quarters, with their font raised
4. The font only: accept GTK's controls at 1.3 to 1.4 times ours

Lean: 1

## Answer

- 2026-12-23T11:14Z option 3: The compositor scales GTK apps to three quarters, with their font raised; Yes, I think a mix of font scaling + total window scaling works. That way the perceived font size remains consistent throughout the OS, but the UI controls in these apps are a little smaller than natively and match better with out style.

## Done when

- [x] Measured, on our compositor at scale 1 and 2: the height and the text size of a button, a text field, a header or tool bar, a list row, a menu item and a window's title area, in a libadwaita app, a plain GTK 4 app, a GTK 3 app and a Qt 6 app, beside ours; each as a ratio to ours.
- [x] Every way of bringing them close, tried and measured where it can be: the font size and text scale alone; a smaller display scale told to those apps by the compositor (a different fractional scale for each client by its toolkit, and how the toolkit is known); the toolkits' own density or compact settings; heights and paddings by stylesheet, with what T378 found about it; for Qt, its style's own metrics. For each: the ratios it gives, what it blurs or breaks (text sharpness, hit areas, layouts), and what it costs to keep.
- [x] Pictures of the same apps beside ours, before and after each way, in a folder and a page the owner can open.
- [x] A recommendation, and the question for the owner with options; what the base system or the compositor would have to do, said to their coordinators.

## Log

- 2026-12-22T13:19Z started
- 2026-12-22T13:31Z Started. Branch kit/t481-toolkit-size from main.
  - Ours, from kit/design and the canvas's layout trees: button and text field 24, menu item 24, list row 24, title bar 38 (44 with a toolbar of large controls), text 13 px.
  - libadwaita's own stylesheet (1.9): button and entry 34, header bar 46 to 47, boxed list row 50, sidebar row 36, menu item 32. It has no density or compact setting (its one 'compact' is a status page's class).
  - Smithay, at our pin, has a per-client scale (set_client_scale, 'a value of 2.0 will make the windows appear smaller'), documented as guaranteed only for the protocols Xwayland uses.
  - Flatpak names the app to the compositor through wp_security_context_v1 (sandbox engine, app id, instance id); our compositor does not implement it yet.
  - The measuring run (a GTK 4, libadwaita, GTK 3 and Qt 6 window measured by the toolkits themselves, at output scales 1, 0.75, 2 and 1.5) is queued on the remote machine: both slots busy.
- 2026-12-22T13:34Z Waiting on the remote machine: its two slots are busy with other kit runs (an idle-caret check and an app-lifetime build); my run is queued (20261222-132919-4cbb). Writing the document meanwhile; nothing else can run these apps (nothing on the Mac).
- 2026-12-22T14:08Z First table (our compositor, headless; ratios to ours, same at scale 1 and 2):
  - libadwaita: button and field 34 (1.42x), header bar 46 (1.21x our title bar), boxed row 55 (2.29x), sidebar row 36 (1.29x our 28), menu item 32 (1.33x), text 14.7 px (1.13x).
  - Our font alone: text 1.00x, heights unchanged (GTK's heights are fixed min-heights). Same in plain GTK 4 and GTK 3 (button 34).
  - Qt 6 Fusion: 1.04x at defaults, 1.00x with our font through kdeglobals.
  - Told the coordinator: the font alone does not close the gap for GTK; it does for Qt.
- 2026-12-22T14:16Z Ways tried and measured (our compositor, scale 1 and 2):
  - Stylesheet of heights (12 rules in gtk.css): libadwaita button, field, header bar, menu 1.00; GTK 4 plain and GTK 3 1.08; sidebar 0.86; boxed rows 1.21. Sharp; hit areas ours.
  - Per-client scale 0.75 (emulated by the output's scale) with GTK's font at 13 pt: buttons 1.06, menu 1.00, header 0.91, boxed rows 1.72; icons and content shrink too; GTK 3 soft.
  - No density setting in libadwaita, GTK 4 or GTK 3; Qt Quick Material has Dense; Qt Widgets already 1.00 with our font.
  - Pictures page: build/t481/index.html in the main checkout (not tracked).
  - Document committed on kit/t481-toolkit-size: desktop/docs/proposals/other-toolkits-size.md (7b740e40, Markdown only).
  - My lean: the stylesheet of heights on by default beside D223's colors, with a check per GNOME release; no per-client scale.
- 2026-12-22T14:16Z checked: Measured, on our compositor at scale 1 and 2: the height and the text size of a button, a text field, a header or tool bar, a list row, a menu item and a window's title area, in a libadwaita app, a plain GTK 4 app, a GTK 3 app and a Qt 6 app, beside ours; each as a ratio to ours.
- 2026-12-22T14:16Z checked: Every way of bringing them close, tried and measured where it can be: the font size and text scale alone; a smaller display scale told to those apps by the compositor (a different fractional scale for each client by its toolkit, and how the toolkit is known); the toolkits' own density or compact settings; heights and paddings by stylesheet, with what T378 found about it; for Qt, its style's own metrics. For each: the ratios it gives, what it blurs or breaks (text sharpness, hit areas, layouts), and what it costs to keep.
- 2026-12-22T14:16Z checked: Pictures of the same apps beside ours, before and after each way, in a folder and a page the owner can open.
- 2026-12-22T14:16Z checked: A recommendation, and the question for the owner with options; what the base system or the compositor would have to do, said to their coordinators.
- 2026-12-22T14:16Z Told os-coordinator what the lean needs from the base (the stylesheet written by the settings daemon, the two Flatpak overrides already in D223's (b), a check per GNOME runtime); the compositor needs nothing under the lean. Told kit-coordinator the page exists. Finished on my side; for review.
- 2026-12-22T14:16Z The study is on main: desktop/docs/proposals/other-toolkits-size.md, read by the coordinator (its summary, the stylesheet section, the recommendation and the question), with two of its pictures looked at (a libadwaita window at its defaults and with the stylesheet of heights, scale 1).
  - Measured by the agent on our compositor: a libadwaita button or field is 34 px against our 24 (1.42), a menu item 32 (1.33), the header bar 46 against 38, boxed list rows 55 against 24; the text only 1.13. Our font alone moves no height in GTK. Qt 6 matches ours with our font.
  - A stylesheet of about twelve rules brings libadwaita's button, field, header bar and menu to ours exactly, GTK 3 and plain GTK 4 to 1.08, boxed rows to 1.21. A per-client scale reaches about 1.06 but shrinks icons and content and softens GTK 3.
  - The pictures and their page are untracked, in the main checkout's build/t481/.
- 2026-12-22T14:16Z asked: How should GTK and GNOME apps be brought to about our size? Measured on our compositor: a GNOME button or field is 34 px tall against our 24 (1.4 times), a menu item 32, the header bar 46 against our 38, and its boxed list rows 55 against 24. Its text is only 1.13 times ours. Our font alone changes no height: GTK's heights are fixed minimums in its stylesheet. Qt apps already match ours with our font, so nothing more is needed there. Two ways close the gap. A stylesheet of about twelve rules, in the same generated file as the colors you decided on (D223), brings GNOME's buttons, fields, header bars and menus to exactly ours; boxed lists stay a little taller (1.2 times). It is sharp and shrinks nothing else. Its cost: the rules name GNOME's internal structure, so each GNOME release, every six months, can break one; a check would fail the build when a size drifts. The other way has the compositor show GTK apps at three quarters of their size with their font raised: no rules to keep, but icons, images and web pages in those apps shrink too, GTK 3 apps turn soft, and it is compositor work. The study, with every picture at true size: desktop/docs/proposals/other-toolkits-size.md on main, and the page build/t481/index.html in the main checkout. (1: The stylesheet of heights, on by default, with the check against each GNOME release; 2: The same stylesheet, behind the switch with the colors, off at first; 3: The compositor scales GTK apps to three quarters, with their font raised; 4: The font only: accept GTK's controls at 1.3 to 1.4 times ours)
- 2026-12-22T14:17Z os-coordinator's reply folded in (779044d7):
  - The two read-only GTK config entries are the owner's ruling under D184/D190; added as the document's second question, with the lean 'allowed, read-only'.
  - On our layout the folders are ~/config/xdg/config/gtk-4.0 and gtk-3.0; an account's own gtk.css there becomes readable by every app, said in the question.
  - The check against each GNOME runtime needs the runtime fetched: it is kit's, on a schedule or by hand, not the base workflow's.
- 2026-12-22T14:17Z reworded: How should GTK and GNOME apps be brought to about our size? Two points: the way, and a permission the way I lean to needs. Measured on our compositor: a GNOME button or field is 34 px tall against our 24 (1.4 times), a menu item 32, the header bar 46 against our 38, and its boxed list rows 55 against 24. Its text is only 1.13 times ours. Our font alone changes no height: GTK's heights are fixed minimums in its stylesheet. Qt apps already match ours with our font, so nothing more is needed there. (1) The way. A stylesheet of about twelve rules, in the same generated file as the colors you decided on (D223), brings GNOME's buttons, fields, header bars and menus to exactly ours; boxed lists stay a little taller (1.2 times). It is sharp and shrinks nothing else. Its cost: the rules name GNOME's internal structure, so each GNOME release, every six months, can break one; a check of ours would fail when a size drifts. The other way has the compositor show GTK apps at three quarters of their size with their font raised: no rules to keep, but icons, images and web pages in those apps shrink too, GTK 3 apps turn soft, and it is compositor work. (2) The permission. For the stylesheet (and for D223's colors) to reach Flatpak apps, which is most apps, every sandboxed app must be allowed to read the account's two GTK stylesheet folders, read-only. Anything else an account keeps in those folders, its own gtk.css included, becomes readable by every app. Without it, the stylesheet reaches only apps installed in the image. This changes what every app may read by default, so it is yours; the base system's coordinator records it. The options below are for (1). For (2) my lean is: allowed, read-only. Say otherwise in your answer if you want it narrower or refused. The study, with every picture at true size: desktop/docs/proposals/other-toolkits-size.md on main, and the page build/t481/index.html in the main checkout. (1: The stylesheet of heights, on by default, with the check against each GNOME release; 2: The same stylesheet, behind the switch with the colors, off at first; 3: The compositor scales GTK apps to three quarters, with their font raised; 4: The font only: accept GTK's controls at 1.3 to 1.4 times ours)
- 2026-12-23T05:52Z answered: Can you use the preview feature so that I can directly see the results from the tasks app? Ask the coordinator about it if you're not sure what I'm talking about.
- 2026-12-23T05:55Z preview: page Other toolkits' controls beside ours
- 2026-12-23T05:55Z The owner, 2026-12-23, answering the question: "Can you use the preview feature so that I can directly see the results from the tasks app? Ask the coordinator about it if you're not sure what I'm talking about."
  - The coordinator set the task's preview: a private page with the study's true-size half (the table of heights and the 18 pictures made at scale 2, each looked at before), opened by Open Preview. The question stays open as asked.
- 2026-12-23T05:55Z asked: GTK and GNOME apps at about our size: the pictures are now behind Open Preview on this task (a private page; each picture at its true size on a Retina screen, with the table of heights). Which way? In each row of the page, from left to right: the toolkit's defaults; our font only (option 4); the font plus a stylesheet of heights (options 1 and 2); the app shown at three quarters with its font raised (option 3). What the pictures show: the stylesheet brings GNOME's buttons, fields, header bar and menus to ours, sharp, and its boxed lists stay 1.2 times ours; the three-quarters scale shrinks everything in the app, pictures and icons too, and GTK 3 turns soft. The second point is unchanged: for the stylesheet and the colors (D223) to reach Flatpak apps, every sandboxed app must be allowed to read the account's two GTK stylesheet folders, read-only. My lean: allowed. Say otherwise in your answer if you want it narrower or refused. (1: The stylesheet of heights, on by default, with the check against each GNOME release; 2: The same stylesheet, behind the switch with the colors, off at first; 3: The compositor scales GTK apps to three quarters, with their font raised; 4: The font only: accept GTK's controls at 1.3 to 1.4 times ours)
- 2026-12-23T05:55Z Noted from the coordinator: the owner asked to see the results through the task's preview; the coordinator set the scale-2 half of the pictures page as the preview and asked again. For next time: a study with pictures has its preview set before its question is asked.
- 2026-12-23T11:14Z answered: option 3 (The compositor scales GTK apps to three quarters, with their font raised); Yes, I think a mix of font scaling + total window scaling works. That way the perceived font size remains consistent throughout the OS, but the UI controls in these apps are a little smaller than natively and match better with out style.
- 2026-12-23T11:15Z The owner chose option 3 (2026-12-23): 'Yes, I think a mix of font scaling + total window scaling works. That way the perceived font size remains consistent throughout the OS, but the UI controls in these apps are a little smaller than natively and match better with out style.'
  - Checking what the build depends on: which protocols honor Smithay's per-client scale at our pin, and whether the settings portal can answer per app. Reading only; nothing is built in this task.
- 2026-12-23T11:16Z What option 3 needs, read in the sources; the document is corrected on kit/t481-toolkit-size (fce26c944, Markdown only), not on main yet.
  - Smithay's per-client scale converts surfaces, regions, outputs and pointer events, but not xdg-shell (window sizes, geometry, the placing of menus), nor the fractional scale. The study said 'to check'; it is work to write.
  - The settings portal cannot answer per app: the raised font goes to every app that reads GTK's font, so each of those must be scaled too.
  - Not settled by the answer: Firefox and other browsers (GTK's font, but web pages would shrink), and GTK 3 at scale 1, whose softness was not on the preview (scale 2 only).
- 2026-12-23T11:23Z done

## Result

The owner chose option 3: the compositor shows GTK apps at three quarters of their size, with their font raised. Recorded as D235. The trial in the compositor is T761; the font comes with T482.
