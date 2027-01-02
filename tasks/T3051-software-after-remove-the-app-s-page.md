---
id: T3051
title: Software: after Remove, the app's page offers Install again
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T04:04Z
parent: T851
---

## Goal

Open an installed app from Library, press Remove… and confirm. The app goes, but its page has no Install button, even a minute later. Going back and opening the app again shows it. Seen twice, with image 39 on arm64, 2027-01-01.

The page is to offer Install as soon as the app is gone and a source still has it. Where no source has it, the page says so.

## Done when

- [x] A test on the whole app shows Install after Remove, from Library and from Discover, and fails before the repair
- [x] Seen on an installed image

## Log

- 2027-01-01T12:17Z started: For desktop 92. The agent that found it repairs it.
- 2027-01-01T12:20Z Cause: a page opened from Library had no sources' offers, and a page of an installed app had no chosen source, so after Remove nothing was looked up. The page now takes the source a press on the tile would. Tests on the whole app failed before; they fail the same on kit/t3039-app-page, and the change applies cleanly on it. 332 Software tests and types pass on the Mac.
- 2027-01-01T12:20Z checked: A test on the whole app shows Install after Remove, from Library and from Discover, and fails before the repair
- 2027-01-01T12:34Z Desktop 92 is merged into kit/t3051-after-remove (ed085c262a): 332 Software tests and types pass. A trial merge onto the joined page (kit/t3034-t3039-join, 666000423b) has no conflict, and there 349 tests and types pass. The hosted run on both processors was started again.
- 2027-01-01T13:02Z The one head with T3063 on top is kit/t3063-press.
- 2027-01-01T14:07Z Read by kit's coordinator and joined into desktop 92 (fbb27e418f), with T3052 and T3063
- 2027-01-01T14:07Z Kit has read it and joined it into desktop 92 (kit/joint-92, fbb27e418f).
- 2027-01-01T14:39Z Confirmed on x86_64 too, on the joined head (53148838178).
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760), in image 42. Left: seen on an installed image.
- 2027-01-01T18:09Z Image 42, x86_64 hosted (runs 53173105239, 53176366923), NOT right from Discover: search 'calculator', open the page, Install, Remove…, Remove: the page says 'App removed.' and 'Reload this page to check the package's permissions online.' with no Install until Reload is pressed, 2 of 2. From Library Install is back at once.
- 2027-01-01T18:09Z Not right on image 42 (x86_64, 2 of 2, 53173105239, 53176366923): an app found by search, installed and removed on the same page, leaves “App removed.” and a hint to reload, and no Install. From Library it is right. So the tests’ stand-in for the service differs from the real one. Being looked into; the repair goes into desktop 93 or 94.
- 2027-01-01T18:13Z Cause: on a page reached by search the source is chosen before Install, so after Remove nothing it was chosen by changes and no Look is sent. The tests passed because they only removed an app that was installed when its page was opened, never one installed on that page. Repair and a test that fails without it are on kit/t3051-again (ec2742c09e, from joint-93); 345 Software tests and types pass, and 366 with kit/t3034-only93 merged in, no conflict. A run on image 42 with the repaired bundle over the image's is going (53178734531).
- 2027-01-01T18:16Z Desktop 93 closes without it; it is the first for desktop 94, with a proof against the real service.
- 2027-01-01T19:19Z On image 42 (x86_64) the image's own Software shows it: after Remove the page found by search says “App removed.” and asks for Reload, no Install (53183424540). A bundle mounted over the image's is refused by the service, so the repaired one is now built into the image before sealing (running).
- 2027-01-01T19:37Z Proved on image 42 (x86_64, real service, 53186870309): with the repair's lines added to the image's own Software and built into the image, Install is back after Remove with no word of Reload, twice on the page found by search and once from Library.
- 2027-01-01T19:37Z Proved on a real image 42 with the repaired program in it: Install is back after Remove without Reload, twice on a page reached by search and once from Library; the same image without the repair shows the fault (53186870309, 53183424540). Handed to Kit for desktop 94, inside T3094’s branch.
- 2027-01-01T21:48Z On main with desktop 94 (8bb87493d5), green on both processors. Open until it has been seen on image 44
- 2027-01-01T21:48Z On main with desktop 94 (8bb87493d5): a failed install can be tried again. The first image with it is 44.
- 2027-01-02T03:29Z On the build of 53219419430, x86_64 VM (gh-53240505219): after Remove on the page reached by search, Install is offered without Reload.
- 2027-01-02T04:04Z checked: Seen on an installed image
- 2027-01-02T04:04Z done

## Result

After Remove, the app’s page offers Install again without Reload. Seen on the build of image 45, which is on main (x86_64 virtual machine): gh-53240505219.
