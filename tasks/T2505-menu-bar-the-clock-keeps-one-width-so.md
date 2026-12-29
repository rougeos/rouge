---
id: T2505
title: Menu bar: the clock keeps one width, so that the icons beside it stand still
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T07:44Z
---

## Goal

The clock's width changes with the minute, since the font's 1 is narrower than its other figures. So every icon before the clock moves by a point or two as the minute turns, also under a person's pointer. Three checks of the bar met it in the night of 2026-12-28.

First a proposal of half a page, with a picture before and after: whether the clock can keep one width as long as its hour has as many figures, by figures of equal width in the clock alone, or by keeping the room of the widest minute.

It is a visual matter. No code before the owner has seen it with the bar's other questions.

## Done when

- [x] The proposal is with kit-coordinator: what moves today, in points, the ways to stop it, one recommended, with a picture before and after
- [ ] The owner has chosen
- [ ] What was chosen is in the bar, and a check sees the icons stand still as the minute turns

## Log

- 2026-12-29T01:12Z started
- 2026-12-29T01:13Z What is known before the pictures. In the font the 1 is 4.9 pt wide at the bar's size, the other figures 6.8 to 7.8 pt, so two minutes can differ by up to 5.7 pt.
  - The font's tabular figures are all 7.8 pt wide, but their 1 is another, wider drawing, which the owner does not like (T206).
  - A job draws the bar's end through one hour and one day, as it is and in four other ways (gh-52423270505).
- 2026-12-29T01:21Z The bar's end was drawn through 39 minutes and 24 hours, as it is and in four other ways (gh-52423270505).
  - Today the icons move at 28 of the 38 turns from 4:00 to 4:38 PM, at 13 of them by 1 pt or more, by 3 pt at most.
  - Recommended: the clock keeps the room of the widest time with as many figures, its words at the start of it. Only AM or PM still moves, and the room after the clock varies, by up to 10 pt at 1:11 PM.
  - The icons still move by 5 pt four times a day, when the hour gains or loses a figure.
  - Not drawn: the 24-hour clock, other languages, the minutes after 4:38.
- 2026-12-29T01:21Z checked: The proposal is with kit-coordinator: what moves today, in points, the ways to stop it, one recommended, with a picture before and after
- 2026-12-29T01:21Z blocked: Waits for the owner's choice of the way, which kit-coordinator puts with the bar's other questions
- 2026-12-29T01:22Z The coordinator chose the proposal's first way: the clock keeps the room of the widest time with as many figures, and its words begin at the start of that room. It is built for the desktop's 69th build, and the owner judges it as it runs.
  - The second choice, if the owner wants the clock's right edge straight: the font's own figures, each in a place of one width.
- 2026-12-29T01:22Z unblocked
- 2026-12-29T01:22Z The coordinator's answer: build the recommended way now, for the 69th, from the 68th's joint branch; the task stays open for the owner's look.
- 2026-12-29T01:28Z Built and pushed (kit/t2505-clock-width, d83cf28672), with the check of the bar and a canvas entry, "Menu bar: the clock through the minutes".
  - The room is as wide as the widest of the times that the day writes with as many figures, laid out with no height under the words. So no width is written down, and it goes with the font, the text's size and the language.
  - Only the bar of the desktop draws this clock. The lock screen has a clock of its own, with figures of one width already, and is as it was.
  - Two jobs check it, with three faults, and draw the hour's change and the 24-hour clock (gh-52425312737 on arm64, gh-52425331679 on x86_64).
- 2026-12-29T02:11Z The first two jobs are green on both processors, with every fault caught (gh-52425312737, gh-52425331679): the bar's check 90 passed and none failed, the icons' check 23 and none.
  - From 4:09 to 4:12 PM nothing at the bar's end moves. Without the room the clock's own line goes red, and the icons' case too as the minute turns within it.
  - In ten pairs of a language and formats no minute of the day is wider than the room.
  - Seen in that comparison: at ten, eleven and twelve o'clock the room was 3 pt wider than any time that exists. Repaired (45b438d9fd). The joint branch is merged in, and both jobs run again on that head (gh-52431085527, gh-52431102072).
- 2026-12-29T02:52Z Green on both processors with the narrower room, every fault caught (gh-52431085527, gh-52431102072). In ten pairs of a language and formats the room is at most 1.25 pt wider than the widest minute, and never narrower.
  - From 9:59 to 10:00 the bar moves by 5.5 pt, as the hour gains a figure.
  - Pictures of the minutes and of that hour are in the first of these runs: the folder twelve, and twentyfour for the 24-hour clock, korean and chinese for theirs.
  - The 69th's joint branch has come, and it changes how a time is written and what is in the bar. It is merged in (9f6ea93766), and the same checks run on that head, with the new menus of the app in front.
- 2026-12-29T03:29Z The same checks again on kit/t2505-clock-width 9f6ea93766, which has the 69th's code (menubar, app-icons, app-menus, column, bar-walk, typing-item, system-menu-key, menu-key, notices).
  - arm64, gh-52436371582: all green, 261 passed and none failed.
  - x86_64, gh-52436390780: all green but one line, typing-item.word (T1922's list of words). Every fault of the clock was caught on both.
  - Before the hand-in I look whether that line is the clock's doing: the part 12 times with the new clock and 12 times with the old one.
- 2026-12-29T04:17Z Handed in for the 69th: kit/t2505-clock-width 9f6ea93766.
  - The run on the red line typing-item.word, gh-52441298011 (x86_64), hit its limit of 45 minutes. Until then the part was green 12 of 12 with the new clock and 11 of 11 with the old one. The red did not come again, and its cause is not shown yet.
  - A repair of that check is on kit/t2505-word-check 8b02f3f128: it waits for the words of the list to go, and tells the values it judged. Its proof is running, gh-52447557448 (x86_64).
- 2026-12-29T04:19Z 9f6ea93766 is read and joined into the 69th by the coordinator. The repair of typing-item.word follows once its proof has ended; T1922's builder is told what changes in their check.
- 2026-12-29T04:24Z The piece is with the coordinator now: its author's session has ended, its runs go on, and the coordinator reads their results.
- 2026-12-29T04:31Z In the desktop's 69th build (kit/joint-69), which is being tested whole. It waits for that landing.
- 2026-12-29T06:04Z On main in 74d797e860 (the 69th joint branch); it comes to the test computer with the base's image 25.
- 2026-12-29T07:44Z assigned: kit-coordinator
