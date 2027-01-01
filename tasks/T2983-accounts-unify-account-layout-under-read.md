---
id: T2983
title: Accounts — Unify account layout under read-only Home (~/): files, apps, config, and visible trash (supersedes D415)
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T13:52Z
---

## Goal

Update the account volume layout so a person's read-only account root (~/, "Home") holds four visible sibling folders — files, apps, config, and trash — replacing ~/user and eliminating the hidden /home/.volume/<uid>/trash path (superseding D415).

Owner, 2026-12-31:

"For all this by the way: no need for complex migration scripts. We can just reset [the M1 Air] and [the test PC]."

"And let's call it files. Both the folder and in the UI. This way you have Apps and Files. Which makes sense. And Home is in the go menu, it's one level up and is the root of what the user can see. That also can't write anything in home, nor delete/rename anything."

Requirements:
- Rename ~/user to ~/files everywhere in the OS (account service, Flatpak grants/ceiling, dev environments, portals, tests, and specs).
- Place Trash visibly at ~/trash beside files/, apps/, and config/ under read-only /home/<user> (0750 root-owned so a user cannot create, write, rename, or delete top-level entries inside ~/).
- Preserve BOTH core guarantees: (1) sandboxed apps only ever receive ~/files (or subfolders) and their own ~/apps/<id> — never ~/ or ~/trash — so Trash remains 100% private from apps; (2) moving items between ~/files and ~/trash remains an instant same-volume rename (check whether mounting the user volume cleanly under /home/<user> or keeping the mount architecture lets ~/files <-> ~/trash rename atomically without hiding anything under /home/.volume).
- No legacy account migration script is required: the owner confirmed existing dev machines will be cleanly reset. Simplify/remove unneeded old-layout migration machinery where appropriate.
- Coordinate the exact paths, mount points, and cutover image with Kit and Apps, and write the decision record superseding D415.

## Done when

- [x] Settle exact mount layout keeping ~/files and ~/trash visible under read-only ~/ with instant same-volume rename and strict app privacy (zero hidden /home/.volume)
- [x] Replace ~/user with ~/files and update Trash to ~/trash across os/accounts, os/services/environments, Flatpak grants/ceiling, tests, and specs (no legacy migration needed)
- [x] Record the decision superseding D415 and coordinate the paired cutover image with Kit and Apps

## Log

- 2027-01-01T02:26Z started
- 2027-01-01T02:26Z Settled and tried in a Linux machine: one mount at the person's Home, with files and trash as plain folders side by side in it.
  - A move to the Trash is one rename. Linux allows that only inside one mount and one volume, so two folders mounted beside each other would not do.
  - Home and the Trash's own folder are locked against any change of what stands in them, for the system's own programs too. This takes the place of the read-only mount.
  - A sandboxed app that is given the files sees no Trash.
  - An account of the old form is not moved and not touched: the sign-in says that an earlier version made it.
  - Kit, Apps and OS land together, with desktop 90. Images 37, 38 and the next one keep the old folders.
- 2027-01-01T02:32Z Step 1 (account service) in hand on base/home-layout.
- 2027-01-01T02:59Z Step 1: one mount, files and trash in it, Home and trash locked; folder root tests pass in a build machine. Other root tests and red checks running.
- 2027-01-01T03:38Z Step 1 committed on base/home-layout (9ef10229a9, not pushed): account service with one mount; unit tests, root tests for the folder and red checks pass in a build machine. Waits for the coordinator's reading.
- 2027-01-01T03:39Z The account service's part is written and read through: one writable mount at Home with files, apps, config and trash, Home and the Trash's own folder locked by the system.
  - An account from before is refused by name at the sign-in and nothing in it is changed.
  - 595 tests pass; the tests with a real disk image pass where they were run. Kit and Apps have the exact interface.
  - Next: the paths in the rest of the system, its tests and the specs, then two outside readings.
- 2027-01-01T04:19Z OS half committed on base/home-layout, not pushed: accounts, paths, tests, specs and docs (up to ce41db77e9).
  - Host and build-machine checks pass. Nothing was run in an image. Kit's, desktop's and Apps' halves still name the old folder.
- 2027-01-01T04:27Z The rest of the system follows the new folders: what apps may reach, the services' words, the dev environments, the tests and the specs. Read through.
  - The test of what apps reach passes whole, 121 checks. No app sees the Trash, the settings or the other apps, whatever its package or the person's own entries name; two guards see to that, and each alone is enough.
  - Two outside readings of the account service are under way.
  - It lands together with the desktop's and the apps' halves.
- 2027-01-01T04:32Z Both outside readings of the account service are judged; seven small review points are being repaired, then the branch is ready for the joint build.
- 2027-01-01T05:17Z Review points repaired and committed on base/home-layout, not pushed. Tests with and without test-hook and the root tests pass; each repair's test was seen red.
- 2027-01-01T05:19Z The OS half is ready to join: the review points are repaired and read through.
  - A folder is now checked completely before it is put in place, and its top is always locked, also when the Trash in it cannot be.
  - 595 tests of the account service pass, and 20 that need a real encrypted folder.
  - Left: desktop 90 with the other two halves, one joint image, and the reset of the two computers.
- 2027-01-01T05:55Z assigned: os-coordinator
- 2027-01-01T06:25Z All parts are joined: the base, the desktop, the apps and Preview. A trial image of them is being built and tested (branch base/home-trial). It does not land from there; it is to find faults early, while images 38 and 39 go first.
- 2027-01-01T08:32Z First trial of one Home on an image (run 53100295172), six jobs still running: nothing found wrong in the image so far.
  - Six jobs red, all in the tests: five places that still named the old folders, and the harness, which asked a virtual machine before it was ready. One row needs no change of the program either: an account of the earlier layout is refused after an update with its plain sentence, and the test now also shows that the earlier image opens it again unharmed.
  - The setup's first field has the keyboard (T2999 holds on the image).
- 2027-01-01T08:44Z The first trial on an image is read to its end (run 53100295172): eleven rows red, each traced to its test, none to the image.
  - Repaired: the old folder names, the order of an example, a restored snapshot put under the protected top of the folder, a changed sentence, a log line read too early, and a reading of what the apps' service may write, which now asks the file system itself.
  - check-sources passes. The repairs have not run on an image yet: the next trial does that, with desktop 90's final head, when most of image 39's tests are through.
- 2027-01-01T09:32Z The second trial on an image is running (53119802786, a full run on both processors). It has desktop 90's one head with Back in Settings repaired (T3013), image 39's changes, the repaired tests, and the new row for Preview's menus in the bar.
- 2027-01-01T11:12Z The second trial on an image is read (53119802786): 72 jobs green, one group red, G7.
  - Only two rows were red, both new: they looked for Preview's menus in the bar while another window was in front. Nothing was wrong with the image.
  - The test now brings Preview forward first, and G7 runs again alone on the same image (53130169059).
  - If it is green, this tree becomes image 40, once desktop 90 is on main.
- 2027-01-01T11:43Z checked: Settle exact mount layout keeping ~/files and ~/trash visible under read-only ~/ with instant same-volume rename and strict app privacy (zero hidden /home/.volume)
- 2027-01-01T11:43Z checked: Replace ~/user with ~/files and update Trash to ~/trash across os/accounts, os/services/environments, Flatpak grants/ceiling, tests, and specs (no legacy migration needed)
- 2027-01-01T11:43Z checked: Record the decision superseding D415 and coordinate the paired cutover image with Kit and Apps
- 2027-01-01T11:43Z done
- 2027-01-01T13:11Z Two tests of the account service that run as root filled the old folder name and have been red on main since image 40; the service itself is not at fault. They are corrected and running. They also test, for the first time with the new Home, that a completely full account can still sign in.
- 2027-01-01T13:36Z The two corrected tests pass with all others that run as root, 76 of 76, and are on main. A completely full account signs in with the new Home.
- 2027-01-01T13:39Z On the test PC with image 40: the old account was listed, not opened and not touched; it was removed and made anew. Its Home is one mount with apps, config, files and trash; neither its person nor root can add, rename or remove anything in Home itself, and a file goes to the Trash by one rename.
- 2027-01-01T13:52Z The M1 Air runs image 40 with the new Home: no failed unit, and its old account's files are kept in two checked archives until the owner says they may go.

## Result

One Home is on main with image 40 (4699e2b22a).
- A person's Home holds files, apps, config and trash, in one mount. The hidden place for the Trash is gone, and a move to the Trash and back is one rename.
- Home itself cannot be written in, renamed or emptied, by the person or by an app.
- An account of the earlier layout is not opened and not changed. There is no migration, as the owner decided; the M1 Air's and the test PC's accounts are made anew when they get this image.
- D577 replaces D415. The full run is green on both processors, G7 after a repair of two new test rows.
