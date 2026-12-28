---
id: T1016
title: Preview — Read an image through Kit inside a Flatpak
status: done
owner: t102-quick-look
area: kit
created: 2026-12-23
updated: 2026-12-27T23:33Z
parent: T681
---

## Goal

The generated Preview entry point in T1014 uses the public picture calls. On 8297f3d5e even a PNG returns unsupported because there is no reader inside a Flatpak.

Use the confined route from T675 with the shared framework extension and one open, read-only document. Keep the public calls the same for apps.

## Done when

- [x] Agree on the path with OS. Check dimensions and pixels, cancellation on replacement, cleanup and failure without the helper. Keep decoding confined with no network.
- [x] Check a generated image through the packaged path on both targets. Measure time to dimensions and the first picture for T865. Track PDF and installed access separately.

## Log

- 2026-12-23T20:15Z assigned: t102-quick-look
- 2026-12-23T20:15Z Scheduled, beside T522. Pictures first (size and pixels of one read-only document); PDF waits for its programs in the extension. The path of the helper in the extension is agreed with the OS side on T1017.
- 2026-12-23T20:15Z started
- 2026-12-23T20:30Z A picture is read inside a real Flatpak: stock platform 26.08.6, an app with only a window and the graphics card, the helper of today's dev image in a throwaway extension (x86_64, hosted run 51430325337, kernel 7.0).
  - The real helper's checks: 15 of 15. By the public calls JPEG, PNG, WebP, GIF, TIFF, BMP and SVG are read; AVIF and JPEG XL were not tried. A PDF is unsupported, as decided.
  - A file that the app only has through the document portal is read.
  - Without the helper, and without Flatpak's portal on the system: unsupported, said once in the log.
  - The right to talk to the portal: an app cannot be without it. Told not to talk to it, the app still read the picture.
  - Times there: a sandbox 48 ms, of which flatpak-spawn itself is 2. A small PNG 55, a JPEG of 12 megapixels 83, of 24 megapixels 101. The size alone comes after 58.
  - One start in place of two for onFacts would gain 2 to 3 ms, and the size would come no sooner. The two starts stay.
  - Found: a cancel took up to 296 ms. The likely cause: one that came while the portal was still starting the helper let it decode to its end. Changed on the branch; both architectures run now to see if that was it.
- 2026-12-23T20:30Z A picture is read inside a real Flatpak (hosted run 51430325337): seven kinds through the public calls, a file from the document portal, and an app told not to talk to the portal. A sandbox costs 48 ms there.
- 2026-12-23T20:35Z The cause given for the slow cancel was wrong, and the change made for it was worse (hosted run 51431169818, x86_64).
  - With SIGTERM through flatpak-spawn, cancels of a helper that was already decoding took 274 to 300 ms: the signal does not end it, and it decodes to its end.
  - One of 60 cancels never ended. It was given up after 15 s and left a process behind.
  - Now a cancel sends no signal in a Flatpak. It closes the helper's output, and the helper ends itself then, as its page says. 63 package tests pass with a stand-in; the real trial runs on both architectures.
  - The same trial kills flatpak-spawn 200 times, to see whether --watch-bus can leave a process behind too.
  - arm64 (hosted run 51431179748, before this change): the real helper's 15 checks pass there too, and the public calls read the same kinds. A sandbox takes 79 ms on that runner, a JPEG of 24 megapixels 127.
- 2026-12-23T20:49Z Two things said earlier were wrong, seen in the trials of 78671ab77 (hosted runs 51433208903, x86_64, and 51433218916, arm64).
  - "Two or three canceled reads overlap": on a slower x86_64 runner ten did, and a cancel took up to 118 ms. The real helper's check failed there for it.
  - "--watch-bus left nothing behind in 400 tries": in the next 400 it left one sandbox half made, for good (arm64).
  - Changed:
  - A new read waits while two canceled ones are leaving, and one canceled as it waits is never started. The new test fails without it.
  - --watch-bus is out. Nothing sends the helper a signal: it ends itself when its output closes, also when the app dies.
  - The trials of both architectures run again, with 400 apps that die as they read.
- 2026-12-23T20:54Z Ready for the outside readers: kit/t1016-flatpak-pictures at c2c3bfb7e (the code is that of 1a98a3508, tried in a real Flatpak on both architectures: hosted runs 51434846204 and 51434856309).
  - The real helper's 15 checks pass. Of twenty quick changes, at most two helpers ran at once.
  - 180 cancels on each: at most 58 ms on x86_64, 86 on arm64. An earlier x86_64 runner, a slower one, took up to 118, nearly all of it the start of the sandbox.
  - Nothing left behind after 400 readers killed as they read, nor after 41 whole apps.
  - Not tried: AVIF, JPEG XL, PDF, and the helper in our real extension (T1017).
- 2026-12-23T21:05Z The coordinator read it whole and found nothing. Both outside readers have it now.
- 2026-12-23T21:19Z Read by both outside readers; repairs under way.
- 2026-12-23T22:20Z The repairs after the outside readings are written, each with a check that was seen to fail without it (91 in the package, on macOS and on both Linux architectures).
  - Found in a real Flatpak on the way: of the signals flatpak-spawn hands on, only SIGINT ends what the portal started. A program that sleeps ended in 4 ms by it, and was left behind by SIGTERM, SIGHUP and SIGQUIT. The call sends it to a helper that has not ended at nine tenths of its 15 s.
  - The app's environment does not reach the new sandbox.
  - Running: the whole trial on the final code, on both architectures.
- 2026-12-23T22:27Z Head for the coordinator's reading and the full run: kit/t1016-flatpak-pictures at 132b817b7. Tried in a real Flatpak on both architectures (hosted runs 51451938220 and 51451948685): the package's 91 tests, the real helper's 15 checks, and nothing left behind after 180 cancels, 400 readers killed and 41 whole apps killed.
  - A helper that goes on with its output closed is ended by the signal, and is gone when the answer comes. One that ignores that signal outlives the call, as the call's text now says.
  - Not tried: AVIF, JPEG XL, PDF, and our real extension (T1017).
- 2026-12-23T22:29Z The check that each helper has an open file of its own was seen to fail on Linux with the caller's file handed on instead (hosted run 51453234137). It fails at the caller's place in the file; the writing half of it was not reached there. With that, every check of the repairs has been seen to fail.
- 2026-12-23T22:29Z The repairs after both outside readings are read by the coordinator at 132b817b7 and accepted. Tried in a real Flatpak on both architectures. It goes in with the next joint tree, whose full run is its run.
- 2026-12-23T22:30Z Read whole and accepted by the coordinator. Last head, with the fifth tree merged in: f8a32b91c.
- 2026-12-23T23:29Z Made again as one commit on today's main: e9941f7a3 of kit/t1016-landing takes the place of f8a32b91c. Types and plain tests pass; this head has not run on Linux itself.
- 2026-12-23T23:47Z Two of the plain tests failed once on a Mac under heavy load. The cause is in one test, not in the code: it cancels four helpers within 1.5 s, and on that machine they had not started by then. Three tests of that kind now have 4 s.
  - The head to land is f102cc71b of kit/t1016-landing. It is repeated under load on both architectures (gh-51466677316, gh-51466707872).
- 2026-12-24T00:15Z Ready to land: e52dad37b of kit/t1016-landing. A second test had a fault of the same sort (its stand-in could end by itself before the signal it waits for), mended in the test file alone.
  - The plain tests passed 9 times of 9 on each architecture, 6 of them with 6 or 20 busy programs a processor beside them (gh-51467028626, gh-51467061184).
- 2026-12-24T01:55Z No work left here but one pick: the change is in the seventh joint tree and waits for its run and landing.
  - The tree has the second of the two test repairs and not the first (f102cc71b, more time for a helper to start on a busy machine); told to the coordinator. Test file only.
- 2026-12-24T01:56Z The missing test repair is ready on the joint tree's head: 997a1b2cb of kit/t1016-repair, one test file. Plain tests on the Mac: 90 pass, 1 skipped, which runs on Linux alone.
- 2026-12-24T02:26Z On main in 287e717e8, read by both outside readers; kit run 51486420154 and desktop run 51480052883, read job by job (Linux arm64 and macOS). Its tests' last repair, for a loaded machine, comes with the next tree. Left: the packaged path on x86_64 and the times.
- 2026-12-24T03:53Z blocked: finished; waits for the seventh joint tree's full run and landing
- 2026-12-24T05:05Z Its tests' last repairs are on main in 9f5b0c1e8. Left: the packaged path on x86_64 and the times.
- 2026-12-24T05:22Z blocked: On main. What is left is OS's image: the packaged path on x86_64, and the times to the first picture.
- 2026-12-25T21:21Z The packaged path is shown on both architectures by OS's T1017 (run 51810335045's images; 32 checks each): an installed app of ours on the stock Platform reads a JPEG, a PNG and an AVIF through the framework's call with the right size and pixels, a broken file gives an error, and each read is in a sandbox of its own that reaches no file of the account, no bus and no network.
  - Left of this task: the two times, from the call to the size and to the first picture. Asked of OS for the next run of that test.
- 2026-12-27T21:45Z blocked: On the image: it becomes a line in the image's delivery test (T2213).
- 2026-12-27T23:33Z checked: Agree on the path with OS. Check dimensions and pixels, cancellation on replacement, cleanup and failure without the helper. Keep decoding confined with no network.
- 2026-12-27T23:33Z checked: Check a generated image through the packaged path on both targets. Measure time to dimensions and the first picture for T865. Track PDF and installed access separately.
- 2026-12-27T23:33Z done

## Result

An installed app of ours reads a picture through the framework's call, each read in a sandbox of its own with no network: shown on both processor types with a JPEG, a PNG and an AVIF, and with a broken file, which gives an error.

The times on the image, in a virtual machine: 58 ms from the call to the size of a small JPEG or PNG, 57 to 60 ms to its pixels. Both are recorded at every run of the base's image tests from its sixteenth on.

PDF has its own tasks.
