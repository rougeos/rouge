---
id: T3094
title: Software: show clear install progress and surface rouge-apps install failures visibly
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T19:08Z
---

## Goal

Show clear install progress and surface install failures visibly in Software (Store) instead of leaving the user with no feedback.

Owner (2027-01-01, live on M1 Air running Image 41): "Also, on [the M1 Air] I've started installed blender from the store. Since there's no progress I have no idea what it's doing. And I don't see it in the app list. Can you check what's going on?"

Observed live on the M1 Air (18:36:02-18:36:03Z):
- rouge-apps failed the Blender install job in 1 second (Failed { error: Failed, too_old: None }), but Software did not make the failure (or progress state) clearly visible to the user, leaving them thinking the install might still be running in the background.

Check both:
- Why the Failed state from rouge-apps wasn't clearly shown on Blender's page / Downloads / Installed list (and whether Software displays actionable error feedback + retry cleanly).
- Ensuring active installs show clear live progress (downloading/installing percentage or stage) so a user always knows what Software is doing.

## Done when

- [ ] When an install job fails in rouge-apps, Software immediately and clearly shows the failure state (and lets the user retry) instead of silently leaving the user guessing
- [ ] Active installs show clear live progress/stage feedback while downloading and installing
- [ ] Covered by automated Software tests and verified against a real rouge-apps install and failure

## Log

- 2027-01-01T18:54Z First reading of the code. Three things come together:
  - The service tells Software how many percent are downloaded, and Software shows only “Downloading…”.
  - A failed install is one grey line on the app’s page, “Software couldn’t finish the operation.”, and nothing in Library.
  - After such a failure the page probably offers no Install until it is reloaded, as in T3051.
  - Next: the same failure is made again on a real image to see what a person sees. Then the behaviour is repaired for desktop 94, and how progress and failure look is shown to the owner.
- 2027-01-01T18:54Z The OS coordinator found why it failed: Blender’s package asks for a graphics part from Flatport that the system does not take from there. The package may be repaired first, and then it installs on today’s image too. The system gets an error of its own for this, so that Software can say what happened.
- 2027-01-01T18:56Z The packagers have taken the part out of Blender and Stremio; both are being built again for both processors. Steam needs its own and goes on being refused until the system’s repair (T3093).
- 2027-01-01T18:57Z started
- 2027-01-01T18:57Z Taken. First the failure is made again on image 42 in a virtual machine (x86_64), with Steam from Flatport, which goes on being refused; pictures at 0.5, 1, 3 and 10 seconds, then Library and back to the page.
- 2027-01-01T19:02Z The rule that refused Blender goes altogether in a later image, by the owner’s word (T3093), so no error of its own is made for it. A failure without a reason still has to be seen in Software, and that is this task.
- 2027-01-01T19:07Z The behaviour part is on kit/t3094-failed-install: after every install that fails or is canceled the source is asked again and Install is back, the line stays until the next press, also after leaving the page, and is announced once. 367 Software tests and types pass on the Mac. The run on a real image that shows what a person sees today is still going (53184214981).
- 2027-01-01T19:08Z Seen on image 42 (x86_64, run 53184214981), Steam from Flatport found by search: the job ends within half a second (the service refuses the part org.freedesktop.Platform.Compat.i386).
  - At 0.5, 1, 3 and 10 seconds the page says the one grey line “Software couldn’t finish the operation.”, there is no Install, and the permissions box says “Reload this page to check the package’s permissions online.”
  - Library has no trace of it. Back to the page by the Back button: Install is there again and the grey line still is.
  - The front page has no Steam tile, so the way from a tile of the front page was not tried.
