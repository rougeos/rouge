---
id: T1614
title: Now playing: the live visualizer, from the sound the computer plays
status: done
owner: t1614-visualizer
area: kit
created: 2026-12-26
updated: 2026-12-27T14:15Z
parent: T555
---

## Goal

The owner, 2026-12-26, in the thread of T555: "how are we doing on the work to get the live visualizer working?"

Beside the song in the black bar a few small bars follow the music that is playing. The owner's earlier words on it: "It's not just output level. We need a breakdown by frequency so that we can properly animate that." and "It doesn't have to be display rate, we can animate in between points. But enough that it reads accurate on cursory glance."

It is step 4 of T555 and nothing of it is built yet: only the volume, Caps Lock, brightness and the song itself are.

The desktop's own helper program reads what the computer plays, turns it into a few numbers some twenty or thirty times a second, and the bar moves between them. No sound is kept or sent anywhere, and no app gets it.

## Done when

- [x] A short page, read by the coordinator: how the sound is read, which program does it, when it runs and when it rests, what it costs, and that no microphone sign is shown for it
- [x] The helper gives the bands for a known sound: a low tone moves the low bar, a high one the high bar, silence none, each seen to fail when it is broken
- [x] It rests when nothing plays, when the song is not shown and while the screen is locked or off, and its cost while playing is measured
- [x] The bar shows it beside the song in the look settled in T555

## Log

- 2026-12-26T11:17Z assigned: t1614-visualizer
- 2026-12-26T11:17Z started
- 2026-12-26T11:22Z Hosted trial job gh-51940512287 started: pw-record on a null output (idle, chunking, delay, volume, default change, no output, restarts, processor time), the transform's cost, and whether our image has pw-record.
- 2026-12-26T11:30Z Page written: kit/docs/proposals/live-visualizer.md on kit/t1614-visualizer.
  - Trial job gh-51940512287 passed: pw-record is in the image; a passive capture of the output costs nothing while nothing plays; while playing about 1 ms a second in the tool and 0.3 in the server.
  - The tool writes 4096 bytes at a time, so it records at 48 kHz in f32.
  - Not measured: the bar's frames, and the lag on real hardware. Waiting for the coordinator's yes.
- 2026-12-26T12:19Z Step 2, the helper: sound.levels.N on kit/t1614-visualizer.
  - Job gh-51945217463 passed: levels 20 PASS, sound 28, sound-real 17, licences; 9 faults each turned its check red.
  - The capture asks a 1 s cycle: at 20 ms it cut the server's cycle from 2048 to 512 samples for every player.
  - Not done: the feed's away (waits for T1516 and T426), the bar's drawing (waits for T555's look), the bar's frame cost.
- 2026-12-26T13:59Z blocked: Waiting: the helper's part (622a404ae) for kit-coordinator to land; the feed's 'away' for T1516 and T426; the bar's drawing for T555's look.
- 2026-12-26T13:59Z Nothing running: step 2's helper part was reported to kit-coordinator and waits there.
- 2026-12-26T14:14Z The helper's half is on main in 49a01ff0a: what the computer plays as a few numbers, some twenty times a second, only while something asks. The bar's half waits for the look (T555, with the owner).
- 2026-12-26T14:14Z The helper's part is on main (the twenty-seventh build, 49a01ff0a). The bar's half still waits for T555's look; the feed's 'away' for T1516 and T426.
- 2026-12-27T07:24Z Woken for the bar's half: T555's look is on main with the thirty-eighth desktop version. First a short plan, then the bars that move, their checks and their cost.
- 2026-12-27T07:25Z Plan sent for the bar's half: sound.levels.4 asked only while the bars are seen, playing, unlocked, not muted, motion not reduced; no new feed word needed.
- 2026-12-27T08:15Z The thirty-ninth version of the desktop is on main (ae8d13980). This piece is planned for the fortieth.
- 2026-12-27T09:08Z Bar's half on kit/t1614-bars. Costs measured (gh-52080759466): spring 59.7 frames a second, step per reading 23.3, 30 Hz toward the reading 27.5; whole surface damaged in each. Width lines: repeats running.
- 2026-12-27T09:26Z Damage, read and not measured (kit-coordinator's word): a surface drawn by the processor always counts as changed as a whole; on a card overlay surfaces go through PresentDamage (renderer, window/surface/damage.rs). The 573,440 px are the software painter's. Coordinator takes step-per-reading (b).
- 2026-12-27T09:37Z The film with a hard beat looked at frame by frame by the coordinator: a step a reading reads as sharply as the spring, and lands a frame or two earlier on each beat. That way is taken. It goes into the joint branch after the fortieth.
- 2026-12-27T10:12Z kit/t1614-bars at 2654f53db: steps by the key, cost check, 31 PASS 0 FAIL on 3 arm64 and 1 x86_64 cold runs, 10 faults red. Width lines were a cold cache: main fails the same without player_checks. Waiting for the coordinator's word to merge the fortieth.
- 2026-12-27T10:12Z Read whole by the coordinator and taken for the forty-first version (kit/t1614-bars 2654f53db). Left: main merged once the fortieth is there, and the part run once more on both processor types.
- 2026-12-27T10:12Z Coordinator read 2654f53db and takes it for the forty-first. Left: merge origin/main when told the fortieth is there, one menubar run on each type, send the head. No runs of mine left going.
- 2026-12-27T10:49Z Fortieth merged, head 683109dc4: menubar part 59 PASS 0 FAIL 0 UNJUDGED on arm64 (gh-52096532735) and x86_64 (gh-52096546399). Sent to kit-coordinator for the forty-first.
- 2026-12-27T10:50Z Main with the fortieth is merged (683109dc4) and the menu bar's part is green once more on both processor types (59 PASS, 0 FAIL). Joined into the forty-first version.
- 2026-12-27T14:15Z checked: A short page, read by the coordinator: how the sound is read, which program does it, when it runs and when it rests, what it costs, and that no microphone sign is shown for it
- 2026-12-27T14:15Z checked: The helper gives the bands for a known sound: a low tone moves the low bar, a high one the high bar, silence none, each seen to fail when it is broken
- 2026-12-27T14:15Z checked: It rests when nothing plays, when the song is not shown and while the screen is locked or off, and its cost while playing is measured
- 2026-12-27T14:15Z checked: The bar shows it beside the song in the look settled in T555
- 2026-12-27T14:15Z done

## Result

The bars beside the playing song move with the sound, on main in the forty-first version (d1042e094). They rest when nothing plays, when the song is not in sight, while the screen is locked and with Reduce Motion. How the sound is read and what it costs is in kit/docs/proposals/live-visualizer.md. Not tried yet with a real player on a real machine.
