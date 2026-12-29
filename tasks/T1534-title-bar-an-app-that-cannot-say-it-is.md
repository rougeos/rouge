---
id: T1534
title: Title bar: the bar of an app that cannot say it is dark matches the app
status: done
owner: t1528-wallpaper
area: kit
created: 2026-12-25
updated: 2026-12-29T03:19Z
parent: T828
---

## Goal

The desktop draws the title bar for an app that does not draw its own header. It draws a dark one only for a window that says it is dark, by a request of ours (T812).

An app of another maker does not know that request. On the test PC, KDE's calculator went dark with the setting and kept a light bar (T340's check, 2026-12-25).

To follow the person's setting alone is not enough: apps on GTK 3 and Qt 5 do not take dark from the system, by T378's study. They stay light, and would get a dark bar.

Ways to look at before one is built:

- KDE's apps can name their colors to a desktop by a public protocol of KDE's own. To find out: which apps do so, and whether they do in a sandbox.
- The setting, together with what the app's toolkit is known to do.
- The app's own picture: whether its top edge is dark. What that costs, and when it is read again.

It waits for the owner's answer on T828, which is about the look of that bar.

## Done when

- [x] The bar of an app that says nothing is dark where the app is dark and light where it is light, at once and while the app runs; an app that says what it is keeps its own word
- [x] Light, dark and no preference are each read from the picture, with a check that was seen to fail
- [x] An app that stays light although the setting is dark is looked at with a real one (GTK 3 or Qt 5), and its bar is light

## Log

- 2026-12-25T07:59Z reworded the title; it was: Title bar: an app that cannot say it is dark gets the bar of the person's setting
- 2026-12-25T07:59Z reworded item 1 of 'Done when'; it was: The bar of an app that says nothing follows the light or dark setting, at once and while the app runs; an app that says what it is keeps its own word
- 2026-12-25T07:59Z reworded item 3 of 'Done when'; it was: An app that stays light although the setting is dark is looked at with a real one, and what its bar shows is written down
- 2026-12-25T07:59Z reworded the goal; it was:
  - The desktop draws the title bar for an app that does not draw its own header. It draws a dark one only for a window that says it is dark, by a request of ours (T812).
  - An app of another maker does not know that request. On the test PC, KDE's calculator went dark with the setting and kept a light bar (T340's check, 2026-12-25).
  - On the Mac the bar follows the person's setting, unless the app says otherwise. The same rule here: the setting is the answer where a window says nothing.
  - To look at before it is built:
  - The compositor does not read the setting today. The portal's service does, from the appearance file. One of the two tells the other, or both read the file, and a file that cannot be read means light, as today.
  - KDE's apps can name their colors to a desktop by a protocol of KDE's own. Whether that is worth reading, for an app that stays light on purpose.
  - It waits for the owner's answer on T828, which is about the look of that bar.
- 2026-12-25T08:25Z reworded the goal; it was:
  - The desktop draws the title bar for an app that does not draw its own header. It draws a dark one only for a window that says it is dark, by a request of ours (T812).
  - An app of another maker does not know that request. On the test PC, KDE's calculator went dark with the setting and kept a light bar (T340's check, 2026-12-25).
  - To follow the person's setting alone is not enough: apps on GTK 3 and Qt 5 do not take dark from the system, by T378's study. They stay light, and would get a dark bar.
  - Ways to look at before one is built:
  - KDE's apps can name their colors to a desktop by a public protocol of KDE's own. It is known which of them do so inside a sandbox, or not at all.
  - The setting, together with what the app's toolkit is known to do.
  - The app's own picture: whether its top edge is dark. What that costs, and when it is read again.
  - It waits for the owner's answer on T828, which is about the look of that bar.
- 2026-12-28T23:50Z assigned: t1528-wallpaper
- 2026-12-28T23:50Z T828 is settled, so this can begin: first which way tells a dark app from a light one, with what it costs, then the bar.
- 2026-12-28T23:50Z started
- 2026-12-28T23:55Z Begun on kit/t1534-bar, from the 68th's joint tree. Two trials run on hosted runners before anything is built:
  - what one read of a window's top edge costs, with each of our painters, at two sizes
  - what real apps of Qt 6, Qt 5 and GTK 3 have at their top edge, from their very first picture on and as the setting turns
  - Read so far: KDE's protocol is spoken by KDE's own theme plugin only, and Qt loads that one by the desktop's name, which here is ours. So a KDE app from the store does not speak it on our desktop.
- 2026-12-29T00:10Z The app's own picture decides. Two trials on hosted runners (gh-52412192919, gh-52413374263), and the plan is with the coordinator.
  - real apps: in the top 4 points every sample was on one side, 239 to 245 of 255 in light and 35 to 53 in dark; further down it is not so clear
  - the setting alone is wrong: Mousepad (GTK 3) stays light in dark, and two Qt 6 apps did not follow it while running
  - the five apps with our bar had their final tone at the top edge in their very first picture
  - a read costs 2 to 3 us with the processor's painter and 55 us with the card's painter in software; a real card is not measured
  - no flicker: after the first picture the edge is read only once it has stood still for 150 ms, and the bar changes at most once a second
- 2026-12-29T00:16Z The way is agreed with the coordinator and written on kit/t1534-bar (e0556805c5), not compiled yet:
  - the bar of an app that says nothing is read from the first 4 points of its picture, once as it opens and then only when nothing was drawn there for 150 ms, with a second between two changes
  - the graphics card is never waited for, also not for the first frame: until it answers, the bar has the person's setting; an answer that does not come is asked for again a second later
  - an app that says what it is, and one with its own header, are never read; nothing of the picture is told but light, dark or not known
  - a build with lint, the unit tests, a new check (bar_tone) and the 20 steps that have windows under our bar are running (gh-52415473965)
- 2026-12-29T00:40Z First results (gh-52415473965): 653 unit tests and the 20 steps with windows under our bar pass on both renderers. Two things were not right, both repaired in c4b05d2b07:
  - lint asked for another way to walk the pixels
  - one line of the new check had two windows one over the other, and a bar shows what is behind it; the tone itself was right
  - now running: the check again with 13 faults put back (gh-52418639695), 31 more steps on x86_64 (gh-52418658032), real apps under the bar in light and dark (gh-52418676654), and the picture of the entry (gh-52418697884)
  - the entry is "Window title bars over apps, light and dark" in the components' canvas
- 2026-12-29T01:06Z The checks at c4b05d2b07: the new check passes on both processors, each of its 13 faults turns its named line red, clippy and the 653 unit tests are green. Of 31 more steps that use a framed window on x86_64, 29 are as they were.
  - scale_ways and scale_follow were red: their test window's first rows run from dark to bright, half and half, so its bar came out dark where the check expects light. The window says now that it is light; no line of the compositor changed for it.
  - Real apps with the finished bar: KCalc, SpeedCrunch, KeePassXC, Mousepad with a dark theme and Chromium each have the bar of their own picture. KCalc and SpeedCrunch stay light when the setting turns dark while they run, and so does their bar.
- 2026-12-29T01:14Z checked: The bar of an app that says nothing is dark where the app is dark and light where it is light, at once and while the app runs; an app that says what it is keeps its own word
- 2026-12-29T01:14Z checked: Light, dark and no preference are each read from the picture, with a check that was seen to fail
- 2026-12-29T01:14Z checked: An app that stays light although the setting is dark is looked at with a real one (GTK 3 or Qt 5), and its bar is light
- 2026-12-29T01:14Z All three items hold (gh-52422423938): the two scale steps pass again, and Mousepad (GTK 3), opened in dark, stays light and has the light bar. Looked at in its picture.
  - The branch has the 68th joint tree merged in (1f3b3f3161). One place met with another change, where a window goes: both lines stay. A last build with lint, the unit tests and 12 steps on that merge is running.
- 2026-12-29T01:32Z Handed in to the coordinator: kit/t1534-bar at 1f3b3f3161. The merge with the joint tree is green (gh-52423473023): lint, 664 unit tests and 12 steps. Not seen: the time of a read on a real card, and a Qt 5 app under our bar.
- 2026-12-29T03:14Z On main with the desktop's 68th (fbf812412d): the bar's color by the picture, its check bar_tone and the window that says it is light in the scale checks. All of 'Done when' is true; it waits for the coordinator to close it. My worktree for it goes.
- 2026-12-29T03:19Z done

## Result

An app of another maker that keeps our title bar has a dark one when the app itself is dark, read from the first rows of its window.
On main with the desktop's 68th build (fbf812412d). Not seen: a Qt 5 app under our bar, and what a read costs on a real card.
