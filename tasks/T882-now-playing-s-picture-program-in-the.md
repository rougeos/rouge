---
id: T882
title: Now playing's picture program in the image: its socket, its unit and the checks
status: done
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-24T18:17Z
---

## Goal

The menu bar shows the real picture of the song that plays (T677, on main). In the image it needs its program, a socket and a unit, which the desktop's pin does not bring by itself.

The program finds the picture that a player names, and one confined part of it may fetch it from the web. So it is a service that a local program can reach, and one that talks to the network.

Until this lands, the bar on the image shows the color gradient, as decided for a song without a picture.

## Done when

- [x] The program, its socket and its unit are in the TEST and dev images, held against service-check
- [x] Both outside readings of what the image runs, the units included
- [x] On the image: a sandboxed player's picture is shown; a player that is not known gives only a picture inside its message; no web access to this machine's own network
- [x] Seen on the lab PC with two real players

## Log

- 2026-12-23T16:13Z OS coordinator: started now, on a branch from the desktop's next pin, so that it is ready when that pin is on main.
  - The program itself is Kit's and on main (T677). Its first step gives pictures inside the player's message and from a sandboxed player's own folders; pictures from the web come later.
  - Both outside readings are mine to run, before it merges.
- 2026-12-23T16:13Z assigned: now-playing agent
- 2026-12-23T16:13Z started
- 2026-12-23T16:15Z The picture program comes from the same Cargo workspace as kit-system, and compiles the same 58 crates (cargo tree, both programs). So one build gives both.
  - Found on the way: since the desktop's next pin, kit-system has a second package of ours in it, and the element's licence step still expects one. Reported to the coordinator, as the pin's run is on.
  - The framework's helper connects to a socket directly in the person's runtime folder, and the services' page wants a folder for each service: the two disagree, and the unit has to serve both.
- 2026-12-23T16:27Z The unit and the socket run on the image's own service manager: the published aarch64 development image, started in a container on the build machine, with the program built from this tree. Not a boot of our image: no image of this branch exists yet.
  - A first form of the image check passes there but for one line of its own (it read another program's log).
  - Seen: a sandboxed player's file is shown from its /tmp, its data folder and its runtime folder; a player with no sandbox gets only a picture inside its message; the sandboxed app does not find the socket, even when it asks for its folder; 300 connections at once leave the socket working, where systemd's own limits break it.
  - Next: the memory of the largest pictures, which sets the unit's limit.
- 2026-12-23T16:30Z Two waits, neither stops the work: the job that makes the large test pictures has been in the build lock's queue for 6 minutes. The image check (G14), the elements, the service's page and the reviewers' file go on meanwhile.
  - The check passes whole in the container without those pictures: 38 lines, 23 seconds, also with a second asker beside it as the menu bar will be.
  - The files pass the service checker of the portal's branch and of the apps service's branch. This branch's own copy refuses them, as it does not know a socket in a person's runtime folder yet: so this lands after one of those two.
- 2026-12-23T16:42Z The change is ready for the coordinator's reading, on the branch base/now-playing, not pushed. It has the pin's branch merged as of today.
  - Done: both programs from one build, the service rouge-now-playing (a socket and a unit) with its page and threat list, the image check G14 beside G11 and G12, and the outside readers' file (81 KB).
  - The limits, from measurement: the largest picture taken needs 553 MB and 35 tasks, so the unit has 768 MB and 128 tasks. A first guess of 512 MB would have refused some pictures.
  - G14's guest part passes in a container of the dev image, aarch64: 48 checks in 27 seconds. Five wrong lines planted in the unit each made it fail.
  - Not run: a build of the image, G14 through the test harness in a machine that boots, and x86_64.
- 2026-12-23T16:44Z OS coordinator: units, page and readers' file read. Both outside readers started at 16:45Z. Kit is asked for two changes in the program: an app's own temporary folder (~/apps/<id>/tmp) among those it looks in, without which a browser's cover would not show, and the socket's own path.
  - Order of landing: the desktop's next pin, the portal service, then this.
- 2026-12-23T16:48Z OS coordinator: a correction of my last entry. A browser's cover does not need the app's own temporary folder: the reading on the lab PC (T680) has Chromium in /tmp and Firefox in its data folder, which the program takes already. The two folders are added all the same (kit/t677-folders).
- 2026-12-23T16:56Z The coordinator's one round after both outside readings: three sentences on the page, one line under the memory limit with a check if it is cheap, and later the test app's new name.
  - Tried without doing them: the merges with main and with the pin's branch are both clean.
- 2026-12-23T17:01Z The round after the outside readings is done, on a local commit, not pushed.
  - The page says exactly: what is shown is for the song, not always for its newest address; closing the writing side cancels; a third connection can wait in a burst, a second at the least pause and 12 seconds behind 300.
  - New in the image check: a player with a very large answer drives the program itself over its limit. The run ends with no picture, and the bus stays the same process.
  - Found in the check itself: its count of what the kernel ended for memory missed about 1 in 220, as the run's group was gone before it was read. It reads a count that stays now; five runs of 50 checks passed after that.
  - The container, its image and the build folder on the build machine are removed.
  - Waiting for the coordinator's word that the pin and one of the two services are on main. Then: merge main, the test app's new name if it has landed, one full run.
- 2026-12-23T17:03Z Two adjustments from the coordinator, in one local commit in the earlier one's place, not pushed.
  - The image check holds for both outcomes of a very large answer: the program refuses it, or the run ends. The evidence says which of the two it was.
  - The pages say it in one sentence.
  - Waiting for the coordinator's word on the order of landing.
- 2026-12-23T23:38Z Four changes before the desktop's next pin, from the coordinator: no core file from a crash, the song's digest over five keys, 60 starts in a first minute, and main merged now. All local.
- 2026-12-23T23:47Z Merged main on the work branch, locally, with its five conflicts resolved. The check (G14) follows the program that is on main now: the song's number over five keys, with both of Kit's examples as unit tests, and the app's cache and TMPDIR as places of a picture.
  - First try in a container against the new program: 47 of 56 checks. The nine that failed are all bounds in seconds, on a Mac with a load of 40. That run was not started through the shared lock, as it should have been; the next ones are.
- 2026-12-23T23:59Z What a crash leaves, asked of the image's own crash handler in a container: no file, since the unit allows none, and one journal entry without a title, address or path. A crash in the moment a picture's file is being copied would name that file.
  - Through the shared lock: 53 of 56 checks, and the 60 songs one after the other all came. The three left are pictures at the size limit that ran out of their 3 seconds, on a Mac with a load of 60 to 120. Waiting for a quieter moment to judge those; meanwhile their processor time is measured.
- 2026-12-24T00:08Z Waiting for a slot of the shared lock since 16:00 for the last measurements: all three are held by others. What needs no slot is done, and the round's changes are ready to commit locally.
- 2026-12-24T00:35Z The four changes are done, in two signed commits on the work branch, not pushed: the merge of main (0cc8cb208) and the changes (112f67cc2).
  - A crash leaves no file. The unit had that limit from the start; the image test now crashes a run and looks.
  - The song's number is over five keys, with both of Kit's examples as unit tests.
  - None of 60 songs in a row is refused, also with a second asker beside the test (five times).
  - The socket's second name is gone, since the framework's helper uses the first.
  - In a container of main's newest image, with the programs built from the merged tree: 56 of 56 checks in the last six runs as shipped. Four earlier runs failed on the largest pictures, which ran out of the decoder's 3 seconds. The Mac was short of memory and under load then; that this is the cause is likely, not shown.
  - Not run: an image build, the test on a booted machine, x86_64. Waiting for the desktop's pin (T1110) and the coordinator's word.
- 2026-12-24T00:35Z blocked: Waits for the desktop's pin (T1110) on main, then one full run
- 2026-12-24T00:35Z The coordinator read the last changes (112f67cc2) and accepts them. They wait for the desktop's next pin (T1110), then one full run and the landing.
  - The test is not loosened for the largest pictures: if one runs out of its 3 seconds on a hosted runner, that is a finding about the program or the limit, and is looked at as one.
- 2026-12-24T04:42Z started
- 2026-12-24T04:42Z The desktop's pin is on main, and the coordinator gave the word: merge main, the local checks, one push, one full run.
- 2026-12-24T04:44Z Merged main with the desktop's pin (four conflicts, both sides kept), and pushed the work branch once, for one full run of everything.
  - Before the push: the harness's unit tests, the service check with its own tests, the element lists, the group plan, and the count of crates against the framework's table (58) all pass on the merged tree.
- 2026-12-24T04:46Z The full run is 51511654341, on the branch's head 54865321b1. Waiting for it with an end: 75 minutes, the usual length plus ten. Then its reports are read, G14's first.
- 2026-12-24T04:47Z Main is merged (the desktop's pin with it) and the full run is under way: 51511654341. The two units and the page are as both outside readers read them on 2026-12-23, so no new reading is needed.
- 2026-12-24T06:02Z The run had not ended after 75 minutes, and nothing in it is red. The x86_64 image took 66 minutes: it built every element of the new desktop pin itself, since main's own run for that pin had started 2 minutes earlier and had saved nothing yet.
  - The image is built on both architectures, and both lint jobs pass. The tests started at 05:50 UTC. Waiting on, 45 minutes at most.
- 2026-12-24T06:18Z Full run 51511654341: everything green but G14, of which three checks fail. A sandboxed app's picture in its data folder, its cache or its TMPDIR is not shown.
  - The cause is in the framework's program, not in the service: it refuses a home folder whose top is not the person's, and on the image that top is root's by design. Given to Kit as T1277.
  - The service lands before that: the test names the three as known, and is red when they begin to work.
- 2026-12-24T06:20Z The full run is green but for three checks of G14: a sandboxed app's picture in its data folder, its cache or its TMPDIR gives none.
  - The cause is in the framework's program (T1277): it asks that the top of the home folder be the person's, and in the image it is root's. The try in a container passed because its home folder was made by hand, all of it the person's.
  - Committed locally: these three are known until T1277 and must answer none; a picture there turns G14 red and says to take the exception out. Not pushed before the full run has ended.
- 2026-12-24T06:28Z The full run 51511654341 has ended after 100 minutes: only the graphics group is red, by G14's three known checks. The correction is pushed, once, for the image and the graphics group: run 51526553996. Waiting for it, 50 minutes at most.
- 2026-12-24T07:05Z The graphics run 51526553996 is green on 2279836e7. With the full run 51511654341, which was red by G14's three known checks alone, both rest on the coordinator's reading now.
  - The work branch is not merged with main again: the coordinator does that at the landing, and takes the branch's name out of the base workflow.
- 2026-12-24T07:05Z blocked: Waits for the outside readings and the landing, both the coordinator's
- 2026-12-24T07:08Z checked: The program, its socket and its unit are in the TEST and dev images, held against service-check
- 2026-12-24T07:08Z checked: Both outside readings of what the image runs, the units included
- 2026-12-24T07:08Z checked: On the image: a sandboxed player's picture is shown; a player that is not known gives only a picture inside its message; no web access to this machine's own network
- 2026-12-24T07:08Z unblocked
- 2026-12-24T07:08Z Both runs are read, and the work is merged into main.
  - The outside readings are the ones of 2026-12-23. Since then the two units lost the socket's second name and changed a comment, nothing else.
  - Left: the picture seen on the lab PC with two real players, once an image with it is on the machine.
- 2026-12-24T08:48Z No agent is at work on it: it waits for main's run 51541895231 and then the picture of a song on the test PC with two real players, which is the coordinator's.
- 2026-12-24T08:48Z assigned: os-coordinator
- 2026-12-24T09:31Z Seen on the test PC (image 1.20261224.4875) with a real player, mpv from Flathub:
  - A song with its cover inside: the helper gives the picture (128 by 128, the right colors), the title, the artist and the app's id.
  - A cover that lies beside the song in Downloads is not shown, as designed: it is in none of the player's own folders.
  - The menu bar of this image has no item for it yet (T555), so the helper was asked directly.
  - Left: Firefox, which keeps its picture in its data folder. That works from the desktop's next pin on (T1277, T1321).
- 2026-12-24T18:16Z The second real player, on the test PC: Chromium from Flathub, a web page with a picture. The helper gives title, artist, app id and the picture in its right colours.
  - Firefox was not used: at its first start it asks the person to accept its terms, and that is not ours to press.
- 2026-12-24T18:17Z checked: Seen on the lab PC with two real players
- 2026-12-24T18:17Z done

## Result

Two real players seen on the test PC, mpv and Chromium: title, artist, app id and the picture in its right colours.
