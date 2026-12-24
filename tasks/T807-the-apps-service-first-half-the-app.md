---
id: T807
title: The apps service, first half: the App Store's real data (list, look, refresh)
status: done
owner: OS agent
area: os
created: 2026-12-23
updated: 2026-12-23T23:27Z
---

## Goal

The App Store gets its real data from one small service of the base: what is installed, what an app is and would get before it is installed, and a fresh catalogue.

It is the first half of the service that will also install, update and remove (T516's design: the store asks, the service decides, the desktop asks the person). It changes nothing for an app.

Three calls, for the person's own programs only at first:
- List: the apps installed in the account and in the image, with version, source and whether an update is there
- Look: one app of the catalogue: name, maker, sizes, what it would get here and what would be refused (T782), and why it cannot be installed, if so
- Refresh: the catalogue, about 20 s and 114 MB the first time

Then, each its own step: install, update and remove (B); the store as a sandboxed Flatpak (C, T516); deleting an app's folder (T770) and the sign-in step for the image's own apps (T515).

## Done when

- [x] A page for the App Store's authors with the calls, answers, errors and one example, sent to Apps before the code is done
- [x] List, Look and Refresh answer on the image, with a clear error when offline, for an unknown app and for a source that is down
- [x] Look says what an app would get and what is refused, with the same words as an installed app's permissions
- [x] The service knows a sandboxed caller by two signs and refuses it
- [x] An image test on x86_64, and both outside readings before it merges

## Log

- 2026-12-23T12:22Z started
- 2026-12-23T12:22Z Branch base/apps-service made from main in its own worktree. Order: the caller's second sign in os/peer, then the page for the App Store's authors, then the service.
- 2026-12-23T12:31Z The page for the App Store's authors is written and sent to the coordinator: List, Look, Refresh, their errors and an example that was run.
  - Refresh answers step by step and goes on if the caller leaves.
- 2026-12-23T12:31Z The caller's second sign is its mount list, not the file under its root: a hardened service may not read that file (measured in the build machine).
  - The code and its tests are written; the first run waits for the shared build lock.
- 2026-12-23T12:31Z Coordinator: the page for the App Store's authors read and passed to the apps coordinator. Its calls, fields and errors are settled from here. The second sign for a sandboxed caller is accepted in the agent's form, with an exact match, a bound and a test for each case
- 2026-12-23T12:35Z Coordinator: List also gives the size of the runtimes that apps share, asked by Apps for the storage page (T813, T802); the page has it
- 2026-12-23T12:35Z The page has one more field, shared_disk: what the runtimes in the account take together (asked by Apps for the storage page).
  - A list of contents with a key in it is refused by app-publish: tried with real keys in the build machine, where main's tool uploads it.
- 2026-12-23T12:46Z Two commits on the branch, not pushed: the caller check's second sign (45 unit tests pass on Linux) and app-publish's refusal of a key or another address in the list.
  - The interface file is written and accepted by systemd's reader. The image tests of both have not run yet.
- 2026-12-23T13:01Z The service answers its four calls against a signed source made in the test; 14 of 18 unit tests passed on the second run, the four others are being fixed.
  - Found: Flatpak's library cannot be stopped while a source is silent (it tries six times, a minute each). So each call is now answered in a process of its own, which can be ended on time.
  - Written, not run yet: the units, the element and the image test (F12), and a long app id beside F11.
- 2026-12-23T13:20Z Committed on base/apps-service, not pushed yet: the service, its unit, its element and its image test (F12).
  - Tried under the real units in the Linux build machine, with Flathub: List, Look and Refresh answer; 20 unit tests pass, also with no network as in the image's build.
  - The unit sees Flatpak's folder and the list of open apps only, not the person's files or their session's sockets.
  - Memory: 181 MB at most in a refresh, 1 MB at rest. The limit is 384 MB.
  - Not run yet: the image tests.
- 2026-12-23T13:27Z Partial run on the branch: 51342412563 (x86_64 image, accounts, lint).
  - Each call's process now ends with everything it started (its whole process group), and with the service if that is killed. Tests: a process that starts another, and a refresh killed in the middle of a file; the old catalogue stays whole. Not in the partial run yet.
  - Memory at rest, measured on aarch64 with glibc 2.43: 35 MB, in 17 pages of 2 MB, one for each thread's heap. With MALLOC_ARENA_MAX=1 in the unit: 1 MB. For the next performance review.
  - Translations: the image's language is en_US.UTF-8 (/etc/locale.conf), so Flatpak fetches one language. F12 will check it on the image.
- 2026-12-23T13:34Z From the coordinator's reading: a process that keeps the output of a call's process can no longer hold the call. Test added; 23 unit tests pass, also with no network.
  - The image test's source with translations was tried in the Linux build machine: Look marks the translations as partial, and an install fetches only /en.
- 2026-12-23T13:44Z Partial run 51342412563: red in the image's build, so no image test ran. One unit test of the service failed there: BuildStream sets LC_ALL to C, which is stronger than the LANG the test sets, so Flatpak counted every translation. The test is fixed and passes under the same settings in the build machine; the service is unchanged.
  - Merged main (the picture helper) and pushed. Second partial run: 51347088433 (x86_64 image, accounts, lint).
- 2026-12-23T14:45Z Partial run 51347088433: red on the App Store service's own image test only (F12 there, F14 now). Everything else in it passed, the long app id in F11 included.
  - The fault was in the test's code: one check overwrote a value that a later one compares with, and the test stopped after 14 of 26 checks, all 14 passed.
  - Before the next run the test's code was run in the Linux build machine. That found two more faults of the test: it started a program its small runtime does not have, and it expected another journal line when root is refused. All three are fixed; the service is unchanged.
  - Root is refused as another account: the unit has a user namespace of its own, where every account but its person's is nobody.
  - Merged main (the slow package server's fix, T824) and pushed. Full run: 51359637895.
- 2026-12-23T15:19Z The shape of what an app gets and what is refused is written, with the three examples, and sent to the coordinator, the shared client's agent and the apps coordinator. The code comes next.
  - Look needs no new network call for it.
- 2026-12-23T15:36Z Found while giving Look and Access their permissions: a person's own unit with ProtectSystem= or ProtectHome= sees no file as root's.
  - Its user namespace knows the person alone; every other account, root too, is "nobody". Flatpak's library takes the image's rules only from root's files, so every answer would have been rules-not-readable on the image.
  - The question goes to a second unit, rouge-apps-rules, without those mounts. In their place it closes the person's files to itself with Landlock before it reads the question.
  - Also waited over ten minutes for the short lock, five jobs in its queue.
- 2026-12-23T15:44Z Interface closed for stage A, with permissions, the build each answer is about, and its branch.
  - The reader for the apps has it (kit/t817-permissions, ad2c7b2fd) and lands first.
  - First compile of the new code: 29 of 31 unit tests pass, the Landlock one among them. The two others were faults of the tests; fixed, second run waits in the short lock.
  - Also fixed: with one app in two branches of a source, Look could show the name and version of the branch it does not offer.
  - Waiting on the locks: the container with our Flatpak has been in the long queue for ten minutes. Nothing is pushed while run 51359637895 goes.
- 2026-12-23T15:52Z Full run 51359637895 on ef72dd437 (before the permissions): every job green but one.
  - F14 passed, all 26 checks, on the image.
  - Red: DL2 in "integrity memory", two of its eleven checks, and it is this branch's own: the test of app-publish's rule on keys and addresses (171bf2329) made an unsigned list, which is refused for that alone, so the rule was never reached. The tool refused in both cases.
  - The test now makes a signed one. Seen on a small repository: refused with the rule, uploaded without it.
  - Permissions, the second unit and the branch fields are committed on top, not pushed. 31 unit tests and clippy pass.
- 2026-12-23T16:02Z Pushed dcb403601 (main merged); run 51376186904 with the accounts tests and "integrity memory" only.
  - A fault found by reading Flatpak's source and fixed: its library passes over an override it cannot open, so Access could have promised what an app does not get. It answers rules-not-readable now.
  - F14 was run in the build machine first, with a stand-in for the library: three faults of the test itself found and fixed there.
  - F14 now also has the probe asked for in T773: an app in a sandbox finds neither the service's sockets nor the installed apps' entries, and the same look outside finds each.
  - Not seen yet: the answers of the real library on the image. This run shows them.
- 2026-12-23T16:05Z OS coordinator: the code is read whole at e0ae48106, but for its tests, and the fix after it at 4fbd9377d. Three of the four outside readings are in, about 75 points.
  - Thirteen are confirmed in the source and went to the agent. The rest are wrong, or choices already made.
  - The most important: the small process that works out permissions gets a tighter system-call filter.
  - Next: an app's page opens also when another source is down, and a version is only given as the newest when the newest release has one.
  - The interface file does not change.
  - Run 51376186904 goes on meanwhile: the first time that these answers meet the real library.
- 2026-12-23T16:11Z OS coordinator: the fourth and last outside reading of the apps service is in, so both outside harnesses have read all of it.
  - Of its points, six are new and right, and went to the agent. The two that matter: the account's configuration and an app's metadata must be read by the same reader as Flatpak's own, and one hostile catalogue that eats memory must not end the other calls.
  - All three lists of repairs go in one push, after the run in progress.
- 2026-12-23T16:34Z The outside readings brought three lists; all points are made, as two local commits, not pushed while the run goes.
  - The two that mattered most: a source no longer checked could pass as checked (our own reader of the configuration missed a group after a space), and one hostile catalogue could end the whole service.
  - Each fix was taken away once in a copy, and its test failed. One test did not at first, and was made again.
  - F14 has two checks more, 36: the filter tried by the real unit, and a hostile catalogue read six times at once.
- 2026-12-23T16:52Z The start limit is repaired: a service that dies often comes back, and its socket stays. Measured with six kills in a row on the real units.
  - systemd's own limit, five starts in ten seconds, took the socket down with the service. A socket's poll limit does not help: it counts anew after each death.
  - The skeleton and os/docs/service.md say it too. The merge of main is ready and waits for the present run (51376186904), of which one job is left.
- 2026-12-23T16:55Z The present run (51376186904) is green: the App Store service's test passed on the image with all its 34 checks. What the service says an app gets is what Flatpak itself prints.
  - Reading the rules takes 26 to 31 ms for an app that asks for 43 things, and 46 to 49 ms for one that asks for 500.
  - Kit's reader is on main and passes its nine tests against the service's interface file.
  - Pushed with all the readings' repairs and main merged: head 2ebe0f826, full run 51387649102.
- 2026-12-23T17:08Z Whole answers of every call are ready as examples for the Store's tests, on a local branch of their own (base/apps-service-answers), to be pushed after the merge.
  - They are taken from the image test's own record. The image test will compare the names and types of their fields with what the image answers.
- 2026-12-23T17:47Z The full run (51387649102) is green but for one test, SV3 of the example service. The App Store service's test passed with all its 37 checks.
  - SV3 waited for a log line that is no longer written: the caller check itself now refuses the account "nobody". The caller was still refused.
  - Only the test is corrected (b79265a0b); the accounts group runs again as 51398485109.
- 2026-12-23T18:37Z The accounts group is green on b79265a0b (run 51398485109): SV3 passes with its corrected words, and the App Store service's test again with all its 37 checks.
  - Together with the full run 51387649102 every test has passed. The branch waits for the coordinator's reading and the merge.
- 2026-12-23T20:33Z Asked by Apps (T1023): which file in the catalogue's folder is an app's icon. Read in Flatpak 1.18.6 and compared with Flathub's aarch64 catalogue as fetched today.
  - The declared name can be relied on at 64x64 and 128x128, scale 1: of 3031 declared at each size, 3030 are there, all 135 named ID.desktop.png among them. The one missing has no icon file at all.
  - Other declared sizes (48, scale 2) are never there: Flatpak publishes only the two.
  - There is no guarantee for a name that several builds share. The last build in the source's order replaces the file, and nothing records which it was.
  - On x86_64 only the metadata was read: Flathub's catalogue could not be fetched just now.
  - The words for os/docs/apps-service.md are in a local commit and wait for the coordinator.
- 2026-12-23T23:27Z checked: A page for the App Store's authors with the calls, answers, errors and one example, sent to Apps before the code is done
- 2026-12-23T23:27Z checked: List, Look and Refresh answer on the image, with a clear error when offline, for an unknown app and for a source that is down
- 2026-12-23T23:27Z checked: Look says what an app would get and what is refused, with the same words as an installed app's permissions
- 2026-12-23T23:27Z checked: The service knows a sandboxed caller by two signs and refuses it
- 2026-12-23T23:27Z checked: An image test on x86_64, and both outside readings before it merges
- 2026-12-23T23:27Z On main in d82c8824b, in the TEST and development images. Apps and Kit have the page and the short note.
  - Next: the example answers and the rules for icons (base/apps-service-answers), then the second half, which starts with a page.
- 2026-12-23T23:27Z done
