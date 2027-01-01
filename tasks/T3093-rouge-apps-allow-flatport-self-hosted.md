---
id: T3093
title: rouge-apps: allow Flatport self-hosted runtimes so Flatport app installs succeed in Software
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T21:37Z
---

## Goal

Fix rouge-apps rejecting Flatport app installs (e.g. Blender) because Flatport is still restricted to 'apps only' while Flatport now self-hosts its own Freedesktop/GNOME/GL runtimes (T2890).

Observed live on the M1 Air (Image 41) when installing org.blender.Blender from Flatport in Software (18:36:02-18:36:03Z):
- rouge-apps: job 18f6b32150e35bc9-1: install org.blender.Blender from flatport, asked by Software
- rouge-apps: runtime/org.freedesktop.Platform.GL.default/aarch64/26.08 is from a source that gives apps only. It is no part of one of its apps, or an app would run on it, or something from another source would use it
- rouge-apps: job 18f6b32150e35bc9-1 ended: Failed { error: Failed, too_old: None }

Flatport now publishes self-hosted Freedesktop 26.08, GNOME 51, KDE 6.10, and GL.default runtimes (T2890) so Flatport apps install cleanly without Flathub. Update rouge-apps's source/runtime policy for Flatport (or allow Flatport's own runtimes cleanly under our security model) and verify installing org.blender.Blender from Flatport through rouge-apps + Software succeeds end-to-end on real hardware.

## Done when

- [ ] rouge-apps permits Flatport's self-hosted runtimes (org.freedesktop.Platform, GL.default, GNOME, KDE) as required by Flatport apps without rejecting them as 'apps only'
- [ ] Covered by an automated rouge-apps test installing an app + runtime from Flatport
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
