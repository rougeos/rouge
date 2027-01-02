---
id: T3094
title: Software: show clear install progress and surface rouge-apps install failures visibly
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T03:12Z
preview: canvas kit/t3094-open: Apps/Software/Install/Try it: Install fails, Try Again succeeds; Apps/Software/Install/Downloading 42%; Apps/Software/Install/Failed, no reason given; Apps/Software/Install/Library while installing; Apps/Software/Install/Library after a failed install
priority: high
---

## Goal

Show clear install progress and surface install failures visibly in Software (Store) instead of leaving the user with no feedback.

Owner (2027-01-01, live on M1 Air running Image 41): "Also, on [the M1 Air] I've started installed blender from the store. Since there's no progress I have no idea what it's doing. And I don't see it in the app list. Can you check what's going on?"

Observed live on the M1 Air (18:36:02-18:36:03Z):
- rouge-apps failed the Blender install job in 1 second (Failed { error: Failed, too_old: None }), but Software did not make the failure (or progress state) clearly visible to the user, leaving them thinking the install might still be running in the background.

Check both:
- Why the Failed state from rouge-apps wasn't clearly shown on Blender's page / Downloads / Installed list (and whether Software displays actionable error feedback + retry cleanly).
- Ensuring active installs show clear live progress (downloading/installing percentage or stage) so a user always knows what Software is doing.

## Thread

- 2027-01-01T20:00Z agent, iteration 1: Is it clear now what Software is doing while it installs an app, and what happened when that fails?
  - When you installed Blender, it failed within a second, and its page said so only in one grey line.
  - In Open Preview, start with the example called “Try it”. Press Install: the first try fails. Press Try Again: the second one works.
  - While it installs, the app’s page names the step (Waiting, Preparing, Downloading, Installing) above a moving bar. Only Downloading has a percentage, as the other steps don’t report one. Library, the list of your apps, shows the same.
  - When it fails, the page says so in red and offers Try Again. It gives the reason where one is known, such as no space or no network. Otherwise it says “Couldn’t install this app.”
  - The failed app also stays in Library until you press the x on its row.
  - One choice: Try Again in Library opens the app’s page, where you press Try Again once more. You see there again what the app may access. It could also install at once, which saves a press but skips that. I’d keep the page.
- 2027-01-02T01:06Z agent, state: no answer needed: Set aside for the larger rethink of Software. The work is kept on its branch; nothing to answer here.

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
- 2027-01-01T19:20Z The behaviour is ready on its branch (6c91991065): after every failed or canceled install Software asks the source again and Install comes back; the message stays until the next press, also after leaving the page, and is said once to a screen reader. 367 tests pass on the Mac; both processors and a real image come next.
  - Seen with it: the whole page shows “Loading the Catalog” for a moment when a job ends. It is looked into in the same piece.
  - The preview of progress and failure for the owner is being built.
- 2027-01-01T19:37Z The behaviour is read and handed to Kit for desktop 94 (13e32c8501): after a failure Install comes back, the message stays, and the page no longer vanishes while the apps are listed again. Tests pass on both processors (53187098130, 53187154998). The preview of how progress and failure look is next.
- 2027-01-01T19:37Z Kit: read at 13e32c8501 and joined into desktop 94, with T3051
- 2027-01-01T19:49Z Real image 42 run with pictures every 100 ms, Steam from Flatport, step 2 (53188992545): the page stays when the job fails, no 'Loading the Catalog'. Left to see: for about 0.1 s the permissions box says 'Checking permissions...' and the icon is the plain one. Install comes back and a second press starts a second job.
- 2027-01-01T19:49Z Step 3 is pushed on kit/t3094-open (09e1105e9d) for the design round. Stills looked at in light and dark; Software has no German yet, so the German ones are in English.
- 2027-01-01T19:54Z Carried on after the coordinator's session was renewed. The stills are looked at: progress and failure read well. Before the owner opens the preview, its sample data is made believable and the failed row in Library is lined up with the others.
- 2027-01-01T19:57Z preview: canvas kit/t3094-open: Apps/Software/Install/Try it: Install fails, Try Again succeeds; Apps/Software/Install/Downloading 42%; Apps/Software/Install/Failed, no reason given; Apps/Software/Install/Library while installing; Apps/Software/Install/Library after a failed install
- 2027-01-01T19:57Z The design preview is tidied and pushed (fa09d29466 on kit/t3094-open): the sample names Flatport and shows believable permissions, the title no longer moves when a failure is said, and a failed row in Library is as wide as the others. 367 tests and types pass on the Mac; stills of all entries looked at in light and dark.
  - The preview is set to five entries. Found: the words 'Nothing was installed' can be false in rare cases, left as they are until decided.
- 2027-01-01T20:00Z The preview is with the owner (kit/t3094-open, 3ee5e75670). “Nothing was installed.” is taken out: an install can fail after the app is already in place, so the sentence could be untrue. 367 tests and types pass on the Mac; the failure and the successful try were looked at as pictures.
  - Not seen: a real install with a long download. Blender is for that, once its new build is out.
  - Found beside it: when the person has the app from another source, the line that says so disappears as soon as the list shows that copy. It is repaired after the owner’s answer.
- 2027-01-01T20:01Z priority: high
- 2027-01-01T21:48Z On main with desktop 94 (8bb87493d5), green on both processors. Open until it has been seen on image 44
- 2027-01-01T21:48Z On main with desktop 94 (8bb87493d5): a failed install can be tried again. The first image with it is 44.
- 2027-01-02T01:05Z Set aside. The owner, as relayed by the lead, 2027-01-02T01:05Z: “The store need a big rethink anyway. But I have more important things to get to first.”
  - The question is out of the owner’s inbox. The branch stays as it is and is read again when the rethink begins.
- 2027-01-02T01:06Z no answer needed: Set aside for the larger rethink of Software. The work is kept on its branch; nothing to answer here.
- 2027-01-02T02:24Z Seen on an installed image (the build of 53219419430, x86_64, gh-53234019317), a first observation that is being repeated: after Install with no network, the page says that you are offline and has no Install and no Try Again, also once the network is back and after Reload. On image 43 Install stayed there.
- 2027-01-02T03:12Z On the build of 53219419430, x86_64 VM (gh-53238261513), page opened online, network off, Install pressed: the page says 'You're offline' and 'Connect to the internet to check permissions', with no Install or Try Again, 2 of 2.
  - It stays so 2 minutes after the network is back, although the service's Look answers an offer by then; Reload, or leaving the page and coming back, brings Install.
  - The build of image 43, same steps (gh-53238254857), keeps Install throughout, 2 of 2: new in this build.
  - After quitting and reopening Software, both builds say 'Reload this page to check the package's permissions online' and have no Install until Reload, 2 of 2 each.
