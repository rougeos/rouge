---
id: T1922
title: Desktop: typing Chinese and Korean out of the box
status: in-progress
owner: t1922-typing-build
area: kit
created: 2026-12-27
updated: 2026-12-29T04:31Z
parent: T193
preview: canvas kit/t1922-settings-page: Keyboard: Korean and Pinyin; Keyboard: the account's own alone; Keyboard: forgetting, the question; Keyboard: forgetting, not confirmed
---

## Goal

A person types Chinese and Korean on a new computer without installing anything.

The owner, 2026-12-27, in the chat, on the languages of the first release: "I'd like to have Chinese and Korean out of the box too."

These languages are typed by composing: several keys make a syllable, or a list of words to choose from. That takes an engine for each language, our compositor between the engine and the apps, and a place in the menu bar and in Settings to switch.

- The way to the apps is the text-input protocol (T332). The same protocol is what the emoji question in T332 is about, with its effect on accents in GTK 4 apps, so the owner's answer there and this belong together.
- The engine is code of others with a license of its own: what ships is the owner's choice.
- An engine sees everything a person types: it runs apart, without the network, and both outside readers read our side.
- The base system's part (the packages, the fonts in the image, a person's own language) is agreed with its coordinator.

## Choice

Typing Chinese and Korean is being built as you decided, in our look. Two small things are left for you.

(1) Which list of Chinese words do we ship? You type the sounds, and the list decides which characters are offered first.

- The one that comes with fcitx5 (my pick). In our trial its first offer was right for 38 of 40 sentences. Debian and Fedora ship it as free software. What speaks against it: its maker does not say where all the words come from, and an older open list is in it whole, whose license asks that anything made from it is shared on the same terms.
- The one from Android's older Chinese keyboard. Its license is plain. It was right for 31 of the same 40, and newer words are missing, WeChat's name among them.

Whichever you take stays a package of its own, so we can swap it later.

(2) Many Korean keyboards have a key that is made for switching between Korean and Latin letters. You chose Control-Space alone.

- That key switches too, on keyboards that have it (my pick). It does nothing else, and nobody without the key sees a difference.
- It does nothing, and Control-Space is the only way.

1. Both as you picked
2. fcitx5's list, but the Korean key does nothing
3. Android's list, and the Korean key switches too
4. Explain more

Lean: 1

## Answer

- 2026-12-28T10:32Z option 1: Both as you picked

## Done when

- [x] A page compares the engines that could ship for Chinese and for Korean: what each types well, its license, its size, what it needs from the system, and where a word list comes from
- [x] The owner has chosen the engines and how a person switches between typing methods
- [ ] Chinese and Korean are typed in our own apps, in the launcher and in GTK, Qt, Chromium and Electron apps, with the list of candidates beside the text
- [ ] What is typed stays on the computer and is in no log line, and no typing method runs in a password field

## Log

- 2026-12-27T03:09Z started
- 2026-12-27T03:09Z t1922-typing: started on branch kit/t1922-typing; reading the repository first.
- 2026-12-27T03:11Z Read the repository: no input code in the compositor yet; the renderer already composes through text-input-v3; freedesktop-sdk at our pin has only client libraries (libibus, fcitx5-gtk) and no engine. Plan sent to kit-coordinator; now researching engines from public pages.
- 2026-12-27T03:16Z The page is written: kit/docs/proposals/typing-chinese-and-korean.md, on kit/t1922-typing at b45476471, not landed. Research and reading only; no job run, no engine downloaded.
  - Open: memory use of the engines was not measured; where libime's word list comes from has to be settled before it ships (a third party calls it derived from a commercial one).
- 2026-12-27T03:19Z asked: Typing Chinese and Korean needs a program that turns keys into syllables or offers words to choose from. We looked at what exists. Nothing has been tried yet. Three choices, with my pick for each: (1) What do we ship to do the typing? My pick: fcitx5, an existing open program, with its Korean and Chinese engines, under our own look and our own page in Settings. It is the soonest and types best. What it costs: its license is LGPL, not MIT. It stays a separate program, and we have to offer its source and our changes to it. It is a lot of other people's code that sees what you type, so it gets no network access, and it is never used in a field marked as a password, nor on the lock and sign-in screens. The other ways: a small service of our own around the same kind of libraries, which is all ours in behavior but takes much longer and still uses LGPL libraries. Or IBus, the other known program, whose engines are GPL. (2) Which Chinese can be typed in the first release? My pick: Simplified and Traditional. Traditional is one more engine and some tables. The other way: Simplified first, Traditional later. This is only about typing. Which translations we ship is the question in T1923. (3) How do you switch between Korean or Chinese and Latin letters? My pick: as on a Mac. Once you have added Chinese or Korean, a tap on Caps Lock switches, and so does Control-Space, and the Korean key on keyboards that have one. A tap on Caps Lock then no longer locks capitals. Nothing changes for people who type only Latin letters. The other way: Control-Space only, and Caps Lock stays as it is. Apps that use Control-Space lose it. Open before we ship: one maker of a competing word list says the Chinese word list of fcitx5 comes from a commercial product. We settle where it comes from first. The whole comparison is in kit/docs/proposals/typing-chinese-and-korean.md. Shall we go this way? (1: Yes to all three; 2: Yes, except the ones I name; 3: Explain more)
- 2026-12-27T03:19Z checked: A page compares the engines that could ship for Chinese and for Korean: what each types well, its license, its size, what it needs from the system, and where a word list comes from
- 2026-12-27T03:19Z The page is on main (kit/docs/proposals/typing-chinese-and-korean.md). Its three choices are with the owner. Its idea for T332: the way into other makers' text fields is offered only to a person who has added Chinese or Korean, so that accents in GTK 4 apps stay as they are for everyone else. Not tried.
- 2026-12-28T03:06Z priority: high
- 2026-12-28T05:18Z answered: option 2 (Yes, except the ones I name); Ok to use that existing program IF we can restyle its UI to match our DE. I've never heard of "tap on capslock", are you sure that's a thing? Let's do CTRL+Space and have an indicator in the menu bar when there's more than one input method.
- 2026-12-28T05:22Z Decided: D263, on main. fcitx5, if all it shows can be drawn in our look; Simplified and Traditional; Control-Space alone; an item in the menu bar with more than one method.
  - Caps Lock as a switch is a real setting on a Mac, by Apple's own guide, and is not taken.
  - By its source, fcitx5 hands its word list, the unfinished text and its status menu to another program that draws them, and takes the choice back. Not tried yet: that trial comes first.
  - Nothing on our desktop uses Control-Space today.
- 2026-12-28T05:22Z checked: The owner has chosen the engines and how a person switches between typing methods
- 2026-12-28T05:22Z assigned: t1922-typing-build
- 2026-12-28T05:22Z started
- 2026-12-28T05:22Z priority: cleared
- 2026-12-28T05:28Z Piece 1, step A begun on kit/t1922-trial (throwaway, never lands).
  - Read first: fcitx5 5.1.25, its Korean, pinyin and chewing engines, at their newest releases.
  - By the source, it shows things in seven ways: its own word list and menu, a tray item, notifications, a question at pinyin's first use, a list drawn inside an app that asks for it, its settings programs, and entries in an app grid.
  - The first hosted job types with a stand-in for its panel and counts each of them, with its own interface on and off.
- 2026-12-28T05:30Z Step C, where the Chinese word list and its statistics come from (public sources only, nobody written to).
  - Statistics (lm_sc.arpa): until June 2022 the open-gram project's file; since then the maintainer's own, "a new set of data instead of open-gram" (release note, 2022-07-03). What text it was counted from is stated nowhere found.
  - The question was put to the project in public (libime issue 140, 2026-09-08) and closed the next day by a file that names a license (LGPL-2.1-or-later) and an author, and no source.
  - Word list (dict_sc.txt): the same file claims LGPL-2.1-or-later. Compared here: all 57,399 words of two or more characters in open-gram's list of 2013 are in today's list of 198,096.
  - Debian records open-gram's data as CC BY-SA 3.0, with MDBG (CC-CEDICT) among its authors. The two licenses do not say the same thing.
- 2026-12-28T05:35Z Step A is complete: everything fcitx5 shows can be off or drawn by us; nothing was found that is neither.
  - Read in the source, then tried with Fedora 44's unchanged packages (fcitx5 5.1.25) in two hosted jobs: gh-52231799852 (40 checks) and gh-52232240110 (10 checks, a real app under a headless compositor), all as expected.
  - Drawn by us: the word list, its help lines, the menu of methods and settings, the method's name at a switch.
  - Off: its own window, the tray item, all notifications, the question at pinyin's first use, the lists of its side modules, the settings programs, a list drawn inside an app.
  - With those off it made no surface, no notification and no tray item. With them on the same counts were 2, 6 and 1.
  - Not possible without an add-on of our own: a list of several columns, forgetting or pinning a word from its row, pinyin's tabs.
  - Step B waits for kit-coordinator's answer.
- 2026-12-28T05:35Z The owner's condition holds: everything fcitx5 shows can be drawn by us or is not shipped (gh-52231799852, gh-52232240110; I read the lines of both). The design page begins now, for a first version without an add-on of our own in fcitx5.
  - Two questions for the owner come with that page: whether we ship the Chinese word list, whose license is stated but not its source, and the Korean keyboard's own key.
- 2026-12-28T05:41Z kit-coordinator accepted step A and asked for step B, the design page: the first version without an add-on of our own, and a line of their own between fcitx5 and the desktop.
  - Two trials beside the writing, on kit/t1922-trial (never lands): gh-52233457884 (one private socket and no bus; the program stopped or killed in the middle of a word; learned words; another word list) and gh-52233465823 (the order of finished text and the key after it, in GTK 3, GTK 4 and Qt 6).
- 2026-12-28T05:52Z Step B: the draft of the design page is written on kit/t1922-piece1 (not pushed yet). Trials for it: fcitx5 on one private line with no bus and no display, run 52233457884, 20 points, all as expected; its shortcuts and help lines on and off, run 52234058923, 7 points, all as expected; its limits, run 52234264034, did not run (the hosted machine allows no such limits). The order of finished text and the next key in GTK 3, GTK 4 and Qt 6 runs again (52234550195): the first try broke for the trial's own reasons.
- 2026-12-28T05:57Z Step B: the design page stands, for kit-coordinator to read: desktop/compositor/docs/proposals/input-methods.md on kit/t1922-piece1, 9b223d9e4, pushed. Nothing is built.
  - The order of finished text and the next key, run 52234550195, 504 tries in GTK 3, GTK 4 and Qt 6: with the space handed on as a key 3 of 72 were wrong, as text 0 of 72.
  - Not run: fcitx5 in its limits (run 52234264034; the hosted machine allows none). Not tried: anything in our own compositor.
- 2026-12-28T05:59Z I read the design page whole and accept it: the desktop asks fcitx5 about one key at a time on a line of their own, with no Wayland interface for typing methods in our compositor. Seven points go into the page before the owner gets its two questions (the word list, the Korean key).
  - A claim about where the word list comes from is taken out of D263 and the first page: the page cited for it does not hold it.
- 2026-12-28T06:03Z kit-coordinator read the page and accepted the private line, the times, the space as text and the list in the desktop's program, with seven points to settle; six are worked in, the size waits for one job (52236194887).
  - A correction: today's word list has 293,115 words, not 198,096. My first count left out the rows without a weight. That the older open list is in it whole holds, now for all 84,053 of its words.
- 2026-12-28T06:04Z The design page with all seven points settled: kit/t1922-piece1, 13a665427, pushed. Size, by run 52236194887: 98 MB as Fedora packs it, about 70 MB without what nobody would miss. Next: a short plan for piece 1, before any code.
- 2026-12-28T06:05Z Piece 1's plan (text input in the compositor with a small engine of ours for the checks) is with kit-coordinator: four steps that land one by one. No code before the answer.
- 2026-12-28T06:11Z The design page is accepted with the seven points in it (13a665427). Piece 1 begins: the text input between the compositor and the apps first, which the emoji picker (T876) uses too.
- 2026-12-28T06:13Z asked: Typing Chinese and Korean is being built as you decided, in our look. Two small things are left for you. (1) Which list of Chinese words do we ship? You type the sounds, and the list decides which characters are offered first. - The one that comes with fcitx5 (my pick). In our trial its first offer was right for 38 of 40 sentences. Debian and Fedora ship it as free software. What speaks against it: its maker does not say where all the words come from, and an older open list is in it whole, whose license asks that anything made from it is shared on the same terms. - The one from Android's older Chinese keyboard. Its license is plain. It was right for 31 of the same 40, and newer words are missing, WeChat's name among them. Whichever you take stays a package of its own, so we can swap it later. (2) Many Korean keyboards have a key that is made for switching between Korean and Latin letters. You chose Control-Space alone. - That key switches too, on keyboards that have it (my pick). It does nothing else, and nobody without the key sees a difference. - It does nothing, and Control-Space is the only way. (1: Both as you picked; 2: fcitx5's list, but the Korean key does nothing; 3: Android's list, and the Korean key switches too; 4: Explain more)
- 2026-12-28T06:20Z The design page is accepted by the coordinator; piece 1 begins with 1a.
  - Drafted on kit/t1922-piece1: src/text_input.rs, an app's text fields and the one way to put text in them, offered to the check's clients alone, with unit tests and a step of its own (test/steps/text_input.py). First build and check: hosted run gh-52238621444.
  - Agreed with T2208's agent: the desktop's own keys first, theirs and Control-Space, then the typing method's; a choice of app finishes the word before it takes the keyboard.
- 2026-12-28T06:29Z 1a builds and does what it should: hosted run gh-52238621444. Unit tests 510 passed, 7 of them new; clippy clean with and without the check's hooks; plain-check 14 passed, so the program for people holds nothing of it.
  - Of the new step's 28 lines on each renderer, one was red: my expectation was wrong, not the compositor (an app that closes a window is told that text input leaves it, and I had left that out). Corrected.
  - Running now: nine faults put back one by one (gh-52239738250), and the throwaway trial of finished and unfinished text in GTK 3, GTK 4, Qt 6 and our own field (gh-52239745812), and in Firefox, Chromium and Electron (gh-52239753527).
- 2026-12-28T06:45Z Piece 1a, the first round read. The step: 29 lines clean; 8 of 9 faults seen red.
  - The ninth (the look at the end of each turn of the loop) was not seen: the compositor already says by hand when the keyboard goes to nobody, so that look did nothing. It is taken out, and the text input follows the keyboard in one place.
  - Real apps with text put in: GTK 4 12 of 12, Electron 12 of 12, GTK 3, Qt 6 and ours 11 of 12.
  - Firefox and Chromium show and finish the text, and say where their caret is only with the first unfinished letter. My script took that for a fault and stopped; it is corrected.
  - Running again: the step, the two faults of the keyboard's moves, and Firefox, Chromium and ours.
- 2026-12-28T07:04Z Piece 1a stands on both renderers (29 lines each, 0 red), with the keyboard's moves told in one place each.
  - Real apps with text from our compositor: Firefox 12 of 13, Chromium 13 of 13, ours 13 of 13, Electron 12 of 12, GTK 4 12 of 12, GTK 3 and Qt 6 11 of 12.
  - What is wrong there is one thing: a Return with the next letter sent in the same instant. Qt 6 and GTK 3 write that letter first, Firefox loses the Return. None at 5 and 40 ms.
  - Piece 1b (src/typing.rs, step typing) is written; its first run was green on both renderers but for two notes of clippy, since corrected. Running: the clean checks again, and 22 faults in three jobs.
- 2026-12-28T07:21Z Piece 1b stands: kit/t1922-piece1, head 3f9ea348e, sent to the coordinator for both outside readers.
  - Step typing 24 lines and text_input 29 on each renderer, 0 red; 510 unit tests; clippy clean; plain-check 14 of 14 (run 52244655705). 22 of 22 faults seen (52244662525, 52244669362, 52244676247).
  - Running: the whole desktop workflow on that head, and the first jobs of 1c (text input by the app's toolkit, known as it connects).
- 2026-12-28T07:30Z Pieces 1c and 1d are written, on kit/t1922-piece1c and kit/t1922-piece1d, each on top of the one before.
  - 1c's first four jobs did not compile and checked nothing; it compiles now and its checks run.
  - 1d: accents and Compose are put together by the compositor for GTK 4, and in every app while a method is on. GTK 4 makes no accents in a password's field either once it is offered text input, so its password fields go the same way; no method is asked there.
  - Running: 1c's four jobs, 1d's six, and the whole desktop workflow on 1b's head.
- 2026-12-28T07:47Z 1b passed the whole desktop workflow (run 52247025882: 8 of 8 parts on arm64 and on x86_64).
  - 1c is checked: 511 unit tests, clippy, its steps on both renderers, 6 of 6 faults seen (52247769940, 52247779478).
  - 1d is checked the same way: 512 unit tests, 8 of 8 faults seen (52248391799, 52248402019).
  - In real apps (52248420234, 52248429415), accents among letters are right in GTK 3, GTK 4, Qt 6, Firefox, Chromium, Electron and our own, 40 and 5 ms apart: with a method on, with one added and off, and with none. So they are in their password fields.
  - Without 1d, GTK 4 loses every accent once it is offered text input, 24 of 24 tries, and in a password's field too (52248439459).
  - Not good: with a method on, Firefox lost a Return once in 8 tries at 40 ms, a person's pace. It was sent in order; it is the fault of section 6, seen slower than before.
  - Running: the three pieces again after a round of changes.
- 2026-12-28T08:05Z Pieces 1b to 1d: a round of changes compiles, and its first clean runs were red in two unit tests and two lines of the step.
  - Three of the four were the checks' own numbers. The fourth was real: a word begun just after unlocking was ended as the lock's picture went away.
  - That is changed, has a line of its own, and the clean runs are started again (1b 721094364).
- 2026-12-28T08:09Z Main (4646f0429) is merged into pieces 1b, 1c and 1d. The desktop's keys come in the order asked for: the switcher, then the menu's key, then typing.
  - The clean runs are started again on the merged heads (1b aa4ec0648); the two before them were stopped, and count for nothing.
- 2026-12-28T08:10Z Correction to the entry before: the menu's key (T2200) is not on main yet, so only the switcher is in, ahead of typing. The menu's key goes between the two when it lands.
- 2026-12-28T08:38Z Pieces 1b and 1d on main (aa4ec0648, 467eb26a5): clean runs green on both renderers, 512 and 514 unit tests, clippy both ways, plain-check 14 of 14 (52254029360, 52254039035).
  - Faults put back: 45 of 47 seen (52254939993, 52254950433, 52254960297, 52254971734, 52254981843). The two that were not: one was written too weakly by me, and one line of the check did not assert what it said. Both are changed (1b 6ff2c1a5b, 1d f9b43da98) and run again now.
  - The whole workflow on aa4ec0648 (52254930102): the compositor's 16 parts passed. The portal's job is red in one line of its own check of the file dialogs; the branch changes nothing there.
  - Running: the clean runs, those faults, the real apps, and the whole workflow on both new heads.
- 2026-12-28T09:03Z Pieces 1b and 1d are checked on main 4646f0429, and handed to the coordinator (1b 6ff2c1a5b, 1d 896cd1c3c).
  - Clean runs green on both renderers: 512 and 514 unit tests, clippy both ways, plain-check 14 of 14 (52258456085, 52258464336).
  - The whole desktop workflow is green on both, 16 of 16 compositor parts each (52259621961, 52259626231).
  - Faults put back: 48 of 48 seen, the two missed before among them (52258473787, 52258482559).
  - Real apps: seven right at 40 and 5 ms; wrong only with all keys at once, in GTK 3, GTK 4, Qt 6 and Firefox (52258492494, 52258500352). Firefox's lost Return at 40 ms stands at 1 of 72 tries.
  - Not verified: a real computer, a pause of the session, fcitx5.
  - Open: the menu's key (T2200) is merged when it lands, and the check run again.
- 2026-12-28T09:13Z Firefox's lost Return at a person's pace (40 ms apart): 1 of 72 tries over five runs. Not repaired now, by the coordinator's call; looked at again when the method itself is there.
  - An idea nobody has tried: after a Return or a shortcut, the next text is held until the app has answered a ping. It would cost a moment after each.
- 2026-12-28T09:20Z Beside this task, by the coordinator's word: the portal check's red line is handed in as a change of its own (kit/t1922-portal-check, 33f680567). A process that is just being taken away now counts as ended.
  - Its step is 5 of 5 green, and red with a program that does not end (52263984066). The order that made it red once did not come again in 6000 tries.
  - Waiting: the menu's key (T2200) on main, and the reading of 1c and 1d.
- 2026-12-28T10:11Z Both outside readings of 1c, 1d and the lock are received and judged. Next: main (58f22078d) with the menu's key merged in, a measurement of what the toolkits write for a dead key before a letter it does not combine with, and a round of changes.
- 2026-12-28T10:28Z Main is merged and what the second reading asked for is on the branch. The clean run is green: job gh-52274237532, the four steps on both renderers, the unit tests, and the build for people with 14 of 14.
  - Now: the faults put back one by one, and a measurement of what GTK 4, GTK 3, Qt 6, Firefox, Chromium and our own field write when a dead key comes to nothing.
- 2026-12-28T10:32Z answered: option 1 (Both as you picked)
- 2026-12-28T10:44Z The owner answered (10:32Z): option 1, "Both as you picked".
  - The list of Chinese words is fcitx5's own; it comes with the piece that brings pinyin, as a package of its own.
  - The Korean keyboard's own key switches the typing method too; it comes with the piece that brings the switching, beside Control-Space.
  - Faults put back on the merged head: 17 of 17 seen, each job's clean run green (52275336239, 52275348648, 52275362146).
  - The measurement is complete: what seven toolkits write when a dead key comes to nothing (52273675785, 52275992088).
- 2026-12-28T10:49Z The coordinator chose after the measurement: accents that no sequence has are kept, as GTK 4 writes them by itself, and Escape ends an open sequence without reaching the app. It is on the branch (0d03fe32e), not compiled yet.
  - Running: the clean run, twelve faults, and a comparison with GTK 4 for every dead key there is.
  - After them: the whole desktop workflow on both architectures, on that head.
- 2026-12-28T11:04Z The first run of the kept accents: the four steps are green on both renderers, with 517 unit tests and 12 of 12 faults seen (52279313901, 52279328473, 52279342650). Clippy was red for one naming rule, now met.
  - Beside GTK 4's own accents, 142 of 183 combinations were the same to the byte (52279356115). One difference was a loss: a circumflex and then a tilde on an e, which Vietnamese needs, came as two characters and not one. Two dead keys now count in either order.
  - Four rare dead keys no longer leave a mark, because GTK 4 leaves none.
  - Running again: the clean run, fourteen faults, and the comparison with pairs in both orders.
- 2026-12-28T11:23Z What the second reading asked for and the kept accents are done and checked on kit/t1922-piece1d.
  - Clean run 52281625222: 517 unit tests, clippy both ways, the steps typing, text_offer, text_input and menu_key with 0 red on both renderers, plain-check 14 of 14. Faults: 14 of 14 seen (52281638889, 52281651875).
  - Beside GTK 4 by itself, 387 of 407 combinations of dead keys and letters are the same text; no accent is missing in the other 20 (52281664404).
  - Main (10a3310f1) is merged. Running on that head, fd565df01: the whole desktop workflow on both architectures. After it the head goes to the coordinator.
- 2026-12-28T11:38Z Pieces 1a to 1d are handed to the coordinator on one head: kit/t1922-piece1d, fd565df01.
  - The whole desktop workflow is green on it, 8 of 8 compositor parts on arm64 and on x86_64 (52284455034).
  - Not verified: a real computer, a pause of the session, fcitx5.
  - Running: the long trial in eight real apps once more, on the same code.
- 2026-12-28T11:51Z The long trial in eight real apps on the handed-in code is read: everything is right at 40 and 5 ms between keys.
  - Wrong only with all keys at once: nine lines in GTK 3, GTK 4 and Qt 6 (52287117382, 88 of 97), two in Firefox (52287126730, 126 of 128).
  - Waiting: the coordinator's reading of fd565df01.
- 2026-12-28T12:47Z Handed over: pieces 1a to 1d are on kit/t1922-piece1d, fd565df01, pushed. No job is running, and no question is open.
  - Left: the coordinator's reading, then main merged in (one conflict, two lists of module names in src/main.rs) and the checks once more on that head, then landing.
  - After it: piece 2, fcitx5 on its line and in its limits.
- 2026-12-28T12:57Z Main (807a5e13d) is merged into piece 1: kit/t1922-piece1d, c5ba806c3. The one conflict was two lists of module names; both sides are kept.
  - Section 15 of the page has the two runs of the eight real apps.
  - Running on that head: the unit tests with clippy and plain-check (52299710055), the steps typing and text_offer (52299726121), and text_input and menu_key with three neighbors that main changed (52299749293).
  - After them, if green: the whole desktop workflow on both architectures. Meanwhile: the plan of piece 2.
- 2026-12-28T13:04Z Piece 2's plan is accepted by the coordinator: the line, the start in its limits, the checks with the real program, in that order.
  - The limits are tried from inside in the desktop workflow's job with the virtual card, and later in the base's image test.
  - A short filter refuses system calls that no typing method needs, built with the picture reader's code.
  - To hold: a key typed in a password field never reaches the engine's line, seen with the fault put back; who connected is asked of the connection itself.
  - The base's packages are on T2308, in three lots.
- 2026-12-28T13:21Z Piece 1 can land: c5ba806c3 on kit/t1922-piece1d, with main merged. The whole desktop run 52300857506 is green on both types, 24 of 24 jobs.
  - Compositor: 9,007 points passed on arm64 and 9,007 on x86_64, none failed, none unjudged. 121 of each are the step typing's. Unit tests: 527 on each.
  - Two points of the portal's job are UNJUDGED, as always there: they need the framework's program, which the kit workflow has.
  - Piece 2, first part, is on kit/t1922-piece2: the line to fcitx5 with 14 unit tests (gh-52302325052). Its start and its limits are written and being checked.
- 2026-12-28T13:30Z Piece 2: fcitx5 runs behind its walls and types Korean, on kit/t1922-piece2.
  - Its start, its end and its line are checked by a new step, engine, with a program in its place that does wrong what it is told to. All unit tests pass: 546, 19 of them new (gh-52303375283).
  - What it may do is tried from inside, in the job with the virtual card: 18 points passed, with Ubuntu's older fcitx5 (run 52304159516). The step takes about a second, and its packages ten.
  - Found by the step and repaired: the end of a word was told to fcitx5 with the first key of a password. No letter was in it, but the moment was. It goes with the next key that fcitx5 is asked about now.
  - Next: each guard taken out once, the eight real apps, two outside readings, one whole desktop run.
- 2026-12-28T14:13Z Piece 2: fcitx5's start and end hold nobody up, and its limits are tighter (branch kit/t1922-piece2).
  - Unit tests 548, clippy both ways, plain build, picture reader 27: hosted 52308702167.
  - Steps engine, typing, text_offer, text_input, menu_key on both renderers: 311 PASS, 0 FAIL, hosted 52308740154.
  - The limits: 19 points on arm64 (52309871650) and 19 on x86_64 (52311111180), fcitx5 typing Korean behind them. 7 limits taken out, 7 seen.
  - Faults of the step engine: 16 of 16 so far (52309938099, 52309978271); 8 more are running.
  - Our own app with the real fcitx5: 18 of 18 (52308882142).
  - Next: the whole desktop run, once the 60th build is on main. Beside it a trial for piece 2b, on a scratch branch: text after a Return waits for the app.
- 2026-12-28T14:28Z Piece 2b's trial, on a scratch branch: after a Return the next key waits until the app has answered a ping.
  - Seven real apps, three waits (none, 250 ms, 1 s): hosted 52311906852, 52311941216, 52311972220.
  - With 1 s nothing is wrong in any app, also when it stands still for 0.9 s. With 250 ms, a longer pause mixes up the lines as with no wait.
  - In an app that answers, a key's text is there as soon as without it.
  - How long it may wait at the most is with the coordinator. Nothing of it is in piece 2.
- 2026-12-28T14:36Z Piece 2: every fault of the step engine has been seen, 24 of 24.
  - One was not seen at first (52309960644). Making the step ask for it found a real fault: an answer was lost when fcitx5 ended right after sending it. Repaired; now it is seen (52314480479).
  - On main with piece 1: 557 unit tests, clippy both ways, plain build (52314546496); steps engine three times, typing, text_offer, text_input, menu_key, command_for_others (52314511923), all green.
  - main has moved again and is merged in; the same two jobs run on it, then the whole desktop run.
- 2026-12-28T14:54Z Piece 2 can land: branch kit/t1922-piece2, code d5671dbc6, then the page alone up to b5d41174a.
  - Whole desktop run 52317131167: 24 of 24 jobs green. Compositor 9,758 passed on arm64 and 9,760 on x86_64, 0 failed. Of these, engine 76 and typing 121 on each.
  - The limits: 20 points on the machine with the virtual card.
  - Unit tests 577 on each type.
  - UNJUDGED 3: the portal's two that need the framework's program, as before, and one on arm64 about a dragged window (the machine stood still for 305 ms). That step runs again by itself.
- 2026-12-28T14:56Z Rulings of the coordinator (#16067).
  - Piece 2 is accepted and goes in the 64th build. main is merged in again once the 63rd is on it.
  - Piece 2b: what comes after a key waits for the app 1 s at the longest. A click, Escape, or a key with Command, Control or Option ends the wait at once.
  - With a method off nobody waits, but in an app that leaves its accents to us (GTK 4), and there only while a method is in the person's list. That person does get the wait: its letters go as text among keys, and 8 of 8 tries were mixed up without it.
- 2026-12-28T15:11Z Piece 2, two questions of the coordinator before the 64th build, on kit/t1922-piece2.
  - A question that can't be sent while what waited is gone through: no key stays behind. The step engine has a point for it now (52320535895), seen red with both guards out (52321732742).
  - The line's socket is made without changing the mask for new files, which other threads have too. That was so already in the head that was handed in.
  - The page says now that an answer that is there when we look counts, if it was we who stood still.
- 2026-12-28T15:25Z Piece 2b (kit/t1922-piece2b): what comes after a Return waits until the app has read it, 1 s at the most. A click, Escape, or a key with Command, Control or Option ends that at once.
  - Unit tests (577), clippy both ways and the build for people: 52321910971. The steps typing, engine, text_input, closing and menu_key: 52321924119; typing twice more, text_offer and command_for_others: 52323424201. All green.
  - Its nine new points in the step typing are each seen red by a fault: 13 faults, 52323266076, 52323276793 and 52323289763. One of them stops the compositor instead of failing its point, so that point gets a fault of its own (running).
  - With no method on nothing waits, but in a GTK 4 app while the person has a method added: its letters go as text then too.
  - Running: the same in real apps, with real fcitx5.
- 2026-12-28T15:56Z Piece 2 is handed in for the 64th build: kit/t1922-piece2, cb8d2dc15, on the 63rd's content (52328678341, 52328692794).
  - Piece 2b (kit/t1922-piece2b) in real apps, with real fcitx5:
  - No line mixed up in 48 tries in each of the seven apps, also while they stand still for up to 0.9 s (52323487853, 52323499612).
  - A click, Escape, Control, Option and Command each end the wait at once, 5 of 5 in each app (52326085763 for GTK 3, GTK 4 and Qt 6; 52328890857 for Firefox, Chromium, Electron and ours).
  - What it costs then, in an app that stands still: the letter can land before the Return, and in Firefox the Return can be lost, as without the wait. No letter was lost.
  - All its faults are seen, 14 of 14 (the last: 52325494900).
  - On the 63rd's content: 52328806308 and 52328818619, green. The whole desktop run is going: 52330040015.
- 2026-12-28T16:08Z Piece 2b is handed in for the 64th build: kit/t1922-piece2b, 12dcb88cc, with piece 2 in it.
  - Whole desktop run 52330040015: 24 of 24 jobs green, 9,898 points on arm64 and 9,900 on x86_64, none failed.
  - Three are UNJUDGED and not typing's: the portal's two, and a dragged window on arm64, which is so on main too (T1591).
  - Not measured: the time from a key to its text in our own app.
- 2026-12-28T16:10Z Pieces 2 and 2b are in the 64th build's tree. Next, agreed with the coordinator, in this order:
  - Switching (started, kit/t1922-switching): the person's methods in keyboard.json, Control-Space and the key 한/영. Both are the desktop's only while there is more than one entry, else the app's as today. A switch finishes the word as it is shown. Two people never share a running fcitx5. The system's question gets no typing method at all.
  - The item in the menu bar, off until a method is added.
  - The list of words with pinyin, Settings, zhuyin. The round with the owner for the list waits.
  - Several layouts stay a task of their own (T1797); the file's form takes them from the start.
- 2026-12-28T16:41Z Switching (item 1 of what is left) is written on kit/t1922-switching: the person's list in keyboard.json, Control-Space and the key 한/영, with one method and with two.
  - A new step, switching, is green on both renderers. 12 of its 13 faults were seen; the 13th needs two methods in the list, which the step has now. The checks run again on 2f90a77b8.
  - Nothing is asked in the system's question, and with nobody's method in the list both keys are the app's.
- 2026-12-28T17:35Z The 64th build is in both branches. kit/t1922-switching (d668a3622): unit tests 586, clippy both ways, eight steps green; all 14 faults of the switch seen; the whole desktop run is on its way.
  - kit/t1922-bar-item, on top of it: the item in the menu bar, absent for a person with one way to type. The compositor tells the bar the list, which is on and why the keys may type plain letters; the bar's menu chooses. Three previews under Desktop/Typing.
  - Its check with the desktop's program under our compositor also measures the time from a key to the text in our own app, which was still open.
- 2026-12-28T17:48Z A correction: the whole desktop run of d668a3622 (52347949285) is green by a fault of the workflow. Its log has one red point on both renderers and both processor types: the check's table of what the desktop's own pieces are offered did not name text input. The table is changed (a0f8437da).
  - The workflow's fault came with 912260e09: a part of the headless check that fails left its job green. Repaired in a16afade9, and told to the coordinator. The other runs since then that had ended have no red line in their logs.
  - The item in the bar: its 5 faults were seen, and in our own app a letter is on the screen 8 ms after its key without a method, 12 with one, 19 right behind a Return (52349104434).
  - Next: one landing branch once the 65th is on main, with the whole desktop run. Meanwhile the list of words, as far as it goes without its design round.
- 2026-12-28T18:03Z The list of words, before its look: what real fcitx5 does on the line (52351558881, 52352915383; branch kit/t1922-words-trial, never lands).
  - It sends the list before the answer to the key that changed it, each time (520 keys), so the two are never out of step, and a press on a row can be asked as the key of its number.
  - Pinyin does not load without fcitx5's add-on for punctuation.
  - A sentence of more than 60 letters with no word picked can take it seconds a key, and more memory than its limit; 50 took 14 ms.
  - As shipped the arrows turn pages; with settings of ours they move the mark.
  - Next, on kit/t1922-words: pinyin as a method, the list in the compositor, and a switch between two methods without a new start.
- 2026-12-28T18:39Z The base's image has pinyin for Simplified Chinese only for now. Traditional is an item of T2308, with zhuyin or before it.
- 2026-12-28T18:44Z Pinyin in the compositor (piece 4a, branch kit/t1922-words): its words come with the answer to each key, and nothing draws them yet.
  - All 13 faults put back were seen (runs 52357771088, 52357780573, 52359927394). One needed the check's stand-in to take a while over its end, as fcitx5 does.
  - The steps pinyin, engine, typing and switching are green on acab4f495, with 591 unit tests. The last round runs on d247f6bfa, with the limits and the real fcitx5.
- 2026-12-28T18:57Z Pinyin, last round on d247f6bfa: 591 unit tests and clippy (52360921440), the steps pinyin, engine, typing and switching (52360908033), the bar's checks (52362389056) and the part typing-item, 6 of 6 (52362398514), all green.
  - The list of words is written on kit/t1922-words-list (d5902cf91): the compositor shows and places it, the desktop's program draws it. Its first checks are running.
- 2026-12-28T19:13Z The desktop's text input for a typing method is on main with its line in the image's list (D469). No typing method is in the image yet.
- 2026-12-28T19:29Z The list of words (4b, branch kit/t1922-words-list, for the 67th) is built, both halves
  - Its look is the menu's own: surface, rows and marks. What a design round has to settle is on the page, section 7.
  - The part typing-item passes 9 of 9 with the desktop's own program, and the step word_list on both renderers. It is not drawn on the locked screen nor over a password's field. 14 faults are running.
  - The landing branch for the 66th was rehearsed on the 65th's own branch: unit tests, steps and the part are green there. It is made for real once the 65th is on main.
  - Settings, by the coordinator's ruling: the list of methods is written with keyboard.settings, and forgetting the learned words is asked for the same way. Both are written on kit/t1922-settings; their first jobs run.
- 2026-12-28T19:57Z The landing branch for the 66th is cut: kit/t1922-land66 at fcc3b3313, on the 65th
  - Typing Korean, the switch and the item in the bar. Its hosted jobs are green (52369390381, 52369416802, 52369443996, 52369470581); the whole desktop run 52371210262 is under way.
  - The list of words for the 67th is handed over to be read: kit/t1922-words-list at 858dffd67. All 14 faults were seen, three of them only after the step was repaired (52367695498, 52367725817, 52369715753). A new list is there 9 to 12 ms after its letter, the first of a session after 0.5 to 0.7 s.
  - Settings, kit/t1922-settings: the list of methods and forgetting the learned words are written with keyboard.settings. 7 of the 8 faults of the compositor's part were seen (52370806807); the eighth ended the step instead of turning its line red, which is repaired and runs again. The helper's 4 were seen (52370157610).
- 2026-12-28T20:02Z The list of words (kit/t1922-words-list 858dffd67) is read by the coordinator and accepted for the 67th build, with the menu's look for now.
- 2026-12-28T20:29Z The landing branch's first whole run (52371210262) had three red points, and is repaired at c6228d813
  - Two were the memory point of the chosen wallpaper (T1528), on both processors. Nobody held the picture: the C library keeps one or two of the software renderer's for the next one, by where small pieces came to lie. With each large piece given back at once the memory is flat on this branch and on the 65th (52374235635, 52374265033).
  - The step now sets that for this one point, and its limit went from 40 to 16 MB, so that one picture that we keep is red (52377266599). Agreed with the coordinator.
  - The third, the signs of life at rest on x86_64 (T2425), is being repeated on this head and on the 65th.
  - The second whole run, 52379081477, is under way.
  - For the 67th: the list of words was read by the coordinator and accepted. A word is drawn on one line now, and has a width that it doesn't pass (52375592462). What Settings writes is done, all of its 12 faults seen (52370806807, 52373402465, 52373501021).
- 2026-12-28T20:47Z Joined for the 66th build of the desktop (c6228d813a): its whole desktop run is green on both processors, 11,395 and 10,380 lines, none failed.
- 2026-12-28T20:47Z kit/t1922-land66 at c6228d813 is handed in for the 66th: the whole desktop run 52379081477 passed on both processors
  - 11,395 points on arm64 and 10,380 on x86_64, 0 failed. UNJUDGED 2, the portal's own two.
  - The line on the signs of life at rest is repaired by the coordinator; my repeats of it were stopped before they said anything.
  - For the 67th, kit/t1922-settings at f3c1ab90d has pinyin, the list of words and what Settings writes. Its whole runs are under way: 52382322917 (desktop) and 52382327383 (kit).
- 2026-12-28T21:08Z For the 67th build: pinyin, the list of words and what Settings writes (f3c1ab90d) are read and accepted by the coordinator. The desktop's whole run is green on both processors; the kit's still runs.
- 2026-12-28T21:12Z Settings' half is read and accepted by the coordinator for the 67th, on a green whole kit run (52382327383, still going)
  - The whole desktop run on kit/t1922-settings is green: 52382322917, 11,492 points on arm64 and 10,474 on x86_64, 0 failed.
  - Begun: Settings' page for the keyboards, for a design round (kit/t1922-settings-page, 510ec5f115). The list with add, move and remove, the key that switches, and Forget Learned Words. It draws from a sample; its types and pictures are being checked (gh-52386638046).
- 2026-12-28T21:17Z preview: canvas kit/t1922-settings-page: Keyboard: Korean and Pinyin; Keyboard: the account's own alone; Keyboard: forgetting, the question; Keyboard: forgetting did not work
- 2026-12-28T21:17Z Settings' page for the keyboards is ready for its design round, 58991fe6d on kit/t1922-settings-page. No round is opened
  - Types pass and nine entries are drawn in light and dark (gh-52387141727); I looked at them. They work from a sample, so adding, moving, removing and forgetting can be tried. Nobody has pressed them yet.
  - To decide in the round: the word Keyboards; a menu on each row for the order, where a Mac drags; that Learned Words shows only while Pinyin is in the list.
  - Not in it: a choice of the switching key, layouts (T1797), and which open apps have to be opened again. The page says only that some may need it.
  - The coordinator's two small remarks on the documents are done, b39e49146 on kit/t1922-settings.
- 2026-12-28T21:20Z Settings' page: Learned Words is always there, whatever is in the list, so that nobody loses the button by removing Pinyin first (the coordinator's word)
- 2026-12-28T21:22Z preview: canvas kit/t1922-settings-page: Keyboard: Korean and Pinyin; Keyboard: the account's own alone; Keyboard: forgetting, the question; Keyboard: forgetting, not confirmed
- 2026-12-28T21:25Z Settings' page for the round is fbfd9f002: after five seconds it says that the removal could not be confirmed, in the apps coordinator's words, as the words may be gone all the same
  - Drawn in light, dark and German and looked at (gh-52388434409). The first row says Your account's layout until layouts have their names (T2481).
- 2026-12-28T21:39Z The whole kit run on kit/t1922-settings is read (52382327383, f3c1ab90d): 9,391 points passed on arm64, 9,185 on x86_64 and 200 on macOS, and one is red on x86_64
  - The red one is app-icons.shown (T2301), not typing's: the minute turned between its two reads of the clock, whose text got 3 pt narrower. Told to its author.
  - canvas.switch was not judged on either processor. Main's own run of the 65th is red in the same entry on x86_64, so it is not from here.
  - Next: main is merged in once the 66th is there, with one new whole run.
- 2026-12-28T21:53Z kit/t1922-settings has the 66th's tree in it (c7e90c504e), merged at 6ecdfc87ee. Three files clashed, each by both sides adding to one line: the compositor's README, feed.rs and the system package's index.ts
  - Green on it: unit tests and clippy (gh-52391475866), eleven steps (gh-52391491943, gh-52391508321), the part typing-item, 10 of 10, with its pictures (gh-52391523762), types and packages (gh-52391539965).
  - Started: one whole kit run. The page for Settings has the same merge, 31275d08d.
- 2026-12-28T22:28Z Settings' half and the list of words are on the tree of the 67th build (6ecdfc87ee). The whole run was green on arm64 and macOS but for lines of checks that are repaired in the 66th.
- 2026-12-28T22:30Z The settings' and the list's half is on kit/joint-67 (6ecdfc87ee), read by the coordinator. Its whole kit run 52393286307: 9,889 points passed on arm64 (macOS included in the run, no red there), five lines red in one shard, behaviour-6
  - None is typing's: the same five are red in the 66th's own run 52388971957, which has none of this, and all five passed on this branch before the merge (52382327383). Two are the paste into a password's field, three the screen reader's connection.
  - x86_64 did not run on the merged head, as it waits for arm64. It comes with the 67th's whole runs.
  - Open on T1922: the owner's look at Settings' page and at the list; which open apps must be opened again; a trial on the test PC; zhuyin and Traditional with T2308.
- 2026-12-28T22:49Z On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.
- 2026-12-28T23:29Z "Forget Learned Words" could start the typing method twice: the person's file was read once more before the request was taken out of it (found in the step `switching` on x86_64).
  - No word is lost by it. A request is now known by the file it was read from, so one file asks once.
  - `kit/t1922-forget-once` c6802a914e, on kit/joint-68. Its job runs: gh-52408230376, with the race made wide, with and without the repair.
- 2026-12-28T23:45Z "Forget Learned Words" starts the method once: `kit/t1922-forget-once` be9d6b3a3c is handed in.
  - 644 unit tests, both clippy runs and the steps `switching` and `typing` are green on arm64 (gh-52409969895).
  - With the race made wide the step is green with the repair and red in three lines without it (gh-52408230376).
  - Not run on x86_64, where it was found.
- 2026-12-29T01:25Z Nothing of this task is being built now. Its parts are on main or in the 68th's joint tree; the page in Settings (`kit/t1922-settings-page`) waits for the owner's look, by the task's Open Preview. The agent works on T2380 meanwhile.
- 2026-12-29T03:07Z The work goes on in its parts: T2380 (its layouts and captures are in the 69th's joint tree), T2511 (handed in) and T2509 (its checks are running).
  - This task itself waits for the owner's look at Settings' page, a trial on the test PC, T2308's third lot and T2481.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
