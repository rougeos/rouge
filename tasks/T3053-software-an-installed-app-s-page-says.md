---
id: T3053
title: Software: an installed app's page says what the app may use
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T21:52Z
waiting: the owner
parent: T851
preview: canvas kit/t3053-app-access: Apps/Software/Installed app that asks for much; Apps/Software/Installed app that asks for nothing; Apps/Software/Installed app whose permissions can’t be read
---

## Goal

Every installed app’s page says “Permission information is unavailable.” Seen with images 37 and 39, on both processors, for apps of both sources.

Read in the code, not yet watched: the apps service tells Software what an app asks for, and on purpose not what the person has answered; it marks that as not for Software. Kit’s reader does not know that mark and takes it for not known. Software then drops also what it did receive.

So the page is to show what the app asks for, and for the person’s own choices lead to Settings, where they are. Only where the service truly gives nothing does it say so.

The words and the place are a design for the owner.

## Choice

An installed app’s page in Software said that its permissions are unavailable. It can now show them, in a section called Permissions:

- what the app has without asking, one line each (Network, Display, Audio, Graphics)
- one sentence with what it asks you for first: “It asks you first before it uses: files in your folders, the microphone, notifications.”
- where your answer about the microphone is: in Settings, under App Permissions
- for an app that asks for nothing, only “This app has no access without asking you.”

The technical names are under Show Permission Details. Open Preview shows three apps. Is this right?

1. Yes, as it is. The page before installing then gets the same words
2. Yes, as it is, and leave the page before installing alone
3. Not yet, I write in the thread what to change

Lean: 1

## Done when

- [x] The cause is seen in a test with the service’s real answer
- [ ] The owner says that the design is right
- [ ] Seen on an installed image, for an app that asks for much and one that asks for nothing

## Log

- 2027-01-01T12:17Z started: For desktop 92. The agent that found it repairs it.
- 2027-01-01T12:23Z preview: canvas kit/t3053-app-access: Apps/Software/Installed app that asks for much; Apps/Software/Installed app that asks for nothing; Apps/Software/Installed app whose permissions can’t be read
- 2027-01-01T12:29Z Cause: the service does not tell Software what the person answered, and Software took that as a reason to hide the whole report, so the page said permission information is unavailable. Proved with the service's answer in a test. Kit's reader needs no change.
  - A design is on branch kit/t3053-app-access: an installed app's page says what it asks for, as before installing, and one plain line says where the microphone and identity answers are in Settings. No link: Kit cannot open Settings at App Permissions.
  - Canvas entries: much, nothing, and can't be read. Stills looked at in light and dark; the Mac module is built (run 53137874865). Software: 326 tests pass, types pass. Not seen on an installed image.
- 2027-01-01T12:32Z checked: The cause is seen in a test with the service’s real answer
- 2027-01-01T12:35Z A trial merge of the design onto the joined page (kit/t3034-t3039-join, 666000423b) has no conflict; there 343 Software tests and types pass.
- 2027-01-01T13:39Z The coordinator looked at the three entries. What the page says is right now; the words get one more pass before the owner is asked: Graphics stands twice, an app that asks for nothing says so twice, and the sentence about what it asks for reads badly.
- 2027-01-01T13:40Z Second pass on the design, kit/t3053-app-access: an installed app's page is titled Permissions, says each access once (a partly refused request is in the details), names what the app asks first (files, microphone, notifications, identity; the camera is not a thing the image asks about), says an app with nothing in one line with no details to open, and shows source and branch only in the details. The page before installing is unchanged. 327 Software tests and types pass. Stills in light and dark looked at. Not seen on an installed image.
- 2027-01-01T13:41Z preview: canvas kit/t3053-app-access: Apps/Software/Installed app that asks for much; Apps/Software/Installed app that asks for nothing; Apps/Software/Installed app whose permissions can’t be read
- 2027-01-01T13:41Z Second pass looked at by the coordinator, f8068b27a0: 327 tests of Software and types pass. Ready for the owner.
  - One thing to know: “It asks you first before it uses …” holds on an image that asks. Today’s test images do. A product image does not limit apps yet, and Software is not told which kind it runs on, so this has to be settled before a release.
  - The page before installing is unchanged. It says “When you open the app, you’ll be asked about …”, which is not exact for the microphone: that is asked when the app first records.
- 2027-01-01T13:41Z asked: An installed app’s page in Software said that its permissions are unavailable. It can now show them, in a section called Permissions: - what the app has without asking, one line each (Network, Display, Audio, Graphics) - one sentence with what it asks you for first: “It asks you first before it uses: files in your folders, the microphone, notifications.” - where your answer about the microphone is: in Settings, under App Permissions - for an app that asks for nothing, only “This app has no access without asking you.” The technical names are under Show Permission Details. Open Preview shows three apps. Is this right? (1: Yes, as it is. The page before installing then gets the same words; 2: Yes, as it is, and leave the page before installing alone; 3: Not yet, I write in the thread what to change)
- 2027-01-01T17:23Z For the same words on the page before an install: an editor’s request to run commands outside is shown as refused today, and a person could think that the editor won’t work with an environment. It does once it is linked (T2980).
- 2027-01-01T18:21Z Merges cleanly into desktop 93 as it is; types and Software's tests pass on the Mac; stills identical to the preview. Its join with T2891 is kit/t2891-t3053-on93 (af3e2108ab). Nothing landed.
- 2027-01-01T21:52Z unblocked: The question is withdrawn. The owner, 2027-01-01, wants Software’s page for an app redesigned in a task of its own: T3124. How this page looks is asked there.
