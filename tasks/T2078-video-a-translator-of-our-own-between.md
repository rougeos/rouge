---
id: T2078
title: Video: a translator of our own between apps and a Mac's decoder
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2027-01-01T20:45Z
parent: T2071
---

## Goal

VLC, mpv and other players use a Mac's video decoder, with nothing changed in them.

They ask for hardware decoding in one language (VA-API), and a Mac's decoder speaks another (the kernel's interface for stateless decoders). This is the piece between the two: a library of our own, under MIT, that the system gives to every app at once.

The owner chose our own over an existing library under GPL-3.0 on 2026-12-27 (D444): "Yes, let's write our own then."

Whoever writes it has not read the source of the existing one, and does not read it.

## Done when

- [ ] A short design: what each format needs, how a picture reaches the app without a copy, how it is tested without a Mac, and the order of the formats
- [ ] It plays H.264, HEVC and VP9 against a made-up decoder in a virtual machine, and refuses damaged video without a crash
- [ ] Every app gets it through one piece that the system supplies; no app is changed
- [ ] VLC and mpv from Flathub play a film with the decoder on the M1
- [ ] Read by both outside readers: it reads untrusted video inside apps

## Log

- 2026-12-27T13:49Z started
- 2026-12-27T13:49Z Design round started: reading the VA-API headers, the kernel's headers and documentation; no source of the existing library is opened.
- 2026-12-27T13:52Z Change of plan, from the coordinator: the goal is every H.264 and HEVC film the chip can decode; the rest is refused at the start.
  - The design names the border between the common part and the formats, so that a second agent can take one format.
  - Read so far: the kernel's and VA-API's headers and the kernel's documentation, side by side.
  - Next: a small recording driver, to see which calls and fields the players really send.
- 2026-12-27T14:01Z A small recording driver ran under VLC 3.0.24, mpv 0.40 and FFmpeg 7.1 in a container. It decodes nothing; it writes down what they ask.
  - All three want a picture's memory before they name a codec. VLC makes 46 pictures at once for the HEVC clip and cycled through 42.
  - VLC never waits for a picture before it shows it, so our library has to wait.
  - Written in Rust it is 333 KB, exports one name, and needs nothing newer than glibc 2.33. The oldest runtime in use on Flathub is Freedesktop 21.08.
  - Next: field-coded and 10-bit films, then the design page.
- 2026-12-27T14:11Z The design stands: build/t2078/design.md. HEVC first, H.264 beside it by a second agent, VP9 third.
  - The border between the common part and the formats is one trait: bytes in, bytes out, no system calls. One file a format.
  - Tried: after a failure in mid-film neither mpv nor VLC goes back to the processor. At the first picture mpv does, VLC does not. So a film is refused when the decoder is opened, or not at all.
  - Tried: FFmpeg leaves two header fields empty, so we read the slice headers ourselves.
  - Going on with stage 1: the common part and plain HEVC, on base/video-translator.
- 2026-12-27T14:14Z The design is accepted by the coordinator; stage 1 begins (the common part and plain HEVC).
  - Added by the coordinator: the parts that read film data forbid unsafe code, and a check holds that.
  - Added: one fuzz target a format from the start; recorded calls of the public films stay out of the repository; a film of absurd size is refused before the kernel is asked.
  - The second agent starts on H.264 when the border is pushed.
- 2026-12-27T14:20Z Interlaced H.264: nothing a player says before the first picture tells it from a progressive film (tried with VLC 3.0.24 and mpv 0.40.0, on interlaced frames and on separate fields).
  - When every picture is refused, mpv goes over to the processor after 3 or 4 errors.
  - VLC does not go over: all pictures failed and none was taken for display.
  - Still to try: failing at an earlier call of the picture.
  - Stage 1: the border to the formats, the bit reader and the HEVC structures are written, not compiled yet.
- 2026-12-27T14:27Z Stage 1, first part pushed to base/video-translator (f040d31cb): the border to the formats, the bit reader, and HEVC's translation (Main and Main 10).
  - Passed: 9 tests, the linter, and one minute of the HEVC fuzz target (4.1 million inputs, no fault).
  - A stray unsafe line outside the border folder stops the build; tried.
  - Not tried yet: a real film, a player, or any decoder. The driver's own part comes next.
  - The second agent can start on H.264; what it must know is in os/video-translator/README.md.
- 2026-12-27T14:32Z Pushed 870b04e17: a format's start now also returns a plain sequence of the film's size and depth.
  - The decoder then names its own buffer size, and refuses a film beyond it before the first picture.
  - V4L2's structures and call numbers are in, held against a C compiler.
  - Next: the calls to the kernel, the pictures' memory, and libva's side.
- 2026-12-27T14:40Z The kernel's virtual decoder can be loaded on GitHub's hosted machines, x86_64 and arm64 (run 52123738234).
  - So the test with real players needs no virtual machine of ours.
  - That run is red only because its script called a tool that was not installed; the check job in it passed, with a minute of fuzzing.
  - Written since: the kernel's calls, opening the decoder, picture memory, and one film's queue. They compile; nothing has run them yet.
- 2026-12-27T14:58Z Interlaced H.264 in VLC: no way found to make it go over to the processor by itself.
  - Tried on the stub: refusing at the start of a picture, at its parameters and at its hand-over, each with six error codes. VLC 3.0.24 kept asking each time and took no picture for display.
  - mpv does go over after 3 or 4 errors.
  - The driver's own part is pushed (83132d438): libva's calls, the queues and the pictures' memory. A run with the kernel's virtual decoder is under way (52125547568).
- 2026-12-27T15:08Z First runs with the virtual decoder: libva loads the driver, and with the call tracer FFmpeg decoded its 10 pictures through it (run 52126783193).
  - At full speed with the kernel's traces switched on, FFmpeg hung. The thread that had handed over the first picture was gone, so a fault inside the kernel's tracing is suspected, not yet shown. The next run checks that (52127348330).
  - An agent waits in the queue for the shared light slot for several minutes at times (five were waiting at 06:53).
- 2026-12-27T15:10Z A whole film goes through the driver with the kernel's virtual decoder: FFmpeg, 50 of 50 HEVC pictures without an error, on x86_64 and arm64; copied to the processor they are 50 different pictures (run 52127348330).
  - The virtual decoder decodes nothing, so this shows the way through, not that a picture is right.
  - The hang was in the kernel, not in the driver: the virtual decoder's trace of an optional control that a request leaves out reads address 0. The test now leaves those two traces off.
  - The pictures' parameters agree with GStreamer's but for the order of the list of earlier pictures. A comparison by meaning, over all of HEVC's controls, runs next.
- 2026-12-27T15:21Z mpv plays an HEVC film through the driver on the virtual decoder: 50 of 50 pictures by the decoder, x86_64 and arm64 (run 52128927970).
  - Two 8-bit films give the decoder the same as GStreamer does, 98 fields over 50 pictures. Two fields differ and cannot be known through libva; the README says why nothing is lost.
  - Not yet: a 10-bit film with many tools is refused by the driver at each picture, and VLC did not get as far as the driver on the test's virtual screen. Both are being looked into.
  - Found by reading and fixed: a slice list with one entry point only, and a decoder that takes one slice at a time but also offers whole pictures.
- 2026-12-27T15:24Z 4:2:2 films (many cameras record them) are a later step for both formats, after the first try on a Mac: the pinned library has a profile for each.
- 2026-12-27T15:37Z The comparison with GStreamer found a real fault of ours: HEVC's scaling lists were turned from the film's order into rows a second time. libva already has them in rows. Every film with such lists would have shown damaged pictures. Fixed, with a unit test; a film with lopsided lists now goes through the test.
  - Also fixed: Main 10 was offered by a decoder that opens for 8 bits only, so a 10-bit film was refused at its first picture. Now a profile is offered with all its depths or not at all, and FFmpeg goes on with the processor (run 52129977729).
  - The two short-term lists, even spacing without tiles, and zeros after a slice agree with GStreamer now, over four 8-bit films.
  - Formats can name the kernel's menus that they want to ask (asked for T2088): commit 96b8c8a03.
  - Open: on x86_64 one run hung at its last picture when slices went one by one, and the virtual decoder did not answer any program after that. It is being repeated.
- 2026-12-27T15:56Z Five 8-bit HEVC films now give the virtual decoder the same as GStreamer does, on x86_64 and arm64: every field but two, for whole pictures and slice by slice, with lopsided scaling lists too (run 52133043662).
  - The two fields are the ones that libva does not carry; they are in the README.
  - The hang: the virtual decoder's own drawing read address 0 at the end of a film, when its file was closed with requests still on their way. The driver now waits for them first. Before: three of four first tries hung. After: none of eight.
  - A decoder that does not answer can no longer hold the player: every wait has an end, and the closing of such a decoder goes on beside the player. No decoder that never answers has been tried yet.
  - Main 10 cannot be shown on the virtual decoder, which has no 10-bit layout. The first real answer comes from the laptop.
  - A folder for a real decoder is written: eight films, each picture's checksum against the processor's. On the virtual decoder it finds every picture wrong, as it must.
  - Open: VLC does not decode through the driver yet in the test, for want of shared pictures in the test's software drawing.
- 2026-12-27T16:06Z The whole test is green on x86_64 and arm64 (run 52134247764): five 8-bit HEVC films as GStreamer has them, a 10-bit film left to the processor, mpv, and a decoder that stops answering.
  - The silent decoder: a test library whose first film gets no answer from its tenth picture on, and whose closing never ends. The driver notices it, a second film in the same player plays whole, and the player ends after 2 seconds.
  - Found while writing that test and fixed: ending a film held a lock that other films need, for up to 2 seconds.
  - VLC is out of the test. It needs a display whose graphics take shared pictures, which the test machines do not have. The README says so.
  - The folder for the laptop is ready for the coordinator to read. Where there is no decoder it says "not tried".
- 2026-12-27T16:12Z Stage 1 is accepted. Three things before the next stage:
  - A fault that T2088 found is being repaired: a picture of more than 8 slices, handed over slice by slice, stopped the driver. The picture's memory went to the decoder only after its last slice, and the ninth slice waited for the first.
  - The laptop's folder will open the decoder's two files only, chosen from what the kernel lists, so that no camera is opened.
  - The structures are to be checked against the base's own libva, 2.24.1.
- 2026-12-27T16:18Z The fault with more than 8 slices a picture is repaired (b39527cdb). A film with 12 slices plays whole and slice by slice on x86_64 and arm64, and agrees with GStreamer (run 52135748775). T2088's author has the commit.
  - Our copies of libva's structures and numbers agree with the base's own version, 2.24.1: 261 places and numbers. The check fails when a field is moved, and runs with the others from now on.
  - The laptop's folder now opens the decoder's two files only. Its test beside a virtual camera is running.
- 2026-12-27T16:32Z Both outside readings are in and judged. Their first part is being repaired now, before the laptop's folder goes out.
  - Done since the last entry: the library loads next to glibc 2.33, the oldest runtime in use, whatever it is built with. No old system is needed to build it.
  - The 147 public HEVC conformance films are fetched and listed. A run of all of them on the virtual decoder is written and waits for the repairs.
- 2026-12-27T16:45Z Review points repaired, the first part. Commit 699b3ffc8 on base/video-translator, run 52139137874: green on x86_64 and arm64.
  - The films also play whole on a slow virtual decoder with as few places for pictures as can do.
  - The library loads next to glibc 2.33 on both.
  - The folder for the laptop is made from this commit. It was tried here without a decoder, and with the processor in the decoder's place.
- 2026-12-27T16:48Z On the laptop: nine films of our own decode on an M1 with every picture right.
  - 8 and 10 bits, twelve slices a picture, scaling lists of their own, odd sizes, and a large one. The kernel said nothing, and it was the first try.
  - The player was FFmpeg in a folder of ours. VLC and mpv from Flathub have not been tried there, so that item stays open.
  - Next: the second part of the review points, then the public conformance films, then one folder with both formats.
- 2026-12-27T17:02Z One folder with both formats is ready for the laptop: the nine HEVC films, nine for H.264, and the rough parts.
  - Rough parts: a film of each format opened ten times in a row, both at once, ended in the middle, and the player killed in the middle.
  - Tried here without a decoder, and with the processor in the decoder's place. H.264 is as it stands on its branch (T2088), with the first part of the review points in.
- 2026-12-27T17:17Z The rest of the review points is repaired: a4436b1e4 on base/video-translator, run under way.
  - Each repair that a test without a decoder can show has one, and each of these fails with the repair taken out.
  - New checks: our copies of the kernel's structures against its headers, libva's in two versions, and the crate's tests under Miri.
  - The laptop script kills the player only with KILL=1.
- 2026-12-27T17:23Z The review points' second part is in (a4436b1e4): the run is green on x86_64 and arm64.
  - On the laptop: 8-bit H.264 is right, 10-bit is not yet. T2088 looks for our own fault first; until it is settled 10-bit H.264 is not offered.
  - Next: every public HEVC conformance film on the virtual decoder. The first run is under way.
- 2026-12-27T17:59Z Public HEVC conformance films: 131 of 147 pass on the virtual decoder, whole and slice by slice. The other 16 have their reason in the list (10 with 10 bits, 4 with a side it does not take, 2 that FFmpeg itself does not read whole).
  - They found one fault of ours, repaired with a test: the order of long-term references.
  - A recorder and a replay without a decoder are in. The run of the last commit is on its way.
- 2026-12-27T18:05Z The run of the public HEVC films is green: 131 of 147 pass, 16 have their reason in the list, none fails without one. Not yet on a real decoder.
  - Next: one folder for the laptop with both formats and these films, when T2088's own films are sorted.
- 2026-12-27T19:47Z The laptop's next folder of films is being prepared: 103 public H.264 films, five of them with 10 bits, played by the same library.
  - It is built once the H.264 half has a green run, which is under way (T2088).
- 2026-12-27T19:49Z T2088's run with the public H.264 films is green (52160191918): 98 play, whole and slice by slice; the others are refused with their reason.
  - The laptop's next folder is being made from that commit (5f73cd7ea), with both formats and their public films.
- 2026-12-27T20:10Z The next folder for the laptop is ready, with both formats and their public films, and is with the coordinator. Its script was tried here without a decoder: every part passed.
  - It is to show whether 10-bit H.264 is right now, and the pictures of the public films for the first time.
- 2026-12-27T20:10Z The second folder for the laptop is made and tried here with the processor in the decoder's place, and is with the Mac's coordinator. It adds the public films of both formats, the repaired 10-bit H.264, and two questions that only a real decoder answers.
- 2026-12-27T20:14Z The laptop has played the second folder: 10-bit H.264 is right now, on the laptop too, and both open questions are answered (our reading of a slice's offset is the right one; the films with order count type 1 play). Six of the public films still give wrong pictures there; the cause of each is looked for.
- 2026-12-27T20:33Z Third try on the laptop: all but a few of the public films are right, 10-bit H.264 too.
  - Four of those few were our comparison, not the decoder: repaired in the test. The rest is played again from a small folder.
  - High 10 is offered now, and HEVC's list of earlier pictures starts with those in use: base/video-h264 at c4e431ba4, run 52167539006 under way.
- 2026-12-27T20:41Z Run 52167539006: six of seven jobs green. The seventh ended early: GStreamer crashed on one film by chance, and the test took that for a fault of the kernel. Repaired and pushed again.
- 2026-12-27T20:46Z Run 52168492090 on bd0530349 (base/video-h264): all seven jobs green. All 131 public HEVC films that the list has as passing do so with the new order of the list, whole and slice by slice.
  - The small folder for the laptop is ready.
- 2026-12-27T21:06Z The laptop's third trial is good: all seventeen parts passed. The six films that were wrong in the second trial are right now, and the change of HEVC's list of earlier pictures is what repaired two of them (five tries each way).
  - Both outside readers now read the H.264 half and the part that both formats share.
- 2026-12-27T21:19Z Both outside readers have read the second form of the translator. One list went to the authors of T2078 and T2088. It asks for this, none of it built yet:
  - A picture that could not be translated no longer leaves an older one in its place to refer to.
  - The end of a film waits for its last picture.
  - A picture whose parts did not all come is refused.
  - What a film does not use is not checked, so that films of other players are not refused for it.
  - Then: the same runs again, and the landing. No third reading; the coordinator reads the difference.
- 2026-12-27T21:19Z The second readings are judged. Work on the first part of the points taken begins on base/video-translator, from bd0530349.
- 2026-12-27T21:42Z Review points repaired: the first part of the list is done, on base/video-translator.
  - 77 unit tests pass, also under Miri; both fuzz targets ran for 20 seconds without a finding.
  - The full run is made once, by T2088, on the joined head.
- 2026-12-27T21:44Z The coordinator has read all the repairs of both halves (bd0530349 to e333043fd) and accepts them. Left: the full run on e333043fd, then the landing with a joint branch.
- 2026-12-27T21:56Z Both halves of the review repairs are joined on base/video-h264, at e333043fd.
  - Its full run, 52175935876, is green in all seven jobs.
  - Next for the laptop: one 10-bit film with this build, together with the small folder that is still to be played.
- 2026-12-27T21:59Z Both formats' last run is green (52175935876, seven jobs), and the translator is in the fifteenth joint branch.
  - It stays in no image and no package. That comes after the decoder driver's repairs.
  - The opening of 10-bit films changed with the last repairs, so a short fourth trial on the M1 follows with a pack of its own.
- 2026-12-27T22:02Z A short folder for the laptop is ready, from the library at e333043fd.
  - Six films of our own: the plain and the 10-bit one of each format, and a large 10-bit one of each.
  - A dry run with the processor in the place of the decoder passes in all 11 parts.
  - The film that goes on smaller in the same surfaces is not in it: FFmpeg makes new surfaces when the size changes.
- 2026-12-27T22:17Z The short folder for the laptop now also has the five public films of H.264 High 10, so one round is enough.
  - All five are films of frames, so none has to be refused. None is published with a checksum of its pictures: FFmpeg decodes each whole and is the judge.
  - The dry run, with the processor in the place of the decoder, passes in all 16 parts.
- 2026-12-27T22:26Z The last trial on the M1 passed: all 16 parts, picture for picture the same as FFmpeg's.
  - Among them for the first time a 10-bit H.264 film in 3840x2160 and the five public 10-bit H.264 films that had never been played on a real decoder.
  - So every public conformance film that the library does not refuse has now been played there.
  - What is left waits for the decoder driver's repairs: the trial with damaged films and under load, and the package that brings the library into apps.
- 2026-12-28T00:06Z blocked: What is built is accepted and lands with the fifteenth joint branch (its full run is going). After that it waits for the owner's word on telling the makers of the decoder's driver.
- 2026-12-28T01:45Z blocked: What is built is on main, in no image. It waits for the owner's word on telling the makers of the decoder's driver.
- 2027-01-01T18:50Z unblocked
- 2027-01-01T18:50Z Owner (2027-01-01): approved packaging and enabling the M1 video decoder translator on TEST/dev images only right now (gated off on product images with a build check, same pattern as T2950) so hardware video decode can be verified live on the M1 Air without waiting.
- 2027-01-01T18:53Z started
- 2027-01-01T18:53Z The owner's word, passed on by lead-coordinator on 2027-01-01: "Yes, but no one is using the product right now, we don't even ship the product image. ... Then let's stop wasting time and let's move."
  - The library goes into the dev image for Macs now, for players outside and inside a sandbox.
  - Product images wait until the decoder's driver is made ready for apps. The build stops if one holds the library.
  - An agent packages it on base/video-driver. Then the films are played on the M1 Air.
- 2027-01-01T18:53Z Packaging agent started: reading how libva finds a driver and how Flatpak runtimes pick up extensions; branch base/video-driver.
- 2027-01-01T19:05Z Way into sandboxed apps found: an unmanaged extension named ...GL.host, branch 1.4, in the image's app installation; Flatpak counts host as an active graphics driver, so no variable and no catalog. Element, product guard entries and a no-Mac check are written; building locally.
- 2027-01-01T19:07Z The owner's decision, 2027-01-01: "Ok yeah. Let's go ahead with the patches, and let's prepare a normal bug report. This way we don't embargo and can move forward."
  - The decoder driver's repairs go into our kernel (the next revision). A bug report is written for the owner to read and send.
  - Then damaged films and load are tried on the M1 Air. When that is green, the library may go into every image; until then the dev image alone has it.
- 2027-01-01T19:29Z Pushed 64e3fcf29b to base/video-driver: the driver is built, installed in the image and for sandboxed apps, and named in the product guard. The generic image's keys are unchanged. Run 53188011064 (the Mac image alone) is going.
- 2027-01-01T19:37Z The decoder's repairs for the next kernel are read by the coordinator; they are pushed after two small changes in the other half. The report for the driver's own project is ready for the owner to read.
- 2027-01-01T19:40Z The driver is packaged for the dev image for Macs (base/video-driver, 64e3fcf29b): for the image's own players and for apps in a sandbox, with no new right for an app. The build refuses a product image that holds it. Its image is being built (run 53188011064); then it is tried on the M1 Air.
- 2027-01-01T19:50Z The kernel with the decoder's repairs is published (rev11) and pinned. One image for Macs with it, the video driver and the Neural Engine is being built (run 53190524253); films are tried on the M1 Air with that one.
- 2027-01-01T20:45Z Run 53188011064 passed on base/video-driver (64e3fcf29b).
  - On the built image the driver loads through the image's libva and from a sandbox: it refuses cleanly with no decoder, and opens the kernel's virtual decoder with H.264 and HEVC.
  - The product check refuses an image that holds it. Waiting for review and merge; nothing is published, and nothing has run on a Mac from this image.
- 2027-01-01T20:45Z The driver is packaged for the development image of the Mac and that image is built and green (run 53188011064). It reaches the image itself and sandboxed apps without any change to an app. No film has been played with it on a Mac yet: that comes with the image that also holds the new kernel, which is being built.
