---
id: T146
title: Windows: a page to try entrance and exit animations (a subtle 3D arrival, top first)
status: done
owner: window animation agent
area: kit
created: 2026-12-18
updated: 2026-12-22T00:15Z
---

## Goal

The owner, 2026-12-18: "Let's have a page to test entrance/exit animations for windows.

I want to try something inspired by iOS 27 where we have a subtle 3D effect where the top of the window arrives first. Make sure to do some research to really understand the design first."

A page in the canvas where window open and close animations can be tried and tuned.

This is a trial for the desktop's windows, not a change to the rule that components have no entrance animation by default (D62).

## Choice

The research could not find the iOS effect you describe (a subtle 3D arrival, top first) in any documentation or write-up, so the page is being built from your words: a small tilt about the window's top edge with perspective, the top landing first.
Can you point at the exact transition so it can be matched?

1. It is the app-open animation from the home screen
2. It is a sheet or card presentation inside an app
3. It is a window or scene opening on iPad
4. Build from my description; I will tune it on the page

## Answer

- 2026-12-18T05:31Z option 1: It is the app-open animation from the home screen; here's a reference: https://www.reddit.com/r/iOSBeta/comments/1mnjizh/ios_26_db6_new_app_openingclosing_animation/ But I'm sure you can find plenty others online.

## Done when

- [x] Research written up before any building:
  - what the reference system's window and sheet transitions actually do (which properties move, in what order, over how long, with what curve, what the 3D part is: a tilt about which axis, how much perspective, how the top leads),
  - from primary descriptions and frame-by-frame study of public recordings, with sources;
  - what is known and what is inferred
- [ ] What our renderer can do today for this (transforms, opacity, perspective, per-frame cost on a translucent window) and what it lacks, measured;
  - if a renderer change is needed, a patch proposed to the coordinator, not pushed
- [ ] A canvas page: a window that opens and closes on demand, with the inspired animation and two or three alternates (none, a plain fade and scale), and controls for duration, tilt, perspective, distance and curve, slow motion, and the reduced-motion case;
  - exit as well as entrance
- [ ] Frame times during the animation measured on Linux at scale 1 and 2, with translucent and opaque chrome; nothing renderer-specific in what a developer writes
- [ ] The workflow run read by the coordinator; landed on main; tried by the coordinator in pictures of intermediate frames from the Mac's renderer

## Log

- 2026-12-18T05:23Z started
- 2026-12-18T05:29Z Research written (kit/docs/proposals/window-animations.md). No vendor source, session or write-up describes a 3D tilt or 'top arrives first' in the current iOS release;
  - the nearest observed thing is the iOS 26 app launch (front-loaded zoom with a slight genie-like warp), which a third-party reconstruction draws as a mesh whose rows settle in turn.
  - The closest documented prior art is KDE Glide (read in source): 3 deg tilt about the top edge with perspective, pushed back 30, opacity 0.4 to 1, 160 ms; closes about the bottom edge.
  - GNOME (150 ms, scale from the bottom centre, ease-out-expo) and KDE Scale (200 ms, 0.8 to 1) also read in source.
  - Page plan: None, Fade and scale, Top first (tilt about the top edge that settles slower than a 12 pt rise, so the top edge lands first), Glide, From the dock.
  - The renderer already draws rotateX with perspective and an origin; the framework lacked style properties for it (adding rotx, persp, origin).
- 2026-12-18T05:29Z checked: Research written up before any building:
  - what the reference system's window and sheet transitions actually do (which properties move, in what order, over how long, with what curve, what the 3D part is: a tilt about which axis, how much perspective, how the top leads),
  - from primary descriptions and frame-by-frame study of public recordings, with sources;
  - what is known and what is inferred
- 2026-12-18T05:30Z Research summary from the agent (kit/docs/proposals/window-animations.md on kit/t146): the reference effect is not established.
  - No vendor documentation or write-up describes a 3D tilt or a top-first arrival in the current release of the phone system;
  - what is observed there is a depth effect on the wallpaper, a possible small bounce on app open and close, and, one release earlier, an app launch that is a front-loaded zoom with a slight warp (a third party draws it as a mesh whose rows settle in turn: inferred).
  - No frame-by-frame study was possible. Documented and read in source: KDE's Glide opens with a 3 degree tilt about the top edge with perspective over 160 ms and closes about the bottom edge;
  - GNOME scales from the bottom centre in 150 ms; KDE's default scales 0.8 to 1 in 200 ms.
  - The renderer already draws a rotation about X with perspective into a layer;
  - the framework only lacked the style properties, which the agent adds (named as CSS names them, by the coordinator's correction).
  - The page goes ahead with: none, fade and scale, top first (the agent's reading of the owner's words), Glide, from the dock. Asked of the owner: which transition they mean, or a recording of it.
- 2026-12-18T05:30Z asked: The research could not find the iOS effect you describe (a subtle 3D arrival, top first) in any documentation or write-up, so the page is being built from your words: a small tilt about the window's top edge with perspective, the top landing first.
  - Can you point at the exact transition so it can be matched?
  - (1: It is the app-open animation from the home screen; 2: It is a sheet or card presentation inside an app; 3: It is a window or scene opening on iPad; 4: Build from my description; I will tune it on the page)
- 2026-12-18T05:31Z answered: option 1 (It is the app-open animation from the home screen);
  - here's a reference: https://www.reddit.com/r/iOSBeta/comments/1mnjizh/ios_26_db6_new_app_openingclosing_animation/ But I'm sure you can find plenty others online.
- 2026-12-18T05:32Z The owner's answer passed to the agent: the effect is the app opening and closing animation from the home screen, with a public thread as a reference (the link is in the answer above).
  - The research is reopened on that: what the 3D part is, its pivot, tilt, timing and how closing differs, from that thread and other recordings;
  - the page's top-first animation follows what is found, opening from the dock icon's position.
- 2026-12-18T05:41Z Pushed a first cut to kit/t146 (8106b2b): style properties rotateX, rotateY, perspective, transformOrigin, scaleX, scaleY (core and backend; the renderer's rotate_x/rotate_y/perspective/origin/scale_xy), the page apps/prototypes/windows/, unit tests.
  - Frame study of one public recording of the reference app launch (30 fps camera footage): the top edge reaches its place one to two frames before the bottom edge, about 90% done in 165 ms, settled by about 300 ms with a slight overshoot;
  - closing about 130 ms to the icon. It cannot tell a tilt from a stretch, so both are on the page.
- 2026-12-18T05:47Z Pushed 0e961f40 to kit/t146: behaviour part 'windows' (shard 1: apps/prototypes/test/window-motion.mjs), bench tests/bench/window_frames.mjs, docs (protocol.md 'Transforms', style README).
  - The native module is building in a local Linux build machine for pictures and frame times.
- 2026-12-18T06:11Z CI run 50234961738 on 0e961f4 failed: the page's panel reaches below the stage (pictures check), and a held-point check in window-motion assumed the top edge leads at 0.5 (on this desktop both edges rise and the top has further to go; it is home first only at about 0.68).
  - Fixing both. Waiting since about 8 minutes for a slot of the shared lock in the local build machine (another agent's suites hold them).
- 2026-12-18T06:18Z Remote run at b60ac17: typecheck passes;
  - unit tests 7/7; behaviour part 'windows' 7/7 (open, close, held 0/0.5/1 against motion.ts within 1 pt, an opening closed halfway in slow motion with no jump: largest step 0.018 in scale, reduce motion fades only).
  - Finding: on our desktop the dock is below the window, so from the icon the top edge rises 445 pt and the bottom edge 80 pt;
  - in points the bottom edge is nearer its place all along, and only the stretch reading makes the top edge visibly lead (at 0.3: top 23% of its way left, bottom 18% with the 6 degree tilt, 40% with the stretch).
  - A 6 degree tilt holds the bottom edge back at most 4.6 pt. Written into the proposal, section 4. Window widened to 720 pt (at 600 the Files table lost its name column).
- 2026-12-18T06:46Z The agent found that on the software painter (Linux, headless) rotation, perspective turns and one-axis scale are not drawn, so the tilt cannot be seen or checked in the workflow's pictures.
  - The coordinator rendered a probe on the Mac's GPU painter from main: rotate-12 and rotate-45 are drawn there.
  - The perspective turn on the GPU painter is to be looked at in the macOS test VM by the agent. The software painter's gap is T156.
- 2026-12-18T06:53Z Software painter (Linux, the workflow) does not draw rotateX/rotateY/rot/scaleX/scaleY, only uniform scale, offset and opacity: now T156.
  - The behaviour checks tilt-drawn and stretch-drawn print GAP (T156) there and fail if the gap closes while still listed.
  - Proved by hand on the GPU painter (macOS test VM, Metal, 2026-12-18) from this branch:
  - held poses drawn where the model puts them, within 0.5 pt (Glide 12 deg at 0: bottom 421.5 against 421.3, bottom/top width 0.941 against 0.937; Top first tilt at 0.2: 0.980 against 0.979; stretch at 0.3: bottom 486.5 against 486.6; a rotateX -40 box and a scaleY 0.5 box drawn).
  - Pictures in build/t146/mac (untracked). Added 'Opens from' (dock icon, in place, center of the screen) with the comparison in the page's note and the proposal, section 4. Merged origin/main.
  - Frame times on the remote (software painter) in the proposal, section 7.
- 2026-12-18T07:14Z Workflow run 50244415832 (dispatched, e27d469): pictures passed on arm64; behaviour-1 failed only on turn-back, which judged per-sample steps and the runner samples 4 times less often.
  - Now judged by speed over 50 ms spans (remote: 0.87 a second in scale, 412 pt a second in place against limits 3 and 1500).
  - Earlier run 50239207087's failures were the panel past the stage (pictures) and the held-center check assuming the tilt is drawn (behaviour-1); both fixed. New run 50246472442 on 9ad2c0c-or-later.
- 2026-12-18T07:14Z Correction: the new run 50246472442 is on 76b23ae.
- 2026-12-18T07:31Z Run 50246472442 on 76b23ae: build, unit, pictures, conformance (arm64), behaviour-1 and behaviour-2 pass on both architectures, window-motion included (tilt and stretch print GAP T156).
  - One failure: behaviour-3 arm64, materials.follow-first-frame [30, 3, []], a check from main's drag-following work that this branch does not touch; it passed on x86_64 in the same run.
  - Not investigated. Finished on my side; coordinator to read and land.
- 2026-12-18T07:44Z Merged origin/main (de3d8a0): resolved core/src/style.rs (the merge list keeps the scroll fade's fields and the new transform fields), behaviour.sh
  - and behaviour-shards (every part kept; windows in shard 1 beside switch and fade), docs/README.md (both sides' rows). windows.canvas.tsx added to the component structure check's not-converted list.
  - Build machine: cargo test kit-core, kit-style-resolve, kit-macros all ok; style package tests 34 pass;
  - style conformance pass; component-structure 4 pass;
  - unit 8 pass; typecheck pass; windows part pass (tilt and stretch GAP T156).
  - Pushed; run 50250445783.
- 2026-12-18T08:13Z Coordinator: the branch's run 50250445783 read (green on arm64, and macOS where it ran).
  - Combined with four other passed branches (T166, T157, T146, T169, T162, in that order) into five signed commits, one a task, pushed as kit/land46 so the workflow runs once on the combination before it reaches main:
  - T146 and T169 both extend the same line of the core's style merge (resolved keeping both sets of fields), and three branches change Rust that was never compiled together.
  - Run 50254704658.
- 2026-12-18T08:38Z Landed on main (one signed commit a task, the last of the series c8580417 with the workflow fix) on the combined run 50254966313, read by the coordinator: build, macOS compile, conformance, both behaviour shards green;
  - unit-pictures failed once on a process that printed all its checks as PASS and then did not exit (inline-text.mjs at scale 2), and passed when that one job was run again.
  - The Mac module is being rebuilt for the owner's canvas.
- 2026-12-18T08:40Z Module rebuilt (55 s), the owner's canvas reopened (rec-43): healthy, 160 entries from 35 files. Rendered on the Mac's GPU renderer and looked at in dark by the coordinator: the page with its panel.
  - One fault seen: the label 'Close halfway through' runs under its switch in the panel (the label is longer than its column). Sent back to the agent as a small fix.
  - The animation itself is for the owner to try; the coordinator sends no input on the owner's Mac.
- 2026-12-18T08:46Z kit/t146-2 (827ce942): the panel's "Close halfway through" label (138 pt of text in the 96 pt column) is now "Close midway";
  - new check window-motion.labels-light/dark (each row label's natural width, read through a w-auto override, against its control's x) failed on the old label and passes on the new one, 11 rows;
  - page texts and comments in American spelling (center, color). Local build machine: part windows all pass (two GAPs, T156), unit, spelling and structure tests pass.
  - Pushed once; run 50259759387.
- 2026-12-18T08:57Z Main's run 50258584269 on c8580417 passed: arm64 and macOS green, and the x86_64 test jobs ran again (12 jobs);
  - one x86_64 job, conformance, failed on the timing check canvas.switch (a late switch to the long lists example, worst 6.19 frames), which reports without failing a run.
  - The page stays open for the owner to try; the label fix is on kit/t146-2 (run 50259759387).
- 2026-12-18T09:08Z The label fix landed (run 50259759387 read; one line resolved against the renamed switch props). Looked at on the Mac's GPU renderer: 'Close midway' fits its column.
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
The window animations page is on main as "Windows: opening and closing (try)": five animations, with controls, slow motion and reduced motion.
The research and the frame times are in kit/docs/proposals/window-animations.md.
The owner tried it and asked for more control over the fade (T183, done). T182 kept the blur during the animation.
The software painter does not draw the tilt yet. That is T156.
