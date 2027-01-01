---
id: T3053
title: Software: an installed app's page says what the app may use
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T12:35Z
parent: T851
preview: canvas kit/t3053-app-access: Apps/Software/Installed app that asks for much; Apps/Software/Installed app that asks for nothing; Apps/Software/Installed app whose permissions can’t be read
---

## Goal

Every installed app’s page says “Permission information is unavailable.” Seen with images 37 and 39, on both processors, for apps of both sources.

Read in the code, not yet watched: the apps service tells Software what an app asks for, and on purpose not what the person has answered; it marks that as not for Software. Kit’s reader does not know that mark and takes it for not known. Software then drops also what it did receive.

So the page is to show what the app asks for, and for the person’s own choices lead to Settings, where they are. Only where the service truly gives nothing does it say so.

The words and the place are a design for the owner.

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
