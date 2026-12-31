---
id: T2641
title: Desktop: the prompt that asks whether it is really you
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T19:18Z
parent: T2530
---

## Goal

An app asks the computer to check that it is really you, and the computer's own prompt appears (D475). The person types their account's password there. The app hears only yes or no.

The base's half asks the desktop over the lock's connection, version 2, as the question for an administrator does (T2380). This is the desktop's half: the words, who asks, and the person's own password.

## Done when

- [x] Each of the four questions (it is you, unlock, a command as administrator, a key of ssh) has its own sentence, with the app's name as sure as the computer is of it; an unknown one has a general sentence
- [x] The keys go to the prompt at once only where the asking app's window is in front, and after a click otherwise
- [ ] Checked on both processors against the base's example lines, each check seen red with its fault
- [ ] Drawn in light and dark and looked at by the coordinator, and shown to the owner

## Log

- 2026-12-29T18:35Z started
- 2026-12-29T18:35Z Both halves are written on kit/t2641-really-you: the compositor takes the question (keys at once only where the asking app's window is in front), and the lock's program draws it. The program's unit tests and types are green here. The compositor, the step and the real program's part are not yet run.
- 2026-12-29T19:09Z First hosted runs: the compositor builds, 749 unit tests and clippy pass on both processors, lock tests 69 pass. Red were the new step (its window was not of the asking app; a question answered before it was told) and one reader check in the part (the program was told to say 'click' before the question had taken input). All three fixed, runs again.
- 2026-12-29T19:34Z The real program's part is green on both processors: 18 PASS, lock tests 70 (runs gh-52595432598, gh-52595462052). The compositor's steps run again after two checks were set right; planted faults run beside them.
- 2026-12-29T19:46Z Held against the base's half (base/is-it-you): its example lines are now ours, word for word; an app's question that an administrator's replaces waits for an answer still to come instead of declining the next; an app's name is cut to one short line. New runs started. To the base: its service still answers 'busy' to an administrator's question while an app's stands.
- 2026-12-29T20:49Z Head a0865e9fba, all runs green: compositor on both processors 749 unit tests, clippy, headless pixman 913 PASS and gles 501 PASS (gh-52603322320, gh-52603340356); the real program's part 18 PASS, lock tests 72 (gh-52599761171, gh-52599779717). Each new part check seen red (gh-52599798373). The compositor's planted faults are in gh-52603352599, still running; handed to the coordinator to read.
- 2026-12-29T20:51Z checked: The keys go to the prompt at once only where the asking app's window is in front, and after a click otherwise
- 2026-12-29T20:51Z Looked at in light and dark by the coordinator: who asks is clear, and a name that only the app says is told as that. Its wording there is long; that goes to the owner as a question of design and holds nothing up. Both outside readings are under way.
- 2026-12-29T20:51Z The base confirms that a yes to a terminal's command gives it no administrator's rights; the app that asked decides what the command may use. That an administrator's question ends an app's is the base's next piece; until then its service answers that it is busy, which holds here too.
- 2026-12-29T20:53Z The planted faults (gh-52603352599, arm64): 12 of 16 red as they should be. One check of a question that is not whole was too weak, one fault had no effect as it was planted, and two never ran, as the job reached its time limit: what was typed is wiped, and no app's id is in the log. These four are done again before it lands.
- 2026-12-29T21:00Z Both outside readings are read. They are worth another round, on which keys count while a question stands and on what is left as one ends; the prompt goes into the desktop's 77th build and not the 76th. None of it is on main.
- 2026-12-29T21:12Z Second round, committed on the branch: a key counts for a question only where it has the keys; a press on the card takes them; a press where a card just ended reaches nothing; the keyboard stays on what stands; a catalogue name only where the line brings it; the card's id and names. TS checks each seen red; compositor checks in hosted jobs now.
- 2026-12-29T23:20Z Second round done on kit/t2641-really-you at f272359a48: both processors green (compositor gh-52629219737 and gh-52629239200, 750 unit tests, 931 pixman and 519 gles checks; real program gh-52633357714 and gh-52633375880, 19 checks). Two new checks could not be made red (nobody at the keyboard, a held modifier): both hold without a change. Waiting for the coordinator.
- 2026-12-29T23:28Z Third round: a fresh review of the second round gave another list. One outside harness declined to read this time, and is not pressed; the other still reads. The repairs are begun; it joins the 77th only with them.
- 2026-12-29T23:29Z Agreed with the base: the optional app_name is the catalogue's name, filled by them later together with the word for the catalogue; until then each app is drawn as one whose name is only its own word. Their time limit for an administrator's question starts anew after an app's answer, so nothing has to change there.
- 2026-12-29T23:32Z It goes into the 78th build, so that it holds nothing else up.
- 2026-12-30T00:13Z Third round: repairs written and built on arm64; new checks for them in it_is_you, word_list, lockScreen and the question part are being run. TypeScript unit tests, tsc and component structure pass on the Mac. Nothing pushed yet.
- 2026-12-30T00:52Z Third round pushed (b157076ab1): the question beside an app, and the name it shows, with their checks. arm64 locally: the question step 80 pass, word list 30, the question part 20. Running now: desktop checks on both processors, hosted jobs gh-52649554872 and gh-52649564616.
- 2026-12-30T01:29Z Pushed 9a0e8e7f90: a menu's refusal reason kept, the Korean question strings in the language's one form, one check more. Full kit run (with x86_64) and desktop run started on it.
- 2026-12-30T02:22Z Third round finished, not landed: kit run 52654940485 and desktop run 52654944429 passed on arm64 and x86_64 at 9a0e8e7f90. Points 1 to 11 and 13 repaired, each compositor check and the picture check seen failing without its repair; the repair proposed for point 12 was not taken, reason in the report.
- 2026-12-30T03:32Z On main with the desktop's 78th build (4a6fe5f21b), 2026-12-30: green in every job on both processors (kit run 52663864143, desktop run 52662798587).
- 2026-12-30T03:32Z checked: Each of the four questions (it is you, unlock, a command as administrator, a key of ssh) has its own sentence, with the app's name as sure as the computer is of it; an unknown one has a general sentence
- 2026-12-30T03:32Z checked: The keys go to the prompt at once only where the asking app's window is in front, and after a click otherwise
- 2026-12-30T19:18Z Image test G49 now expects the desktop to draw an app's question (words, no answer by itself, password gives yes, Escape a no). Passed twice on a hosted x86_64 runner against image 32's test image (trial runs, not a check). The commits wait for the OS coordinator.
