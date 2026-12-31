---
id: T2477
title: Sound: outputs have names that people know, and the one with something connected is chosen
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-31T07:06Z
parent: T498
---

## Goal

On the test PC, Settings and the sound menu name the output "800 Series Chipset Family Audio Context Engine (ACE) Digital Stereo (IEC958)". Nobody knows what that is.

The sound server already has what a good name needs: the connected screen's own name, and for each socket whether something is plugged in.

A second thing seen there: the output chosen by itself is the digital one, where nothing is connected. The screen is connected by HDMI and can play sound. A person would press Play and hear nothing.

Both are done once, in the base, so that every app shows the same. Agreed with the apps coordinator on 2026-12-28.

## Done when

- [x] Each output and input has a short name made from what is connected or where it is: the screen's own name, Headphones, Line Out, Digital Output, Microphone
- [x] Two of the same kind can be told apart, and the identifier that apps keep does not change
- [x] With nothing else plugged in, a connected screen with sound is chosen before a digital output of which nobody knows whether anything is connected
- [ ] Settings, the sound menu and an app show the same name, on an image and on the test PC

## Log

- 2026-12-28T21:03Z assigned: t2299-microphone
- 2026-12-28T21:03Z Given to the agent who knows the sound server's rules, while its own branch waits for an image.
- 2026-12-28T21:03Z started
- 2026-12-28T21:06Z Read what the sound server knows on the test PC, its documentation and its sources. The rule for the choice is proposed to the coordinator before it is built.
  - Names come from the active socket or the screen. They have to follow when headphones are plugged in, which needs a small module in the sound server beside the script.
- 2026-12-28T21:07Z The rule for the choice is agreed: a digital output of which nobody knows whether anything is connected comes after a connected screen, and the choice of a person always wins.
  - Names are given when an output is made, without a piece of C. The choice is built first, then the names.
- 2026-12-28T21:14Z The choice is built and tried with made-up sound cards: a connected screen is taken before a digital output, unplugging and plugging in follow, a chosen output stays, and speakers come before a screen. Without the rule two of the seven checks are red, as on the test PC.
  - On the machine only, not in an image yet. Next are the names, and the test in the image.
- 2026-12-28T21:36Z The names are written: a small library, and a changed copy of the session manager's script that asks it when an output is made. By itself the library is right in 18 of 18 made-up cases, the built-in microphones of a Mac among them.
  - Not tried yet inside the sound server or in an image.
- 2026-12-28T22:14Z A new agent goes on. First the row for the choice in the test image, with a made-up sound card as a test program.
- 2026-12-28T22:22Z The choice of the output has its row in G24, with a made-up sound card as a test element (in no product image). The element builds; on the build machine the check is green with the rule and red in two of five without it. Not run in an image yet.
- 2026-12-28T22:47Z The names are a commit of their own, not pushed. Inside the session manager, with the build machine's sound card, the output reads Built-in Audio with the change and Built-in Audio Stereo without it. The test machine gets a card with a line out for that row of G24. The element builds; not run in an image yet.
- 2026-12-28T22:48Z Known: an input whose socket is of no known kind reads Built-in Audio, not Microphone. It is true of it, and left so.
- 2026-12-29T00:02Z The first run of the choice in an image is red in G24: the check compared the answer with pactl's error line joined to it. The reading is being repaired.
- 2026-12-29T00:28Z On an image (run 52414390223): alone the digital output is taken, a connected screen comes before it, also after it was unplugged and plugged in again, and the person's own choice wins.
  - The names that people know are in the twenty-third joint branch; its full run is their first image.
- 2026-12-29T01:58Z In the twenty-third joint branch's second full run (52427324947); its rows were green in the first one.
- 2026-12-29T05:03Z assigned: os-coordinator
- 2026-12-29T05:03Z The work is done and in the twenty-third joint branch, whose full run is 52448023589. The coordinator reads it and lands it.
- 2026-12-29T05:19Z On main with the twenty-third joint branch (145881156f), after its full run 52448023589. The points still open above stay open.
- 2026-12-29T07:22Z On the test PC with image 23, sound goes to the connected screen by itself and Settings names it. Before, it went to an output with nothing attached.
- 2026-12-29T08:51Z checked: With nothing else plugged in, a connected screen with sound is chosen before a digital output of which nobody knows whether anything is connected
- 2026-12-29T08:55Z A second agent adds the missing rows in G24: inputs, a screen's own name, headphones and line out, two of a kind, the unchanged identifier. Tried first in a small virtual machine on the Mac.
- 2026-12-29T09:19Z G24 has five more rows, on branch base/sound-name-rows: inputs read Line In and Microphone, two line outs are numbered, identifiers are the same without our names, a screen reads its own name, headphones and a digital output read so.
  - Green in a virtual machine of the main build of image 23, and each row red with its rule taken out. About 3 s more in G24. Not run as the whole group yet.
  - Still for the test PC: the names of its real outputs, the screen's own name from the screen, and headphones when one is plugged in.
- 2026-12-29T09:20Z The missing rows are written and read, for image 26: the names of inputs, two outputs of one kind, a screen's own name, headphones and a digital output, and that the identifiers which apps keep do not change. Each was seen red without our rules, in a virtual machine.
  - Left: these rows on image 26, and a look at the real outputs on the test computer, in the sound menu, Settings and an app.
- 2026-12-29T10:43Z On the test PC with image 24: the connected screen is chosen and shows its own name; beside it stand Digital Output and, for sound coming in, Line In. The sound menu, Settings and an app are given the same name. Left: the rows on image 26.
- 2026-12-29T18:24Z checked: Each output and input has a short name made from what is connected or where it is: the screen's own name, Headphones, Line Out, Digital Output, Microphone
- 2026-12-29T18:24Z checked: Two of the same kind can be told apart, and the identifier that apps keep does not change
- 2026-12-31T07:06Z Test PC, image 34: the sound menu, Settings and the name that the sound server gives to apps agree (GLKVM, the screen's own name; Digital Output). The analog outputs with nothing plugged in are left out of the menu. Not tried: headphones, which need somebody at the computer.
