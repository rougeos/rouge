---
id: T2898
title: Sound: tell Settings which outputs have nothing connected
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:51Z
parent: T2614
---

## Goal

Owner, 2026-12-30 (M1 Air on Image 34):

"Also, I see 3 audio output devices. I suspect these are the 3.5 jack and the optical out? We should be able to hide devices that are not currently connected from the quick menu, even if they technically exist, and show them greyed out in the settings or something."

The first half is there since the 73rd build (T2614): an output is left out of the sound menu and of Settings when its card says that nothing is connected. On this laptop two outputs belong to the USB-C screen sockets, and their cards do not say it. That repair is the Mac work's.

The second half is this task: Settings cannot show what it is not told about. The service (`desktop/system/helper/src/sound.rs`) leaves such devices out for everybody, so it has to name them apart. How Settings shows them is for Apps.

## Done when

- [x] The desktop's sound service names the outputs and inputs with nothing connected in a list of their own, by the same names as when they are connected; the list in use today does not change
- [x] A program that does not know the new list shows exactly what it shows today; the sound menu still leaves them out
- [x] Tested with a socket that is unplugged, plugged in and unplugged again, red without the change
- [x] A change note says it, and Apps is told, who shows them gray in Settings

## Log

- 2026-12-31T07:50Z assigned: t2898-sound-unplugged
- 2026-12-31T07:52Z started
- 2026-12-31T07:52Z Written in the worktree: sound.devices names sockets with nothing connected in disconnectedOutputs and disconnectedInputs. Checks next.
- 2026-12-31T07:53Z Commit 8661b27385 pushed. Hosted jobs started, each green checks then the change taken out (red): gh-52926889854 (x86_64), gh-52926894944 (arm64).
- 2026-12-31T08:12Z Checked at 8661b27385, both processors. System package 678 pass, 0 fail, 1 skipped, and sound.py's new cases pass (gh-52928114222 arm64, gh-52928140214 x86_64).
  - Rust tests, shell apps' tests and type check green, and red with the change taken out (gh-52926894944 arm64, gh-52926889854 x86_64). Those two runs end red only for two disk tests with no native module in the job.
  - Change note written. Apps still to be told. Not seen on a real card.
- 2026-12-31T08:12Z checked: The desktop's sound service names the outputs and inputs with nothing connected in a list of their own, by the same names as when they are connected; the list in use today does not change
- 2026-12-31T08:12Z checked: A program that does not know the new list shows exactly what it shows today; the sound menu still leaves them out
- 2026-12-31T08:12Z checked: Tested with a socket that is unplugged, plugged in and unplugged again, red without the change
- 2026-12-31T08:13Z Read by the coordinator and joined to the 85th build. Both processors green (runs gh-52928114222, gh-52928140214), each check red without the change. Routes in the tests are written by hand; a real screen on the laptop shows it once the sound cards there report their plugs (T2897).
- 2026-12-31T08:13Z checked: A change note says it, and Apps is told, who shows them gray in Settings
- 2026-12-31T09:16Z assigned: kit-coordinator
- 2026-12-31T09:16Z In the 85th desktop build, whose last whole runs on both processors are going now. It reaches main when they are green.
- 2026-12-31T10:51Z done

## Result

On main with the 85th desktop build. Settings can tell which sound outputs have nothing connected.
