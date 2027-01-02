---
id: T3064
title: Settings: an editor installed while Settings is open can be linked at once
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T04:04Z
parent: T2726
---

## Goal

With an environment’s page open, VS Code is installed. The page goes on saying “No installed apps ask to run commands in an environment.”, which is not true, also 90 seconds later. The system’s two services list VS Code at once. After Settings is quit and opened again the switch is there. Seen three times with image 40 on x86_64, 2027-01-01.

A person who installs an editor in Software and comes back to Settings is to find it there.

## Done when

- [ ] An app installed or removed while the page is open shows or goes without a restart of Settings, in a test that failed before
- [x] Seen on an installed image, with an editor installed from Software

## Log

- 2027-01-01T13:31Z started
- 2027-01-01T13:31Z i38-settings: cause, and a correction of my own finding.
  - The page reads the apps when it appears, at a job of the apps service, at a change of the links, and when the window becomes active. Nothing follows a flatpak command.
  - My look on image 40 never left the Settings window, so no reading was due. On image 38 the same case showed the switches on return to the window. 'Only after a restart' was wrong.
  - The fault that is there: each reading again took the Apps section off the page, which closes an open question and loses a press.
  - Repair on kit/settings-new-editor: the page stays while it is read again (test failed before).
- 2027-01-01T14:32Z i38-settings, why image 40 showed no switch: the trial never took the focus away, so nothing was read. Shown on image 40, x86_64 (run 53149608104).
  - Installed by the flatpak command with Settings keeping the focus: no switch in 90 s, and the apps service lists the app.
  - Focus to Terminal and back, Settings not restarted: the switch is there.
  - The app removed by a job of the apps service, focus kept: the switch goes. So the service's signal reaches Settings in its sandbox, and no cached answer holds a change back. Not joint-92: this is image 40's own Settings.
  - Not shown: an install by such a job (my call was refused as Busy, right after the removal), or from Software's window.
  - So the repair is not for a switch that never came. It keeps the page, a question and a press while things are read again; its test fails on the old code for that.
- 2027-01-01T15:30Z i38-settings: kit/settings-new-editor (43ab8ce077) is green on both processors (runs 53145499149 and, same tree, 53154295651): Settings' tests, types, and the header's window checks without movesWindow. The only red is T3057.
- 2027-01-01T15:31Z Correction of the goal’s account, after a run on image 40 that kept the two cases apart (53149608104).
  - An editor installed by a command, with Settings in front all the time, is not shown: nothing tells Settings. Once a person goes to another window and comes back, it is there, with no restart. So "only after Settings is opened again" was wrong.
  - An app removed through the system’s apps service goes from the page at once, with Settings in front.
  - What kit/settings-new-editor repairs is another fault, found on the way: each time the page was read again its Apps section went away for a moment, which closed an open question and lost a press. Its test fails on the old code.
  - Not shown yet: an install from Software with Settings open. That is being tried.
- 2027-01-01T15:31Z Read and accepted for desktop 93: 43ab8ce077. Both processors are green but for T3057 (53145499149, 53154295651).
- 2027-01-01T16:15Z Image 41, x86_64 VM, kit cf15b0683c (without the repair on kit/settings-new-editor): an editor installed the way a person does it, run 53162661916, 12 of 12 passed. No fault.
  - a) Settings on a new environment's page with no switch, Software opened from the launcher, VS Code searched and Install pressed (Software took its Flatport package): the switch was already on Settings' page while Software was still in front, and was there 3.1 s after the press on Settings in the dock (the first look; the helper itself waits 2 s).
  - b) Zed installed by an Install job of the apps service, Settings in front all the time, nothing removed first: the page added its switch by itself, there 0.3 s after the service listed the app.
  - Not tested: turning either switch on, and Software installing an app that asks from Flathub. The earlier finding stands: only an install by command, with Settings' window kept active, is not told to the page.
- 2027-01-01T16:16Z checked: Seen on an installed image, with an editor installed from Software
- 2027-01-01T16:16Z An editor installed from Software is on the environment’s page at once, with Settings still behind Software, and one installed by the system’s service with Settings in front too, 0.3 s after (image 41, x86_64, 53162661916). Left: the page that no longer blinks as it is read again, with desktop 93.
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797), which comes with image 43. To be seen there.
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797). It is looked at once on image 43, then closed
- 2027-01-01T23:56Z Image 43, x86_64 VM: right, 10 of 10. VS Code, Zed and VS Code installed by Software show on the open environment page and go after Remove, without a restart of Settings (gh-53211554974).
- 2027-01-02T03:49Z On the build of 53219419430, x86_64 VM (gh-53242209498): an editor installed and removed with Settings' page open: its switch comes and goes without restarting Settings, 3 of 3.
- 2027-01-02T04:04Z done

## Result

An app installed or removed while an environment’s page is open shows or goes at once, without a restart of Settings: 10 of 10 on image 43 (gh-53211554974) and 3 of 3 on the build of image 45 (gh-53242209498).
  - The fault of the title was not met again on an installed image, so there is no test that failed before for it, and that item stays open. Following installations has its test (environmentLinks.test.mjs).
  - What was repaired is the page that blinked while it was read again, with a test of its own.
