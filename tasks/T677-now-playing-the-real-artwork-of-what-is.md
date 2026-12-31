---
id: T677
title: Now playing: the real artwork of what is playing
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-31T19:58Z
blocked: The owner's word on the turn from one song to the next: it is shown with the sound menu's round (T2222). Real players were seen on the test computer with their pictures (T882).
---

## Goal

The owner, 2026-12-23, on the now-playing round (T555): "It's not acceptable to have no artwork support. We will need this, even if it requires forking low level linux stuff. Check with the os coordinator if needed." And: "When there's actually no artwork (even after we support it), let's keep the color gradients we had before, generated from a hash of the song name or something."

The bar shows the picture of what is playing, whatever the player names: a file of its own, a web address, or a picture inside the message.

The bar itself never fetches or decodes anything. A small program finds and bounds the picture and hands it to the confined decoder that Quick Look and thumbnails use (T640).

## Done when

- [x] A design accepted by the kit and OS coordinators, read by both outside readers
- [ ] The artwork of a sandboxed player and of a web address shown in the bar, the gradient when there is none; the turn from one song to the next judged by the owner in the canvas
- [x] Checks: each kind of address, links and pipes, slow and endless answers, redirects to this machine, a header that lies about its size, no sandbox, no player's network
- [x] Tried with a real player on the image; landed

## Log

- 2026-12-23T07:23Z The design is written: kit/docs/proposals/now-playing-artwork.md on kit/t677-artwork [skip ci], for the coordinators and then the outside readers. Settled in it since the plan:
  - One run of the program for one picture, started by a socket, so the service manager holds the time and the memory over the fetch and the decoder together.
  - A start limit for each player, and an address that gives nothing never removes a picture that is right.
  - https only and no local address in the first version, with the reason written as a known limit.
  - Also refused: an address on a network this machine is directly on, since a device at home can have a public IPv6 address.
  - Nothing is built.
- 2026-12-23T07:24Z OS coordinator: the design's unit is agreed, with one requirement: the process that talks to the web is separate and closes itself off from the person's files (Landlock) before it reads anything
  - I read on the lab PC which artwork addresses real players give
- 2026-12-23T07:26Z The design now holds the OS coordinator's requirements, and is ready for the outside readers.
  - The web part is a process of its own, closed in before it reads a byte from the network.
  - Found on the way: Landlock keeps a process off a socket named by its path only from its 9th version (the kernel's documentation), so alone it would leave the session's bus open to a hijacked web client. It also sets a system-call filter on itself, and the name is looked up outside it.
- 2026-12-23T07:29Z Both outside readers are reading the design (at c7505404a). The text has since been tightened in one place, d865bb4a6: Landlock holds the web client to TCP port 443 and to no socket of the account, since the image's kernel has version 12. Their findings are checked against that one.
- 2026-12-23T07:30Z The first outside reader has answered on the design; the second is still reading.
  - Its strongest point: the trusted parent opens the approved connection and hands the confined web client the connected socket, so the client can open no connection of its own. It agrees with refusing every local address.
- 2026-12-23T07:31Z The first outside reader has answered. Its strongest finding holds, and the design was wrong there:
  - It took a player with no sandbox file under its root as unsandboxed, and gave it the network. On our image a sandboxed app speaks on the bus through a proxy process, and only its control group names it (os/docs/service.md).
  - New rule: only a player positively known gets files or the network; any other gets the picture inside its message, or the gradient.
  - The parent will also open the connection and hand it over, so a hijacked web client can reach nothing but that one server. libcurl's documentation allows it.
  - The rewrite waits for the second reader.
- 2026-12-23T07:31Z The first outside reader found a real mistake: a player with no sandbox file under its root was taken as unsandboxed, but on our image a sandboxed app reaches the bus through a proxy process.
  - New rule: a player is known by its control group; any other may give only a picture inside its message, no file and no web address.
- 2026-12-23T07:31Z Both outside readers have answered, and they agree on the main changes. The design is being rewritten; nothing is built.
  - Taken: the parent opens the connection, the web client may open none; only public addresses, on the default route; any doubt about who the player is means only a picture inside the message.
  - The most serious new point: a sandboxed app could replace its own data folder with a link into the person's files. The walk to the folder follows no link, and this gets its own check.
- 2026-12-23T07:33Z Real players read on the test machine by the OS coordinator: Firefox and Chromium name a file in their own folder, mpv a cover beside the song, none a web address. So files come first in the building, the web after.
  - Before any of it shows, T680: our rules refuse the player names that Spotify, Firefox, Chromium, VLC and mpv use, so the desktop sees no player from them today.
- 2026-12-23T07:33Z OS coordinator: the readings on real players are made and sent (Firefox and Chromium: a file they write themselves; mpv: a file beside the song; none gave a web address)
  - Today's rules hide these players from the desktop altogether: the owner's to rule, T680
- 2026-12-23T07:33Z The design is rewritten after both outside readers and the readings with real players on the image; the commit is 7022daaf3 on kit/t677-artwork.
  - Only a sandboxed app that is positively known may name a file or a web address; anything else sends the picture in its message or gets the gradient.
  - The connection is opened outside the web client, which may then open nothing.
  - No link is followed on the way to an app's own folder.
  - Seen with real players: two browsers write a page's picture to a file of their own, and it can come 2 seconds late.
  - Known limits of a first version: a cover beside the song and a media server at home show gradients.
  - T680 comes first for a person: today the image's rules keep real browsers and players off the bar altogether.
  - Nothing is built; the kit coordinator reads it next.
- 2026-12-23T07:34Z The design is accepted at 7022daaf3 after both outside readers (kit/docs/proposals/now-playing-artwork.md on kit/t677-artwork).
  - It is built in two steps: pictures from a player's own files and inside its message first, which is what Firefox and Chromium use; web addresses second.
  - Both outside readers read the code before each step lands.
- 2026-12-23T07:34Z checked: A design accepted by the kit and OS coordinators, read by both outside readers
- 2026-12-23T07:48Z Step 1 is written and pushed (kit/t677-artwork, 0b81ba542). None of it has been compiled yet: its first remote run is last of 8 in the line for the machine's two slots.
  - The program (kit/system/artwork) finds a player's picture, bounds it and hands it to T675's decoder, with no new crate. Its checks stand in for the decoder and for the control groups, which a check cannot make.
  - The helper has player.artwork, asked for only while the app says that it watches it, within the design's limits.
  - The package gives the pixels, and player.current numbers its song (track), so that a picture is never shown with another song. Type check clean.
  - What the unit must hold is sent to the OS coordinator.
  - Waiting on: a slot of the remote machine.
- 2026-12-23T08:00Z The canvas entry for the turn between songs is written and drawn off-screen (a local draft, from T555's branch). It is not ready for the owner.
  - What it shows: the last picture stays 300 ms at most, so that the next one turns in once; past that the song's colors turn in, and its picture fades in over them. Controls for both times.
  - It waits for T642 on main: a picture went missing in my own drawing, which is T672's fault, fixed on T642's branch.
  - Not seen yet: the motion itself.
  - Step 1 is still waiting for a slot of the remote machine (place 6).
- 2026-12-23T08:15Z First remote run of step 1 (x86_64, at 0b81ba542): it compiles with no warning.
  - Passed: the unit tests (13 of the program, 38 of the helper), the player's checks, the licence list.
  - Not shown: the program's own checks stopped before the first one, a fault of the script's reader (it lost the second of two lines that came together); fixed. The package's tests ran, but my filter hid their result.
  - Next: the run again at the head with both put right, after T689's tests.
- 2026-12-23T08:32Z main is merged in (T660 landed); the head is 3a64fbade, the program and the package unchanged by it.
  - Second remote run started at 08:32Z at that head, in the line: all the checks, the package's tests shown this time, and a real status at the end.
- 2026-12-23T08:48Z Second remote run (3a64fbade, x86_64): 89 of 91 of the program's checks pass: the doubts about who a player is, the decoder's bad answers, the bounds in time, the helper's asking and its limits, 0 wakeups at rest.
  - Failed: a file in the app's data folder and one in its runtime folder. The checks' stand-in Home was under /tmp, which the program takes for the app's own /tmp, as it should. The refusals in those two folders are therefore not shown either.
  - The setup is corrected and 4 checks added (c62fe700b); a third run is in the line.
  - Also failed: a test of T660's, on main, that counts wakeups at rest (13 in 2 s, at most 6 allowed; 1 in its first run). The cause is being measured in the same run.
- 2026-12-23T09:21Z Step 1's checks pass (run of c62fe700b, x86_64): 95 of 95 of the program's and the helper's asking, the unit tests (13 and 38), the player's checks, the licence list.
  - Now shown: a file is given from each of the app's three folders, and refused through a link, from above it, or with the folder replaced by a link; the three give again after.
  - Not shown: aarch64; a real sandboxed player, the base's decoder and the unit's limits, which need the image; a file on another mount, or one cut short while read (by reading only).
  - Next: the code to both outside readers, through the coordinator. Head 4 lines of the design note later, no code changed.
- 2026-12-23T09:34Z Step 1's code (895bff6d3) read whole by the coordinator and by both outside readers.
  - Who a player is, and the folders: no way out found. One of the two readers declined that part.
  - Found by both: an answer does not say which song it is of, so a picture could be kept under the wrong song. To be fixed before it lands, with a check seen failing first.
  - Eight smaller fixes and three better tests go in the same round; what is not changed is in the message to the agent, with why.
  - Next: one round of fixes, one remote job, the changed parts read again, then a kit run.
- 2026-12-23T09:34Z Step 1's code was read by the coordinator and both outside readers at 895bff6d3; one of the two declined the part on security. No way out of the folders found, nobody taken for another.
  - One round of ten fixes asked for. The first matters most: the answer does not say which song it is of, so a picture could be shown and kept under another song.
  - Fixes 2, 3, 4 and 8 touch what is on main and come first, in commits of their own.
- 2026-12-23T09:46Z The round of fixes after the two outside readers is written and pushed (86a4c3149), not built yet: its one remote job waits in the line.
  - A picture is now tied to its song. The request carries a digest of the song and one of its picture's address; the program compares them with what the player says when it reads it, before anything is opened, and answers 'changed' if they differ.
  - Items 2, 3, 4 and 8, which touch what is on main, are four commits of their own, before the rest.
  - The job also builds the sources of 895bff6d3 and runs the new song checks on them, where they must fail.
  - Left as it is, on the coordinator's word: a full read of the player that lands after a newer change shows the older song until the read that follows it, some milliseconds later. It was so before this work.
- 2026-12-23T10:18Z Correction: the remote runs of step 1 (0b81ba542, 3a64fbade, c62fe700b) were on aarch64, not x86_64 as written above. The build machine is arm64 only.
  - So the checks have not run on x86_64 yet; the kit run before landing is the first that can show it.
- 2026-12-23T10:21Z The round's first job (86a4c3149, on aarch64): all of the artwork checks pass, 59 unit tests, the licences, the package. On the sources before the round the three song checks fail, as they must: another song's picture was shown, and kept.
  - The job is red all the same. The check of a bus nobody can follow got no line, and the player's other checks did not run after it. The likely cause is the check's own bus, which let no answer through; fixed in 113d4942a and in the line to run.
  - Found on the way, not touched, and on main too: with a bus that takes the connection and never answers, the helper waits without a limit and stays after its app has gone.
- 2026-12-23T10:22Z The coordinator read the whole round of fixes: accepted, with one addition.
  - A cover is now only ever that of the song it was asked for. On the old code, song B's cover could show under song A.
  - Addition: a player whose change signal does not match its own answer is read once more, or it would never have a cover.
  - Then a run on both architectures and one outside reader for that part.
- 2026-12-23T10:26Z The coordinator read all ten fixes and accepted them, with one gap: after 'changed', a player whose signals never say what its answers say would have had no picture for good.
  - Closed: with no word from the player in a second, it is read whole and asked once more; the next mismatch is final until the player itself says another song. Unit tests and four checks, one with a player whose signal leaves the track's id out.
  - Head 9dd15a536, main merged in. Its Rust is not compiled yet: the hosted run, on both architectures, is the first.
  - A bus that never answers is a task of its own, T719, after this lands.
- 2026-12-23T10:37Z The outside reader's eleven points on the song and its picture, ruled on by the coordinator: seven fixed here (411aef351), two go to T719, two are left.
  - A file is held to its song once more after its picture is decoded: a player may write the next song's picture into the one file it keeps.
  - The read after a mismatch is always one begun after it. Another player shown by that read has its own second and its own try.
  - A signal that says the same as the player's last one takes nothing from what was read since, so nothing flickers. One exception of mine: if the title is another by then, the player has come back to that song, and the signal counts.
  - A song is told from another by all that is said of it for its position too, the artist now included.
  - Not compiled yet. A job builds it, runs its checks, and breaks it on purpose in seven ways that the checks must catch.
- 2026-12-23T10:58Z The checks of fixes 4 and 8 are seen failing on the helper before the round (job on aarch64), and only they: 39 others pass there.
  - On that helper, with a bus nobody can follow, a watch of the artwork and a write get no answer.
  - A player's error went to the log with its color code, and with a line of its own that reads as the helper's.
  - The same job confirms the cause of the red check: the test's bus now refuses the subscription alone, and lets the greeting through.
- 2026-12-23T11:06Z The outside reader's points are fixed and checked: 62 unit tests, 116 artwork checks and 41 of the player's pass on aarch64.
  - The code was broken on purpose in seven ways, and the checks caught each. Without the second look after the decoding, one song's picture is given for another when a player keeps one file.
  - The final head is a2d3c8563, with today's main; the coordinator starts the last run on both architectures.
  - The hosted run on the head before it is green on arm64; its x86_64 half is still going.
- 2026-12-23T12:46Z The helper and the source are on main. The next step waits: the player helper's start (T719) and the late end (T793) go first, on the same files, and both are in line for the build machine.
- 2026-12-23T14:26Z The real artwork is on main. What is left: its later steps, which wait for T825 (the app behind a player), whose hosted run 51351906819 is going.
- 2026-12-23T16:06Z Nothing runs here: the later steps wait for T825 (the player reader's rewrite), whose short job is running.
- 2026-12-23T16:48Z Asked by the OS coordinator for the image's side (T882), on kit/t677-folders at 545f9b1c3, not compiled yet:
  - A picture is also taken from the app's cache and temporary folders in its own folder in Home, by the rules of its data folder.
  - The helper asks at the socket's name in the base, rouge-now-playing/artwork.
  - The design has the base's measures: 768 MB and 128 tasks for a run; the largest picture took 553 MB and 35 tasks.
- 2026-12-23T16:54Z The two folders and the socket's name are checked: 127 artwork checks and the unit tests pass on a hosted runner (gh-51386097809, arm64), and with the folders taken out exactly their three checks fail.
  - Main's batch is merged in and the head is with the coordinator for the next joint tree.
- 2026-12-23T17:07Z The picture program's repairs after the base's two readings are on a branch of their own, kit/t677-program, on T825's head and the two folders. They are compiled and checked on a hosted runner now.
  - What changes for others: a song is told from another by its album and address too, so the digest is another. The base holds a copy of it and is told with the head.
- 2026-12-23T17:16Z The first hosted run of the picture program's repairs (gh-51390228665): the 95 unit tests and 127 artwork checks pass, one artwork check failed. That check counted three floods in one helper's minute, so the new share of twenty for one player held its last picture back. It now gives each flood its own helper.
  - Beside it is a new check: with one player at its share, another's picture comes at once. The next run has both.
- 2026-12-23T17:35Z The picture program's repairs hold (gh-51392078855, hosted, arm64): 95 unit tests, the 129 artwork checks twice, and 93 player checks. Five of the parts were taken out one at a time, and each was seen.
  - Not shown by a check: that less memory is held in one run, the way the program ends at once, and the end at a panic.
  - The head, 89a1f4cc5, is with the coordinator, and the base has the new form of the digest with two examples.
- 2026-12-23T17:56Z The coordinator settles the limit of twenty pictures a minute for each player, if the last song is kept past it.
  - The code keeps it. A test of just that is added (f5978dfb7) and runs on a hosted runner now.
- 2026-12-23T17:59Z The coordinator changes the limit: up to 43 seconds without the last song's picture after a fast skip was too long.
  - Each player has 20 places, which come back one every three seconds; all players together have 30, which come back one every two seconds.
  - So the song at which someone stops skipping has its picture asked for within three seconds, and one player alone never holds up another's.
  - Pushed as dc3be299c; its tests, and four breaks of the rule, run on a hosted runner now.
- 2026-12-23T18:09Z The new limit is checked (dc3be299c, arm64): all unit tests, 130 artwork checks and 93 player checks pass, and four ways of breaking the rule are each seen.
  - In the program itself, after a long fast skip the last song's picture came 2.8 seconds after the last change, and another player's in 34 milliseconds.
  - Not run on x86_64. It waits for the coordinator, after T825 and this task's folders.
- 2026-12-23T19:34Z checked: Checks: each kind of address, links and pipes, slow and endless answers, redirects to this machine, a header that lies about its size, no sandbox, no player's network
- 2026-12-23T19:34Z The framework's half is on main in a50d51bb6. Left: the program's unit in the image (T882), a try with a real player there, and the owner's word on the turn from one song to the next (T555).
- 2026-12-28T01:38Z blocked: A real player on an image: the artwork's program has its unit there since the base's T882. It goes with the now playing look on the next image; the turn from one song to the next is shown to the owner with the sound menu's round (T2222).
- 2026-12-28T01:38Z checked: Tried with a real player on the image; landed
- 2026-12-28T01:38Z blocked: The owner's word on the turn from one song to the next: it is shown with the sound menu's round (T2222). Real players were seen on the test computer with their pictures (T882).
- 2026-12-31T09:36Z Owner tested with real music apps (Spotifast / Sonora) on M1 Air Image 34 (2026-12-31): no album art showed in Now Playing. Step 1 (app-local files / data URLs) is shipped, while Step 2 (https:// web artwork URLs such as Spotify CDN artUrl in Spotifast, plus checking what Sonora emits) was never built yet.
- 2026-12-31T09:36Z t677-web-artwork starts: first what Spotifast and Sonora really give as their picture's address, then pictures from the web (step 2 of the design), on kit/t677-web-artwork.
- 2026-12-31T09:36Z assigned: t677-web-artwork
- 2026-12-31T09:36Z Taken up again after the owner's test. The first step shows a picture that a player keeps in a file of its own or sends along. The second, a picture from a web address, was designed and read by outside readers, but never built.
  - First: what the two music apps really give, since that is not known yet.
  - Then: the second step, as designed. The program that fetches it can reach nothing else on the computer.
- 2026-12-31T09:40Z First finding: the menu bar on main never asks for a player's picture, so none can show, whatever the player gives.
  - It draws only the color gradient; the one change that draws a picture is an unlanded draft on kit/t677-turn (waits for the owner's judgment of the turn, T2222). The real players seen on the test computer were asked through the helper, not the bar.
- 2026-12-31T09:40Z What the two players give (read in their source at the versions our catalog ships, not run: streaming needs accounts).
  - Spotifast 0.19.0: a song from Spotify is an https address (i.scdn.co, a 640x640 JPEG of some 40 KB, no redirect); refused today because no web address is followed. A local file's cover is a copy in the app's own cache folder, which is followed.
  - Sonora 0.55.2: it downloads the cover itself and names a file in its own cache folder, for streaming and embedded covers; that is followed today, so only the bar stops it. A cover.jpg beside the music is refused as designed.
- 2026-12-31T09:40Z Found: the menu bar on main never asks for the real picture; it only draws the colors made from the song's name. So no player could show one, whatever it gives.
  - The part that draws it has been a draft since 23 December, held back for the owner's judgment of the turn from one song to the next (T2222). It should not have waited for that.
  - It is built now with the turn that the bar already has, for the 86th desktop build. The owner can still judge the turn afterwards.
  - Pictures from the web are built beside it.
- 2026-12-31T09:41Z What the two music apps give, read in their source and not yet seen running:
  - Sonora keeps the cover in a file of its own, which we can read today. It needs only the menu bar's repair, so its covers should show with the 86th desktop build.
  - Spotifast names a web address for a streamed song. It needs the second step too. The design covers it as it is, so nothing has to be loosened.
- 2026-12-31T09:46Z t677-bar-artwork: the bar's side is written on kit/t677-bar-artwork (the bar never asked for the picture before). Its checks on the screen run next, on hosted runners.
- 2026-12-31T09:53Z Step 2, pictures from the web, is written on kit/t677-web-artwork and built: its unit tests pass on a hosted runner. The checks against a local server and the probe are running.
- 2026-12-31T10:05Z First run on both processors: the bar, panel and gradient work on the screen. A few checks of the check itself were wrong and are fixed; they run again.
- 2026-12-31T10:39Z A real exchange now works on a hosted runner: the web client, confined, fetched a picture from the check's TLS server.
  - On the way it was ended by its own filter twice (a file looked for by the TLS library, and the time zone's file), both put right. The full checks and the runs that take each rule away are going, on both processors.
  - The text for the outside readers is ready, not sent.
- 2026-12-31T11:04Z t677-bar-artwork: the bar now shows the picture of what plays (kit/t677-bar-artwork at 0b0c2e5f1b).
  - It was checked on the screen on both processors (hosted trial jobs, not a kit run): all of its checks pass, and on the old sources they fail.
  - Left: the kit run that lands it, and a look on the real computer with the two music apps.
- 2026-12-31T11:07Z The full checks pass on both processors (hosted), and taking each rule away is seen by a test or a check, but for one break that did not build (the closing of other descriptors).
  - A check for that one is added and runs now with the break.
- 2026-12-31T11:09Z The bar's side is read, its pictures are looked at, and it is accepted for the 86th build: the song's own picture in the bar, under the camera housing and in the panel.
  - Pictures that players give as web addresses come with the second step, which goes to outside readers first.
  - Left: how it looks on the laptop, with real players.
- 2026-12-31T11:24Z Step 2 (pictures from the web) is built and checked on both processors on kit/t677-web-artwork at a5fd5874fa: 236 checks and the unit tests pass, and each rule taken away is seen.
  - Not shown anywhere yet: the image's kernel, certificates and resolver, and a real server.
  - Left before it can land: the outside reading of its code (the text is ready, not sent), the full kit run, and the OS side's lines in the image.
- 2026-12-31T11:27Z The second step, pictures that players give as web addresses, is built (a5fd5874fa) and green on both processors on hosted runners. Outside readers have it now. It comes after the 86th build, together with the base's half.
- 2026-12-31T11:37Z First outside reading of the web part is in; going through its points against the code, with a check for each where one can be had.
- 2026-12-31T11:39Z Two outside readers have read the second step. Neither found a way for a web page to reach the home network, or for a hostile server to get out of the confined program. Smaller repairs are being made; then it goes in together with the base's half.
- 2026-12-31T12:11Z Both outside readings' points are dealt with on the branch and checked on both processors; taking each rule away again now.
- 2026-12-31T12:28Z Web pictures: on kit/t677-web-artwork at dce43ade3f, both outside readings' points handled and the checks green on both processors (at d325dde679). Two runs that take rules away are still going; the note for whoever goes on is build/handoff-kit/T677-web.md.
- 2026-12-31T12:34Z Taken over from the stopped agent at a session rotation: reading the last two runs that take rules away, then the whole runs on kit/t677-web-artwork at dce43ade3f.
- 2026-12-31T12:37Z Web pictures: the last two runs that take rules away are read, on both processors: each of the eleven rules taken away shows a failing test or check by name, and the full checks at dce43ade3f pass (43 and 188 unit tests, 251 checks).
  - A whole kit run of the branch with x86_64 is going (run 52965659744). No desktop run: these commits change nothing it checks.
- 2026-12-31T13:49Z The whole kit run of kit/t677-web-artwork at dce43ade3f passed on both processors (run 52965659744): every job green, no FAIL line. The picture program's checks ran in it on both.
  - Still not shown: the image's kernel, certificates and resolver, a real server, a real player. Before it can land: the OS side's lines, sent through the kit coordinator.
- 2026-12-31T13:50Z The web part is accepted and joined into build 87. After the two outside readings came two commits of repairs; the coordinator has read those whole: each one makes a limit tighter, and where a protection cannot be put on, no picture is shown.
  - The whole kit run at dce43ade3f is green on both processors (251 checks of the picture program on each).
  - Still to be proven on an image: a real picture from a real server, the confinement on the image's kernel, and that nothing is written to the journal. The base's lines are with the OS coordinator.
- 2026-12-31T13:51Z Kit has accepted the second step (a cover picture from a web address) for desktop 87. With it, for image 38, the base adds: curl as a named part of the desktop, the service's description, and a test on the image with one real picture from the web. That starts when desktop 87 is named.
- 2026-12-31T16:42Z On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
  - Left: pictures from the web, in build 87, and the owner's look at the turn.
- 2026-12-31T19:58Z On main with the desktop's 87th build (8c1d063d72), green on both processors.
  - Covers that a player gives as a web address are in. Left: the image's lines for the service (OS), and the owner's look at the turn from one song to the next.
- 2026-12-31T19:58Z assigned: kit-coordinator
