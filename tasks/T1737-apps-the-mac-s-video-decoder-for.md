---
id: T1737
title: Apps: the Mac's video decoder for sandboxed apps
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-27T19:12Z
blocked: On main. Left: a film on the M1, which waits for the decoder driver's repairs
parent: T603
---

## Goal

A film played in an app on a Mac uses the Mac's own video decoder, so that the battery lasts longer and the processor stays free.

The decoder works on our system since 2026-12-24 (T603, first stage), but no sandboxed app may use it. Whether apps may is the owner's ruling, as for every kind of device (D184).

## Choice

May apps on a Mac use the Mac's video decoder?

The decoder is a part of the chip that does one thing: it turns a video file into pictures. Without it the processor does that work, and the battery empties faster while a film plays.

Today no app may use it, because we start from "block everything". It is a device of its own, so it needs your word.

How it would work: an app that may already use the graphics card may also use the decoder. Nearly every app that shows something has the graphics card. The camera is a separate device and stays closed until the person says yes.

Example: a video player from Flathub plays a film. With a yes it uses the decoder, and the person sees no question. With a no it plays the same film with the processor.

- Which apps gain at once: video players built on GStreamer, such as Showtime and Clapper.
- Which do not yet: browsers, mpv and VLC. They need one more piece, and I would bring that to you separately.
- What it risks: the decoder is shared by all apps, as the graphics card is. I write that part to you in the chat, since this page is public.
- What it costs: a small change of ours to Flatpak, to keep up to date.

1. Yes: an app that may use the graphics card may also use the video decoder (Recommended)
2. Yes, but with a switch of its own that the person sees when the app first starts
3. Not for now: films play with the processor

Lean: 1

## Answer

- 2026-12-27T13:28Z option 1: Yes: an app that may use the graphics card may also use the video decoder (Recommended); What's the missing piece we need for browsers/VLC? We need all videos apps to do hardware decoding.

## Thread

- 2026-12-27T13:29Z agent: The missing piece is a translator. A Mac's decoder is a device of its own, and it speaks a newer language than the one browsers, VLC and mpv use to ask for hardware decoding.
  - Players built on GStreamer speak the newer one already, so your yes is enough for them.
  - For the others, a small library has to sit inside the app's own environment, where only Intel's and Nvidia's have a place today. One exists as open source. Its license is GPL 3, so whether we use it, write our own or go another way comes back to you as a question, with a recommendation.
  - Our own browser is easier: its engine can speak the newer language itself when it is built that way.
  - On PCs the access is there already, but it does not follow that every app uses it: browsers on Nvidia cards are known to be difficult. So T2071 checks each video app on each kind of computer, starting with the test PC.
- 2026-12-27T13:36Z owner: If we write our own translator, or use the GPL one, can we bundle it in apps that we ship to our own flatpak registry? Like, could we get Chrome and Firefox to use it? Or does it also need a source change in these apps?
- 2026-12-27T13:42Z agent: Yes to the first part, and we would not have to put it in each app. Read in the source of the parts today, not tried yet.
  - The environment that apps run in has a place for exactly this piece. Intel's and Nvidia's sit there already. We put ours there once, and every app that uses it finds it, also apps straight from Flathub. VLC, mpv and similar players need no change.
  - Chrome and Firefox speak the common language on ARM computers too, so they would find it. But each of them locks up the part of itself that decodes video, and lets it open only the devices it knows.
  - Firefox already allows video decoders on ARM, but not the second device file that a Mac's decoder needs. That is a small change in Firefox's source. We propose it to Mozilla, or carry it in a build of our own, and a changed build may not simply be called Firefox.
  - Chrome's list has the graphics card and no separate video decoder. Chrome is closed, so only Google can change it. In our own browser, which uses the same engine, we can.
  - On PCs none of this is needed: there the decoder is part of the graphics card, which both browsers allow.
  - On the license: for VLC, mpv and Firefox the GPL one should be fine. Loaded into a closed program such as Chrome it is a doubtful case, and one of our own avoids the question. So I lean to our own. T2071 measures what works first, then this comes to you as a choice.
- 2026-12-27T13:44Z owner: Yes, let's write our own then.
  - And from what I understand, we should be able to get this working in our own browser + Chromium, but not closed source Chrome?
- 2026-12-27T13:45Z agent: Then we write our own. It is recorded as D444, and the work is a task of its own.
  - On the browsers, nearly:
  - Our own browser: yes. We build it, so we also change the list of devices it may open.
  - Chromium: yes when we build it, or once the Chromium project takes the change. The one people download from Flathub today has the same lock as Chrome.
  - Chrome: not by our own hand. But Chrome is built from Chromium. If that project takes the change, Chrome, Brave and the others get it with a later version. Proposing it to them is your call, and I bring it to you once a trial shows that it is what is missing.
  - There is a small chance that Chrome works without any change: it loads drivers before it locks itself up, and one of our own could open the decoder at that moment. We will try it, but do not count on it.
  - One thing you should know, since it came in after I gave you my lean: the study is done, and it leaned the other way.
  - Writing our own is a large piece of work, and we keep it up for good.
  - The existing one plays most HEVC test films on an M1 already, but only about half of the H.264 ones. It would have reached VLC and mpv sooner.
  - Neither of the two gets browsers working sooner.
  - I still stand by our own: we can ship it with every app, closed ones too, and we need no one's permission to change it. If the time matters more to you, say so here; nothing is written yet.
- 2026-12-27T13:47Z owner: Ok. Sounds like a good plan. We'll do a custom Chromium build in our flatpak to support this, and try to upstream it.
  - Let's have agents start work now to implement the component. If it's a lot of work, better start early. And goal should be full HEVC + Full H264. Is this all or are there other formats that the M1 can decode natively? ProRes maybe?
- 2026-12-27T13:54Z agent: Started. An agent is on the translator now, with full H.264 and full HEVC as the goal: every film the chip can decode is decoded by it, and what it cannot do goes to the processor with nothing lost on the screen. We measure that with the public test films for each format.
  - What the M1 decodes in hardware:
  - H.264, HEVC and VP9. VP9 is what much of YouTube uses, so it comes third.
  - ProRes: not the plain M1. Apple added it with the M1 Pro and M1 Max.
  - AV1: not the M1 either. It came with the M3.
  - ProRes needs another way in: the language that players speak for hardware decoding has no word for it. It matters for video editors on the Pro and Max, not for browsers. I note it for later and we do not build it now.
  - On Chromium: noted as your decision, both the build of ours and offering the change to the Chromium project. You see the text before anything is sent.
  - The build is the engine that our browser and every web view use, so it is Kit's work and one build, not two.
  - It cannot be built on this Mac or on GitHub's free machines. Kit brings you the question of renting one, with its price, before that step.
- 2026-12-27T13:56Z owner: Ok. Good.
- 2026-12-27T14:10Z agent: Where it stands: the half that lets apps open the decoder, and never the camera, is written and in its test run. The translator's design is being written now. On a Mac neither opens for people before the decoder's driver has its repairs.
- 2026-12-27T16:47Z agent: Our own translator between apps and a Mac's video decoder (T2078) has decoded its first films on an M1: nine films of our own in HEVC, 8 and 10 bit, every picture the same as the processor's, no fault from the kernel.
  - H.264 follows in the next folder. Films in apps on Macs open once the decoder's driver is made ready for apps.
- 2026-12-27T19:12Z agent: News, nothing to answer: our own translator plays its first films on the M1. All nine HEVC test films and all eight ordinary H.264 ones come out right, picture for picture, on the chip's own decoder. H.264 with 10-bit color is not right yet: the fault was on our side, its repair is written and gets its next try on the laptop. ProRes comes later, as you asked, on the Pro and Max chips. Still in the way of showing it in an app: the repairs to the decoder's driver, which wait for your word on telling its makers first.

## Done when

- [x] The owner has ruled
- [x] On a yes: an app gets the decoder and never the camera, by our patch to Flatpak and a rule that marks the decoder's files; a test holds it to that
- [ ] A video app from Flathub plays a film with the decoder on the M1

## Log

- 2026-12-26T17:33Z asked: May apps on a Mac use the Mac's video decoder? The decoder is a part of the chip that does one thing: it turns a video file into pictures. Without it the processor does that work, and the battery empties faster while a film plays. Today no app may use it, because we start from "block everything". It is a device of its own, so it needs your word. How it would work: an app that may already use the graphics card may also use the decoder. Nearly every app that shows something has the graphics card. The camera is a separate device and stays closed until the person says yes. Example: a video player from Flathub plays a film. With a yes it uses the decoder, and the person sees no question. With a no it plays the same film with the processor. - Which apps gain at once: video players built on GStreamer, such as Showtime and Clapper. - Which do not yet: browsers, mpv and VLC. They need one more piece, and I would bring that to you separately. - What it risks: the decoder is shared by all apps, as the graphics card is. I write that part to you in the chat, since this page is public. - What it costs: a small change of ours to Flatpak, to keep up to date. (1: Yes: an app that may use the graphics card may also use the video decoder (Recommended); 2: Yes, but with a switch of its own that the person sees when the app first starts; 3: Not for now: films play with the processor)
- 2026-12-27T13:28Z answered: option 1 (Yes: an app that may use the graphics card may also use the video decoder (Recommended)); What's the missing piece we need for browsers/VLC? We need all videos apps to do hardware decoding.
- 2026-12-27T13:29Z checked: The owner has ruled
- 2026-12-27T13:29Z started
- 2026-12-27T13:29Z The owner's answer is recorded as D442. The goal for every video app is T2071.
  - What is left here: the decoder is given with the graphics card, by a patch of ours to Flatpak and a rule that marks the decoder's files; it opens once the decoder's driver is ready for apps (T603).
- 2026-12-27T13:33Z Read D442 and the hardware notes. Sent the coordinator a short design: which files are marked, how Flatpak learns them, and who may open them. No code yet.
- 2026-12-27T13:35Z Design agreed by the coordinator. GStreamer pairs the two files with what a sandbox already has (read-only /sys); nothing more is needed, as read in its source. Building on base/video-decoder.
- 2026-12-27T13:49Z Built on base/video-decoder (7a60f8097): the Apple variant's rule, Flatpak patch 0013, test F27, the docs. Pushed for one run with [image] [accounts]. In a local trial with files made by hand, an app with the graphics card saw nothing without the patch and only the two linked files with it.
- 2026-12-27T13:57Z Written on base/video-decoder and read by the coordinator: the image's device rules name the decoder's two files, and our Flatpak gives those and no other to an app that may use the graphics card. Its image run is under way (F27).
- 2026-12-27T14:29Z Image run 52118113607: 26 of 27. An app with the graphics card gets the decoder's nodes, one without it does not. The three cases of a program that an app starts beside itself did not run, because the test's runtime has no sleep; the test is being repaired.
- 2026-12-27T14:47Z Run 52118113607: 26 of 27 jobs passed; F27 red from two faults in the test (a program the test runtime lacks, and a folder the portal needs that was not made). Repaired in 07c93218f, tests only. By hand with the portal all three sub-sandbox cases pass, and each went red with its protection removed. Running short-1 again: run 52125106890.
- 2026-12-27T15:11Z Run 52125106890 (short-1 on 07c93218f, against the image of run 52118113607): green, F27 passed with all seven cases. base/video-decoder is ready for the joint branch. Still to show: a film with the decoder on the M1.
- 2026-12-27T16:27Z The base's half is on `main` with the twelfth joint branch: an app that may use the graphics card also gets the video decoder, and a test holds it to that. On Macs it opens once the decoder's driver is made ready for apps.
- 2026-12-27T16:27Z checked: On a yes: an app gets the decoder and never the camera, by our patch to Flatpak and a rule that marks the decoder's files; a test holds it to that
- 2026-12-27T16:47Z Our own translator between apps and a Mac's video decoder (T2078) has decoded its first films on an M1: nine films of our own in HEVC, 8 and 10 bit, every picture the same as the processor's, no fault from the kernel.
  - H.264 follows in the next folder. Films in apps on Macs open once the decoder's driver is made ready for apps.
- 2026-12-27T18:28Z blocked: On main. Left: a film on the M1, which waits for the decoder driver's repairs
