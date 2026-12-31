---
id: T606
title: Compositor and bar: a panel's camera housing and the kernel's capture indicator
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-31T04:36Z
blocked: T1068 is on main. Steps 1 and 2 follow step 1 of T985 (each fact kept with its screen), which touches the same files; the coordinator gives the word after the next batch. How the bar sits with a housing waits for the owner's answer.
waiting: the owner
preview: canvas kit/t606-steady: Menu bar: many menus (try); Menu bar: many menus
---

## Goal

The Mac coordinator's handoff, 2026-12-23 (its task T598): the kernel of the Apple Silicon variant reports, through standard Linux interfaces, two things the desktop must take into account, and a third is coming.

1. A built-in panel with a camera housing has a connector property that says whether the full panel is exposed (the housing cutting into the top edge) or only the area below it. The compositor chooses; the menu bar and the rounded desktop are laid out for the choice.

2. Built-in cameras and microphones say whether the kernel itself draws the capture indicator on the built-in panel. Where it does, the desktop draws no second indicator on that panel, and still draws its own on other displays.

3. A wide-gamut mode of the built-in panel, with the next kernel update (the desktop's color work: T529, T531).

Nothing here is specific to one maker in the compositor: it reads the standard properties, and a machine without them behaves as today.

Not started: placed after the menu bar's first version on the laptop. How the bar sits with a camera housing (beside it, or below it) is a design question for the owner, as a design round.

## Thread

- 2026-12-23T23:19Z agent, iteration 1: One question: does the menu bar sit beside the camera housing, or below it? The screen and the housing are made up.
  - Beside it (my pick): the bar is as tall as the housing's strip, and windows get the whole screen under it. Below it: nothing has to go around the housing, but windows lose the bar's height.
  - To try: the Menu bar switch first. Then Menus: Many, a light wallpaper, and the buttons Volume Up, Caps Lock and Next Song.
  - With many menus, those that do not fit go on after the housing. If they need more room, Wi-Fi goes first, then sound, then the battery; the clock stays. You may want another order.
  - Not drawn: if the menus are still too many after that, one last menu holds the rest.
  - Your turn: beside or below, and anything to change.
- 2026-12-26T11:22Z agent, iteration 2: Beside the housing, the bar is now exactly as tall as the housing, with no pixel under it. That is what you asked for in the now playing round.
  - Before, the bar was 2 points taller than the housing. The menus, the text's size and everything else are as they were.
  - To look at: the lower edge of the bar at the housing, with Housing on Outlined, on the dark and the light wallpaper.
  - Your turn: does the menu bar sit beside the housing (my pick) or below it, and is there anything to change?
- 2026-12-27T02:37Z owner: Yes. Matching the notch size is the right approach. We can tweak further when we test on reach hardware with notch like the M5 air.
  - For the "many" menus. If we still don't have enough space enough when overflowing on the other side, let's have an overflow menu.
  - We also need to design the "many" menus case when there's no notch, and its interaction with Now Playing.
- 2026-12-27T02:37Z agent, state: seen
- 2026-12-27T03:06Z agent, iteration 3: Many menus are drawn now, with a camera housing and without one, and there is an overflow menu.
  - Open "Menu bar: many menus" to see each case at once. In "Menu bar: many menus (try)", drag the slider to make the screen narrower.
  - No menu ever moves because of a song. Without a housing, the song keeps the middle while there is room. Then it sits beside the status icons, and then only its artwork and level are left.
  - If that is still too long, Wi-Fi goes first, then sound, then the battery. Then the song goes, and the last menus move into one menu at the end, under a double arrow. The clock always stays.
  - While a song is paused, it gives way before the icons do.
  - With a housing it is the same, but the menus go on after the housing and the song stays on its two sides.
  - Question 1: while a song plays, should its artwork stay longer than Wi-Fi, sound and the battery? My pick is yes, because the Control Center still has all three.
  - Question 2: is the double arrow right for the last menu? My pick is yes.
  - What this screen cannot show: how the bar looks beside a real housing. We look at that again on such a machine, as you said.
  - Your turn: the two questions, and anything to change.
- 2026-12-31T00:05Z owner: General logic is good. Now playing moves eratically when the number of menu items changes. That needs fixing.
- 2026-12-31T00:06Z agent, state: Read. Finding out why Now Playing jumps around when the number of menus changes, then repairing it.
- 2026-12-31T01:01Z agent, iteration 4: Now Playing moves once now, straight to its place, when the number of menus changes.
  - Before, each change drew the whole screen again: the song vanished, came back at the left edge and slid across the menus. You were right to call it erratic.
  - Try it: switch Menus between A Few and Many, with the song playing and paused, and drag the slider. The preview opens at 64%, so that the whole width fits beside this thread.
  - Measured picture by picture over 40 changes: no jump, no turning back, no moment without the song.
  - Going from few to many, the song still passes over the new menu titles for a moment, on its way to the right. It has a black backing now, so that the words do not mix.
  - your turn: Is the movement right now?
  - Should the song slide over the titles as it does here, or fade out and come back at its new place? (my pick: slide)
- 2026-12-31T04:36Z agent: You asked to merge the other task about menus without room (T2516) into this one: done, this is the one design now.
  - The mini version is here: with many menus the song moves beside the status icons, and with less room only its artwork and level stay there. The third row of "Menu bar: many menus" shows it.
  - What did not fit even then goes under the double arrow at the end.
  - your turn: Is the mini version right? And the open question from before: when the number of menus changes, should the song slide to its new place (my pick) or fade out and come back there?

## Done when

- [x] The short design, read by the coordinator: what the compositor reads, what it chooses by default, and what the bar and the rounded desktop are told
- [ ] The owner has settled how the bar sits with a camera housing, in a design round
- [ ] The compositor reads the housing property and the shell pieces lay out for it; a machine without it is unchanged; a check with a stand-in
- [ ] The capture indicator: none of ours on a panel where the kernel draws one, ours elsewhere; a check with a stand-in

## Log

- 2026-12-23T23:01Z assigned: t656-app-package
- 2026-12-23T23:01Z started
- 2026-12-23T23:05Z The short design is written and waits for the coordinator's reading: desktop/compositor/docs/proposals/camera-housing.md on kit/t606-housing. Nothing is built
  - Until the bar is laid out for a housing, the compositor asks for the area below it only; then for the whole panel, with the bar beside the housing. No window is ever under it.
  - Our capture indicator is left out only where the kernel says it draws its own, for that device and on that screen, and shows it. In every other case ours is drawn.
  - The interface was read in the kernel's public documentation. Nothing was tried on a panel with a housing.
  - The owner's question, beside the housing or below it, is in the page with a pick; it is not in the inbox.
- 2026-12-23T23:10Z checked: The short design, read by the coordinator: what the compositor reads, what it chooses by default, and what the bar and the rounded desktop are told
- 2026-12-23T23:10Z The coordinator has read and accepted the design (c136aa859); it goes into the sixth tree
  - The OS coordinator is asked what its monitor can pass on for each capture. Nothing waits for the answer yet.
  - The owner's question becomes a design round with pictures, drawn by the menu bar's agent.
  - Steps 1 and 2 of the page wait for T455, T972 and T1068, and for the coordinator's word.
- 2026-12-23T23:10Z blocked: Building waits for T455, T972 and T1068, which change the same files, then for the coordinator's word. The bar's place beside or below a housing waits for the design round.
- 2026-12-23T23:11Z The page is read and accepted by the coordinator (c136aa859), and goes in with the desktop's sixth joint tree. How the bar sits with the housing is drawn as a design round next, on kit/t606-bar.
- 2026-12-23T23:11Z checked: The short design, read by the coordinator: what the compositor reads, what it chooses by default, and what the bar and the rounded desktop are told
- 2026-12-23T23:11Z The design round on how the bar sits with a camera housing is started: kit/t606-bar, from main at f5c756ef4. Pictures go to the coordinator first.
- 2026-12-23T23:19Z The design round's entry is drawn: "Menu bar: with a camera housing (try)" on kit/t606-bar (3da628c93). The pictures are with the coordinator; it is not posted to the owner yet.
  - One switch moves one desktop's bar between beside the housing and below it. A few or many menus, and a dark or light wallpaper, are switches too; buttons show the volume, Caps Lock and the next song.
  - Checked: the type check, and the pictures looked at in light and dark. The 172 pictures of the 86 existing desktop entries are the same bytes as main's. Nothing pressed yet.
  - Open: a menu list that is still too long once every status item has given way.
- 2026-12-23T23:19Z preview: canvas kit/t606-bar: Menu bar: with a camera housing (try)
- 2026-12-23T23:20Z The design round is posted to the owner as iteration 1, after the coordinator looked at the pictures (kit/t606-bar, 3da628c93): the bar beside the housing (the pick) or below it.
  - For step 3, a case the library's MenuBar does not cover: a gap between two titles.
  - Smallest example: a bar 1480 pt wide whose middle, 594 to 886, is taken. The titles up to "Layer" fit before it; "Image" must start at 886.
  - MenuBar draws its titles side by side and takes no place for one. The prototype puts the space inside the title after the gap (useBarRoom.ts, TitlePlace in desktop.tsx).
  - The cost, read in the code and not tried: that space belongs to the title, so with a menu open the pointer over the gap opens its menu.
  - It blocks nothing until the real bar is laid out for a housing.
- 2026-12-23T23:31Z The OS coordinator's answer on the capture monitor, which is decided and not built (T114): both points go into its design
  - For each capture it passes on what the device's own file says: kernel, none, no such file or not read; and again when it changes.
  - For a device made by software it names the real devices that the media service's graph shows at that moment. Where a program breaks that chain the answer is 'not known', and then ours is drawn, as the page has it.
- 2026-12-24T02:26Z The page is on main in afaaf9582.
- 2026-12-24T05:22Z blocked: T1068 is on main. Steps 1 and 2 follow step 1 of T985 (each fact kept with its screen), which touches the same files; the coordinator gives the word after the next batch. How the bar sits with a housing waits for the owner's answer.
- 2026-12-26T11:16Z The owner, in T555's thread, 2026-12-26T11:06Z: "Let's align the height of the menu bar exactly to the notch height. Not sure we need to waste extra pixels under it."
  - So the bar is exactly as tall as the housing wherever a screen has one, on the real desktop too.
- 2026-12-26T11:18Z The entry's bar beside the housing is now exactly as tall as the housing: 34 pt, where it was 36 with 2 under the housing. On kit/t606-bar-height, on top of kit/t606-bar.
  - Nothing else in the entry changed. Its pictures are being made; then it is posted in the thread and the preview opens this branch.
- 2026-12-26T11:22Z preview: canvas kit/t606-bar-height: Menu bar: with a camera housing (try)
- 2026-12-26T11:22Z Posted to the owner as iteration 2: beside the housing, the bar is exactly as tall as the housing (kit/t606-bar-height, 56c5f64c8). The preview opens this branch.
  - Pictures looked at: beside it on the dark wallpaper, beside it with many menus on the light one, and below it. Types pass (gh-51940104007, arm64). Nothing was pressed, and the preview's window was not opened.
- 2026-12-26T11:47Z The design page says it too: the bar is exactly as tall as the housing, and 28 points where a housing is shorter. 92297e8d8 on kit/t606-housing-height, Markdown only, for the coordinator to take.
- 2026-12-26T15:55Z The housing's height, place and the panel's corner radii can be read from the base already, in whole panel pixels (T598, the Mac coordinator). The desktop's half is to read it at start and use it for the bar's height, by the same rule as T555.
- 2026-12-27T02:38Z The owner on iteration 2, in the thread, 2026-12-27T02:37Z:
  - "Yes. Matching the notch size is the right approach. We can tweak further when we test on [real] hardware [...]."
  - "For the 'many' menus. If we still don't have enough space enough when overflowing on the other side, let's have an overflow menu."
  - "We also need to design the 'many' menus case when there's no notch, and its interaction with Now Playing."
  - Settled: the bar sits beside the housing and is exactly as tall as it.
  - To draw in iteration 3: the overflow menu, and many menus on a bar with no housing while a song plays.
  - It is drawn on kit/t606-bar, on top of iteration 2 (56c5f64c8).
- 2026-12-27T02:46Z Iteration 3 is drawn and pushed to kit/t606-bar (68ba3a312), with main merged in
  - Two entries: "Menu bar: many menus" shows each case at once; "Menu bar: many menus (try)" is one screen with a slider for its width.
  - Type check passes; the pictures are looked at in light and dark, the open last menu and the song's panel among them.
  - A press check of the live entry is started on a hosted machine; the iteration is posted after it.
- 2026-12-27T03:01Z The live entry was pressed on a hosted machine (gh-52046720998, 68ba3a312): every step passed, and its readings showed two faults no step asked about. Both are corrected in db1c57bbd
  - At some widths the song came back beside the last menu, and the battery came back where the song had gone. Now what has given way stays away as the bar gets narrower.
  - The room was sometimes worked out from the bar as it stood a moment before, and then too many menus went into the last one. The clock is now measured itself. Provoked on purpose, the old code was wrong in 9 of 12 pictures, the new one in none of 12.
  - The 164 pictures of the 82 older desktop entries are the same bytes as before.
  - The press check runs again on the new head (gh-52047835959); the iteration is posted when it is read.
- 2026-12-27T03:06Z preview: canvas kit/t606-bar: Menu bar: many menus (try); Menu bar: many menus
- 2026-12-27T03:06Z Posted to the owner as iteration 3 (kit/t606-bar, db1c57bbd): the overflow menu, and many menus without a housing while a song plays
  - The preview opens "Menu bar: many menus (try)" and "Menu bar: many menus" on this branch.
  - The press check on this head passes, 28 of 28 (gh-52047835959): the last menu and a menu in it, the song's panel among the titles, the slider down and back, and what is shown at seven widths.
  - Pressed without a housing only; with one, the pictures were looked at. The preview's window was not opened.
  - Two questions wait for the owner: whether a playing song's artwork stays longer than the status icons, and the double arrow.
- 2026-12-27T03:06Z Correction to the entry above: the press check has 32 steps, not 28; all 32 pass.
- 2026-12-31T00:06Z The owner, in the thread, 2026-12-31T00:05Z: "General logic is good. Now playing moves eratically when the number of menu items changes. That needs fixing."
  - So the order in which things give way stays as drawn. The place of Now Playing is repaired.
- 2026-12-31T00:06Z Now Playing repair started: branch kit/t606-steady from main, this round's prototype files brought over (kit/t606-bar is 4,000 commits behind).
- 2026-12-31T00:21Z Measured on a hosted runner (old code): every change of the menus takes the song away (about 4 frames), then brings it back at the screen's start and slides it across to its place; after many menus the bar also shows a frame of all titles at once. Cause: the entry remounts the whole screen on a menu change, and the layout is found in steps. Repair in progress.
- 2026-12-31T00:46Z preview: canvas kit/t606-steady: Menu bar: many menus (try); Menu bar: many menus
- 2026-12-31T00:49Z Repaired on kit/t606-steady (fa73fcf9ed): the song goes to its new place once, in one direction, never vanishing; on a hosted runner 40 menu changes: old code 10 with two moves and a turn, 187 wrong song frames; new code none. The preview now opens this branch. Running the prototypes' behaviour tests and the workspace tests.
- 2026-12-31T01:00Z Checks on fa73fcf9ed: the prototypes' behaviour tests pass on a hosted runner (362 checks, the new bar_room.py among them); types and structure checks pass. The workspace tests stop at one failure outside this change (packages/system, the copy of the base's interface file). Not tried on macOS. Ready for the coordinator to read; nothing posted to the owner.
- 2026-12-31T04:36Z T2516's design of titles that have no room is merged into this one, by the owner's word there (2026-12-31T04:35Z): what plays gets a mini version beside the status icons, as this task has it. The coordinator looked at the entry's eight cases; the third shows it. The owner is asked to review
