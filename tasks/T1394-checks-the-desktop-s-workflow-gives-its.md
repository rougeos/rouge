---
id: T1394
title: Checks: the desktop's workflow gives its verdict in about 14 minutes, twice what our notes say
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-24
updated: 2026-12-29T02:29Z
---

## Goal

The workflow that checks the compositor runs in four parts side by side. Our notes promise a verdict in about 7 minutes.

The apps side read the last eight complete runs: the slowest part took 830 s from start to end in the middle case. The checks and the clean-up alone take 605 to 683 s; on one x86_64 machine the packages took another 138 s.

The compositor's checks have grown with what it does: about 5,400 on each processor type. Either there are more parts, or the steps that cost most are made shorter, or the packages come with the machine's image.

More parts mean more machines at once, and each pays for its own start. So measure first.

## Done when

- [x] Where the time of a part goes is measured on both processor types: the machine's packages, the build, each step, the clean-up
- [ ] The verdict comes in about 8 minutes from the start, or the page says what stands in the way and what lifting it would cost
- [ ] AGENTS.md, agents/ci.md and the workflow's page give the time that is measured then

## Log

- 2026-12-24T21:32Z To measure in the same review, on arm64 (from T426's measurements on a hosted runner): the C library reserves 2 MB pieces for each thread that allocates, and the compositor holds about 4 MB more for it than it uses. glibc.malloc.hugetlb=0 or one arena took it away there.
  - Our apps have had two arenas since T522; the compositor and the desktop's other services have not. The runner has glibc 2.43 and the image 2.44, so it is first read on an image.
- 2026-12-24T22:30Z From T1507's first reading on one of the two real machines, for the review: with a large translucent window of ours in front of an app that draws all the time, the desktop fell below the screen's rate, with the cheaper blur too. With a smaller one it holds it. To be measured with the size of the window as the only difference: the processor's part, the card's part, and what a blur at a smaller scale would give.
- 2026-12-25T06:20Z One more way for `first-size` to be red on a slow machine: main's run 51735010759, macOS 27, the case `late`.
  - The window waited its whole 150 ms, and the size was told 2 ms after that. The rule for "not judged" (T1111) covers a size told in time, or more than 50 ms late, and not this.
  - The app's own second render came 114 ms after its first, where 40 are asked for. So the machine was late at each step.
  - Seen once. To be counted with the others in this review, and the rule widened only with an argument.
- 2026-12-25T08:47Z For the review: the compositor's frame-time check (T586) knows a machine loaded by other programs, and not one that is slow by itself. On 2026-12-25 it failed on such a runner, 5.37 ms where 5.0 is allowed, with four free cores and no waiting (51750804543); the same code takes 1.1 ms elsewhere. The framework's canvas check measures the runner's own speed first; the same could be done here.
- 2026-12-26T16:07Z For this review, from T1714: without a graphics card a blurred entrance of a panel of 640 by 300 points takes 58 ms a frame at scale 1 and 227 ms at scale 2 on a hosted runner, so it has room for a few frames only.
  - To measure first: a notice, which is much smaller. To weigh then: whether the software painter leaves the blur out of an entrance and only fades and scales.
- 2026-12-27T03:30Z For the review: the Tasks app runs git three times, one after the other, before it draws its first picture (seen while looking for T1887's cause). Starting them after the first picture, or side by side, would show the window sooner. Not measured yet.
- 2026-12-27T10:12Z From the level bars' work (T1614): with empty caches the first change of song in the menu bar stalls while the drawing code is compiled for its first use. Seen on hosted machines that draw in software, on main without that change; a check of the item's width passes only because an earlier one has filled the caches. To look at in the review: what a person sees at the first use after an installation or an update, on a real card, and whether the common draws can be prepared while nothing waits for them.
- 2026-12-27T10:59Z Measured for the review, from the fortieth version's two whole runs (desktop 52090795296, kit 52090782158):
  - The desktop's verdict takes 24 minutes from the start, not the 15 that our notes give. The slowest part took 1,434 s.
  - In each of its eight parts the check itself takes 1,016 to 1,128 s, the build 88 to 179 s, the packages 16 to 134 s. The unit tests and clippy, in part 1 alone, take 90 to 106 s more.
  - The framework's verdict takes 26 minutes: the build and its hand-over 280 to 320 s, then the slowest of six behaviour parts, 1,254 s. The parts lie between 904 and 1,254 s.
  - So the checks' own steps are the time, not the set-up. To weigh: build the compositor once for a processor type and hand it to more and shorter parts (it is built four times today), and the parts of both workflows cut again by measured times.
- 2026-12-27T11:33Z The job "autocorrect floors" went red twice because the server of its two dictionaries answered "unavailable" for a moment, and it asked again only once, after a second. From the forty-first version on it asks for a minute.
- 2026-12-27T11:34Z Counted for the review: os.window.submenu on macOS was red once (main's run 52096417118: a submenu did not open within the wait, on macOS 26). The same job repeated is green, macOS 27 in the same run was green, and so were 264 kept runs before it. If it comes back, it gets a task of its own.
- 2026-12-27T16:02Z Measured for the review, step by step, from the desktop's run 52128474344 (all 256 steps with both renderers, on both processor types):
  - The steps take 4,350 s on one processor type. They run one after the other in each of four parts, so the slowest part cannot be under 1,090 s. That is the whole answer to "why 24 minutes".
  - Of that time 30 % is fixed sleeps, 18 % the pauses between two looks at something awaited, 9 % the decoding of pictures.
  - One step, `modes`, sleeps 150 s of its 275 s. It waits 0.2 s after nearly every press. `glides`, `material_move` and `cursor_pictures` sleep another 220 s together.
  - Eight parts of the same steps would take 545 s each, ten 435 s. Each part builds the compositor for itself today, 90 to 180 s.
  - The proposal: build once for a processor type and hand it on, eight parts, and the sleeps of the four worst steps replaced by waiting until the compositor is at rest. Expected: a verdict in 11 to 12 minutes.
- 2026-12-27T17:45Z T2128 measured: the desktop's verdict is 13 to 15 minutes from 23 (runs 52142566336, 52139609414, 52145199835). What stands before 8 minutes: the build (3 min) and 570 s of steps a part at eight parts; the fixed sleeps left are listed in T2128.
- 2026-12-27T23:04Z From T1864 (the sound output read through the desktop's database): the first change after start costs 2 ms more, one in about 300 later ones 3 ms more.
- 2026-12-28T08:31Z For the review, counted over the 200 newest runs of all areas (06:47 to 08:30 UTC on 2026-12-28):
  - The desktop's verdict takes 14 minutes in the middle case, 17 at most; the framework's 19 on a branch, 22 at most. On main the framework's took 40 to 48 from its order, because each waits for the one before it.
  - Of 129 trial jobs that ended, 62 ended red, after 6 minutes in the middle case. Why is not counted yet: a fault found, a check that was wrong, or a script or a compile error that says nothing. That last kind is the one to make cheaper, so it comes first in the review.
- 2026-12-28T23:09Z assigned: t061-frost
- 2026-12-28T23:09Z started
- 2026-12-28T23:09Z Begun as this week's performance review of our checks, on the coordinator's order (#17528).
  - First a measurement and a table, nothing changed: the joint tree of the 67th, desktop run 52404589084 and kit run 52405068224, both processor types, the waits for a machine apart from the work.
  - Then the three changes that would save most, for the coordinator's word.
- 2026-12-28T23:18Z Read so far, from the 45 newest finished runs of each workflow (2026-12-28, 13:40 to 22:52 UTC); nothing is changed yet.
  - Waiting for a machine is no part of it: 5 s in the middle case, 6 s for 95 of 100 jobs on arm64, 3 s on x86_64.
  - The framework's ten behaviour shards have drifted apart. The longest is 341 s over an even share in the ten newest runs, 71 s in the oldest one read. Their sum grew by 28 % in the same nine hours, from 7,389 to 9,481 s.
  - After a new pin of the renderer each branch compiles it again: 535 s for the build and not 295, in 10 of 45 runs. An artifact of the same pin is looked for on main and on the branch itself only.
  - Of the desktop's 5,870 s of steps on one processor type, 1,765 s are fixed sleeps and 1,341 s pauses between two looks.
  - 12 of 36 red framework runs had no red line of their own, only lines that were red on three branches or more.
  - Going: the joint tree's two runs, and four trials on hosted runners of checks run side by side on one machine (gh-52406643360, gh-52406654852, gh-52406666758, gh-52406678946).
- 2026-12-29T00:14Z Measured on the joint tree of the 67th, and the table is with the coordinator (nothing changed yet).
  - Desktop 52404589084: verdict at 937 s on arm64, 1,080 s on x86_64. A part is 25 s of set-up and 768 s of checks; the build before it 126 s and 262 s.
  - Framework 52405068224: 2,031 s on arm64, 2,403 s on x86_64. The build 545 s, then behaviour-6 with 1,410 s of checks.
  - A machine is waited for 5 s.
  - The three changes that would save most:
  - Desktop, four slices at once on a machine: tried in 32 slices, the longest group took 208 s on both processor types, the processors 15 to 45 % busy (gh-52411082914, gh-52411092494, gh-52411115193, gh-52411137577). One round only, and the step with the card's pictures cannot run there.
  - Framework, the ten shards evened again: 436 s less, computed by shards.py and not run.
  - Framework, a compiled renderer of the same pin taken from any branch of ours: 240 s less a run; 6 of the last 11 cold arm64 builds had one to take.
  - Two or three framework shards at once are not ready: seven lines were red in company that are green in a whole run (gh-52411146359, gh-52411155940). A control of the two parts alone is going (gh-52415051292).
- 2026-12-29T00:14Z checked: Where the time of a part goes is measured on both processor types: the machine's packages, the build, each step, the clean-up
- 2026-12-29T00:27Z The coordinator decided on the table (#17668): the shards evened and git's limit for the 68th, the shared renderer build with a key that holds how it is built for the 68th, the desktop in four slices for the 69th after five rounds, then the job without a build.
  - Two or three framework shards on one machine: not done. The two parts that were red in company are green alone on the same kind of machine, twice each (gh-52415051292: assistive 18 checks, files-home 142). So it is the company, not the machine.
  - Branch kit/t1394-even, on the 68th's tree: a1963a645c (git gives up a silent connection after 30 s) and 29d73adf02 (the renderer's key and search). The shards follow when run 52412193045 has ended.
  - Branch kit/t1394-slices f9f02845a6: a part in four slices at once, a slice that ends early is red, the job with the virtual card cut in two. First round of five: 52416956135.
- 2026-12-29T00:40Z The ten behaviour shards are even again on `kit/t1394-even` edce66d806: 733 to 1368 s a shard become 928 or 929, by run 52412193045 of the 68th's tree.
  - The parts themselves take 9286 s now, against 6019 s when the ten were made two days ago (53 new parts 2403 s, the others 864 s longer).
  - Run 52418712197 is for its build job only (the artifact under the new key), and is stopped after it. `kit/t1394-key-trial` is a trial branch for the key, never to be merged.
- 2026-12-29T00:40Z The desktop in four slices, round 1 in the workflow's machines (52416956135, `kit/t1394-slices` f9f02845a6): red, 4 of 16 parts. Verdict after 449 s on arm64 and 514 s on x86_64.
  - Two causes: checks of a frame's cost are disturbed by the slices beside them (T431's corners on both types, 100 windows of 10 surfaces on x86_64); and one slice ended early in `between_people` (no `people` within 5 s, arm64), named and red as it should be. Repair before round 2.
- 2026-12-29T00:53Z The renderer's key, shown on one branch (`kit/t1394-key-trial`, never to be merged) against the artifact that `kit/t1394-even`'s build job made (run 52418712197, stopped after it):
  - a comment more in `build-addon.sh` keeps the key …d67d4e8eaef1, and that branch takes the other branch's artifact (gh-52420089603, 905 MB in 5.8 s);
  - one changed setting in the same script gives …cee91b840642, and none is found: a cold build (gh-52420366159, which ended red only because it then listed a folder that is not there).
  - `kit/t1394-even` edce66d806 is handed in for the 68th.
- 2026-12-29T00:56Z In kit/joint-68: `kit/t1394-even` edce66d806 (the coordinator, #17758). Asked for now, with no change yet: the twenty longest parts, which of them are new, and what to do about each kind.
  - Two hosted jobs run those parts with a measure of where their time goes (fixed pauses, waits, answers of the app, programs, processors).
  - The desktop's round 2 (52419208587, `kit/t1394-slices` 9999179751): red in 1 of 16 parts, `pinyin` with OpenGL on arm64. An app whose toolkit is not read within 100 ms is offered no text input, for as long as it runs; on a busy runner it took longer. The steps wait up to 5 s now (acc68c1eee), but for those that hold the reading up.
- 2026-12-29T01:32Z Both causes of an early end in the desktop's slices are found and repaired on `kit/t1394-slices` 81fd6d241b:
  - `between_people` (round 1): the check's stand-in for the account service looked at a connection with a peek that could wait up to 10 s, when another thread read the byte first; it let nobody in meanwhile. Three stops in 532 repeats, nine at once (gh-52418997327), all three with that cause; none in 248, four at once (gh-52418971178).
  - `pinyin` (round 2): the reading of what an app is built with took longer than its 100 ms. The same stop comes with each reading held up for 300 ms, and with the steps' own limit of 5 s the step passes (gh-52420770348: 964 checks green as it is).
  - A step that stops a run now prints the end of its compositors' logs.
  - Round 3 runs.
- 2026-12-29T01:58Z The twenty longest behaviour parts, in seconds, by run 52412193045 (arm64). Together 3639 of the 9286 s. "New" is one of the 53 parts that came in the last two days; five of the twenty are.
  - main with menus and tables 331, prototypes 282 (230 two days ago), lists 264, caret 233, zoom-jump 222 (new)
  - canvas-zoom 185, slow-press 184, windows 179 (was 116), lifetime 167, launches 166
  - dock 165 (new), kept-focus 159, lock 154 (new), questions 152 (new), item-edit 145 (new)
  - launcher 142 (was 95), back-to-back 137 (was 42), compositor-gone 133, motion-set 124, menubar 115
  - Where their time goes, measured in gh-52420998310 and gh-52421004627. Eighteen of them, 3344 s; windows and motion-set are written for Node and are not in these sums:
  - fixed pauses in the scripts: 1066 s
  - waits until something holds: 785 s
  - the check's own work, mostly pictures decoded in Python: 337 s (lock 106, main 61, dock 50)
  - answers of the app, mostly its whole tree: 295 s
  - a fixed pause after each key and click, from shared helpers: 293 s
  - other programs, mostly one gdbus process for each value read: 245 s (questions: 8118 of them)
  - waits until the app is at rest: 218 s
  - starts of apps and compositors: 105 s, of which compositor-gone 73
  - Rendering in software is not what holds them up: the apps used 1708 s of processor time in 3344 s on four processors, 13 %.
  - Why older parts grew: since T1893 the segmented control's selection moves, and a check that waits for rest waits for that. back-to-back went from 43 to 133 s, windows from 144 to 168 and prototypes from 230 to 283 with the landing of f2a40ee49d (runs 52292138649 and 52300777009), and none of the three scripts had changed for it.
  - What I would do, the best return first. The gains are estimates but where a run is named:
  - back-to-back asks for less motion, one line, as it checks the order of presses and not the motion: 90 s.
  - The shared pause after a key or a click ends when the app has answered: about 190 s, in every part that uses the helpers. A check that nothing happens keeps a pause of its own.
  - Fewer rounds on branches, all of them on main: slow-press 5 tries for 10, compositor-gone 10 rounds for 20, zoom-jump 20 random sequences for 40: about 180 s. It costs some chance to see a rare fault before it lands.
  - Pictures decoded by a library and not in Python: about 200 s. It needs one more package in the checks' container.
  - One lasting connection to the bus in place of a process for each value: about 110 s.
  - The app writes an answer in one piece; today each bracket and name is a write of its own. One line in the core: lists 251 to 197 s, prototypes 274 to 272 (gh-52426092706). canvas-zoom gained nothing and had one red line there, `zoom.fit-swipe-during-zoom`, which I have not read yet.
  - The other fixed pauses, script by script, only in main, lists, launches, questions and prototypes: about 230 s, and the slowest of these to do.
  - Not worth doing: sharing the starts of an app. All of them but compositor-gone's, which is about starting, are 32 s.
  - All of it together is about 1050 s, or 105 s a shard of ten.
- 2026-12-29T01:58Z `zoom.fit-swipe-during-zoom`, red once in the trial gh-52426092706, is read: the check asks the app twice between the press and the swipe, and on that runner both answers together outlasted the zoom, five times. It was green in the eleven runs that I have logs of. Nothing points at the one-piece answer, but one run does not rule it out either.
  - The desktop's rounds 3 (52425889766) and 4 (52427243822), `kit/t1394-slices`: each red in 1 of 16 parts, verdict after 458 to 473 s. Round 3: the panel at a button's release was looked for in the same instant, and it may wait 0.3 s for its picture. Round 4: a large window on its way must have five pictures, which is what a quiet machine gives. Both repaired (eb2d40efd4, 8cd5bde78c).
  - `between_people` after its repair: 588 repeats, nine at once, no stop (gh-52425914709; three in 532 before).
- 2026-12-29T01:59Z A correction to the list above: neither the pictures nor the bus needs a new package. The checks' container has Pillow and Python's GObject bindings already (`kit/tests/ci/setup-fedora.sh`). The pictures are decoded byte by byte in one shared function, `png_rows` in `kit/tests/lib/pixels.py`: one change there serves every part that uses it, with the old way kept for a Python without Pillow.
- 2026-12-29T02:04Z The coordinator's choices (#17862): fewer rounds on branches in three parts, yes, with limits; the order of the changes as proposed. Back-to-back's one line is on `kit/t1394-less-motion` 2c05c083cf and may go into the 68th; five runs on each processor type are under way.
  - The job without a build is written, `kit/t1394-nobuild` bb994ee1e6: `unit-first (arm64)` starts with the run and holds the types, the Python tests and 31 packages; `unit` keeps the five that need the native module.
  - The pause after a key or a click is written, `kit/t1394-parts` 70b36534cc: it ends when the input has reached the app and the app is at rest, and otherwise lasts as long as before. A first run of the 66 parts that use it is started.
- 2026-12-29T02:14Z The job without a build, first proof (gh-52429790286): `unit-first` takes 277 s from nothing, all 31 packages and the Python tests green. Put in and seen red: a package that needs the native module (stopped after its two minutes, "kit_node_host.node not found"), a package name that does not exist, a wrong type.
  - The other half was red: `unit` named its five packages from `kit/` and npm looks from the folder it runs in. Repaired in 98d45fa87e, proof under way in gh-52431513016.
  - A correction to the list of the twenty: `slow-press` makes 5 tries a case, not 10. On a branch it now makes 2, `compositor-gone` 10 of 20 and `zoom-jump` 15 of 40, and the lines say so (`kit/t1394-parts` 1f9dfe7c43).
- 2026-12-29T02:25Z Six slices at once, about half as much again as the workflow will have, on eb2d40efd4 (gh-52427200987, gh-52427220388, gh-52427239912): 31 runs of a part, and four more places whose timing left no room. Repaired in ea40e618bf:
  - `corners_any` read what lies behind a window's corner after the window was there; it now takes the color it read before.
  - `desktop_corners` took its picture as the lock said that it was open, a frame before that is seen.
  - The panel that comes back when an app does not open was looked for after 0.1 s; it is waited for.
  - `between_people` counted the words of a change from before the last answer to the one before it.
  - Beside them only `held_pictures`, which needs a virtual card that these machines lack.
  - Round 5 of the desktop runs on ea40e618bf (52432797182), and three more jobs with six slices beside it.
  - Back-to-back with less motion: 84 to 85 s in five runs on arm64, all green (gh-52429568293), so it gives 50 s and not the 90 I had estimated: with less motion the selection fades for 0.2 s, and each wait for rest waits for that.
- 2026-12-29T02:26Z Back-to-back with less motion is handed in for the 68th: `kit/t1394-less-motion` 456a7a2a32, base `kit/joint-68` fbe57815e5. Five runs on each processor type, 9 PASS each time, 84 to 85 s (gh-52429568293, gh-52429596586).
- 2026-12-29T02:28Z Back-to-back with less motion is in the desktop's 68th build (kit/joint-68 b7e88defef): 84 s a run where it took 133 to 137.
- 2026-12-29T02:28Z The job without a build is handed in for the 69th, after the slices: `kit/t1394-nobuild` 98d45fa87e, base `kit/joint-68` fbe57815e5. `unit` with its five packages takes 170 s where the whole suite takes 423, both green (gh-52431513016); `unit-first` 277 s. Not seen yet: the new job in the workflow itself.
- 2026-12-29T02:29Z The job without a build (kit/t1394-nobuild 98d45fa87e) is read by the coordinator, right: it runs exactly where the arm64 build runs, so no test is left out. For the desktop's 69th build.
- 2026-12-29T02:29Z Back-to-back is in `kit/joint-68` (b7e88defef). The job without a build is read and accepted for the 69th (#17937); the slices and the parts are to come as two branches, each with its own proof.
  - The pictures read by Pillow, first run (gh-52430621162): `lock` 154 to 92 s, `dock` 165 to 139, `kept-focus` 159 to 74 (with the shorter pauses). Two lines of `dock` were red: its check pressed as soon as anything of the dock was seen, and the slow reading of the picture had given the dock the time to arrive. It now waits until the dock is at rest (df256d8a6d).
  - So a faster reader can bring out such places in any part that looks at pictures, and all of those belong in the five runs too. The comparison of both readers did not run, by a fault in my script; it is started again (gh-52433478936).
