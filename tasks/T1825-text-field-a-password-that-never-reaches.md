---
id: T1825
title: Text field: a password that never reaches the app's own code
status: done
owner: t1825-password-field
area: kit
created: 2026-12-26
updated: 2026-12-29T07:35Z
parent: T1813
---

## Goal

Settings will ask for the person's password to change it, to add or remove an account and to make a new recovery key (T1813). Today a secure field hands its text to the app's code at every key.

The setup of a new computer may do that, since it is the only program and ends right after (T1817). Settings runs for hours beside the person's other programs.

What is wanted is a field that keeps what is typed to itself. The app knows whether something was typed and says to which call it belongs, and the framework hands it to the service.

Example: a person changes their password in Settings. The page never holds the old or the new one. It learns that the change was made, or why not.

The same field serves the desktop's question for an administrator (T933), a Wi-Fi network's password, and later the setup. The new recovery key, which Settings has to show once, is part of the page's question.

It is needed before Settings can change a password. The base builds other parts first.

## Done when

- [x] A page, read by the base's side and the apps before any code: what an app writes, where the typed text is held and when it is wiped, how it reaches a service, and what the field cannot protect from
- [x] The field exists with a stand-in for tests; both outside readers have read it
- [x] Settings' password page uses it, and nothing of what was typed is found in the app's own code, its log or its saved state

## Log

- 2026-12-26T23:31Z assigned: t1825-password-field
- 2026-12-26T23:31Z started: The page and small trials first, no product code. Branch kit/t1825-password-field.
- 2026-12-26T23:36Z The plan is with kit-coordinator.
  - Read: the field from the key to JavaScript, the service client, the lock's password, and the renderer's edit crates at our pin.
  - Next, one hosted job: a search of the process's memory for a typed word after the field closed, with today's field and with a rough patch that keeps the text back.
- 2026-12-26T23:46Z Trials so far, two hosted jobs, both on a rough patch or on today's field, nothing committed of either.
  - Input method (gh-52026266630, ended ok): in 3 of 3 runs an ordinary field took the input method's text, the secure field none of it, and four typed keys all arrived.
  - Memory search (gh-52026079090, ended FAILED, so not counted): its own control asked for the word in a field whose app takes every key, and such a field is empty. The control is corrected, the search now names what it cannot read and proves that it can find base64, and it runs again.
- 2026-12-26T23:54Z The page is on kit/t1825-password-field at 4ab9ea818: kit/docs/proposals/password-field.md, 150 lines. A proposal, no product code; not yet read by the base or the apps, so no Done when item is ticked.
  - Memory search, second run (gh-52026969656, ended CONTROL ok, nine runs): a word of 12 letters, counted whole or from six letters on.
  - Today's secure field, 4 of 4: 19 copies while open, 16 once closed, 6 after 20 seconds and 136 other letters.
  - Kept in the native part by a rough patch, 4 of 4: 2 while open and after sending, 0 once closed, 0 later; the call held the exact word.
  - A field that asks for every key got all 12 letters, once in one run: the build needs a guard.
  - Not tried: a sending that fails, a paste, x86_64, the graphics painter, core dumps turned off by the app.
- 2026-12-26T23:59Z The page's settled form is on kit/t1825-password-field at 605e01572 (150 lines): the base's and the apps' answers in section 7, the rules for a page of several fields in section 1.
  - Read in the code, not tried: accents, dead keys and Compose are put together by the keyboard library in the app, so they go on working on Linux in a password field.
  - Read too: inspect's tree tells only the field's name; a picture and a screen reader get one dot for each letter, so its length.
  - Next is piece 1, on kit/t1825-field.
- 2026-12-27T00:00Z The page is settled with the base and the apps, and on main with its decision record D248.
  - Next: piece 1, the field with its handle, the wiping and the guard of the keys. Both outside readers read it before it lands.
- 2026-12-27T00:00Z checked: A page, read by the base's side and the apps before any code: what an app writes, where the typed text is held and when it is wiped, how it reaches a service, and what the field cannot protect from
- 2026-12-27T00:00Z The page's last form is kit/t1825-password-field at de4afd74a: a picture for our checks shows what the screen shows, so that line is out of piece 1.
  - Piece 1 is planned on kit/t1825-field, nothing written yet. The plan and its size are with the coordinator.
- 2026-12-27T00:01Z Piece 1 is agreed as one landing (about 950 lines, 570 of them product code). The guard is stricter than planned: only Return, Escape, Tab and keys with Command or Control leave the field; a paste over 1,024 bytes puts nothing in. Writing it on kit/t1825-field.
- 2026-12-27T00:11Z Piece 1 is written on kit/t1825-field: the core, the native part, the handle, PasswordInput, the canvas entry, the docs and a check with the memory search.
  - Types are clean and the handle's Node test passes (6 of 6). Nothing of the Rust has been compiled before now: hosted job gh-52029744966 does it, with the core's and the native part's tests and the new check.
- 2026-12-27T00:16Z Hosted job gh-52029744966 did not compile: a closure's lifetime in the native part, a missing import in the core's test, and a function private to its file. Nothing was checked by it but the interface's list, which is taken over. Repaired; gh-52030313228 runs the same again.
- 2026-12-27T00:22Z The coordinator's word on the five minutes: they count while the machine sleeps too. Written: a clock that goes on in sleep, read at each key before the field has it, and by the waiting thread every five seconds; nothing wakes the machine for it.
- 2026-12-27T00:25Z Hosted job gh-52030313228: it compiles, the core's and the native part's tests pass (78 there, 3 of them the password's; 4 with the next push), clippy is clean.
  - The new check: 14 lines passed, 5 failed. Three failures are the check's own mistakes: a wrong expected word, a wrong place for Control+S, and 1,023 letters typed one by one until the time ran out. So the 1,024 bytes, the disabled field and clear() are not checked with real keys yet.
  - The memory search found nothing at all, not even its control, the word in an ordinary field. So its line "nowhere once closed" counts for nothing. The cause is not known; gh-52031300034 looks for it.
- 2026-12-27T00:26Z Correction to the entry before: 15 lines of the new check passed in gh-52030313228, not 14; 5 failed, as said.
- 2026-12-27T00:35Z Hosted job gh-52031300034, all green on arm64: the core's tests, 79 of the native part, clippy, and the new check's 25 lines, the 1,024 bytes, the disabled field and clear() with real keys among them.
  - The memory search, one run: 12 letters are there twice while the field is open, never as a JavaScript string, and nowhere once it has closed. An ordinary field's word was found 29 times, 9 of them as a JavaScript string.
  - Why the search was blind in the run before: most likely the 1,023 letters whose time had run out went on being typed into the next app, between the letters of the words. That typing is gone. Not proven; each search now has to find the ordinary field's word, or its line is red.
  - Merged main. Running now: the framework's whole workflow on c56ff8c27, and gh-52032320020, which puts eight faults back one at a time.
- 2026-12-27T01:01Z The workflow on c56ff8c27 (run 52032313363): the arm64 behaviour, pictures, conformance and macOS jobs are green; the unit job is red with two tests. One is mine: the handle's Node test read before React had told of a field that is gone; it now waits for that. The other is the answers service's copy of its interface file in kit/packages/system, untouched here; main's own run is red in the same job.
  - Eight faults put back, gh-52032320020: six are caught by the lines named beforehand. Two are not: the window's own guard, and the guard for a field that is disabled while it is typed in. Either the check does not reach them or they guard nothing. gh-52035191618 looks at which.
- 2026-12-27T01:02Z Piece 1 is read whole by the coordinator, and both outside readers have it now, as it stands at c56ff8c27.
  - Open before it can land: two of the eight faults that turned nothing red, the handle's Node test that is red on the runner, a clean run on x86_64, and what the readers find.
- 2026-12-27T01:13Z Both outside readers have read piece 1. Their points are judged and with the agent; what they are is told by message until they are repaired.
  - Two rules come out of it: an input that asks for a password keeps that one for its life, and one table of the fields that hold something decides when they are emptied and when a crash leaves no dump.
  - The check of Return was blind and is written anew. Both readers then read once more what has changed.
- 2026-12-27T01:27Z Pushed a11eeaa1a: what the two outside readers asked for in the field, judged by the coordinator.
  - An input keeps the first password it is given, in the core and in the client; one table and one thread for every field that holds something; every key, paste and menu edit goes through one function first.
  - The check is stricter: Return with a plain input that shows what it was given, the limit letter by letter, a disabled field compared with its repeat, the end of the time read twice.
  - Checked on the Mac: the handle's Node test 8 of 8, each of its two new tests seen to fail with its fault, types clean. The build, x86_64 and eleven faults run in five hosted jobs now (gh-52037921281, gh-52037932044, gh-52037945589, gh-52037957900, gh-52037970417).
- 2026-12-27T01:44Z Read the five jobs on a11eeaa1a. Core, 81 backend tests and clippy are green on arm64 and x86_64; 13 of 14 faults turned red what was named before.
  - Three lines of the limit's check were red with the clean build, on both: a click sets the caret among the dots, and the two fields are not equally wide, so I think the letter went in at different places. The check now presses End first; the next run shows whether that was it.
  - One fault was not caught (an expiry said twice): a slip in the table undid it. Repaired: a field leaves the table only where its text is wiped.
  - Merged main at bdbc2b254; only changes.md met. With the logo key as Command (T1796) in, a key with a modifier now counts as typed exactly where the renderer types it.
  - Head 3974308a4. Running on it: the workflow (arm64, macOS), a clean x86_64 job (gh-52039765485), five faults (gh-52039782213, gh-52039798180). (My entry before said eleven faults; they were fourteen.)
- 2026-12-27T01:53Z Head 3974308a4 is with the coordinator for both outside readers' second reading.
  - Read on it: a clean x86_64 job (gh-52039765485) with core, 81 backend tests, clippy and the password part 33 of 33; the same part 33 of 33 on arm64 (gh-52039782213). The limit's three red lines were the caret's place, as thought: with End pressed first they pass.
  - Seventeen faults in all, each seen red on the line named before, the expiry said twice now too.
  - The workflow (arm64, macOS) still runs. Not tried: a real suspend, assistive technology for real, accents on macOS, a real input method, the GPU painter.
- 2026-12-27T01:59Z The coordinator has read the native part and the interface at 3974308a4: both hold.
  - Both outside readers have it for their second reading.
  - A small commit for the renderer's fork is written, asked for by the coordinator; it is being tried on the build machine. The workflow on 3974308a4 is still running.
- 2026-12-27T02:04Z The small commit for the renderer's fork is tried on the build machine and told to the coordinator by message; the password check with it: 33 of 33.
  - The workflow on 3974308a4: macOS, unit, conformance and pictures green, five behaviour shards still running.
- 2026-12-27T02:12Z Second reading judged by the coordinator: six points to repair, no third outside reading after them.
  - Repaired at e273796cc, each with a check:
  - what one surface hands to another of a password is taken while it is held, and let go when nobody takes it;
  - an edit that comes by no key begins the field's time anew;
  - the checks of Return in a disabled field, of focus() and of 'said once' look closer.
  - The workflow on 3974308a4: all green but the launches part, which stood still at the place that T1633 names.
  - Jobs: gh-52042700495 (arm64), gh-52042717970 (x86_64), gh-52042738151 (the faults).
- 2026-12-27T02:30Z The repairs at e273796cc are checked: 83 Rust tests, clippy and 34 of 34 lines of the password check, on arm64 and x86_64.
  - Seven faults put back one at a time, each red on the line named beforehand.
  - Three small commits for the renderer's fork are with the coordinator for the next pin; what they change was measured once by hand.
  - Waiting for the coordinator's reading, then the whole runs.
- 2026-12-27T02:40Z The coordinator has accepted e273796cc and the three commits for the renderer's fork; they are in its next version.
  - The page now says that a paste was measured on Wayland, and not on X11 or macOS.
  - Next: merge the commit of T1592 that moves the pin, then the thirty-sixth build once it is on main, and run this task's own parts on that.
- 2026-12-27T02:42Z Merged the commit that moves the renderer to its next version, with this task's three commits in it (774ca2db8).
  - Waiting for the thirty-sixth build on main; then this task's own parts run on that.
- 2026-12-27T03:31Z Merged main with the thirty-sixth build in it (ba2ef4073); one line of the canvas entry takes the new name of its text color.
  - Two hosted jobs run on it, arm64 and x86_64: types, the Node tests, the Rust tests, clippy, and nine behaviour parts that type, paste or hand a field over.
- 2026-12-27T03:53Z Piece 1 is handed in for the thirty-seventh build: head 5760982a4, with main's thirty-sixth and the renderer's next version in it.
  - On arm64 and x86_64: types, Node tests, Rust tests, clippy and nine behaviour parts green. The first two jobs (gh-52051046907, gh-52051065525) were red for one thing, the interface's list, which lacked the shortest press; written, and kit-core's tests are green with it (gh-52052885141, gh-52052899022).
  - Not run here: the two checks that need our compositor, and macOS since 3974308a4. The coordinator's whole run has them.
  - Next: one try of accents in the macOS machine, and piece 2, each on the coordinator's word.
- 2026-12-27T03:57Z Piece 1 is taken for the thirty-seventh build. Piece 2, the list of calls and the sending, begins on kit/t1825-calls.
  - Its plan is with the coordinator: one function on the interface thread connects, writes, sends and wipes; JavaScript gets the open connection and reads the answer.
  - Until the answer only the Rust part is written.
- 2026-12-27T04:25Z Piece 2: the two red lines of gh-52054793355 (and of gh-52054814223, x86_64) are read; the check was wrong, not the program.
  - The app answers Return before a letter typed after it reaches the field: the framework keeps the order of keys and answers (docs/threads.md). So what went out was what the person had confirmed. The second line only counted that call.
  - The check now says so in a line of its own, and a run with that order switched off shows whether this reading is right.
  - Two passwords that are not the same are checked with a page that does not look, with no timing in it.
  - The list of calls and the client are held to the account service own interface and examples, which are on main (7dd901c45).
  - Jobs under way: gh-52056495636 (arm64), gh-52056508227 (x86_64).
- 2026-12-27T04:38Z Piece 2: the reading of the two red lines is proven; one test of mine does not compile and is repaired.
  - With the holding of keys switched off, only the line about a letter after Return is red: notSame, and nothing sent (gh-52056495636, arm64). With it on, both password parts are green, 58 lines, on arm64 and x86_64 (gh-52056508227).
  - Types, addon, the Node tests and the 85 tests of the backend are green on both.
  - The tests of the core and clippy did not run there: the new test of the examples called a function that our base64 setup leaves out. Repaired; the core, clippy and four faults run again.
  - gh-52056837279 and gh-52056851437 will be red in the same two steps for the same reason.
- 2026-12-27T04:48Z Piece 2: the pushed code is green; two checks of mine could not fail and are repaired.
  - Green on arm64 and x86_64: both password parts (58 lines), Node tests (react 217, system 221, cli 91), backend 85, types, addon (gh-52056837279, gh-52056851437); core 427 unit tests and the rest, clippy (gh-52057846674, gh-52057861392).
  - With the wiping of the message taken out, the search of the window memory stayed green (gh-52056866024). A test of the core now looks at the stack the call ran on.
  - With a wrong address of the service in the list, the test stayed green, for one address is the start of the other. It is compared whole now.
  - The other faults turned red what was named, and one line more that follows from the same fault.
  - Under way at the new commit: core, clippy and the faults on both architectures.
- 2026-12-27T05:04Z Beside piece 2, asked by the coordinator: the kit workflow plan step counts every path that starts it (kit/plan-step-paths at 55f79f424, from main).
  - Four entries were missing: the services interfaces, the recorded answers, the element of the native module, the check of desktop entries.
  - A new check of the unit job compares the two lists both ways, and what the step answers for a file of each entry (kit/tests/ci/plan_test.py). It is red on main as it was, and with an entry taken out of either list.
  - The desktop workflow has the same kind of list, and nothing is missing there.
  - A run on Linux is under way (gh-52060355737).
- 2026-12-27T05:05Z The check of the two lists in the kit workflow is green on Linux, and red there with an entry taken out (gh-52060355737). Head 55f79f424 handed to the coordinator for the thirty-eighth.
- 2026-12-27T05:13Z Piece 2 is settled and handed to the coordinator: kit/t1825-calls at a9e994396.
  - Green on arm64 and x86_64: password parts, Node tests, backend, types and addon at fe1377483; core (428 unit tests) and clippy at 3ef718438. Since fe1377483 only tests of the core and the design page changed.
  - Every fault turns its named lines red. The search of the window memory finds a message left on the heap (gh-52060037649); the wiping itself is judged by a new test of the core, on Linux.
  - Not run: macOS, the interface-thread model, the real accounts service, the whole workflow.
  - Next: both outside readers, started by the coordinator.
- 2026-12-27T05:30Z Piece 2: both readings are in, with work. The points are with the coordinator by message; repairs begin with the core and react, each with its fault seen red.
- 2026-12-27T05:44Z The changes after the two readings are written and committed on kit/t1825-calls: core, backend, the handle, the exchange, the window check and the pages.
  - Next: main merged in (it has the first piece now), then the checks on both types.
- 2026-12-27T05:50Z Main is merged into kit/t1825-calls (c2dc8f91e), with the first piece as it landed. Four hosted jobs run on it: the whole of core, backend, clippy, types, Node tests and both password parts on each type, and two jobs that take each repair out again to see its check fail.
- 2026-12-27T06:07Z checked: The field exists with a stand-in for tests; both outside readers have read it
- 2026-12-27T06:07Z Piece 1, the field with its stand-in, is on main (e8a55cc34). Both outside readers read it. Piece 2, the call that sends it to a service, goes to them a second time.
- 2026-12-27T06:13Z Handed in again: kit/t1825-calls at c2dc8f91e, main merged in.
  - Whole on arm64 (gh-52064967896) and x86_64 (gh-52064978680): core, backend, clippy, types, the Node tests of react, system and cli, and both password parts, 66 lines each.
  - Every changed check was seen to fail with its change taken out (gh-52064991229, gh-52065003126, and Node's tests here).
  - Not run for this piece: macOS, the model where the app's code runs on the thread that draws, the real accounts service, the whole workflow.
- 2026-12-27T06:23Z Accents in the password field on macOS, tried once on the macOS virtual machine (macOS 27.0.1, U.S. layout, kit/t1825-calls at c2dc8f91e), with a stand-in service that shows the bytes.
  - A key that gives the accented letter itself arrives exactly: Option+C is ç, Option+S is ß.
  - A dead key does not: Option+E, then E gives ee, not é. The system's own password field does not join them either: it gives e. So ours has one letter too many, from the renderer's reading of the dead key.
  - The call itself runs on macOS: 20 lines of its check pass there. Those of the order of keys do not, as the design page says of macOS.
  - Removed from that machine: my folder and my session.
- 2026-12-27T06:34Z Both outside readers have read the second piece again. Most of the repairs hold. Five small points are left, and a few lines of the checks; the agent has the list.
- 2026-12-27T06:39Z The second reading of piece 2 is in, with a small round of work: repairs, checks that say more, two sentences for the page. Being built on kit/t1825-calls.
- 2026-12-27T07:09Z Piece 2: the round after the second reading is built (6d86dcecf), green on both machine types (gh-52070711031, gh-52070723024). Main with the thirty-eighth version is merged, c54c2db93; the check on that head and the faults are running.
- 2026-12-27T07:32Z Piece 2 handed in: kit/t1825-calls at 2a519c14e, with main's thirty-eighth version merged.
  - The last code, adb98a61c, is green on both machine types (gh-52073937845, gh-52073948384); after it only comments and the page changed.
  - A small part of it stands alone on kit/t1825-held at 128f8f6b6, for the next version.
  - Not run: the whole workflow, the real accounts service, and the model where the app's code runs on the drawing thread.
- 2026-12-27T07:34Z Piece 2 is handed in and accepted (kit/t1825-calls 2a519c14e): the third outside reading left nothing in the code, both types are green, every guard was seen to fail when broken. It goes into the thirty-ninth version together with T1830's calls.
- 2026-12-27T08:15Z The password calls are on main (ae8d13980, piece 2): an app of ours sends what was typed to our service without reading it. Left: Settings' own password page.
- 2026-12-27T09:55Z blocked: Settings' own password page: it is drawn after the owner's answer on how Settings is laid out (T372), and needs the accounts service's second stage in the image
- 2026-12-27T21:40Z blocked: Settings' password page, after the owner's answer on T372. The accounts service's part is on main.
- 2026-12-28T01:40Z The check that a password's message is wiped holds in an optimized build too. It failed there because the compiler had left out the copy that the check looks for as its control, not because of the wiping.
  - Tried on both processor types, in both builds: green as it is, red with the wiping taken out (gh-52203215562, gh-52203227460). It comes with the forty-eighth build.
- 2026-12-28T18:12Z unblocked
- 2026-12-28T18:12Z Settings' own password page goes to the apps' coordinator: it is in apps/settings, and it no longer waits for the layout's answer (T372). What it stands on is on main. The last item is checked with that page.
- 2026-12-28T18:13Z blocked: The last item is checked with Settings' own password page, which the apps' coordinator makes (T2446).
- 2026-12-29T07:35Z unblocked
- 2026-12-29T07:35Z checked: Settings' password page uses it, and nothing of what was typed is found in the app's own code, its log or its saved state
- 2026-12-29T07:35Z done

## Result

An app can have a password typed without its own code ever holding it. Settings' password page uses it since the 66th build: the 161 checks on each processor type found nothing of what was typed in the app's code, its log or its saved state, and the page was tried on an installed image.
