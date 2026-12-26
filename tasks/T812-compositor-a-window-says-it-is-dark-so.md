---
id: T812
title: Compositor: a window says it is dark, so that its shadow and outer line are dark's
status: done
owner: window edge agent
area: kit
created: 2026-12-23
updated: 2026-12-23T16:32Z
---

## Goal

The owner settled the window's edge as a double line in both appearances (T622, 2026-12-23): "Yes, let's double in both light and dark."

In dark the outer line and the shadow are stronger than in light. The compositor draws both, but it has no way to know that a window is dark: neither the window shape protocol nor the material protocol carries it, and it asks for every piece in light.

Until this is done, a dark window on our desktop has light's fainter outer line and light's shadow.

What is proposed:

- A new request in the window shape protocol (version 2) that says the window's appearance.
- Our framework sends it for an app's own window.
- The compositor asks for the shadow piece in that appearance.

The title bar the compositor draws is also asked for in light only. That is the same gap, and is to be decided with this task: a window with our title bar has no shape object, so it needs another way to say it.

It comes after T622's first part, which puts the light line on the real windows.

## Done when

- [x] A window of ours tells the compositor whether it is drawn light or dark, with the commit that shows it, and again when it changes
- [x] The compositor asks for the dark shadow piece for a dark window, and its own shadow, used when no piece is ready, follows the same appearance
- [x] A window that says nothing is drawn as today (light)
- [x] Both outside reviews are read before it merges, since any client can send the request
- [x] Pictures of a dark window over a dark and a light one, at scale 1, 1.75 and 2, looked at

## Log

- 2026-12-23T12:57Z started
- 2026-12-23T12:57Z Started while T622's runs go, on kit/t812-dark-windows, cut from T622's branch. It lands after T622.
- 2026-12-23T13:03Z Written on kit/t812-dark-windows at 4b75c3e4e, on top of T622's branch. Not compiled yet: a quick build and check is queued on the build machine.
  - The window shape protocol has a version 2 with one request: the window is drawn light or dark. It waits for the commit like the rest, light is the default, and any other value is a protocol error.
  - The compositor asks the painter for the window's shadow, outside line and buttons in that appearance. The shadow it makes itself follows it too.
  - Our framework sends it for an app's own window, after the frame that draws it, as with the rest of the shape.
  - The title bar the compositor draws: it follows the same request in the compositor, but our framework does not send it for those windows yet. So a dark app under our title bar still has a light bar, as today. Whether that changes here or in a task of its own is the coordinator's to say.
  - New checks: said, committed and taken back; a bad value; a server-framed window's bar; the shadow with no painter at scale 1 and 2; and a real app window turned dark and light.
  - The prompt for the two outside readers is written (171 KB). It is sent only once the code has compiled and its checks pass.
- 2026-12-23T13:19Z T622's corner fix is merged into kit/t812-dark-windows (signed, pushed, [skip ci]): the dark shadow the compositor makes itself has the same room for the corner.
  - The job in line on the build machine checks the commit before this merge; it says whether the Rust compiles.
- 2026-12-23T13:56Z T622's checked head and main are merged into kit/t812-dark-windows (signed, pushed, [skip ci]); one conflict, an import. Types and the components' 100 Node tests pass.
  - The Rust of this branch is still not compiled: its first job is in line on the build machine.
- 2026-12-23T14:03Z First check on the build machine (job 20261223-130250-e08f, 4b75c3e4e): it compiles, and a dark window has dark's outside line on our compositor.
  - Our app's window at scale 1 and 2: the line reads 2 where the shadow beside it reads 24; back in light it is light's again. The shape part: 53 passed, 0 failed.
  - The shadow the compositor makes itself follows too.
  - Not run: the protocol's refusals and the bar of a server-framed window (I named a step wrongly).
  - A fuller job is in line on the merged head, 7dd902857: those, both renderers, and pictures of a dark window over a dark and a light one.
- 2026-12-23T14:03Z Correction to the last entry: the shape part passed 57 checks, not 53; 0 failed.
- 2026-12-23T14:07Z The coordinator started the desktop workflow on 7dd902857 (run 51351679783): it compiles the compositor and runs all its checks, the refusals and the server-framed bar with them.
  - My job on the build machine is replaced by a smaller one for what that run cannot give (20261223-140714-f2e0): pictures of a dark window over a dark and a light one, and the shape part.
- 2026-12-23T14:17Z The desktop run on 7dd902857 is green: 51351679783, all four parts, 194 unit tests, lint with the test code.
  - Its own checks passed on both renderers:
  - a window that says it is dark has dark's shadow and buttons from its commit, and light's again when it says so;
  - the bar of a server-framed window follows what the window says;
  - any other value ends that client only (bad_appearance);
  - with no painter, the line outside a dark window reads 2, where a light one's reads 23.
  - The outside readers' prompt is made from this same commit and can be sent.
  - Left: pictures of a dark window over a dark and a light one (job 20261223-140714-f2e0, in line), the two readings, the framework's full run.
- 2026-12-23T14:26Z Both outside readings are in. One certain fault of this change: the bar the compositor draws without a painter stays light on a dark window. It is being repaired, with four smaller points and three older faults they named. Desktop run 51351679783 was green on both painters.
- 2026-12-23T14:57Z The list from both readings is written and pushed (e04ed34de), with main and T867 in it; not yet compiled or run
  - emergency bar and buttons dark on a dark window; the shadow kept over a content one point high; the emergency shadow made again at a change of scale; the appearance reported for windows with our bar; version 1 checked on the wire
  - the framework tells the shape just before the frame is handed over, so the frame's own commit carries it
  - a job on the build machine shows each new check failing on the code before, then passing; the hosted runs follow on the final head
  - the dark pictures from the build machine are read: dark over dark and dark over light both have the dark line outside and the light one inside, at 1, 1.75 and 2
- 2026-12-23T15:18Z Before and after on the build machine, for what both readings asked: with the old sources the three new checks fail on both renderers (the dark bar and buttons drawn with no painter, the shadow of a window one point high); with the new ones 71 of 71 pass on the software renderer.
  - The job then stopped on a fault of its own script. The rest is queued: the same on OpenGL ES, and the framework's check that a window tells its shape before the frame it belongs to, first with that taken out.
  - The head is now 4f2ccc9f1, with T867 and main in it.
- 2026-12-23T15:20Z The coordinator takes 65227e59b into the joint tree, right after the renderer's new version; that tree's runs are its runs, and its kit run is the first compile of the framework's part.
  - Still wanted before this is called done: the check of the order failing with the hook taken out. The build machine's job 20261223-151846-3780 shows it, and is waiting in the line.
- 2026-12-23T15:31Z The coordinator asked me to join the three compositor pieces, T563, T867 and this one, on the tree with the renderer's new version. Branch kit/corners-and-dark; its runs are the runs of all three.
- 2026-12-23T15:33Z The three are joined in kit/corners-and-dark, aefb5cc30: the renderer's new version, T867 and this one, and T563. Runs on it: kit 51369987559 with both architectures and macOS, desktop 51369995958.
  - Two things met: main's new frame loop already does what T867 did on a real screen, so its order stays; and the corners are cut the same way on both renderers now, so nothing of the old path for them is left.
- 2026-12-23T15:45Z The joint desktop run 51369995958 on aefb5cc30 is green: 3,681 checks, none failed, none unjudged, on both renderers. The kit run is still going.
- 2026-12-23T15:51Z The proof of the order check, on the build machine, with the renderer that main still pins.
  - With the frame hook taken out, the shape's appearance is told after the frame's own commit and the check fails; with it back, it is told before the first commit. Seen on a window the graphics processor draws, both ways round (dark, then light again).
  - The two lines for the processor's painter failed with the hook as well, for another reason: main's renderer opens a see-through window on the graphics processor whatever is asked, so no such window was there to check. The order in them was right. The new renderer (T766) opens it on the processor's painter; the same proof is started there, on a hosted runner.
  - The compositor's four steps for dark windows also pass on the GL renderer: 71 of 71, as on pixman.
- 2026-12-23T15:51Z checked: The compositor asks for the dark shadow piece for a dark window, and its own shadow, used when no piece is ready, follows the same appearance
- 2026-12-23T15:51Z checked: A window that says nothing is drawn as today (light)
- 2026-12-23T15:51Z checked: Both outside reviews are read before it merges, since any client can send the request
- 2026-12-23T15:51Z checked: Pictures of a dark window over a dark and a light one, at scale 1, 1.75 and 2, looked at
- 2026-12-23T16:03Z The proof is complete, with the new renderer, on a hosted runner: with the frame hook taken out the order check fails on both painters, in both directions (4 lines); with it back all 61 lines of the part pass.
  - So a window's appearance is told before the commit of the frame that shows it, whichever painter draws the window.
- 2026-12-23T16:03Z checked: A window of ours tells the compositor whether it is drawn light or dark, with the commit that shows it, and again when it changes
- 2026-12-23T16:28Z The full kit run on the joint branch is green on arm64, x86_64 and macOS (51369987559): no failing line. The checks that need our compositor are judged on arm64 only.
- 2026-12-23T16:32Z done

## Result

A window says that it is dark, and gets the dark shadow and edge. On main as 8a63d4ffe.
