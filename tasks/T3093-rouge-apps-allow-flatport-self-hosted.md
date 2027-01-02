---
id: T3093
title: rouge-apps: allow Flatport self-hosted runtimes so Flatport app installs succeed in Software
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-02T03:28Z
---

## Goal

Fix rouge-apps rejecting Flatport app installs (e.g. Blender) because Flatport is still restricted to 'apps only' while Flatport now self-hosts its own Freedesktop/GNOME/GL runtimes (T2890).

Observed live on the M1 Air (Image 41) when installing org.blender.Blender from Flatport in Software (18:36:02-18:36:03Z):
- rouge-apps: job 18f6b32150e35bc9-1: install org.blender.Blender from flatport, asked by Software
- rouge-apps: runtime/org.freedesktop.Platform.GL.default/aarch64/26.08 is from a source that gives apps only. It is no part of one of its apps, or an app would run on it, or something from another source would use it
- rouge-apps: job 18f6b32150e35bc9-1 ended: Failed { error: Failed, too_old: None }

Flatport now publishes self-hosted Freedesktop 26.08, GNOME 51, KDE 6.10, and GL.default runtimes (T2890) so Flatport apps install cleanly without Flathub. Update rouge-apps's source/runtime policy for Flatport (or allow Flatport's own runtimes cleanly under our security model) and verify installing org.blender.Blender from Flatport through rouge-apps + Software succeeds end-to-end on real hardware.

## Done when

- [x] rouge-apps permits Flatport's self-hosted runtimes (org.freedesktop.Platform, GL.default, GNOME, KDE) as required by Flatport apps without rejecting them as 'apps only'
- [x] Covered by an automated rouge-apps test installing an app + runtime from Flatport
- [ ] Verified live on the M1 Air installing org.blender.Blender from Flatport via Software

## Log

- 2027-01-01T18:54Z started
- 2027-01-01T18:54Z Cause: the image still says of Flatport that it gives apps only. That was so until Flatport began to host the shared parts that apps run on (T2890). An app of Flatport that names one of these parts itself, as Blender does with the graphics part, is refused since then.
  - The repair is the one designed in T2890: a list in the image of the shared parts that Flatport may give, in place of the word apps-only. Everything else from it stays refused.
  - Being tried on the test PC now, with a way around it for today.
- 2027-01-01T18:55Z A worker (shared-parts) has started on the repair: a list in the image of the shared parts that Flatport may give. Branch base/shared-parts.
- 2027-01-01T18:56Z Seen on the test PC too: the same refusal, within a second.
  - Flatport looked through all its 160 apps. Three name shared parts themselves: Blender, Stremio and Steam.
  - Blender and Stremio do not need to. Both are being built again without it, and then install on the images that people have today.
  - Steam needs its parts and waits for the change in the system, which an agent is writing (base/shared-parts).
- 2027-01-01T18:58Z The change is written (list, both halves, Look, new refusal NotFromHere, image check); now running the service's tests in the build machine.
- 2027-01-01T19:02Z The owner decided against a list of allowed shared parts: Flatport is to be the default, before Flathub. The list is dropped; now removing 'apps only' altogether and taking each runtime from the first source in the image's order.
- 2027-01-01T19:04Z The owner decided: Flatport is the default before Flathub, also for the parts that apps share, with no list of allowed parts: "What do you mean explicitely allowlisting runtimes? We want flatport to be the default, before flathub. Did we allowlist runtimes for flathub?" (2027-01-01, through lead-coordinator).
  - The word apps-only goes. A part that apps share comes from Flatport first, for apps of Flathub too, and from Flathub when Flatport lacks it. What is installed stays with its source.
  - On the test PC Blender installs from Flatport with today's image once the graphics part is there from Flathub. So nothing else stands in its way.
- 2027-01-01T19:38Z Pushed base/shared-parts (d3af2e0566 and ba246dc980). The service's tests pass (226 and 3), and the new ones fail without the change. Flatport is now asked first for every runtime; 'apps only' is gone. Waiting for the run with the accounts tests on a built image.
- 2027-01-01T19:42Z Read by the coordinator, nothing to change: a shared part comes from the first source in the image's order that has it, Flatport before Flathub; Flathub is asked when Flatport has not the part or has not answered after five seconds. Its tests on a built image are running (run 53188979303). It is in image 44.
- 2027-01-01T20:17Z The owner's decision is recorded: D579, shared parts come from Flatport first.
- 2027-01-01T20:42Z Seen from the PC: Flatport has the Nvidia graphics parts for the driver of our image (620.85.02), the one for 64-bit and the one for 32-bit programs. A driver version that it lacks still comes from Flathub.
- 2027-01-01T21:07Z Image run: the dictation check's app install did not end in 300 s. It runs with no network, and now Flatport is asked as well as Flathub; the check answers both names itself. Committed, to be pushed when the run ends.
  - Seen from this: where a name gets no answer at all, 'flatpak install' from another source waits for Flatport and for Flathub in turn.
- 2027-01-01T21:37Z Run 53188979303 ended: all accounts parts pass but two. DT: the install timeout, fixed. FP: one App Store row still expected Flathub where a job now waits for Flatport first (fixed), and F38, which the base branch fails too and has fixed since. Both parts now run again on that image.
- 2027-01-01T22:34Z On the image of run 53188979303 the two parts run again: DT passes (run 53203040095); in FP (run 53203396534) every row passes, F30 and F14 among them, but F38, which the base branch fails too and has fixed since. Done from my side; the branch's head is 0ca069fa01.
- 2027-01-01T22:34Z Checked on a built image: Flatport gives the shared parts first, for apps of any source, and Flathub comes after it. Image 44 has it, in its full run now.
  - Left: Blender from Flatport on the test PC, once the owner gives it free again.
- 2027-01-01T23:01Z Blender and Stremio are published in Flatport in the repaired form. Apps installs and opens both from Software in a virtual machine, on image 43 now and on image 44 when it is out. The test PC is not used, as the owner paused it.
- 2027-01-01T23:29Z The owner has resumed testing on the test PC. Apps has asked the OS coordinator for a turn there: Blender and Stremio from Software with the real graphics card, on image 44 if it is out.
- 2027-01-01T23:32Z Image 44's full run found one thing: our own delivery tests took the real platform from Flatport, which now comes first, and it filled the test machine's small disk. The image is right; the tests no longer reach the real stores (d85ec435f6). They run again on the same image: run 53216745783.
- 2027-01-01T23:39Z On image 43 in a virtual machine (x86_64), Blender 5.3.1 and Stremio 1.3.1 from Flatport install from Software, open, draw their windows and are removed (runs 53215674558 and 53213410331). Looked at by the coordinator.
  - Blender fetches no shared part: it uses the image’s own. Stremio’s shared parts all come from Flathub, 1.55 GB in all with a second copy of the graphics part, as image 43 does not ask Flatport first yet.
  - Next: the same on image 44, where Flatport is asked first, then the test PC with its real graphics card. arm64 and the M1 Air are still to be tried.
- 2027-01-01T23:39Z Flatpak on Stremio’s shared parts: every GNOME 51 app fetches them, so they are expected. To be seen on image 44: all five come from Flatport and none from Flathub, and the image’s own GL.default is used, with no second copy fetched.
- 2027-01-01T23:57Z Image 43, x86_64 VM: Blender and Stremio install from Flatport, open and are removed (gh-53215674558). Stremio's shared parts still come from Flathub. The M1 Air item is not seen.
- 2027-01-02T02:36Z Blender and Stremio tried from Flatport on image 45, on a virtual Mac with 16 KiB pages, with Flatport first and Flathub second.
  - Blender 5.3.1: installed in about 3 minutes, opens, draws, and can be removed. It brought no shared part.
  - Stremio: installed in under 30 seconds, opens and shows its catalog, and can be removed. All five of its shared parts came from Flatport, none from Flathub.
  - To look at: it downloaded its own copy of the basic graphics part (140 MB), although Blender ran without one.
- 2027-01-02T02:37Z Why Stremio downloaded its own basic graphics part, as the Flatpak coordinator explains it: an app's shared system that is installed for one person takes its add-ons from the same place, not from the image's. Blender uses the image's shared system, so it used the image's graphics part too.
  - It is how Flatpak works and no fault. The cost is 140 MB, once for each person, when the first such app is installed.
- 2027-01-02T03:28Z checked: rouge-apps permits Flatport's self-hosted runtimes (org.freedesktop.Platform, GL.default, GNOME, KDE) as required by Flatport apps without rejecting them as 'apps only'
- 2027-01-02T03:28Z checked: Covered by an automated rouge-apps test installing an app + runtime from Flatport
- 2027-01-02T03:28Z On main with image 45. What is left is the last point, Blender from Flatport on the M1 Air itself, once that image is on it.
