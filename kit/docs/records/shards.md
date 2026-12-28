# How the behaviour shards came about

Moved from [the page of the checks](../ci.md#the-behaviour-shards) (T2268). The numbers of shards
are those of the day each was written; a part's shard is the one its file names. A new measurement
of a part or of the shards goes at the end of this page.

Measured on 2026-12-17 (arm64; the unsplit job of runs on `main` before the split, and run
50174410524 after):

| Part | Time in one job | Shard |
| --- | --- | --- |
| `main` (the main test app: controls, menus, rings) | about 150 s | 1 |
| `menus` (until T125 `menus24`, the menus again at 24 pt rows; now the menu bar, the select, the one row size and the tooltip), `desktop` | about 33 s and 35 s (`menus24`) | 1 (`menus`), 2 (`desktop`) |
| `tables` | about 30 s | 1 |
| `prototypes` | 92 to 96 s; 278 to 299 s on 2026-12-26 (hosted), 226 s since T1640 the same day; its limit 420 | 1; 6 now |
| `settled`, `prototypes-settled` | 33 s and 40 s | 2 (`settled`, since T418), 1 |
| `lists` (54 of its 111 checks glide, about 4.3 s each) | 259 to 290 s; 308 s on 2026-12-18 | 2 |
| `caret` (the caret's height, from T048) | 24 s | 2 |
| `switch` (the switch thumb's curve, frame by frame, from T147) | about 35 s, estimated; 28 s on 2026-12-22 | 3 (since T418) |
| `fade` (the scroll fade's length and edges, from T149 and T167) | not measured yet | 2 |
| `min-prop` (the smallest size a window gives itself, T439) | 11 (hosted, arm64) | 4 |
| `kept-size` (a window opens at the size the person left it, T565) | 21 (hosted, arm64) | 2 |
| `list-ends` (a list keeps its end when its window's width and height change in one step, T307; needs the renderer patch) | 21 to 26 (hosted, arm64) | 1 |
| `canvas-pan` (a content-sized entry pans, from T159) | not measured yet | 2 |
| `blur` | 24 to 28 s | 2 |
| `pinch` (a touchpad's pinch reaches `onZoom`, T1025) | not measured yet | 2 |
| `dialogs` (a dialog's control sizes and its one-line title, T286) | not measured yet | 2 |
| `patches` (checks that prove a renderer patch nothing else sees, T042: `patches.present-confirmed`, and `patches.layer-only` with our compositor) | not measured yet | 2 |
| `range` (a list at rest tells its app no range, T471) | 32 s on arm64, 2026-12-22 | 3 |
| `bar-center` (the bar's middle as one system: the overlay's pill and the now-playing panel, the title change frame by frame, T194) | 12 s on the remote machine, 2026-12-22, its test app built with the prototypes' | 1 |
| `tasks`, `worker` | 57 s and 42 s | 1 |

Each of those times held 10 s per app started, the whole timeout of a wait for a socket that
only the demo app opens (`tests/lib/kitapp.py`, `wait_sockets`): 140 s of the components suite.
That wait now ends as soon as the app's own sockets are there. After the split, the shards'
suites take 3m02s, 4m25s (lists alone is most of it) and 3m33s, and their jobs 3m46s to 6m04s
with the container's setup (five runs); the check 5 to 11 s. With `caret` added and the shards
re-evened (run 50192056839, 2026-12-18): suites 3m28s (shard 1), 5m06s (shard 2, `lists`
alone) and 3m42s (shard 3), jobs 4m11s to 5m50s on arm64.

Two shards since T152 (2026-12-18), to free a runner per architecture while runners were the
limit: `menus` and the rest of shard 1 above with the old shard 3 in one job (shard 1), and
`lists` with `desktop`, `caret` and `blur` (shard 2). Merging shards 1 and 3 as they were made a
job of 9m30s against conformance's 8m21s, a run 1.1 minutes longer (run 50242687364); moving
`desktop`, `caret` and `blur` to the lists shard evened it: shard 1 8m12s, shard 2 6m00s,
conformance 7m48s, and the run's last arm64 result was still conformance's (run 50244709457).
Shard 1 is within seconds of conformance, so a part that grows there lengthens the run.

Four shards since T436 (2026-12-22), below; three from T359 (2026-12-21) until then. Shard 2 had grown to 29 parts and a job of about 21
minutes, against conformance's 12. That made it the last arm64 result of every run, by about 9
minutes. Its parts' times, from behaviour-2 (arm64) of `main`'s run 50842047245 (stage 1225 s;
a part's time is from the last line of the part before it to its own last line, so a few
seconds either way; x86_64 gives the same order):

| Part | Seconds | Shard since T359 |
| --- | --- | --- |
| `lists` | 280 | 2 |
| `caret` (the caret's height and the selection's shape) | 272; about 155 after T359 (below) | 3 |
| `windows` (window motion, in a headless canvas) | 131 | 2 |
| `motion-set` | 117 | 2 |
| `desktop` (with the builds and the session's start) | 71 | 3 |
| `fade` | 56 | 3 |
| `animated-number` | 50 | 3 |
| `canvas-reload` | 46 | 3 |
| `cross-fade`, `canvas-pan`, `table-columns` | 28, 26, 25 | 3 |
| `focus-at-start`, `switch` | 19, 18 | 2 |
| `shell-appearance`, `painter`, `shape`, `min-size`, `shell` | 13, 12, 11, 11, 10 | 3, 2, 2, 3, 3 |
| `prototype-windows`, `blur`, `inline-text`, `truncate-fade`, `edge-fade` | 8, 8, 4, 4, 2 | 3 |
| `assistive`, `images`, `pictures`, `dialogs`, `spelling`, `patches` | 1 or 2 each | 3, except `patches` (2) |
| `template` (the template app, then an app made from it by `kit-react create`, built and checked; T244, added after the measure) | about 15 on the remote machine | 3 |
| `launcher-pools` (the two scripts that start an installed app limit its memory pools to two, and no program it starts is handed the limit; T522, added after the measure) | about 30, most of it one build of its own app | 4 |
| `start-failures` (a start that cannot load its app ends at once, and the launcher bundled into one file as the image has it starts an app; T384, added after the measure; an app that fails around its first frame, T306) | about 12 on the remote machine (5 of them working starts left running); 15 on a hosted arm64 runner with T306's cases (6 of them one that must go on) | 4 |
| `initial-selection` (a text field that opens with part of its text selected, typed into; T639, added after the measure) | 9 on the remote machine | 3 |
| `given-selection` (the arrows in a list whose selection its app gives; T763, added after the measure) | 9 on the remote machine | 3 |
| `field-caret` (where a field's caret is, told and asked, and a long text opened where it was; T791, added after the measure) | 10 | 3 |
| `shorter-field` (a field that gets shorter keeps its caret's line in view, on both painters; T900, added after the measure) | 22 on a hosted runner | 3 |
| `text-foot` (a press and a drag in the empty foot of a text area; T901, added after the measure) | 17 on a hosted runner | 3 |
| `soft-hyphens` (a line that ends at a soft hyphen shows a hyphen; T958, added after the measure) | 8 on a hosted runner | 3 |
| `menu-ring` (no focus ring around a menu or a web view's surface after a key press, by pictures; T697, added after the measure) | about 25, by its waits | 3 |
| `unseen-exit` (what a stalled frame carried past its blank start still leaves, and what has no ink goes at once; T442, added after the measure) | 37 on a hosted runner, its session's start and its app's build included | 2 |
| `menu-exit` (how a closed menu leaves, and what the next press and key reach; T760, added after the measure) | about 40 in the workflow's arm64 job | 5 |
| `live-query` (one click drawn whole in the next frame by every live query that reads it, T396, added after the measure) | 14 on the remote machine, the suite's builds of the test apps included | 3 |
| `truncate-middle` (a name cut in its middle against every cut that could have been made, and the tooltip that shows it whole; T861, added after the measure) | 13 (run 51375305570) | 3 |
| `cut-text-layout` (the control that shows a cut name whole changes nothing in the layout around it, in boxes and in popovers; T957, added after the measure) | 8 (job gh-51408042647) | 4 |
| `new-emoji` (the characters new in Emoji 18.0 drawn from an emoji font the check makes; T652, added after the measure) | under 1 (job gh-51395286688) | 4 |
| `emoji-layers` (an emoji of colored layers keeps its colors at soft edges, on white and on black; T945, added after the measure) | 1 (job gh-51398234970) | 4 |
| `emoji-size` (emoji larger than small text, as the Mac draws them, with the line, the caret and the selection unchanged; T131, added after the measure) | 3 (job gh-52045525758) | 4 |
| `older-bundle` (an app built as its interface was first published, on today's framework, and four copies spoiled on purpose; T427, added after the measure) | 28 (job gh-51419972221) | 4 |
| `canvas-focus` (the window of a task's preview: a menu for more than three pages, and which page it opens on; T1616, added after the measure) | 21 on a hosted runner | 5 |

Shard 2 then held about 590 s of parts and shard 3 about 520 s. Both came in under conformance once
each job's set-up (about a minute) was added.

Evened again on 2026-12-22 (T418), when the cuts to conformance and the pictures had made the
shards the last jobs of a run: shard 1 was 12m04s and ended runs, against 10m10s and 10m34s
(run 50971817578). `switch` (28 s) went to shard 3 and `settled` (33 s) to shard 2; moving
`tasks` (1m29s) to shard 2 instead overshot (shard 2 12m16s, run 50975446325). After it: 12m20s,
10m56s and 10m54s (run 50980006574), on a runner about 1.2 times slower than the first; shard 1
stays the longest by about a minute. Of its parts only `worker` (23 s) moves without
overshooting another shard, for about 20 s; the rest is `main`, `menus` and `tables` in one
process (behaviour.py), `prototypes`, `prototypes-settled` and `tasks` (1m29s). A new part then
went in shard 3, or in 2 if it needed the compositor. The parts that came to `main` meanwhile were
placed by their times in `main`'s run 50980107498: `flick` (12 s) and `window-size` (4 s), which
need the compositor, in shard 2; `start-failures` (6 s) and `live-query` (3 s) in shard 3.
`back-to-back` (T440: two presses back to back, by the inspect interface and by real input) took
36 s in behaviour-3 (arm64) of run 51002286077, from the last line of `live-query` to its own
last line, and is in shard 3.
`closing` (T432: what runs as an app's process ends, 14 short app starts) needs the compositor
too and is in shard 2: about 2 s in run 50991951164.
`see-through-start` (T766: a see-through window's first frame, 16 short app starts) needs the
compositor too and is in shard 2; it takes 1 s on the remote machine.
`image-fonts` (T371: the fallback for each script drawn against the image's own fonts) is in
shard 2 since T436 (it was in 3), and the workflow's fonts step goes with it: the step reads the
shard from the part's own file, `parts/225-image-fonts.sh`. It takes 16 s on the remote machine. Its job also fetches the fonts before the container starts
(see ["What is carried, and where"](../ci.md#what-is-carried-and-where)). Reading them from the registry, the first time a digest is
seen, took 90 s on arm64 (run 51010311369), when behaviour-3 took 12m44s.

Four shards since T436 (2026-12-22). With the cuts of T418 to conformance and the pictures, the
three shards had become the last jobs of a run: 12m32s, 10m59s and 10m43s (run 50982065061),
about 33 minutes of work against a build of about 4. `behaviour.sh` now prints each part's own
time (`behaviour.sh: part NAME took N s`), and the shards are evened by those lines. The first
split, from estimates, left shard 3 at 12m13s (`prototypes` took 259 s, not the 95 s of
2026-12-17) and shard 1 at 6m46s (run 50985413477); `windows` then went to shard 1 and
`animated-number` to shard 4. The parts' times in that run (arm64, seconds):

| Shard | Parts and their times | Sum |
| --- | --- | --- |
| 1 | `main`, `menus`, `tables` (one process) 291, `windows` 142, `prototypes-settled` 21, `shell` 14, then `worker` 24 | 492 |
| 2 | `lists` 310, `canvas-pan` 27, `focus-at-start` 20, `switch` 19, `cross-fade` 18, `settled` 17, `painter` 14, `window-size` 12, `flick` 12, `shape` 10, `scroll-points` 6, `session-start` 3, `patches` 1 | 469 |
| 3 | `prototypes` 259, `motion-set` 118, `shell-appearance` 15, then `tasks` 88 | 480 |
| 4 | `caret` 156, `animated-number` 63, `desktop` 56, `fade` 53, `canvas-reload` 50, `assistive` 26, `table-columns` 22, `pseudo-entries` 21, `fallback-fonts` 15, `min-size` 10, `template` 9, `blur` 9 (last), and twelve parts of 1 to 7 s | 520 |

`caret` is longer since T909 by its run between the whole scales: 39 s on a hosted arm64 runner
(gh-51393706331), so shard 4 comes to about 560 s until the parts are evened again.

Four parts came after that run, each in the shard with room for it: `shell-feed` (T431, 5 s) in
shard 1, `closing` (T432, under our compositor, 3 s) and `image-fonts` (T371, 16 s on the remote
machine, with the fonts' fetch) in shard 2, `back-to-back` (T440, 36 s) in shard 3.
`commands` (T094: two panels, each a focus scope, driven with real keys and the menu bar) took
about 5 s in behaviour-3 (arm64) of run 51022116794, from the last line of `live-query` to its
own last line, with its test app built before the session; it is in shard 1, the shortest
without the compositor (9m27s, against 2's 9m09s plus `image-fonts` and the fonts' fetch).
`input-at-once` (T908: keys and clicks while something moves, and what is typed fast in a long text)
took 28 s on a hosted arm64 runner (run gh-51399800080); it needs no compositor and is in shard 3.
`lifetime` (T486: an app that runs without a window, 15 short app starts, on sway and under our
compositor) needs the compositor and is in shard 2: 8 to 9 s in the workflow's container on the
remote machine (arm64), where `closing` took 2 s; 25 s there with T561's declared-size starts,
60 s (four runs, 20261222-194834-5665 and 20261222-195941-a21a) with T569's twenty-four early
closes, on sway and ours, each start holding its first render 1.5 s, and 85 to 86 s (two runs,
20261222-205837-e218) with main's memory checks and the start window's three checks (a first
render of nothing, a close while it loads, a start that wants no window). Its memory bound, 48 MB of private memory for
the kept process with no window, is set from that container's figures: 32.9 to 34.7 MB in three
runs (the test app, a window of 40 rows). The room, about 40 %, is for the x86_64 runner, whose
figure the first workflow run gives, and for the framework's own growth; what the bound is there
to catch is the allocator's pools coming back, which put the same process at about 88 MB.
Two cases of T541 open and close a heavier window many times, kept between, and read the memory
after two forced collections and the backend's release of free memory to the system.
`cycles`, a page of 1,000 buttons opened and closed 60 times, is judged where it has levelled
off (by the 20th close): what is in use grows within 2 MB from close 40 to 60, and the private
memory at the 60th close is within 34 MB of the windowless start's. Ten runs sat 20.1 to 24.1 MB
over the start; the reconciler keeping removed descendants (a leak at each close), 170 MB; the
core's node map kept (a fault that is bounded, so no growth), 47.1 to 50.8 MB. That last figure is from
before T581: the map's slots now hold a pointer and not the node, so a map kept empty is by its size
about 0.1 MB, and this case no longer sees it. `list-cycles`, a
list of 1,000 template rows opened and closed 30 times: what is in use at the 30th close within
2 MB of the tenth.

What is in use is the native allocations' bytes, by the allocator's own count, and the worker's
script heap (T696). Both cases judged the growth of private memory at first, and `list-cycles`
failed on 2026-12-23 at 4.3 MB over a room of 4 with nothing kept (run 51287451091): private memory
also counts free pages, held at one reading and given back at the other. The figures, in MB over
the 20 closes each case is judged on:

| | Private memory | In use |
| --- | --- | --- |
| `list-cycles`, 49 readings on the workflow's runners | 0.3 to 4.3 | 0.2 to 0.8 |
| `list-cycles`, ten runs on 2 processors and ten on 4 (20261223-090201-dc59) | 0.2 to 0.8 | 0.2 to 0.3 |
| `list-cycles`, each list's scratch tree kept, three runs | 17.8 to 19.8 | 17.9 to 18.0 |
| the same fault since a row's elements are small (T566), one run | 4.2 | 3.7 |
| `cycles`, 49 readings on the workflow's runners | -1.5 to 7.6 | -0.7 to 0.3 |
| `cycles`, ten runs on 2 processors and ten on 4 | -1.5 to 1.6 | -0.7 to 0.2 |
| `cycles`, the reconciler keeping removed descendants, three runs | 51.5 to 53.2 | 23.5 to 24.4 |

The room of 2 MB, 100 KB a close, is 2.5 times the worst good reading and 1.8 times under the smaller
fault (9 times before T566). So `list-cycles` also counts the scratch trees left, and there may be
none.

The private memory keeps a wide room of its own over the same 20 closes, 16 MB: twice the
most seen with nothing kept, it is there for memory mapped outside the allocator and the script
heap (a buffer a window, for one), which the count of what is in use does not see, from 0.8 MB a
close. `cycles`' bound over the start and `rest` are still on private memory alone. Both have the
room for the swing: over the start 10.8 to 21.3 MB of 34 in the same 49 readings, and `rest` -0.1
to 4.6 MB of 16. `rest` is there to judge what the machine holds, so in-use bytes would not do.

The cycles of the two cases take about 8 s and 3 s on the remote machine's container (4.0 s for 30
of the buttons' in T541's runs), and each settled read about 1 s more. `rest`, the buttons' page opened and closed 60
times read with no collection of the check's own, needs a collection at rest before each read and
the 60th close within 16 MB of the tenth: fourteen runs gave +2.4 to +9.2 MB; with the collection
off, +30.9 to +62.3 MB (ten runs), and with a full collection in its place, +25.5 to +61.2 MB
(seven).
`launches` (T486: launches that reach a running app, on the session bus of the shard's session)
took 8 s on the remote build machine's container, with its 22 checks (13 s before its waits were
cut; three pauses of 1.1 s remain, past the rate a caller is held to), and 13 s with T579's
`handoff` (20261222-220124-6333, 27 checks), 20 s with its signal and drain checks and main's
memory release at rest (20261222-222241-e04c, 31 checks), and 45 s with T558's 78
(20261222-233849-d2c8, its held ending's 1.5 s included; 52 s with 67 before the checks' hook shortened the quiet times of the
starts by the bus that refused, from 30 s to 2 s and 300 ms: KIT_QUIET_FOR_MS, the `test-hooks`
feature of the checks' build of the native module), and 71 s with T584's 94
(20261223-024038-fbce: its `serving` checks, 3 s of a root's look held by a hook, and the five
starts with no launch that wait their quiet time of 2 s), and 85 s with step 3's 101
(20261223-034546-1bc5: three more starts of the app, and opens whose paths a hook makes 1.5 s
slow to read), and 94 s with its review's 109 (20261223-041608-a460, 93 s with 4 processors:
four more starts by the bus, two of them waiting 1.5 s on such a path). It is in shard 2 beside `lifetime`, and needs no compositor: the bus is
the same under ours. The session sets `KIT_NEW_INSTANCE=test` (tests/lib/session.sh), so that
every other check's starts of one app are processes of their own; `launches` unsets it.

`scroll-into-view` (T779: an element brought into view, and the focus given to the first thing in one;
T1628: a padded area's padding kept in sight, `reveal_padding.py`)
takes 2 s on the remote machine (20261223-120712-8acf), beside its app's bundle, and is in shard 1.

`back-forward` (T548: the mouse's back and forward buttons as the app's Back and Forward) needs our
compositor and is in shard 2; without the binary it is UNJUDGED. Its script runs on macOS too (below).

`list-top` (T874: a list shown with one row first in view), `long-press` (T872: a press held still,
by a real pointer) and `scroll-place` (T549: scroll views that open where they were left; 3 s on a
hosted runner) are in shard 1.
`answering` (T662: an app whose code is stuck, loading, slow or ended, as our compositor finds it; its ping
waits 1.5 s there, not 3) took 28 s on a hosted arm64 runner (gh-51466206654), its two apps built. It
needs the compositor.

`description` (T544: an element's name and description, read from outside the app) takes 1 s on a hosted
runner (arm64, gh-51395234365), beside its app's bundle, and is in shard 4.
`blur-layers` (T1123: a blurred panel stays blurred in a group that fades, tilts or stretches) takes
4 to 6 s on a hosted runner (gh-51488955998), beside its app's bundle, and is in shard 4. It is drawn by the GPU painter
over the software driver.

`launch-token` (T511: a press in a bar brings an open app's window forward, and the same start without
the press's token does not; T773: so does a start by the app's id, `startApp`, running or not) took 7 s on the remote machine (20261223-085312-84dc), its own build of
the app included. It needs our compositor and is in shard 2; without the binary it is UNJUDGED.

`menubar` (T430: the menu bar as it ships, under sway, read from the display's pixels) took 14 s
in behaviour-1 (arm64) of run 51116298447, and 4 s on the remote machine; it is in shard 1
beside `shell` and `shell-feed`, for the same reason as `commands`. Since T555 it also checks the
volume over the system helper, which it takes from the build job (the shards' container has no
Rust); where cargo is and no helper was handed over (the remote machine, a developer's), its
build makes one, 10 to 11 s on the remote machine with the crates fetched; with neither, one FAIL
line, `menubar.system-helper`, says so.

`table-in-view`, `table-pictures` and `decoded-pixels` (T642: the rows in view a table reports, the
pictures in its rows, and pixels decoded elsewhere with what they cost) took 26 s, 6 s and 15 s on
the remote machine (20261223-065715-26d9 and 20261223-064723-66dd); they are in shard 1.

`overlay-surfaces` (T535: a menu at a small window's edge, in the window and in a popup of its
own, under our compositor on the CPU painter, 5 opens a path and the behaviors of each) took
30 s on the remote machine's container at 2 CPUs and at 4, with the compositor of T583 (run
20261223-021644-4db8; 61 s before it, when a dismissing press could need a second), and 39 s on a
hosted arm64 runner with its menus read over the accessibility bus (gh-51408385395); it needs the
compositor and is in shard 2. The backend's `overlay-surfaces` feature is built in by default,
its switch off but for this part's popup path; a module built without it makes both paths
UNJUDGED.

`shell-menus` (T879: menus out of a bar of the shell that never takes the keyboard, each way one can
end, from title to title, and the bar taken away and at another scale with one open; T535: the same
menu read over the accessibility bus, and no work done for a reader when there is none, counted) took
53 s on a hosted arm64 runner (gh-51408385395; 24 and 26 s before the reader's checks), before the cases
of a second surface (T808); it needs the compositor and is in shard 2.

`several-surfaces` (T808: two and five shell surfaces of one program, on sway and under our
compositor) took 26 s on a hosted arm64 runner (gh-51405107778). It is in shard 2, for the
compositor. `surface-gap` (T808: what the launcher and the lock screen do to the
bar's animation in the same program) took 19 s there; it needs no compositor and is in shard 3.

`launcher` (T972: the desktop's program with the bar and the launcher under our compositor, then the same
with a launcher that fails) took 63 s on a hosted arm64 runner (gh-51488872368). It is in shard 2, for
the compositor.

`surface-material` (T1068: the material of a shell surface, at scale 1 and 2: its corners, its shadow,
its opaque form, on a curve, closed and opened again, and shown by another surface) took 45 s on a
hosted arm64 runner (gh-51488872368). It needs the compositor.

`several-windows` (T820: an app of several windows, each with a size, a title, the keyboard, menus and
frames of its own, the app's first closed before the others; what a window tells of itself, one that
makes way for another, the window a launch goes to, and what a further one costs; on sway and under our
compositor, there also the material of two, T1068) took 45 s on a hosted arm64 runner (gh-51488872368).
In an earlier run (gh-51480080273) a second and a third window had their first frame 23 ms after they
were asked for, and took 1 and 3 MB of private memory (37 MB with the first). It needs the compositor.
What a further window does to the frames of the first is
`tests/bench/several_windows.sh`'s to say.

`may-confirm` (T949: a press or a key that came too early in its window confirms nothing, by the keyboard, the
pointer and assistive technology, and the second press of a double press that closes one window over another;
on sway and under our compositor) took 64 s on a hosted arm64 runner (gh-51510429254). It needs the
compositor and is in shard 2. `CONFIRM_MEASURE=1` measures how late the app reads a key.

`active-look` (T593: a window opened in front and behind, and its menu's keyboard taken by another
app's window, on sway and under our compositor) took 3 s in the workflow (run 51314909495); it needs
the compositor and is in shard 2.

`canvas-zoom` (T674: a zoomed page of each kind swiped to its four edges, and swiped while the zoom
still glides) took 120 s on the remote machine (20261223-080356-20c4; 153 s before it looked only
once at what the kinds of page share). Most of it is real swipes and the waits for the page to come
to rest. It needs no compositor and is in shard 3: shard 2, where `canvas-pan` is, already holds
`lifetime` and `launches`.

`desktop-look` (T810: our compositor with the wallpaper it draws, the menu bar, the windows' painter
and an app's window, light and dark, at scale 1 and 2) leaves its four pictures in the job's logs,
`desktop-look/<look>-<scale>.png`, to look at. It needs the compositor.

`dialog-height` and `checkbox-label` (T860, T870: dialogs in a window 360 points high, with real keys
through every choice, and labels too long for their row) took 35 s and 2 s on a hosted arm64 runner
(job gh-51377483246). They need no compositor and are in shard 4, the shortest.

`radio-tab` (T915: where Tab enters a radio group and a segmented control, and arrow keys pressed
faster than an app answers) took 13 s on a hosted arm64 runner (job gh-51385072108). It needs no
compositor and is in shard 4.

`lock-screen` (T310: the lock screen as the owner settled it: its one bar, the clock's roll frame by
frame, the field's dots until the answer, and signing in and locking again in the canvas's live
entry) took 35 s in behaviour-3 (arm64) of run 51369085283, its three test apps built with it. It
needs no compositor and is in shard 3. There is no GPU there, so it sees the gold's plain form.

`window-parent` (T1070: a window over another program's, on both painters under our compositor: its
first frame, a stuck app, an app or a window that goes, a desktop without the protocol, a second and a
third window of one app, and a file dialog used with real keys) took 71 s with a session of its own on a
hosted arm64 runner (job gh-51479750640), and 109 s on another one (gh-51481543624). On the first
machine it took 59 s without the app of several windows. In about 25 s of it an app answers nothing for
6 s, four times. It needs the compositor.

Each shard also builds the test apps and starts its session, about 25 s, before its first part.

What the fourth shard costs, measured on the shards of those runs: a job takes 19 to 21 s from
its start to the suite (the runner, the checkout, the artifacts, the container), and about 25 s
more for the test apps' builds and the session before its first check: about 45 s of runner
time a run on each architecture, two more jobs at once against the organization's limit of 60
(T424), and the wait for those runners when the limit is reached. What it saves: the longest
shard goes from about 12.5 minutes to about 9.5 (sums of 469 to 520 s, a job of about 9 to 10
minutes), so about 3 minutes off every verdict.

T359 also cut the caret checks' time without changing what they check. They had sent their
keys one call a key, each followed by a fixed 0.25 s: 408 keys in the selection's shape alone.
They now send each list of keys in one call, 30 ms apart, in the same order. On the remote
machine the part took 291.1 s before and 172.8 s after, with the same 84 PASS and no FAIL.

T1640 cut the prototypes' part the same way: of its 299 s, 229 were fixed waits, and starting all
its windows took 5. An input whose effect the check reads next now waits for the app instead
(`Answered` in `apps/prototypes/test/behaviour.py`):

- A frame asked for after the input is on the screen. The display system sends the app its input
  and the word that a frame was shown in order, so the input has been read by then.
- The app has answered it, nothing moves, and a second frame holds nothing newer.

An input after which something must not happen keeps the fixed wait, as only time can say that. So
does every recording of frames.

On a hosted runner (arm64) it took 299.8 s before and 225.5 to 226.0 s in three rounds after, with
the same 303 names, 298 PASS and 5 UNJUDGED in each. On the remote machine it took 270.8 s before
and 191 s after, with 303 PASS each time. On the hosted runner with every processor kept busy it
took 390.9 s before and 329.7 s after; there the fixed waits failed once (a key read before it had
arrived), and the new ones did not.

With eleven faults put into the apps, the same 34 checks fail in the old form and in the new one.

Measured and left as they are:

- `lists` waits 1.2 s after the app reports idle at the end of each glide, and that wait is
  needed. The inspect's idle returns before a glide has ended: in 46 of its 54 glide cases,
  frames were still drawn after it, up to about 830 ms later (remote machine, T359).
- `motion-set` sleeps a fixed 1.2 to 1.6 s after each change of set (about 27 s in all) so that
  the next motion starts from rest. Polling for rest instead would change how that start is
  judged, so it is not clearly the same check.
- `windows` spends about 50 s measuring its labels, one canvas edit a row, light and dark.
  Measuring every row in one edit would lay them out together, which is not the same
  measurement.

Splitting further does not shorten a run today: the conformance job (7m48s to 10m16s) is the
longest one, and a run is bounded by the build plus conformance. In conformance,
`canvas.sidebar-scroll` alone takes about 83 s in nearly every run, most of it waiting up to a
minute for the canvas to show its entry count; that is the next place to look.

A run on `main` is 25 jobs (a branch's 13 to 24, ["What runs where"](../ci.md#what-runs-where); 23 before T1247, 19 before T1127, 15 before the fourth shard, T436) and the organization runs 60 at once, shared with the OS workflows, so three
or four runs in flight fill it: at a busy moment on 2026-12-17 test jobs waited up to 4 minutes
for a runner after their build.

`quick-look-room` (T2324: the Quick Look panel in short and narrow windows, and at its own place where there
is room) took 4 s on a hosted arm64 runner (job gh-52250309521). It needs no compositor and is in shard
4, beside `quick-look`.

`sign-in` (T2398: the sign-in screen as the locked screen's program draws it, under our compositor) took 65 s
on a hosted arm64 runner in each of four rounds (job gh-52336767296; 48 to 49 s before its checks of the pointer,
of names and of a wait). It needs the compositor's binary and is in shard 10.
