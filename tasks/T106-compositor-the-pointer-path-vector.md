---
id: T106
title: Compositor: the pointer path (vector cursors, animated by the renderer, standard cursors recognised)
status: done
owner: compositor agent
area: kit
created: 2026-12-18
updated: 2026-12-23T12:47Z
parent: T101
---

## Goal

D83 (owner, 2026-12-17): the compositor
- draws each cursor kind from its vector drawing at the display's scale,
- animates the busy cursors with the renderer at the display's rate,
- takes a kind by name from programs that use the cursor-shape protocol,
- recognises a standard cursor sent as pixels by programs that do not (how: Q98) and draws the vector one in its place,
- shows a program's own picture only when it is not a standard cursor,
- and always lets a program hide the pointer.

For when the shell's compositor is built (D66); not started. Before it: measure which toolkits rescale a theme's cursor bitmaps, which settles Q98.

## Choice

Cursors for programs that send pixels instead of naming a cursor (older toolkits, GTK3's old cursor names, every X11 program). You proposed a theme of colored squares that the compositor recognizes and replaces with our vector cursor.

Measured (GTK3, GTK4, Qt 6 and SDL3 against our compositor at 1, 1.5 and 2):
- Current toolkits name their cursor, and already get our vector set. Nothing to do there.
- A program that sends pixels shows, on today's image, a tiny blocky two-color arrow (10 by 16 pixels, half size on a 2x screen), because the image has no cursor theme.
- Nothing rescales a theme's pictures on the way: they arrive exact. So recognizing them works with real pictures too, and squares are not needed for it.
- With squares, any miss (an app container with its own theme copy, a size we did not ship) shows the person a colored square instead of a cursor.

Which way?

1. Our real cursors as a bitmap theme on the image (24, 36, 48, 72 px). No compositor change. Recognizing them to draw the vector one is added later, only if the blur at 1.5 or the spinner's rate bothers you
2. Real bitmaps, and recognition built right away (crisp at 1.5, spinners at the display's rate; a compositor change that needs both outside reviews)
3. Colored squares as first proposed, recognized and replaced

Lean: 1

## Answer

- 2026-12-21T23:36Z option 2: Real bitmaps, and recognition built right away (crisp at 1.5, spinners at the display's rate; a compositor change that needs both outside reviews)

## Done when

- [x] A measurement of what X11 programs and the common toolkits send for a themed cursor (exact pixels or rescaled), with Q98 put to the owner.
- [x] The compositor draws the standard kinds from the vector set at scale 1, 1.5 and 2, the busy cursors turning at the display's rate.
- [x] A program's bitmap of a standard cursor is replaced; a custom picture and a hidden pointer are honoured.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:17Z D84 (owner, 2026-12-17) bounds this task: whatever a program does with the pointer (hide, lock, confine), the action that returns to the desktop releases it (T107).
- 2026-12-21T23:14Z assigned: compositor agent
- 2026-12-21T23:14Z started
- 2026-12-21T23:14Z Started by the compositor agent, as the coordinator ordered (2026-12-21): first the measurement for Q98 (what X11 programs and the common toolkits send for a themed cursor: the theme's exact pixels, or rescaled), half a day at most; then a proposal for how the compositor draws the vector set, for the coordinator's ruling, before any building. Branch kit/t106-cursors when building starts.
- 2026-12-21T23:15Z Started 2026-12-21. The compositor agent's correction, accepted: most of the second item is on main since T312 (the vector set drawn by the painter at the output's scale, kinds taken by name, the compositor's own states, the busy cursors from the painter's sheet, a client's own surface drawn as it is, hidden honoured). What is left there is listed and closed small (scale 1.5, the spinner's rate, a stale README paragraph). The measurement is of Wayland clients without the cursor-shape protocol (no X11 program reaches our compositor before T346), then Q98 goes to the owner.
- 2026-12-21T23:26Z The measurement (item 1), in the build machine: gtk3 3.24.52, gtk4 4.22.5, Qt 6.11, SDL3 3.4.22 against our compositor, headless, at scale 1, 2 and 1.5.
  - With cursor-shape offered (as on the image today), all four send set_shape for the arrow and the text cursor, and no pixels: they get our set.
  - With cursor-shape hidden and the Adwaita theme: GTK3, Qt and SDL3 send exact theme frames (24 px; 48 px at scale 2 for Qt and SDL3, 36 px under a viewport at 1.5 for SDL3; GTK3 stays 24 px at buffer scale 1). GTK4 ignores themes and sends its own 32 px picture under a viewport.
  - With no theme (the image today): libwayland-cursor's built-in fallback, a 10x16 two-colour X11-style arrow and I-beam at buffer scale 1, so half-sized at scale 2; SDL3 at scale 2 squashes it to 5x5.
  - Source reading: nothing rescales theme frames (libwayland-cursor never; libXcursor only with XCURSOR_RESIZED, off by default, nearest neighbour). Xwayland copies the X cursor 1:1 and never uses cursor-shape.
  - Who still sends pixels: GTK3 for legacy names and before 3.24.49, GTK4 4.14 to 4.16, Qt before 6.6, SDL2 before 2.32, Chromium before M122 and Electron before 29, every X11 program, and any app's own bitmap cursor.
- 2026-12-21T23:26Z Item 2's gaps, on kit/t106-cursors (11a69472):
  - the cursors check runs at scale 1.5 too (pass on pixman and gles; its first failures were the check's own rounding, not the compositor);
  - the spinner cursor's rate check asks for 20 frames in 0.5 s at 60 Hz, where 10 were asked (25 to 27 seen);
  - the README's stale paragraph on the pointer is rewritten.
- 2026-12-21T23:26Z checked: A measurement of what X11 programs and the common toolkits send for a themed cursor (exact pixels or rescaled), with Q98 put to the owner.
- 2026-12-21T23:26Z Item 1 was ticked early: its measurement is done, but Q98 is not yet put to the owner. The coordinator puts it (the recommendation is in the report), so read the tick as half true until then.
- 2026-12-21T23:29Z asked: Cursors for programs that send pixels instead of naming a cursor (older toolkits, GTK3's old cursor names, every X11 program). You proposed a theme of colored squares that the compositor recognizes and replaces with our vector cursor. Measured (GTK3, GTK4, Qt 6 and SDL3 against our compositor at 1, 1.5 and 2): - Current toolkits name their cursor, and already get our vector set. Nothing to do there. - A program that sends pixels shows, on today's image, a tiny blocky two-color arrow (10 by 16 pixels, half size on a 2x screen), because the image has no cursor theme. - Nothing rescales a theme's pictures on the way: they arrive exact. So recognizing them works with real pictures too, and squares are not needed for it. - With squares, any miss (an app container with its own theme copy, a size we did not ship) shows the person a colored square instead of a cursor. Which way? (1: Our real cursors as a bitmap theme on the image (24, 36, 48, 72 px). No compositor change. Recognizing them to draw the vector one is added later, only if the blur at 1.5 or the spinner's rate bothers you; 2: Real bitmaps, and recognition built right away (crisp at 1.5, spinners at the display's rate; a compositor change that needs both outside reviews); 3: Colored squares as first proposed, recognized and replaced)
- 2026-12-21T23:29Z The compositor agent's measurement and recommendation, read by the coordinator with its pictures (today's case is a 10 by 16 two-colour arrow, blocky at scale 2). Q98 put to the owner with the recommendation: our real cursors as a bitmap theme on the image, recognition later if needed. The theme's files are installed by an image element, the base system's; its coordinator is told when the owner has answered. The three small gaps of the second item are on kit/t106-cursors (11a69472) and land on its desktop run.
- 2026-12-21T23:36Z answered: option 2 (Real bitmaps, and recognition built right away (crisp at 1.5, spinners at the display's rate; a compositor change that needs both outside reviews))
- 2026-12-21T23:38Z Owner, 2026-12-21, answering Q98: option 2, 'Real bitmaps, and recognition built right away (crisp at 1.5, spinners at the display's rate; a compositor change that needs both outside reviews)'. Recorded as D218 (main b9a6c486); Q98 is settled. The compositor agent builds the theme from our vector set and the recognition, checks first; both outside readers read the recognition before it merges; the theme's files reach the image through an element of the base system's.
- 2026-12-21T23:40Z Q98 answered by the owner: D218, the theme and the recognition both built now.
  - Design sent to the coordinator for its ruling before building:
  - the theme generated once by one tool from the SVGs and committed;
  - the compositor builds its table from the installed theme files at start;
  - recognition is the same as the client naming the shape;
  - shm only, bounded reads, no allocation.
- 2026-12-21T23:41Z The compositor agent's design for D218, ruled by the coordinator:
  - The theme's Xcursor files are generated once from the set's SVGs by one tool and committed (about 2 MB); the compositor keeps no table of its own and hashes the frames of the theme folder it is given at start, so what it recognizes is what ships. A manifest with each source's hash guards against the set changing without the theme.
  - Recognized means: one shm ARGB cursor surface whose size is one of the theme's, whose logical size and hot spot match the drawing's, and whose pixels hash (keyed at random per process) to a frame of the theme; it is then handled exactly as if the client had named that kind, which every client may already do. No allocation, a bounded read through the guarded pool, nothing granted.
  - Additions ruled: no failed start for a missing theme; a switch to turn recognition off on a running image; our own hot spot when recognized; what a person sees on each miss written down.
  - Two pushes: the theme with its check and the image's patch first (it alone replaces the blocky arrow), then the recognition, which waits for both outside readings.
- 2026-12-21T23:48Z The second item's three gaps are on main (the commit above): the check at scale 1.5 on both renderers, the busy cursor held to 20 frames in half a second at 60 Hz, the README's paragraph. Desktop run 50924955131 on 11a69472 read green by the coordinator, and the diff read (the check only; no compositor source changed).
- 2026-12-21T23:49Z Push 1 of D218 on kit/t106-recognize (b188f024): our cursor theme, rouge, in desktop/cursor-theme.
  - The 17 cursors at 24, 36, 48 and 72 px; the busy ones in 16 frames; 72 older and near names as links; 2.7 MB, committed.
  - Rendered by desktop/cursor-theme/theme.mjs with resvg in a build machine.
  - Its --check renders nothing and holds the sources and files to the manifest. Seen failing on a changed SVG, a changed file and a stray name; it runs first in the desktop workflow.
  - Proved with GTK3, Qt6 and SDL3 (cursor-shape hidden, the theme installed as the image would): all three send our frames.
  - The image patch (the theme's install, default/index.theme, XCURSOR_THEME and XCURSOR_SIZE in environment.d) went to the image agent, with a copy to the OS coordinator.
- 2026-12-22T00:13Z Push 2 of D218 on kit/t106-recognize (b46ea072, on a merge of main): the compositor recognizes a picture from our theme and draws our cursor of that kind.
  - --cursor-theme DIR; the table is built at start from the installed files, keyed SipHash; shm ARGB8888 of a frame's size only, copied once a commit inside Smithay's guard.
  - Exact size in points, hot spot within a point, drawn at our hot spot.
  - ROUGE_CURSOR_RECOGNITION=off; a missing theme recognizes nothing; each said once in the log. Debug target rouge_compositor::cursor_recognize.
  - Check cursor_pictures: 34 failures on pixman before recognition was consulted; passes on pixman and gles.
  - GTK3, Qt6 and SDL3 recognized at 1, 1.5 and 2 in the build machine.
  - Waits for the two outside readings before it merges.
- 2026-12-22T00:14Z The theme is on main (the commit above the board's next sync): desktop/cursor-theme, 17 cursors under 89 names at 24, 36, 48 and 72 pixels, 2.7 MB, with its manifest and the check that holds the committed files to their sources. Read by the coordinator: desktop run 50928856956 green on b188f024; the README and how the check works; the check run on the merged tree (PASS, 17 cursors, 89 names). The workflow's conflict with the two-job change was resolved by hand: the theme's check runs in the pixman job only. The OS coordinator's image patch follows through the image agent on the next pin.
- 2026-12-22T00:35Z Main's desktop run 50930896918 failed in bad_options (a refusal timed out at 10 s); fixed on kit/refuse-first 6a1b2a7b.
  - The cause read: the control path's check came after the renderer's start, which with no renderer given tries OpenGL ES first.
  - Timed on the remote machine: 1,100 runs of that invocation, up to 32 at once, all refused in under 100 ms; so the start is slow only sometimes (most likely a cold OpenGL ES start on a loaded runner, not proven).
  - The fix: the check now runs first in run(), before anything that can block, and again where the socket is bound.
  - The order is held by a new check line: at debug, the refused start logs nothing but the refusal. It failed on the old order (30 lines before the refusal) and passes on the new.
  - Clippy clean, 27 unit tests pass, and a valid control path still listens (mode 0600).
- 2026-12-22T00:37Z Recognition final: kit/t106-recognize 215f35ef (with main merged), desktop run 50933161722 green on pixman and gles.
  - Sent to the coordinator for the two outside readings; it does not merge before them.
  - The image agent was told to hold the --cursor-theme session line until the recognition is on main.
- 2026-12-22T00:39Z The recognition is final on kit/t106-recognize (215f35ef), desktop run 50933161722 green on both jobs. Both outside readings started by the coordinator at 00:39Z, each from an empty folder outside the repository, with the sources inside the prompt and the project's names stripped; the first lines of the first show its working folder is that empty folder and no instructions file was loaded. It merges only after both are read.
- 2026-12-22T00:45Z Owner, 2026-12-22, in conversation with the coordinator, after having chosen real bitmaps on 2026-12-21: 'I'm actually kind of changing my mind: unless we think there are cases where we wouldn't be able to match, having simple color squares would make it easier to debug when the cursor replacement is not working.'
  - The coordinator's answer: there are such cases, listed in docs/cursors.md ('Pictures from our theme'): a size we do not ship (a toolkit's own resize, or a viewport at a scale such as 1.25), a frame with any pixel changed (a toolkit that tints or shadows it), a cursor in another buffer kind, the first frames before the painter has drawn ours, the switch that turns recognition off after a fault, and a program that draws the theme's picture inside its own window (a recorder, a remote desktop, a game's software cursor), which the compositor never sees. In each of those a person would be left with a colored square as their cursor.
  - So the shipped theme stays the real bitmaps, by the owner's own condition, and the wish behind it (a miss must be obvious) is met another way, proposed to the owner: a debug switch on the running compositor that marks every cursor drawn as sent, and every one recognized, so that a miss shows at a glance, with the reason in the log. Being built with the review fixes; the owner can still ask for squares as the shipped theme or as a second theme for development.
- 2026-12-22T00:46Z Both outside readings are back, each run from an empty folder outside the repository.
  - The first (correctness; it declined the security reading, which was not pressed): 4 findings, one medium (a recognized busy cursor published without its spinner while the spinner sheet is prepared), three low.
  - The second (the ways in): 7 findings. It found no way for a client to make the compositor draw something misleading: exact size, whole buffer, normal transform, a hash keyed at each start and our own hot spot each held.
  - high: the read of client memory has a barrier after the copy but not before it, so the store that arms the protection against a truncated pool could be moved past the copy by the compiler; a truncated pool would then end the compositor. The function is older than this change and guards every read of client memory.
  - medium: the theme loader would hang on a FIFO or read a device without end; a recognized cursor could stay the client's bitmap if the renderer drops its buffer after import.
  - low: unchecked offset sums in the Xcursor reader; a crafted theme file that makes the start hash gigabytes; frame callbacks and buffer release for a recognized cursor surface; a debug line written every frame.
  - All eleven given to the agent: confirmed against the code first, a check seen failing where a check can show it, then the fix, one push. The coordinator merges on that head's run.
- 2026-12-22T00:46Z Review findings received: the first reader's four (correctness) and the second reader's seven (security), plus the debug mark the owner asked for (a mark on each cursor showing whether it was recognized).
  - All go in one push: each with a check first, seen failing where a check can show it; then the local suite, the run, and a line per finding to the coordinator.
  - Done so far: finding 1 (the two parts of the progress cursor published together; the path cannot be reached today, so no check can fail) and finding 2 (an ambiguous picture is refused at load; its unit test failed first).
- 2026-12-22T01:01Z Review fixes and the debug mark committed on kit/t106-recognize as 972612cb (not pushed yet; the full local suite is running first).
  - Seen failing first, against the old code: shared pictures, a FIFO in the theme, 1024 entries over one image, frame callbacks of a recognized cursor (0 in 0.5 s), a miss logged every frame (11 lines over ten frames), and the mark.
  - Pass either way, as expected: the cut pool (the guard already held in this build), the offsets far off (cannot wrap on 64-bit), the buffer transform (the code already refused it; only the docs lacked it), and buffer release (the same in both cases at the pin).
  - Clippy is clean, 32 unit tests pass, and the cursor steps pass on pixman and gles (247 checks).
- 2026-12-22T01:40Z Pushed kit/t106-recognize 972612cb: both outside readings answered and the debug mark added. Desktop run 50943942230 is green (pixman, gles).
  - The full local suite passes: 0 failed of 1,419. A line per finding went to the coordinator for the merge.
  - Open, proposed as a follow-up: fold a cursor surface's buffer offset into its hot spot on commit, as anvil does. That gap also affects cursors drawn as sent.
- 2026-12-22T01:40Z The compositor agent's answer to both outside readings is on kit/t106-recognize (972612cb), with the debug mark; its run (50943942230) is green on both renderers, on the workflow as it was before the four-part split.
  - First reading's four: fixed or documented, each with a test (a picture owned by two kinds is refused at load; the theme test now counts owners).
  - Second reading's seven: the read barrier added (the built code was already in the right order, shown from the assembly); the theme files opened once, regular files only, bounded read (a FIFO hung the old loader for 5 s in the test); shared images bounded by the file's length; frame callbacks now sent to a recognized cursor surface as to one drawn as sent (0 in half a second before, 20 after); log lines no longer every frame; a poisoned lock recognizes nothing. Two were not reachable at our pin and are fixed anyway.
  - The three things the reader could not see: a focus change resets the cursor (yes); the painter's hot spot is within half a pixel of the theme's; wl_surface.offset is not folded into the hot spot, for drawing as sent either: a follow-up.
  - The debug mark: off by default; ROUGE_CURSOR_DEBUG=on or the control socket's cursor_debug; an 8-point square by the hot spot, green when recognized, magenta when drawn as sent, blue for a named cursor or our own; misses logged once each.
  - Not merged yet: the branch is 27 commits behind main, so it merges main after the check's warm-up fix lands and takes one four-part run.
- 2026-12-22T01:54Z Merged main with the warm-up fix (T380) and pushed kit/t106-recognize fa1f2719, no job named, for the four-part run.
  - STEP_SECONDS gets cursor_pictures (43, 44), scaled from local times against cursors'.
  - On the merge: layer_first, cursors and cursor_pictures pass on both renderers; clippy is clean; 32 unit tests pass.
- 2026-12-22T02:07Z kit/t106-recognize fa1f2719 green on the four-part desktop run 50948877156; reported to the coordinator for landing.
- 2026-12-22T02:11Z Merged main again (the scroll fix, 80e6e928). The conflicts were the control requests and the step list; both sides kept.
  - On the merge: layer_first, cursors, cursor_pictures and scrolling pass on both renderers; clippy is clean; 41 unit tests pass.
  - Pushed 6943df86, no job named.
- 2026-12-22T02:20Z On main (a68e1c49, from 6943df86). Read by the coordinator: the four-part compositor run on that head, merged with the scroll fix, green on every part; the two outside readings answered finding by finding before it. Still open: the session's leader passes the theme's folder to the compositor only from an image whose pin holds this commit (the image agent has the line); a hot spot moved by a buffer offset is T382.
- 2026-12-22T02:20Z checked: The compositor draws the standard kinds from the vector set at scale 1, 1.5 and 2, the busy cursors turning at the display's rate.
- 2026-12-22T02:20Z checked: A program's bitmap of a standard cursor is replaced; a custom picture and a hidden pointer are honoured.
- 2026-12-22T02:20Z blocked: the coordinator: the work is on main; what is left is the coordinator's look on a booted image whose pin holds it (another toolkit's program with the debug mark on: green squares for the standard cursors), which comes with the pin after the one now building
- 2026-12-23T12:47Z checked: Checked by the coordinator and on main.
- 2026-12-23T12:47Z done

## Result

On main and in the image: the compositor draws our vector pointer, recognizes a toolkit's standard kinds, and keeps a program's own picture. Seen by the coordinator in the picture taken on the test PC on 2026-12-23.
