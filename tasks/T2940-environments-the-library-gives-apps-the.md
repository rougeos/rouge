---
id: T2940
title: Environments: the library gives apps the images and the apps that can be linked
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T19:58Z
parent: T2937
---

## Goal

Settings lets a person choose the Linux of a new development environment, and shows which one an existing environment has (T2726). The service gets the calls for it in T2937, for image 37.

The library that apps use does not pass these on yet. It also leaves out the image that the service already names for each environment.

It starts when the service's calls are final.

## Done when

- [x] The list says which image each environment was made with
- [x] Settings can read the images to choose from, with the default marked, and make an environment with one of them
- [x] Settings can read which installed apps can be linked
- [x] The fake service answers all of it, a service without these calls is told apart from an empty answer, and Apps is told

## Log

- 2026-12-31T12:46Z assigned: t2940-environments
- 2026-12-31T12:46Z The service's calls are final (T2937, for image 37), so this starts. The agent also takes the first item of T2952, the color in the list and the call that changes it, as both are in the same file.
- 2026-12-31T12:46Z started
- 2026-12-31T12:47Z Names for Apps, in @rouge-kit/system/environments (being built; a change is logged here at once):
  - EnvironmentColor (red, orange, yellow, green, teal, blue, purple, pink) and ENVIRONMENT_COLORS, in that order.
  - color?: EnvironmentColor on Environment, so also in the links and requests lists. image?: string (the full name) on DevelopmentEnvironment.
  - developmentEnvironmentsService.images({ signal }) reads { kind: "read", images: [{ id, name, image, isDefault }] }.
  - environmentLinksService.linkableApps({ signal }) reads { kind: "read", apps: [app id] }.
  - Both can also say unsupported (a service without the call), refused, noService, notRead.
  - developmentEnvironmentsService.create(name, folders, { image: id }); without it, the default.
  - developmentEnvironmentsService.setColor(environment, color) ends as a change does.
  - New refusal reasons: image (create), color (setColor), unsupported (setColor).
- 2026-12-31T12:51Z Pushed 9bbfe4db4f on kit/t2940-environments, names as logged above. Red first: 12 of 14 new tests failed before the code (the other two held already on the stub). Green on the Mac: the package's typecheck and tests (640 pass, 53 skipped as not for this system, 0 fail). Whole kit run on both processors is under way.
- 2026-12-31T13:18Z Correction: run 52967863754 does not cover x86_64. Its x86_64 test jobs wait for green arm64 tests and were skipped (only compositor, catalog reader and web engine ran there). Two arm64 jobs are red, neither from this change:
  - conformance: canvas.switch, one entry of 140 at 6.34 frames against a limit of 6, on a runner 1.86 times slower (the noise noted on the board on 2026-12-29).
  - behaviour-8: sound-menu.swipe, a fault of the branch point. The swipe check (T2900) still expects the position as the volume, and since T2922 the helper writes macOS's curve (67 % is 0.642613, as written). Not repaired in kit/joint-87 at 9f10333ff8.
- 2026-12-31T13:27Z First run 52967863754 ended: conformance and behaviour-8 red, as logged, and the behaviour summary job with it. Pushed 90ac3dfd02 (the swipe check's repair and kit/joint-87) and started a whole run with x86_64: 52973068802. canvas.switch: the limit is 6 frames and one first visit (WindowAndToolbar) took 6.34. The speed gauge read 1.86 before and 0.98 after, so the check allowed nothing for a slow machine; my calling the runner slow was not supported.
- 2026-12-31T14:18Z Second run 52973068802: all arm64 green but conformance-frames, twice: first-frame.entries, the Playback bar entry only (T2902, being repaired on kit/t2902-first-frame). The sound menu check passes. canvas.switch passes: worst 7.19 frames measured, 4.58 after the runner's gauge of 1.57, limit 6. Its x86_64 tests were skipped for that red, so kit/joint-87 is merged again (cfe0261906) and run 52980320086 runs both processors at once.
- 2026-12-31T14:56Z Third run 52980320086, both processors at once: every job read. Red: first-frame.entries on x86_64 (Playback bar only, T2902); files.new-window on both (not from this change's files; comparing with another branch that has the Move to Trash change); canvas.switch on arm64.
  - canvas.switch: WindowAndToolbar first visit 6.24 frames, limit 6, runner gauge 0.94. On fast runners on the base it took 4.9 to 5.2 frames (5 runs).
  - The same entry has a visit about 1.4 frames over its usual, with the same render time, in 5 runs of other branches on slower runners, where the gauge excuses it. So it looks like a missed frame near the limit, not extra work, but no same-machine comparison was made.
- 2026-12-31T15:01Z Done, on kit/t2940-environments, for the coordinator to read. kit/joint-87 is merged, and EnvironmentIcon takes EnvironmentColor as a type from the service library; its word list stays, held equal by a test, so that drawing an icon loads no client. Typecheck and both packages' tests pass on the Mac; no further whole run, as agreed. Run 52980320086's three reds are T2885's check (repaired), T2965 and T2902. The fake and the types were read against OS's interface and code for image 37; nothing was run against the real service.
- 2026-12-31T15:01Z checked: The list says which image each environment was made with
- 2026-12-31T15:01Z checked: Settings can read the images to choose from, with the default marked, and make an environment with one of them
- 2026-12-31T15:01Z checked: Settings can read which installed apps can be linked
- 2026-12-31T15:01Z checked: The fake service answers all of it, a service without these calls is told apart from an empty answer, and Apps is told
- 2026-12-31T15:04Z Read whole, accepted and joined into build 87 (408e1a5202). Not tried against the real service yet: that comes with image 37.
- 2026-12-31T16:17Z No agent is at work on it: the library's part is finished and in build 87 (pushed, e61c9b154a). Its whole run on both processors is 52995873507; the task is looked at again when the build lands on main.
- 2026-12-31T17:57Z No agent is at work on it: the piece is finished and in build 87 (7bc7500e27). Its desktop run 53009610166 is green; its framework run 53009606306 is going, nothing red so far. Looked at again when the build lands on main.
- 2026-12-31T19:21Z assigned: kit-coordinator
- 2026-12-31T19:58Z done

## Result

On main with the desktop's 87th build (8c1d063d72), green on both processors.
The library gives the images, colors and linkable apps of the environments, and a stand-in. It was checked against the stand-in; the system's real service is looked at with Settings on an image (T2726).
