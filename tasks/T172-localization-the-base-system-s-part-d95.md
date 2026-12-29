---
id: T172
title: Localization, the base system's part (D95, D154)
status: in-progress
owner: t172-languages
area: os
created: 2026-12-18
updated: 2026-12-28T19:17Z
blocked: Its part is on main with the sixteenth joint branch. Left: the texts of the can't-start screen, which wait for T1540.
---

## Goal

The base system's part of localization (D95: it ships with the first release; D154; the framework's plan is kit/docs/proposals/localization.md, section 9.3).

The OS owes:
- the user's languages and region in the session's environment (LANGUAGE, LANG, LC_*) from a setting kept in the user's folder, with one written mapping between the framework's formats and glibc's variables;
- a machine language for the screens before sign-in, kept in the machine area;
- text before the desktop exists (disk unlock, update progress, the emergency screen), possibly drawn to pictures when the image is built;
- our services sending a message id with values and never English prose;
- the extraction check for os/ in the OS workflow;
- and what ships of glibc's locales and of the framework's formatting data once the language list is known (Q153, the owner's).

## Done when

- [x] The session's environment carries the user's languages and region, with a test
- [x] A machine language setting that the screens before sign-in read
- [ ] Early-boot text in the machine's language, with the way it is drawn chosen and measured (initrd size)
- [x] Our services' messages to a person are codes with values; the OS lint job checks every interface file for prose without a code
- [x] Locale data in the image settled with the kit coordinator and the language list (Q153)

## Log

- 2026-12-27T02:43Z Chinese and Korean come with the first release, without a download, as relayed by Kit from the owner on 2026-12-27. The full list is asked in T1923, and Kit writes the record (Q153).
  - What it means here once it is answered: the fonts for Chinese, Japanese and Korean, today only in the test image, go into the images for people; the locales of the list; and an engine for typing each language.
  - The engines are Kit's page (T1922): it says what each needs from the base. This task starts after both.
- 2026-12-27T14:16Z assigned: t172-languages
- 2026-12-27T14:16Z started
- 2026-12-27T14:24Z Languages, items 1 to 3 of the brief, pushed on base/languages for one full run.
  - Which 'Done when' items are true: item 2 is, item 5 nearly, item 1 in part; items 3 and 4 are missing.
  - Fonts: Noto CJK (93 MB, 70 MB compressed) and the other Noto fonts (112 MB, 37 MB compressed) go into every image. Noto CJK alone would also draw English and French.
  - Found: Spanish in Ecuador and English in the Seychelles are missing from the platform's locales, by a mistake in its build. An element of ours adds the two; the running list for upstream has the row.
  - A new check of fonts and regions, language by language. It fails with Noto CJK taken away (tried in the development image).
- 2026-12-27T14:25Z The coordinator's answer: both Noto sets go in every image now. The reason is in os/docs/fonts.md (Markdown only, so no new run).
  - Next: a page on item 1, the person's ordered languages and region, before any code.
- 2026-12-27T14:27Z The page on a person's languages and region is written, for the coordinator to read before any code.
  - Seen in the development image: with English first and German second in LANGUAGE, programs answer in German; so the list ends at the first English.
  - One LC_ variable that names a locale the image lacks turns a whole program to plain English.
  - systemd's sign-in module can set all of it from the user record we already give it.
- 2026-12-27T14:28Z The page on a person's languages and region is read and agreed on our side; its words went to the desktop's coordinator. No code before the answer.
- 2026-12-27T14:30Z The page has what a sandboxed app and a dev environment see.
  - Tried with one app from Flatpak, words in German: with formats of French Switzerland and French never fetched, the whole app is in English.
  - Repair, tried too: name the language in Flatpak's extra-languages at the change and update; 22 s, 117 MB for French, and the app is right.
  - So the app service gets a small piece of work beside the account service's. No code until Kit has answered.
- 2026-12-27T15:19Z Kit's question, tried with a real app from Flathub: yes, an app installed as a Flatpak gets PANGO_LANGUAGE, LANGUAGE and LC_TIME from the session's service manager.
  - Also when the program that starts it has none of them itself, and in a second start through Flatpak's portal.
  - Not tried: an app that the session's bus starts.
- 2026-12-27T15:19Z The fonts' full run (52122363377) has one red check so far, in a part this branch does not touch: NW4, "Leave ends a join, and the reply comes after the file", of the network service.
  - After Leave was answered, the file still said that it joins, and the join ended with "replaced" and not as left.
  - The fonts' own checks (F1, the lint of each image) are green. Three jobs still run; the red one is then run once more.
- 2026-12-27T15:24Z Kit agrees with the page; the two fields of the account's record are begun, on a branch of their own.
  - The fonts' run counts as read once its last job ends: the red check (NW4) is a fault of that test, repaired elsewhere.
  - Still to try, in the image test of the two fields: an app that the session's bus starts.
- 2026-12-27T15:28Z The two fields are written and committed locally on base/languages-account, not pushed: that waits for the twelfth joint branch on main.
  - The account service's own tests are green (308), the mapping as a table of twelve cases among them. The 79 that need root run on GitHub.
  - G25 is extended and not run yet: a list with a language that the image lacks, formats, and a program that the session's bus starts.
  - Spec 26 has the mapping and what a rollback does.
- 2026-12-27T15:34Z checked: Locale data in the image settled with the kit coordinator and the language list (Q153)
- 2026-12-27T15:34Z The fonts' full run (52122363377) has ended, and the coordinator counts it as read. One red check in all of it: NW4, the fault of that test which is repaired in the twelfth joint branch.
  - Everything else is green: images for both architectures, lint, integrity, updates and accounts.
  - Item 5 is ticked: Kit needs no more than these locales.
- 2026-12-27T16:05Z The two fields: more languages without a language of one's own is now refused by the name of what is missing, language, as the coordinator asked. The interface's text says so. The account tests run again.
- 2026-12-27T16:09Z The account tests pass with it: 308 ok, 79 left for GitHub (root). Committed in the worktree, not pushed; it waits for the twelfth on main.
- 2026-12-27T16:38Z base/languages-account is up to date with main as of the twelfth joint branch, and pushed.
  - The refusal for languages without one's own stays in a person's own change; setting an administrator's right does not ask it.
  - Account tests: 315 ok, 79 left for GitHub. The list's tests: 13 of 13 on Linux. On the loaded Mac one of them waits over 5 s for a file notice, on main's copy too.
  - Neither of the thirteenth's two language branches is needed: main's image has every locale that the test uses.
- 2026-12-27T17:47Z Both outside readings are judged; review points repaired in the worktree, each test seen red first.
  - G25 was red in run 52138746755 by the test's own fault, twice:
  - It asked for the change from the console's session, not from a program of the person's own session. The service refuses that, rightly, and did so before main was merged too. The test now asks from her session.
  - The folder for a session's own bus services is made by the bus itself when it starts. The test takes it as it is.
  - It also gives everything back at the end, and checks that nothing of it is left after the next sign-in. Next: G25 on a virtual machine with this run's image and the new service, before the push.
- 2026-12-27T18:26Z Review points repaired: b87d417ae on base/languages-account, pushed without a run. It goes into the branch of T1607, whose run judges both.
  - Account tests: 322 ok, 79 left for GitHub.
  - G25 passes with the new service on this branch's own image (aarch64, a virtual machine), every check.
  - It found one thing on the way: the compositor's fixed list of variables for the desktop's own pieces has no PANGO_LANGUAGE. They do not draw with Pango, so nothing is seen of it. The test names the exception; the list is Kit's.
- 2026-12-27T18:30Z Merged into T1607's branch (a124b262c); its full run 52152607280 and root tests 52152607177 judge both. When it meets the joint branch, the one new log line in userdb.rs has to use the services' log macro.
- 2026-12-27T18:37Z Lands with the thirteenth joint branch. Its full run, 52138384319, is green: 63 jobs, 407 tests, 402 passed and 5 that only record. Fonts and formats for the first release's languages are in it. An account's further languages and formats come with the fourteenth.
- 2026-12-27T18:41Z The fonts, the locale data and the services' part of the formats are on main (831c39738). The worktrees languages and languages-fetch are removed; languages-account stays until the fourteenth has landed.
- 2026-12-27T20:21Z blocked: Accepted and in the fourteenth joint branch, whose runs are going. After it is on main: the apps service takes over a person's further languages and formats too.
- 2026-12-27T20:50Z On main with the fourteenth joint branch: an account's further languages and its formats. Next: apps from the store get the person's further languages too.
- 2026-12-27T21:02Z The follow-up begins on base/languages-apps: an app that a person installs has their further languages and their formats' language too.
- 2026-12-27T21:13Z The follow-up is on base/languages-apps (5e4bf344e); full run 52172292132.
  - The apps service takes the person's other languages and the one of their formats into Flatpak's own setting, beside their own language. An app that is installed later has them all.
  - A language that is added is fetched at once, by the daily round's rules. One less, or another order, fetches nothing; before, it made a round for nothing.
  - No word of an interface changes.
  - The unit tests pass (121), the two changed ones seen red first. F28 has two checks more, and runs on GitHub for the first time.
  - The page on our image says now that Noto is in it.
  - The three old worktrees, their local branches and the build cache are gone.
- 2026-12-27T22:29Z Full run 52172292132 on 5e4bf344e is green, every job. F28 passes with its four checks: a new language, the others with the formats, an app installed later, and back to the computer's language with nothing fetched. The branch merges with main without a conflict. Ready for the coordinator.
- 2026-12-28T01:45Z blocked: The apps service takes over a person's further languages and formats: on main with the fifteenth joint branch. Left: the session's environment, the start's own text, and our services' messages.
- 2026-12-28T01:58Z unblocked
- 2026-12-28T01:58Z The next stage begins: the session's environment by the person's languages and formats, then our services' messages as ids with values. It lands with the seventeenth joint branch.
- 2026-12-28T02:00Z The next stage has begun, on base/languages-session. First the reading of the four open items, against the sixteenth joint branch:
  - Item 1, the session: built. The one mapping is in os/accounts/src/userdb.rs (session, line 232) and spec 26; G25 tests it in the service manager, the compositor, a text sign-in and a program that the bus starts.
  - Missing in item 1: a test with a sandboxed app, a planted fault, and a decision on a change made while signed in. Spec 26 and the framework's notes say it holds from the next sign-in.
  - A dev environment of ours does not exist yet, nor its terminal. A plain container gets none of the variables.
  - Item 2, the computer's language before sign-in: true (rouge-computer line 429, rouge-greeter.service line 28; tests CA1 to CA4 and G25).
  - Item 3, text before the desktop: missing. The only text of ours found is os/files/stop/words.en; it is drawn by a program on the EFI partition, not in the initrd.
  - Item 4, messages: missing. Most interfaces found so far answer in short codes. The installer's Note carries an English sentence beside its code. Nothing in os/ uses the framework's message form, and the lint job has no check.
- 2026-12-28T02:00Z checked: A machine language setting that the screens before sign-in read
- 2026-12-28T02:00Z Where the four open items stand, read in the code:
  - The session's environment by the person's languages and formats is built; its test does not yet cover a sandboxed app, and gets a planted fault. A change takes effect at the next sign-in, for everything, as agreed.
  - The computer's language for the screens before a sign-in: on main and tested (CA1 to CA4, G25). Ticked.
  - Text before the desktop: only the two screens of a computer that cannot start. What eight languages add is measured; their words wait for the owner (T1540).
  - Our services answer with codes. A list of every text that a person can still see in English follows, with the smallest change for each.
- 2026-12-28T02:06Z The next stage, as far as it is:
  - Item 1: G25 also asks an app in Flatpak's sandbox, and what is started after a change in the same session, which keeps the languages of the sign-in. Pushed on base/languages-session with a run of G25 alone; no result yet.
  - Item 3, measured in scratch copies with draft words: the program of the two early screens is 59 to 61 KB today, about 102 KB with the five European languages added, and about 347 KB with Chinese and Korean too. Both architectures are the same to within 1 KB.
  - Correction to the reading of this morning: words.en is not the only text before the desktop. rouge-boot-failed writes two English lines on the text console.
  - Item 4: every interface, unit, script and patch under os/ is read for texts. A new source check, os/tools/interface-words, refuses a field of prose without a code beside it; its self-test and the other source checks that run on a Mac pass. Committed, not pushed while the run goes on.
- 2026-12-28T02:10Z Every text of ours that a person can come to see was looked for, in our services' interfaces and in the rest of the base:
  - Our services answer with codes; the desktop and the apps have the words. A small check in the lint job keeps it so.
  - Shown and still English: the texts of a computer that cannot start (two screens and two lines on the console), the boot menu's "Help with starting", and the names of the folders Desktop, Documents and Downloads in Files.
  - The first waits for the owner's word on the text (T1540). The menu is drawn before any language is known and stays. The folders keep their names on the disk; showing them translated is passed on to Files.
  - The program that draws the two screens is about 60 KB today; with all eight languages it would be about 350 KB, most of it Chinese and Korean letters.
- 2026-12-28T02:11Z Correction to the list: the folders that a person's own folder starts with are named by D407. Files' translated names for them are in design already (T658, T1690), with the real names kept on the disk.
- 2026-12-28T03:19Z G25 is green in run 52206368007, with the sandboxed app and the change that waits for the next sign-in.
  - The three planted faults run in a local VM now. A first try proved nothing: that disk carried a key for remote access, so the computer had an account already.
  - My mistake: the lint commit was pushed without naming its job and began a full run. It was cancelled within a minute, and the lint alone runs now (52215894890).
- 2026-12-28T03:24Z The three planted faults are seen by G25 in a local VM, each in its own visit:
  - A variable taken from the sandboxed app: the app's check is red.
  - A change that reaches the running session: the check after the change is red.
  - LANG taken from the person's service manager: the checks of the manager and of a program it starts are red.
  - One more check was red there, and is no fault of the branch: main's image still has the older desktop, whose pieces get no PANGO_LANGUAGE. The branch's own run, with the newer desktop, is green.
- 2026-12-28T03:31Z base/languages-session read by the coordinator and merged into the sixteenth (326bf9716), with an exception for a Bluetooth device's own name.
  - Each of G25's three new checks turned red on its planted fault.
  - It needs the desktop's version of the sixteenth, which it has there.
- 2026-12-28T03:31Z reworded item 4 of 'Done when'; it was: Our services' user-facing messages are ids with values; the extraction check runs in the OS lint job
- 2026-12-28T03:46Z The lint run 52215894890 is green at 13a165bd2, the head of base/languages-session: the source checks with the new one, and the lint of the x86_64 images.
  - The branch is ready to be read. It has had no full run, and the lint of the aarch64 images did not run.
  - Open in T172 after it lands: item 3, which waits for the owner's words (T1540).
- 2026-12-28T05:26Z blocked: Its part is done and lands with the sixteenth joint branch; what is left after that (the texts of the can't-start screen) waits for the owner's answer on T1540.
- 2026-12-28T06:04Z checked: The session's environment carries the user's languages and region, with a test
- 2026-12-28T06:04Z checked: Our services' messages to a person are codes with values; the OS lint job checks every interface file for prose without a code
- 2026-12-28T06:04Z blocked: Its part is on main with the sixteenth joint branch. Left: the texts of the can't-start screen, which wait for T1540.
- 2026-12-28T19:17Z The screen of a computer that cannot start has its final look on main (T1540, c679471ad). Its texts can be translated now.
