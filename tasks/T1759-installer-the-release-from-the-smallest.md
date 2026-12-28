---
id: T1759
title: Installer: the release, from the smallest disk to the published file
status: in-progress
owner: t1876-into
area: os
created: 2026-12-26
updated: 2026-12-28T11:44Z
blocked: The first stick made from published images, which needs the product's desktop, and the trial on real hardware. The look at the test PC without Nvidia's driver is done.
parent: T1558
---

## Goal

The installer becomes something a person can download and use: the last stage of its design (D428).

Until then everything runs on TEST keys and with a test's smallest disk of 24 GiB.

It waits for the stages before it (T1559, T1561, the start-up keys, the screens) and for real signing keys, which do not exist yet.

## Done when

- [x] One smallest disk, held by the service and told to the screens as needed_bytes: a disk sold as 64 GB is accepted, a smaller one is refused (D428). The TEST image keeps its own number
- [ ] Tests have shown whether 64 GB is roomy enough, or the owner is asked about 128 GB before the release
- [x] One stick holds the standard system and the one for Nvidia cards, and picks the right one
- [ ] The published file comes with its size, hash and signature in a form a program can read, and a finished stick can be checked (for the stick tool, T745)
- [ ] Tried on real hardware with a person beside it: firmware settings, keys, the whole way to the first sign-in

## Log

- 2026-12-27T07:18Z assigned: t1876-into
- 2026-12-27T07:18Z The first three items can start now: the stages before them are in the tenth joint branch, and none of them needs a real signing key. A design of one page first.
  - The published file and the trial on real hardware still wait: for the keys, and for a person beside the machine.
- 2026-12-27T07:19Z started
- 2026-12-27T07:19Z Reading the decisions and measuring what the two system images share, for a design of one page.
- 2026-12-27T07:31Z Measured on the sealed images of main's run 52053463787, file by file: the Nvidia system adds 672 MB to the standard one (53 files); 84 of its 95 layers are the standard one's.
  - Tried: one store holds two systems, keeps each shared file once, and gives every layer of the second back as it was (103 of 103), with the right fingerprint.
  - Next: the page with the choices, for the coordinator.
- 2026-12-27T07:32Z The design page is written and with the coordinator. Seven choices wait for an answer; no code before it.
- 2026-12-27T07:39Z The page is accepted, with all seven choices as proposed. Building on base/one-stick, in this order:
  - first a whole installation of the second system from the stick's store, started with Secure Boot on, as a cloud run; nothing else is built before that holds;
  - then the rule for the card, the smallest disk, and two comments of the interface.
- 2026-12-27T07:41Z The design is accepted: one stick with both systems (about 0.72 GB more on the stick, 0.25 GB more to download), the installer picks by the card, 64 GB is the smallest disk it names.
  - First to be built: a whole installation from the stick's own store.
- 2026-12-27T07:46Z Written, not yet run: the second system from the stick's own store.
  - The stick's signed command line gives its fingerprint; the installer works it out from the store before anything is written, and compares the installed disk with it again.
  - A stick whose second system is missing or damaged is refused on a computer that needs it ("make the stick again"); the standard system is never installed in its place.
  - The test I16, in part IG: such a stick installs its second system with no network, and the disk starts with Secure Boot on.
  - Checked so far: the unit tests, and the unpacking on a tiny store. The whole installation needs a cloud run; it waits for the next joint branch to be pushed.
- 2026-12-27T07:53Z Pushed for its first cloud run (run 52077737938, the images alone); then part IG alone on that image.
  - Added after the coordinator's reading: each layer from the stick's store is compared with its digest as it is written, because bootc takes a wrong one from a folder without a word (tried).
  - A damage that shows only after the disk was erased is said as before it: make the stick again, and the disk is empty now.
  - Meanwhile, locally: the card rule's tests and comparison with the driver's own list, then the smallest disk's file.
- 2026-12-27T07:58Z Written while the images build, not pushed yet:
  - the rule for the card is compared with the list in the driver's own package at each build: 299 cards of this driver from number 1E02 up, 879 older ones up to 1DF6, so the rule (from 1E00) parts them exactly;
  - the smallest disk the screens ask for is a file of the image; one up to 5 % smaller is taken, and without the file none is offered;
  - the two comments of the interface, as accepted;
  - the test I16 also offers a disk of 62 GB and refuses one of 60 GB where 64 GB is asked for.
  - Unit tests are green. The first whole installation from a stick's store runs once the images are built.
- 2026-12-27T08:39Z The images are built (run 52077737938, green, 46 minutes; no job for the kernel's or the driver's cache was behind it on this branch). Part IG alone runs on them now (run 52082680008): the first whole installation from a stick's store, and the installation beside another system.
- 2026-12-27T08:39Z Correction to the entry before: the reason given there for the 46 minutes was a guess. Measured: the framework's native module alone took 14 minutes and the build 19, against none and 3 in run 52056199774. Why they were not in the cache was not looked into.
- 2026-12-27T09:04Z The first whole installation from a stick's own store holds (I16, run 52082680008, attempt 1): no network, Secure Boot on, a made-up Nvidia card.
  - The installed disk starts with Secure Boot on, with the fingerprint that the stick's signed command line gives, and follows its own name.
  - A stick that lost its second system is refused before anything is written.
  - 135 s for the installation: 61 s to copy the system from the store, 44 s to install it, 26 s to check it. The second system added 79 MB to the stick (two nearly equal test images).
- 2026-12-27T09:05Z The second system installs from the stick's own store: test I16 passes in a virtual machine with Secure Boot on, no network and a made-up Nvidia card (run 52082680008).
  - 135 s in all, 61 of them copying. A stick whose second system cannot be found is refused, and nothing else is offered in its place.
  - The rest of the change (the rule for the cards held to Nvidia's own list, the smallest disk as a file of the image) is read by the coordinator and accepted. Both outside readers have it now.
  - Not shown: a real Nvidia card, and the product's two images on one stick.
- 2026-12-27T09:05Z Steps 2 to 4 are accepted, and main is merged into the branch locally (one line in a test met main's own repair of it; main's is kept). Unit tests are green on the merged tree. Not pushed: the outside readers' points come first, then one push with the images and the update tests.
- 2026-12-27T09:14Z Both outside readers have read the change; their points are judged and the repairs are with the author. One push with a new image follows.
  - Two readers found that the new check for the smallest disk could never pass, because of its name. That would have cost a whole image build.
  - Reading the whole stick before the disk is erased is a task of its own.
- 2026-12-27T09:17Z Review points repaired, locally; unit tests are green on macOS and Linux. The push with the images and the update tests waits for the second run of the installation beside another system (I15).
- 2026-12-27T09:27Z The eight review points are repaired (00469a223), read and accepted. Pushed once as soon as the second attempt of part IG is green.
- 2026-12-27T09:35Z The second run of the installation beside another system passes too (I15 and I16, run 52082680008, second attempt). The part takes 30 minutes, 22 of them the tests.
  - The repaired change is pushed once, with a new image and the update tests: run 52088969266.
- 2026-12-27T10:29Z The pushed change is green as a whole: images and all 16 parts of the update tests (run 52088969266, 52 minutes).
  - A stick with both fingerprints on its signed command line installs the second system with Secure Boot on and no network (I16). A disk of 62 GB is offered where 64 GB is asked for, one of 60 GB is not.
  - The build holds the rule for the cards to the driver's own list: older drivers' up to 1DF6, this driver's from 1E02.
  - Part IG took 38 minutes on a slower runner, so the parts' time limit goes from 100 to 115 minutes; that commit is local, and needs no run of its own.
  - Not shown: a real Nvidia card, and the product's two images on one stick.
- 2026-12-27T10:41Z Branch base/one-stick (74e967601) joined to base/joint-11; its run 52088969266 is green: I1 to I9, I15 and I16. Lands with the eleventh.
- 2026-12-27T10:41Z blocked: the eleventh joint branch's full run and landing
- 2026-12-27T11:34Z The eleventh joint branch's full run started at 11:34Z on 022977caf (run 52102315716).
- 2026-12-27T14:12Z checked: One smallest disk, held by the service and told to the screens as needed_bytes: a disk sold as 64 GB is accepted, a smaller one is refused (D428). The TEST image keeps its own number
- 2026-12-27T14:12Z checked: One stick holds the standard system and the one for Nvidia cards, and picks the right one
- 2026-12-27T14:12Z unblocked
- 2026-12-27T14:12Z On main since 14:00Z with the eleventh joint branch (90c7e62ba). One stick holds both systems and picks the right one (I16); the stick is read whole before a disk is erased with the next batch (T2016). Next: a look on the test PC without the Nvidia driver, once main's image is published.
- 2026-12-27T15:46Z blocked: On main. Left: two pictures from the test PC (the installer's screens without the card's own driver), which the coordinator takes today, and the first stick made from published images.
- 2026-12-27T16:35Z The look at the test PC without Nvidia's driver is done, and it settles the question whether our own compositor draws there
  - With the kernel's own driver for the card (nouveau), and with no driver at all, only the firmware's picture: the sign-in screen's compositor starts and draws over the whole screen, a padlock alone, as it should until T1276. With the usual driver back, the desktop is as before.
  - So the start entry with simple graphics, thought of for a black screen, is not built: this look shows no need for it. It was one card.
  - Not shown: a program's own window in these two cases (the compositor draws the padlock itself), the installer's screens with a person, and that computer started from the stick. They belong to the trial on real hardware.
- 2026-12-27T16:35Z blocked: The first stick made from published images, which needs the product's desktop, and the trial on real hardware. The look at the test PC without Nvidia's driver is done.
- 2026-12-27T19:55Z Item 4: a proposal for the description of the published stick file is written and with the coordinator, for the app that writes sticks. Nothing is published.
- 2026-12-27T20:15Z Item 4: the description of the published stick file is rewritten with the review by Apps.
  - Tried with made-up sticks, cut at each point of the new order: a stick that starts at all has a body that was already read back whole.
- 2026-12-27T22:19Z One more start of the test PC with somebody signed in and four apps open (image 1.20261227.7154): back in under a minute, no unit failed, no program crashed. The update's restart before it was the same.
- 2026-12-28T11:44Z The first program that writes our installer to a USB stick runs on Windows, Linux and macOS (D562, T745); it may follow the first release. From here it needs what a published stick comes with: its address, size, checksum and signature, and how each is checked.
