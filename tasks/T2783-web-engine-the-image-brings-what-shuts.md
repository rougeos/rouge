---
id: T2783
title: Web engine: the image brings what shuts its pages in
status: done
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T07:09Z
parent: T2732
---

## Goal

A page in the browser runs in a small sandbox of its own, inside the app's. If a page breaks into the program that draws it, it still reaches nothing of the person's.

The framework's half is ready (T2732). The image has to bring a small helper program, zypak, and the engine's folder and launcher in the form the framework expects. The framework's half alone would show no page, so this comes first or in the same image.

With it, the condition goes that nobody signs in to an account in Cosmos.

## Done when

- [x] The helper is built from source at its pinned commit for both processors, with its licence texts, and passes the library check
- [x] The web engine's extension holds the engine and the helper in a folder of their own for each version, so that an update under an open app never mixes files
- [x] The launcher starts the engine through the helper, and a package without it shows no page and says why
- [x] On the image, a test with an installed app shows that a page is shut in: no files of the person, no network of its own, no other process, and it is red when the helper is missing or runs pages open
- [x] Cosmos opens a page on an image with 16 KiB memory pages with all of this in

## Log

- 2026-12-30T11:21Z Taken from the desktop's coordinator, with what the image has to bring. The trials use the framework's branch; it goes on main only after the outside readings and with the framework's build.
- 2026-12-30T11:21Z started
- 2026-12-30T11:24Z Read the framework's side. Writing the helper's element and the engine's new layout; short trials on hosted runners first.
- 2026-12-30T11:33Z On base/engine-walls: the helper built from source with room for patches of ours, the engine's new layout and launcher, the tests. Source checks passed here. A trial on hosted x86_64 and arm64 is running (52741244835, 52741248322).
- 2026-12-30T13:42Z First hosted trial on both processors stopped at the 45-minute limit while building parts of the base that our cache holds and a hosted job does not. Nothing of the helper was run. The trial now builds only what it needs and runs again.
- 2026-12-30T14:38Z Hosted trial on both processors (runs 52768226148, 52768230582) with the helper unpatched: a page is drawn and shut in, the helper and the folder come out the same twice, an open app keeps its own engine across an update and a new start takes the new one, and both red cases turn the outside look red.
  - The patches of ours for the helper are now in, at the framework's head; the trial and an image run are running again with them.
- 2026-12-30T14:51Z Now at the framework's final head (base/engine-walls 546fe7b1be). The image test (DL7) also runs the framework's three checks of shut-in pages on the installed extension, one of them again with the development switch in the app's environment.
  - Hosted trials 52774246423 (x86_64) and 52774250252 (arm64) and the image run are going.
- 2026-12-30T15:06Z Hosted trials at 546fe7b1be passed on both processors (52774246423 in 800 s, 52774250252): all lines as expected, with the three checks of shut-in pages, the update under an open app and both red cases. The image run 52774241690 is building.
- 2026-12-30T15:07Z Waiting on the image run 52774241690 (usual length of a run with the image; a watch ends it at the first failed job or its end).
- 2026-12-30T15:07Z checked: The helper is built from source at its pinned commit for both processors, with its licence texts, and passes the library check
- 2026-12-30T15:07Z checked: The web engine's extension holds the engine and the helper in a folder of their own for each version, so that an update under an open app never mixes files
- 2026-12-30T15:07Z checked: The launcher starts the engine through the helper, and a package without it shows no page and says why
- 2026-12-30T18:43Z Image run 52774241690 read. On the image the element builds on both processors, DL6, DL8 and DL10 pass, and Cosmos's page is shut in (G7); G7's one red check is the Software catalogue icon, red on Cosmos's branch too and not from this work.
  - DL7 was red only because the framework's check was copied into the app's data, where nothing can be run; it now goes with the test app's files, and a shorter image run checks it.
- 2026-12-30T18:45Z Waiting on two runs: the shorter image run 52815924438 (DL7 with the framework's check) and the 16 KiB variant image 52815993805. The VM slot for the 16 KiB check is asked for.
- 2026-12-30T19:34Z Shorter image run 52815924438: three of the framework's checks pass on the image; the fourth could not start its program, as the test read the engine's folder wrongly. Fixed, running again.
  - The 16 KiB variant run failed before building: the CI step that names cache entries stops for this variant (on main too). Fixed on the branch with a case in its self-test, and started again.
- 2026-12-30T20:34Z Image run 52824708102: DL6, DL8 and DL10 pass; DL7 has three of the framework's checks passing and every outside look, the fourth still failed because the test read the engine's folder with a program the stand-in Platform lacks. Fixed; running again. The 16 KiB image is still building.
- 2026-12-30T22:02Z 16 KiB check with the trial pin done (variant run 52824705296, mac-vm test G7): Cosmos opens a page and it is shut in; the one red check is the Software catalogue icon, red on Cosmos's branch too. It is repeated with the final pin, building now.
- 2026-12-30T22:02Z Coordinator: with 16 KiB pages, as on the M1, Cosmos shows pages and each page is shut in: all its checks pass in a virtual machine. It was the engine before its final version, so the check is made once more with the final one; that image is being built.
- 2026-12-30T23:58Z Coordinator: in image 34 together with desktop 82, whose full run has started. With the final engine all checks of shut-in pages pass on the image. The repeat with 16 KiB pages is under way.
- 2026-12-31T00:23Z checked: Cosmos opens a page on an image with 16 KiB memory pages with all of this in
- 2026-12-31T00:23Z Final pin (desktop 82): image run 52845608858 passes DL6, DL7 with the framework's three checks, DL8 and DL10; G7's one red is the Software catalogue icon. 16 KiB check repeated on the image of run 52845632728: Cosmos opens a page and it is shut in.
  - A hosted trial at the final pin now shows the two red cases again.
- 2026-12-31T00:24Z Coordinator: the final check with memory pages of 16 KiB, as the M1 has, has ended. With the final engine and desktop 82 every check of Cosmos passes in a virtual machine on arm64, with the page shut in. The one red row beside them is the picture in Software's catalogue, repaired since image 33. Not yet seen: the same on a real M1.
- 2026-12-31T00:43Z checked: On the image, a test with an installed app shows that a page is shut in: no files of the person, no network of its own, no other process, and it is red when the helper is missing or runs pages open
- 2026-12-31T00:43Z Hosted trials 52869999175 (x86_64) and 52870002022 (arm64) at the final pin: all as expected, with both red cases (no helper; a helper that runs pages open) turning the framework's check and the outside look red. The red cases are shown on hosted runners; the image shows the page shut in and no page without the helper.
  - Delegated work finished; for the coordinator: merge of base/engine-walls at 34173bbb84 with the pin on main's commit.
- 2026-12-31T00:43Z Coordinator: the closing report is read. With the final engine the installed app's page is shut in on the image, on x86_64 and with 16 KiB pages on arm64.
  - That the test goes red without the helper, and with one that runs pages open, was seen with the same package on hosted runners on both processors, not on the whole image. I accept that for the fourth item.
  - The engine's own delivery tests on an arm64 image run for the first time in image 34's full run.
  - Not tried on a real computer yet.
- 2026-12-31T04:20Z Coordinator: on main with image 34 (7ce0fed8bb). main's own full run is going (52900441777); it is closed when that is green and what is left on its list is seen.
- 2026-12-31T06:56Z Test PC, image 34: Cosmos, started from the launcher, opens a public page. Every page process has two system call filters, process numbers of its own and a network of its own that holds only the loopback.
- 2026-12-31T07:09Z done

## Result

Cosmos opens real web pages, and every page is shut in: no files of the person, no network of its own, no view of other processes. It is in image 34, held by the image's own test, and seen on the test PC with a public page.
