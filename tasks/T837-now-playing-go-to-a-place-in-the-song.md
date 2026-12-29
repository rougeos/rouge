---
id: T837
title: Now playing: go to a place in the song from the bar
status: done
owner: t2330-app-icon
area: kit
created: 2026-12-23
updated: 2026-12-28T22:49Z
---

## Goal

A click or a drag on the now playing panel's progress bar moves the song to that place, on the running desktop.

The owner, on T555's thread, 2026-12-23: "Why can't I click the progress bar to adavance the song?"

The line takes the press in the canvas since T555's iteration 3. On the running desktop it can't yet: the system's player source (player.current) gives the position but has no way to ask for another.

It goes on top of T719, which changes the same files.

## Done when

- [x] player.current says whether the player can go to a place in its track (canSeek), false for a stream or a player that does not say its length
- [x] The package has a write that asks for a place in seconds, for the player and the song it was pressed on: a press on a song that has gone moves nothing
- [x] The bar's line takes a press and a drag where canSeek is true, and only shows the position where it is false
- [x] Checks with the stand-in player: a seek, one past the end, one on a song that has changed, a player that refuses or does not answer
- [x] The package's README, the helper's README and changes.md say it

## Log

- 2026-12-23T13:52Z started
- 2026-12-23T13:54Z Written, not compiled yet: kit/t837-seek, on top of T825 and T719.
  - The value says canSeek; the write names the player, the song and the seconds. The player is given its own id of the track, so a late one moves nothing in the next song.
  - Checks written: done and read back, past the end, another song or player, several waiting, one it cannot do, refused, not answered.
  - Next: its job on the build machine after T825's, then the bar's line on T555's branch.
- 2026-12-23T14:35Z Its first compile and its checks: a hosted run (arm64) of 466e1e3a started.
- 2026-12-23T14:52Z On it again after the restart. The hosted run of 466e1e3a has built; its checks are going. The joint job for T719, T825 and T837 is started on the build machine: the player's checks four times, then ten faults put in one at a time.
- 2026-12-23T15:05Z The hosted run on the branch's head is green: every arm64 job, and the ten checks of going to a place in the song.
  - The repeats and the ten faults are on the build machine: four rounds of the player's checks passed, the faults are running.
- 2026-12-23T15:17Z Waits for T825's new reader, whose code it stands on. Its hosted run was green; the repeats passed four times. The faults are done again on the new head.
- 2026-12-23T16:10Z Merged with T825's rewritten reader and pushed at d0e33b29f. A place that the player took has it read again through the new table of reads.
  - Its first compile, its checks and its four breaks on purpose are in one hosted job (gh-51377906639).
- 2026-12-23T16:26Z First compile on the rewritten reader (hosted job gh-51377906639): 56 unit tests, and the player's 89 checks twice, pass.
  - Three of the four breaks on purpose are caught. The fourth, a place that is not read back, was not: a read still due from the seek before found it by chance. The check waits for quiet first now; run again with T825's next head.
- 2026-12-23T16:34Z The fourth break was still not caught (hosted job gh-51381461731), and the reason I gave above was not the whole one.
  - The stand-in player said its state after every call, a place included, and that alone had it read again. A real player says at most that it has moved. The stand-in does the same now; all four breaks run again.
- 2026-12-23T16:51Z All four breaks on purpose are caught by the check named for each, now that the stand-in player is as quiet as a real one (hosted job gh-51383318787 on 4d93d0538, arm64): a place in any song, a place not read back, a place past the end, every place asked for.
  - The unit tests and the player's 89 checks pass there, twice.
  - Left: T825's last change merged in, one full hosted run on that head, the coordinator's reading; then the bar's own progress bar (T555), after the owner's word on its design.
- 2026-12-23T17:35Z T825's repairs and tonight's main are merged in and pushed (d5c682b1c). Its checks and its four breaks run on a hosted runner now.
- 2026-12-23T17:51Z Going to a place in the song, on the repaired player reader (d5c682b1c): the unit tests and all 104 player checks pass, twice, on a hosted runner (arm64).
  - Four repairs taken out in turn are each seen by a check: a place in another song, a place not read back, one past the end, and every place asked for instead of the last.
  - Next: the reader's last test merged in, a full run, then the coordinator's reading.
- 2026-12-23T17:52Z The reader's last test is merged in (b8e61b08e) and the full run of the branch has started.
- 2026-12-23T18:22Z The full run is green on arm64 (b8e61b08e, run 51399491324), with the 104 player checks in it. x86_64 and macOS did not run.
  - Given to the coordinator to read. It lands after T825.
- 2026-12-23T18:30Z The coordinator has read it and it is in the joint tree whose full run comes next, with the player reader and the picture program.
- 2026-12-23T19:34Z checked: player.current says whether the player can go to a place in its track (canSeek), false for a stream or a player that does not say its length
- 2026-12-23T19:34Z checked: The package has a write that asks for a place in seconds, for the player and the song it was pressed on: a press on a song that has gone moves nothing
- 2026-12-23T19:34Z checked: Checks with the stand-in player: a seek, one past the end, one on a song that has changed, a player that refuses or does not answer
- 2026-12-23T19:34Z checked: The package's README, the helper's README and changes.md say it
- 2026-12-23T19:34Z On main in a4427ec7c: canSeek and the seek write. Left: the bar's own line, with the owner's answer on T555.
- 2026-12-28T01:38Z Back in the queue: the calls are on main, and the panel with what plays too (T555). Left is the panel's line, which takes a press and a drag where the player can go to a place.
- 2026-12-28T19:19Z assigned: t2330-app-icon
- 2026-12-28T19:19Z started
- 2026-12-28T19:21Z Built on kit/t837-line (from kit/joint-65): the bar asks the shown player for the place, naming it and its song; a song that changes under the pointer ends the hold; the line is a focusable slider. Checks for press, drag, another song and a player that cannot are in nowPlaying.py; a hosted run with four faults put back has started.
- 2026-12-28T19:21Z Waiting on the hosted run gh-52367544736 (no built modules fit, so it builds the addon first).
- 2026-12-28T19:39Z T837 ready for the 66th: kit/t837-line 162408f4e (one commit over kit/joint-65). Run gh-52367544736 (arm64): types ok, npm test 3434 tests 3425 pass 0 fail 9 skipped, menu bar part clean 73 PASS 0 FAIL. Faults, each red where named: canSeek never (line-is-a-slider), nothing sent (line-press, line-drag), held over another song still asks (line-held-over-another-song), a line where it cannot (line-only-shows-where-it-cannot). Not checked: arrow keys and a screen reader working the slider (only its role and name), the keyboard focus ring not looked at, x86_64.
- 2026-12-28T19:40Z The keyboard never gets to the line in the running bar (the bar's surface is keyboard never; Control-Escape lends the keyboard only to open the system menu; the panel is no menu), so as the coordinator asked there is no Right and Left check, the README says so, and the line is not focusable again. Second commit e5296a29b, its run gh-52370847303.
- 2026-12-28T19:41Z The line that goes to a place in the song is on the tree of the 66th build. Read by the coordinator: asked on release only, and nothing where the song has changed meanwhile.
- 2026-12-28T19:50Z T837: the second commit is kit/t837-line e5296a29b. The keyboard never gets to the line in the running bar (the bar is keyboard never, Control-Escape lends it only to open the system menu, the panel is no menu), so there is no Right and Left check: the README says it in its place, and the focusable line and its ring from 162408f4e are taken out again. Screen reader: role and name only, not tried with one. Read from the code and docs, not tried on a running bar. Run gh-52370847303: types ok, menu bar part 73 PASS 0 FAIL.
- 2026-12-28T21:30Z Whole on the joint tree of the 66th build. Nothing left to do before it lands but its deciding checks, which are running.
- 2026-12-28T22:00Z blocked: Done and on the tree of the 66th build; it waits for the landing alone.
- 2026-12-28T22:49Z unblocked
- 2026-12-28T22:49Z checked: The bar's line takes a press and a drag where canSeek is true, and only shows the position where it is false
- 2026-12-28T22:49Z done

## Result

On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.

A press or a drag on the line under a song goes to that place, where the player can. Where it cannot, the line only shows the position.
