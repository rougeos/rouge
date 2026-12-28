---
id: T2398
title: Desktop: the locked screen's program shows who is chosen, so that it can be the sign-in screen's look too
status: in-progress
owner: t2398-sign-in
area: kit
created: 2026-12-28
updated: 2026-12-28T19:56Z
parent: T1276
---

## Goal

The sign-in screen has the approved look of the locked screen.

Today the sign-in screen is the compositor's own plain cover: the chosen person's sign-in name, the password's field, and marks where Left and Right choose somebody (T2326). That works, and is what the next image has.

The compositor already tells the locked screen's program the people, who is chosen, the step of a sign-in and why the last one failed. The program (`kit/apps/lock`) reads none of it. It shows the account it runs as.

- So at the sign-in screen it would lie over the cover, show the screen's own user and never say who is chosen.
- That is why the unit (`os/files/session/rouge-greeter.service`) keeps `--no-shell-folders`. The base takes it out once the program can do this.

Found by the base system's work on joint branch 19 (T2391).

## Done when

- [x] At the sign-in screen the program shows the people, who is chosen, the step of a sign-in and why the last one came to nothing
- [x] With no such program, or while it is gone, the compositor's own cover does the same, as today
- [ ] The base's coordinator is told, and the sign-in screen's unit loses --no-shell-folders

## Log

- 2026-12-28T14:45Z assigned: t2398-sign-in
- 2026-12-28T14:45Z started
- 2026-12-28T14:48Z The compositor's half is whole and needs no change: people, who is chosen, the step, why, and a choice after a press are on its line and checked. What is missing is all in the program.
  - Piece 1: it reads those words and draws the chosen person, their field and the row of small pictures beside the bar. The row's look goes from the prototype into packages/lock-look. A check of its own runs our compositor as a sign-in screen with a stand-in for the account service.
  - Agreed with T2219 who changes which file: the compositor, the volume's pill, the bar's items, Tab and menus are theirs.
  - More than five people: the approved look has a +n menu. Until T2219's menus are there it is a sign that opens nothing; Left and Right reach everybody.
- 2026-12-28T14:56Z The program draws the sign-in screen, on kit/t2398-sign-in at 316dec712. Not proven yet: the first hosted job has just been started.
  - What it does: the person and the field as on the locked screen, everybody's pictures beside the bar where there are several, a sentence for each step and each refusal, a press on a picture.
  - Run on the Mac: types, the Node tests of the lock (6) and of lock-look (4), the translations' check. All pass. No fault has been put in yet.
  - Choices the coordinator agreed to, which the owner may turn: a person's color comes from the sign-in name (the locked screen's too, so it can change once for somebody); +n is a plain sign and no button until T2219's menu; the texts 'Signing in…' and 'Not everything was saved at the last sign-out.'
  - One more of mine: a try refused while the last sign-out runs says 'Still signing out. Try again in a moment.'; the quiet line under the field says 'Signing out…'.
- 2026-12-28T15:06Z First hosted job, gh-52320754776, on db0b95a05: red, and read line by line.
  - Green in it: the lock's own check (17 PASS, 0 FAIL), and the locked screen against the approved design, six pictures in light and dark, 0 pixels differ.
  - The new check of the sign-in screen: 3 PASS, 12 FAIL and stopped before its end.
  - Most of that was the check's: Escape on an empty field goes back to the first person, arrows were sent before a longer list had come, and the longest list there can be (1.2 MB) is more than the program's socket takes, which lock-line.md says; the cover has the screen then.
  - One fault was the program's: with the chosen account gone and one person left, nobody is chosen, and there was no picture to press. Repaired in 29380b650, with a check.
  - Also repaired there: a name of 256 characters stays on its line, and the initial of a name that begins with an emoji is a whole character. Both have a check, not seen red yet.
  - Second job: gh-52322154230, running. It also compares the approved row of people drawn from main and from this branch.
- 2026-12-28T15:11Z Second hosted job, gh-52322154230, on 29380b650: 18 PASS, 3 FAIL.
  - The approved row of people, moved into packages/lock-look: drawn from main and from this branch it is the same, 0 values differ in light and in dark.
  - The 3 FAIL were expectations of the check: 1,019 is written with its comma, an emoji's line is a point taller, and the home folder is not left empty. What draws keeps its shader caches there; nothing of a person.
  - To know about the look: when somebody is chosen quickly after another, the large name follows up to 0.3 s late, as the approved cross-fade waits for the fade that runs. The ring is right at once. Kept as approved; the check now holds that it settles on the right person.
  - Started on 2b3b41321: 25 faults in four jobs (gh-52322972815, gh-52322983448, gh-52322994290, gh-52323004143), each after a clean run of its own; what the program reads (gh-52323014825); the check under the system call filter of the sign-in unit (gh-52323025768).
- 2026-12-28T15:15Z Two quick changes of person: the later one takes the arriving one's place at once, and a letter typed ends the fade (kit-coordinator's word, commit 2d9666f28, usePersonFade.ts; CrossFade itself is unchanged).
  - Not proven yet: both parts on this commit and the two faults for it run now (gh-52323724438, gh-52323735748); the six jobs on the commit before still run.
- 2026-12-28T15:21Z The job on 2d9666f28 (gh-52323724438): the lock's part green; the sign-in part 21 PASS, 1 FAIL, the new line itself. Two quick choices were right, but after a letter the person before was still drawn fading out: with the same test id the fresh fade is the same element to the renderer. Repaired in 24461dfdd (the key is on the box around it).
  - Run again: gh-52324782230 gh-52324796496
- 2026-12-28T15:28Z The sign-in check is not steady yet, by a fault of its own: on 24461dfdd one clean run was green (22 PASS, gh-52324796496) and another had 4 FAIL (gh-52324782230). It typed a letter while a wrong password was still being checked, and the compositor takes none then. It waits for the answer now (7117a8772).
  - Faults so far: of 18 of the first 25, 15 are red as named. Of the other three one was red a line earlier than named, one stopped the check instead of failing it, and one was not caught: a name without spaces never breaks, so the longest name is one of words now. The two for quick changes of person are red as named.
  - Under the sign-in unit's system call filter the check is green (21 PASS, gh-52323025768, on 2b3b41321).
  - Running: eight clean rounds on two machines, and those three faults again with two more: gh-52326042807 gh-52326057335 gh-52326069620
- 2026-12-28T15:33Z What the program reads at the sign-in screen, and what that user is missing.
  - Seen in the sign-in check, from inside the program (gh-52326178329; a container with no services of ours, no graphics device, no bus):
  - its own files: the app, the runtime, the fonts that the app ships (Inter, Fira Code)
  - the system's fonts, the Vulkan and Mesa files under /usr/share and /etc, the TLS library's configuration, the keyboard's compose table
  - /proc and /sys: processors, memory, its own control group
  - it asked for a session bus and went on without one; it opened no connection off the computer
  - it writes in its home only: about 100 files of shader caches, 2.4 MB, and one empty settings folder (.config/glib-2.0/settings). No name and nothing typed is in a file there or in the log. The home of the unit is in memory and goes with it, so those 2.4 MB are memory.
  - Only by its sources, not seen there (nothing of it was in the container):
  - /run/rouge/network/state.json, which everybody may read: the screen shows the bars, never a network's name
  - /run/rouge/accounts-list/<user number>.json: there is none for this user and none is needed, as everybody on the screen comes from the compositor
  - the battery's files under /sys
  - It closes its memory to every other process of the same user, as on a person's own lock: a tracer beside it could read no path.
  - What is missing for that user:
  - fonts: nothing
  - pictures of people: there are none yet, so the screen draws initials. When there are, the program must not read them in people's homes: they have to be in a place that this user may read, or come with the list. That is a question for the account cards' design.
  - a person's own settings (language, text size, contrast): none before they sign in. The language is the computer's own, which the unit gives; the text size and contrast are the usual ones.
  - Not proven: the graphics device for this user on a real computer. The compositor runs as the same user, but the program opens the device by itself.
- 2026-12-28T15:39Z For os-coordinator: what the base has to change so that the sign-in screen is drawn by the program. Not to be done before this branch is on main, with what both outside readings find repaired.
  - What to change: in os/files/session/rouge-greeter.service, take --no-shell-folders out of ExecStart, and the comment "Stand-in until the compositor has its greeter mode: locked, with no shell" with it. The header of os/elements/kit/lock.bst says that the sign-in screen keeps the cover: that sentence goes. The ref of kit/lock.bst and kit/node-host.bst moves to a commit that has this branch.
  - Where it has an effect: the test and dev images only. The product has no lock.shell (os/files/product-absent), so there the cover stays as today.
  - Why it is safe:
  - Of all pieces in the folders the compositor starts only the one with lock = yes at a sign-in screen, no other and no --shell (main.rs, is_greeter; greeter.py checks it).
  - It reads /usr/share/rouge/shell.d and /etc/rouge/shell.d only, and takes a file or a program only when it is root's and nobody else can write it (pieces.rs).
  - The program is told how many characters are typed, never which. It has no word that signs anybody in.
  - The account service answers only the process that leads the greeter's session (greeter-guest.py checks it), so the program cannot ask it anything.
  - Without the program, or with one that hangs or ends, the cover is there and signing in works by the keys.
  - It runs under the unit's system call filter: the whole check is green with the same calls refused (gh-52323025768, on 2b3b41321).
  - It keeps its shader caches in the unit's home, which is in memory: 2.4 MB in the check. No name and nothing typed is in them.
  - What is not proven: the unit itself with the program, in a booted image and on a real computer (the graphics device for that user, and the time until the first picture; the cover is seen until then).
  - The way back: the flag put in again.
- 2026-12-28T15:39Z Piece 1 is ready, and the check holds pieces 2 and 3 as well. Commit 7117a8772 on kit/t2398-sign-in.
  - the sign-in part: eight clean rounds on two machines, 22 PASS and 0 FAIL each, 48 to 49 s (gh-52326042807, gh-52326057335); the lock's part: 17 PASS, 0 FAIL (gh-52326042807)
  - faults: 27, of which 25 are red on the line named for them. Open: a press that chooses nobody was red two lines earlier than named, and a name that may take several lines is not caught (gh-52327893083 looks at both)
  - both outside readings run (kit-coordinator)
- 2026-12-28T15:47Z The first of the two outside readings is in, and a round of repairs has begun by kit-coordinator's judgement of it. Commit 301a4c7d1 before it: only the check and the record of its time changed since 7117a8772.
- 2026-12-28T15:47Z Kit coordinator: both readings received, judged; one round of repairs. The pictures looked at and right.
- 2026-12-28T16:07Z The round of changes after the readings is written: the compositor's part 9c0e4cb0f, the program's 2c7297fb3 (all seven languages, new texts as drafts).
  - Types, the source rules and the line's plain tests pass; each of 16 faults put into the line's reader turns the test red that was named for it.
  - Running on hosted runners: the compositor's unit tests, clippy, five steps and four faults; both parts of the program's check; the approved pictures against main.
- 2026-12-28T16:21Z Compositor's part green in a hosted run: 556 unit tests, clippy, the steps greeter, between_people, lock_line, lock_input and closing with 0 failed; four faults put in on purpose are red as named.
  - Both parts under this compositor: the locked screen green; the sign-in screen with 45 lines green and 3 of the new ones red. Two of these were wrong in the check itself and are repaired; the third, a press while the list changes, is being looked into with a trial.
  - The approved pictures are as on main, but for the sentence that was ordered to change.
- 2026-12-28T16:40Z Clean with the branch's own compositor: the sign-in screen four times and the locked screen once, 0 failed, nothing unjudged (job gh-52336767296).
  - The press while the list changes was the check's mistake: a trial shows that a press goes to the person it began on, wherever their picture is then. The check now waits until the program has the press.
  - Beside a long name that two people share, the sign-in name stands whole.
  - Under way: 42 faults put in on purpose, in six jobs, and what the program reads, with a control.
- 2026-12-28T16:52Z Kit coordinator: read and accepted for the 65th build, together with T2316's first part.
- 2026-12-28T17:15Z Ready to land at ef42ac8f3, together with T2315's branch as kit-coordinator said.
  - Sign-in screen and locked screen: 0 failed on arm64 and on x86_64, each with the sign-in screen four times. 42 of 42 faults put in on purpose are red as named; two of them were replaced on the way, as they could not fail any more.
  - At the sign-in screen the program does not open the accounts list: 0 times as it is, 3 times with the old reading put back.
  - Not proven: the real unit on a booted image, the kit workflow on this branch, and the texts in seven languages, which are drafts.
- 2026-12-28T18:55Z Handed in and on the joint tree of the 65th build. Nobody works on it until the build is on main; then the unit's switch is the base's.
- 2026-12-28T19:56Z checked: At the sign-in screen the program shows the people, who is chosen, the step of a sign-in and why the last one came to nothing
- 2026-12-28T19:56Z checked: With no such program, or while it is gone, the compositor's own cover does the same, as today
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). The locked screen's program is the sign-in screen's look. Left: the unit's switch, with the base.
