---
id: T558
title: Framework: an app declares what it opens; an open launch for anything else is refused
status: done
owner: app lifetime agent
area: kit
created: 2026-12-22
updated: 2026-12-23T00:21Z
---

## Goal

Found in T486's step 2 (a launch reaches the running app): every app with an id accepts an "open these paths" launch. Kit checks who the caller is and the form of the paths, and answers success to the caller whatever the app then does with them.

So a caller is told a file was taken by an app that cannot open it, and nothing in the system knows which app opens which kind of file. Files will need that the day a double click on a file must open something.

Two parts, the first small:

- An app declares what it opens (kinds of files, folders, or nothing) in the kit section of its package file. An "open" launch for an app that declares nothing, or not that kind, is refused on the bus with a named error, before the app is started.
- Which app opens a kind of file by default, and how the user changes it: a design with the apps coordinator (Files, Settings) and the OS coordinator (what a sandboxed app may ask to have opened), not built here.

## Done when

- [x] The declaration and the refusal, with checks: an app that declares nothing refuses an open launch with a named error and is not started; one that declares folders takes a folder and refuses a file
- [x] kit/docs/changes.md says it, and the apps coordinator is told
- [x] A short design for defaults by kind of file, with the apps and OS coordinators' needs, read by the coordinator

## Log

- 2026-12-22T17:55Z From the apps coordinator, 2026-12-22: the declaration must allow for an app that opens some folders and not every folder (Files opens folders under Home). So the declaration says kinds, and the app itself may still refuse a given path after it is started: that refusal needs a way back to the caller, or at least must leave the app's view as it was. Defaults by kind of file stay a separate design with Settings and the OS coordinator.
- 2026-12-22T18:21Z assigned: app lifetime agent
- 2026-12-22T18:21Z started
- 2026-12-22T18:21Z Given to the agent that built the launch. Its plan: a short reading first, since a refusal before the app is started must sit where the start happens (the launcher and the service file the bus starts the app from), not only in the running app; the options and a recommendation come to the coordinator before any code.
- 2026-12-22T18:24Z Read: service-files.mjs, launch.mjs (claimInstance), bus.rs and app-structure.md 'Launches', on main.
  - The bus starts an app on any call to its name, Open included, so the app's own check cannot keep it from starting.
  - Options sent to the coordinator:
  - A: the app's check only.
  - B: A plus MimeType= in the desktop entry, which standard callers read first.
  - C: B plus a start by the bus that shows nothing until its first launch.
  - D: a broker, refused.
  - Recommended C, with kit.opens as a list of MIME types (inode/directory for folders).
  - Not read: whether rune-dbus can answer a call later (a way back for a refusal after the check). Not verified on the image: the MIME database and the desktop entries' cache.
- 2026-12-22T18:25Z The reading, from the agent: the bus starts an app that is not running on any call to its name, an open included, and a plain app shows its window at start before it sees the call. So a check in the running app alone cannot keep it from starting.
  - Ruled by the coordinator, the agent's third option: the declaration (kit.opens, a list of MIME types, inode/directory for folders) is also written into the desktop entry as MimeType=, so a caller that follows the standard never asks the wrong app; the app's own check stays as the backstop; and an app started by the bus shows nothing until its first launch, and ends without a window when that launch is a refused open. 'Not started' means: nothing seen, and none of the app's own code run; the check is in the launcher and the native side before the app's bundle is evaluated. The wait for the bus's held call is set from a measurement, not two seconds by guess. The change goes to both outside readers before it merges.
- 2026-12-22T18:25Z The coordinator chose C (#2770).
  - 'Not started': nothing is seen and none of the app's own code has run. So the refusal sits in the launcher and the native side, from the declaration, before the bundle is evaluated.
  - The bound for a start by the bus is to be measured: the latest arrival of the held call over a hundred starts, at 2 and 4 CPUs and one loaded. A start by hand acts as activate after about a quarter second.
  - Where the MIME database is missing, the kind is application/octet-stream and the start says so once.
  - The deferred reply is named as open, not built. The change goes to both outside readers before it merges.
  - Next: the proposal's section, then T561's build first.
- 2026-12-22T18:26Z The base's answers, from the OS coordinator, tried on its test machine: the image has the MIME database, so a file's kind can be read from its name. The desktop entries' MIME cache is missing from the image, and standard callers see an app's kinds only through it; the OS coordinator filed that as T564. Our own launcher reads the declarations itself and does not depend on that cache.
- 2026-12-22T18:33Z The proposal is written: kit/docs/proposals/opens.md on kit/t558-opens (f0352552, [skip ci]), indexed in kit/docs/README.md.
  - It names the code of ours that runs before a refusal: Node, the launcher's modules, the native module and the bus connection. The app's bundle is not evaluated.
  - A kept app started with no call stays a windowless start, as at sign-in.
  - The bound for a start by the bus is to be measured before step 4.
  - Open: the refusal after the check (a deferred reply), and defaults by kind of file.
  - Building after T561.
- 2026-12-22T18:38Z From the apps coordinator: Files' reopen check expects today's temporary behaviour (an undeclared folder is delivered and ignored) and will fail once the launcher refuses first. Its update lands with this task, in the same commit, written here and read by the apps coordinator before the landing.
- 2026-12-22T18:38Z From the apps coordinator (#2798): apps/files/test/reopen.py, lines 130–140, expects today's delivery of an open to Files.
  - T558's branch must change it with the refusal: a named refusal, no Files callback, the same view, while Files declares nothing.
  - Files' own declaration stays the apps' task.
- 2026-12-22T18:57Z From the apps side's review: the launcher's --open folded a path's components before the filesystem saw it (a folder reached through a link and '..' could become another folder), while the bus path keeps it as written. Ruled: paths are passed as written by both routes, with a check through a link; an empty value is refused by name; a name that is not valid UTF-8 is carried whole or refused by name, never cut; and a refused open does not bring the app's window forward.
- 2026-12-22T18:58Z The proposal took the review of the apps side (#2819, #2822) and the coordinator's rulings (#2821, #2825); head ab5c6509, then the last.
  - The launcher's --open paths as the bus's: verbatim, nothing folded. This is a fault on main since step 2, with its own check.
  - Empty and missing values are refused. A name holding U+FFFD is refused, as a known limit of the command line.
  - A refusal by kind raises nothing. A refusal by the app after the check still raises the window: a documented limit until the way back.
- 2026-12-22T19:05Z started
- 2026-12-22T19:05Z Building, on the kit coordinator's word (#2838), on kit/t558-opens with main merged (2cc24f06).
  - Order: the proposal's build steps 1 to 6, one remote job a step, the wait bound for --from-bus measured before it is set.
- 2026-12-22T19:16Z Step 1 committed: kit.opens read and checked (e631fd08); the launcher passes the kinds as KIT_OPENS.
  - Remote run 20261222-190752-5d49: the declaration and service-files tests, 15 of 15 pass.
  - Step 2 written, not yet built (5e5e1a20): kit_core::opens, the kind of a path and the check, with its unit tests.
  - Paused for T569, which the kit coordinator put ahead of this task's code.
- 2026-12-22T19:51Z Steps 4 and 5 written, pushed [skip ci] (b5352371, main merged in 37f3b1df); not built yet. T569 has the remote slot, so this waits for it.
  - Step 4, --from-bus: a start by the bus waits, once its name is owned, for its first call, with no window and before the bundle is evaluated.
  - Taken: the call is the app's first launch, and the only one: no activate before it.
  - Refused: answered; the name is let go and the start ends 0 (the unit restarts on failure only).
  - None within the bound: the start goes on as one with no call (an activate, or nothing for a windowless start).
  - The bound is 2 s for now. It will be set from a measurement: 100 starts by the bus at 2 and at 4 CPUs, 50 loaded, and 50 through the unit's 20 ms polling. A trace line, KIT_TRACE_LAUNCH, gives when the call came after the name was owned.
  - Checks in the launches part: from-bus.refused (the error answered, the start ends, no bundle evaluated), from-bus.accepted, from-bus.no-call.
  - Step 5: MimeType= from kit.opens in the desktop entry; --from-bus on every unit's ExecStart; service-files tests.
- 2026-12-22T19:53Z The apps coordinator's requirements for the second part (which app opens a kind of file), 2026-12-22, as a proposal; the Settings scope is the owner's, asked by the apps side in Tasks.
  - One shared entry point: Files asks 'open this file with its default' and gets back distinct outcomes (no app, unsupported, unavailable, access refused, launch failed); it parses no desktop command.
  - Open With lists the eligible installed apps and marks the default; a one-time choice changes nothing; 'Always open this kind with' is explicit, per user and reversible; nothing is reassigned silently at an install.
  - Settings, Files and the desktop read one set of effective choices; web and mail links are apart from file kinds.
  - With no handler: say which file and why, offer a chooser if there are candidates.
  - Other toolkits' apps and Flatpaks count equally by what they declare; claiming a kind gives no access to a file.
  - Cases to check: an app removed, disabled, a changed default, a stale handler.
- 2026-12-22T19:53Z The OS coordinator's input for the second part, 2026-12-22 (read on the running image where it says so; the rest marked as its reading).
  - The person's choice lives in the standard per-user file, inside the encrypted home, written only through the platform's own call and only by Settings or an 'always open with' answer; no file of our own.
  - The image ships no defaults today; when two of our apps declare one kind, an element of the OS side's ships the list, proposed by the apps side, and the launch-files check verifies it.
  - A sandboxed app can never set a default; the pick among several apps stays the person's, in a chooser that is the desktop's to build. The image has the portal's front part and no back part, so nothing implements a chooser today; what happens without one is not tried.
  - From a sandbox a local file is opened only by a descriptor the app already holds; 'open' never runs anything; an address scheme of ours is untrusted text.
  - Not tried by the OS side: the behavior without a back part, and whether a Flatpak can export a defaults file.
- 2026-12-22T19:55Z Part 2: proposal kit/docs/proposals/default-apps.md (b71a08f7), written from the apps coordinator's needs (#2955) and the OS coordinator's (#2956).
  - Sent to the kit coordinator to read, and to the apps coordinator for review.
  - One choice for the kit coordinator: how the person's choice is written (GIO in the writing process only, or our own writer); I lean GIO.
- 2026-12-22T19:55Z A first draft of the second part's design is written (kit/docs/proposals/default-apps.md on the branch): the standard files only, one entry point for opening a file with seven named outcomes, an Open With chooser where a one-time choice changes nothing. Ruled by the coordinator: the person's choice is written by starting the platform's own tool with validated arguments, not by linking its library (LGPL, the owner's call) and not by a writer of our own. It goes to the apps and OS coordinators for review; the early-close fix stays first.
- 2026-12-22T20:18Z Part 2: the proposal is in its third draft (aa17e74d), with the apps coordinator's review and the OS coordinator's in it.
  - no reset in the first build; gio on the image is the writer;
  - an unavailable saved choice asks first;
  - three kinds refused, not five;
  - the portal's chooser asks by upstream's rule.
  - Remote job 20261222-201435-66ac is running: steps 2 to 5 and the bound.
- 2026-12-22T20:18Z checked: A short design for defaults by kind of file, with the apps and OS coordinators' needs, read by the coordinator
- 2026-12-22T20:18Z Correction: I ticked the third Done-when item too early. The design has both reviews in it, but the kit coordinator has not yet said it has read the third draft. The tool has no way to untick.
- 2026-12-22T20:18Z The second part's design (kit/docs/proposals/default-apps.md, third draft) is read whole by the coordinator and accepted by the three coordinators as the design to build from; what the OS side has not yet tried on an image stays marked untried. Decided by the coordinator, from the owner's earlier rule that behaviour follows the classic macOS guidelines: opening a file from Files asks no extra confirmation. The way back to the system's choice is T575. Nothing of it is built before the first part is on main and the owner has answered T572.
- 2026-12-22T20:20Z Part 2 accepted by the kit coordinator as the design to build from (#3040), at aa17e74d. 3e821bfa records the acceptance and the coordinator's decision: no confirmation for our own apps' opens (D63). The way back is T575. Nothing of part 2 is built before part 1 is on main and T572 is answered.
- 2026-12-22T20:29Z Remote job 20261222-201435-66ac (steps 2 to 5, first build):
  - cargo check clean; launcher tests 30 of 30; addon and type check OK;
  - kit-core: 33 of 34. One rule was wrong: a name's kind must try the globs that keep case first, as the MIME specification says (x.C is C++, not C). Fixed;
  - launches: 38 PASS, 3 FAIL. Two refused cases hit the caller's rate (the new cases made twelve calls in a row), now paused; from-bus.no-call read the app's launches before it wrote them, now waited for;
  - the new from-bus refused and accepted cases passed. The refused open answered the error, the start ended and no bundle was evaluated; the held call came 0.46 ms after the name was owned;
  - the bound did not run: the session's bus had gone after the behaviour part. The next job starts a fresh session first.
  - Second job 20261222-202925-05b7 at e600ecd5.
- 2026-12-22T20:51Z From the apps side's early integration on main at 2eaf47ee: an app whose first commit at a visible start holds no window, then renders its window later, has it reopened even though the person closed the start window in between. The coordinator's rule: that close stays owed to the first window that claims it, whenever it comes; only a launch after the close shows a window. The agent reproduces it and fixes it as its own small commit ahead of this task's landing.
- 2026-12-22T20:53Z The null first commit, read from the code by the agent: on main a visible start whose first commit holds no window hides the start window, and a window rendered later shows it again, so an app whose root returns nothing while it loads flashes at its start; the close the apps side saw reopened can only land in the short gap before that hide. The coordinator's earlier reading (a dropped close) is replaced by this one. Approved fix, its own commit ahead of this task's: at a visible start the start window waits for the first window claim; an app that wants none says so with a claim that is not shown.
  - The first part's remote job passed at 3fc653a2: the core's 34 unit cases, the launcher's 30, launches 41 PASS 0 FAIL.
- 2026-12-22T20:58Z Null first commit (coordinator's #3086), its own branch kit/t569-null-first-commit, b4e2e8c5 [skip ci].
  - At a visible start the start window waits for the first <Window>: a first render of nothing no longer hides it and shows it again, and a close made meanwhile is told to that <Window>.
  - New: <Window isShown={false}> hides the start window for a start that wants none, and shows it when isShown turns true.
  - Checks: 5 unit cases, and 3 lifetime lines on each compositor (no-flash, a close in the delay, hidden-start).
  - The remote job 20261222-205837-e218 runs them on the fix and again on main's reconciler.
- 2026-12-22T21:05Z Part 1 revised, ea0bda3a on kit/t558-opens [skip ci], after main merged (8bcf6688).
  - Names: a name that is not UTF-8 is refused on the bus as NotText, with nothing of the call opened; a real U+FFFD is delivered. The command line still refuses U+FFFD; the doc and open-paths.mjs say so.
  - Exec: the desktop entry's Exec ends with --files %F when kit.opens is not empty. The new launcher flag --files takes every argument after it as a path, none included.
  - FIRST_CALL_WITHIN is 250 ms, with the four figures in its comment; the lifetime part's time in ci.md is 71 s.
  - First launches, route by route, read from the code: none lacks one. New lines launches.first.open, first.new-instance and first.dev.
  - New: launches.opens.name.*, launches.exec.* (none, one and two paths, refused cold and running, two paths cold).
  - Docs: kit.opens in app-structure.md, the guarantee sentence, and an Act entry in changes.md.
  - Files' reopen.py: its unsupported-open check now expects Kit's refusal.
  - Its remote job waits for my slot (the null-first job is running).
- 2026-12-22T21:08Z Null first commit: remote job 20261222-205837-e218 passed at b4e2e8c5.
  - The fix: react 31 of 31; lifetime 53 PASS, 0 FAIL, two rounds.
  - Main's reconciler with the same checks: the 5 new unit cases fail, and no-flash fails on sway (window=false then true; the window mapped in 33 of 83 samples).
  - T558: the apps review's two points are done at 737d66fe.
  - The Files check allows only the namespace advisory beside its one refusal.
  - --open, --files and --app are made absolute once, before chdir; a kept app's start again gets those paths. New launches.first.relative lines.
  - Remote job 20261222-210842-fa86 is queued.
- 2026-12-22T21:16Z Apps review of part 1 closed: no remaining objections (#3129), verified on 6d39b1b0.
  - Taken in this revision: the Files hunk's advisory, relative paths through the start again, U+FFFD in the starting folder's name, and --app not folded.
  - The one remote job for the revision: 20261222-211557-b706 at 6d39b1b0.
- 2026-12-22T21:22Z Part 1's remote jobs passed at cec67705.
  - 20261222-211940-88f0: launches 64 PASS, 0 FAIL; files-home 49 PASS, 0 FAIL (both unsupported-open lines on native storage, FILES_TEST_ROOT=/tmp).
  - 20261222-211557-b706: kit-core 34/34, launcher tests 33/33, typecheck OK; its 3 failures were the check's own, fixed in cec67705.
  - The diff and the outside readers' prompt are with the coordinator.
- 2026-12-22T21:23Z Part 1's revision passed its remote job at cec67705 (launches 64 PASS, Files' home part 49 PASS, core 34 of 34, launcher 33 of 33), after four review points from the apps side were taken in: the Files test's count, relative paths made absolute before the second start, a relative path refused from a folder whose name is not text, and the app's folder not folded through a link. The apps side has no objection left. Both outside readers were started by the coordinator on the launch refusal; no workflow run before their findings.
- 2026-12-22T21:31Z Both outside readers read part 1; the coordinator read both answers whole. It does not land as it is.
  - Reader one (correctness only; it declined the attack questions, which is not worked around): a name starting with '--' refused after --files; the JS side accepting more kinds than the Rust side; the database loaded only when a file is judged, so a folder's alias depends on the order of paths; one unreadable line losing a whole database file; which path a refusal names; eight tests that pass without proving their name.
  - Reader two: the start by the bus. A first call whose body does not decode, or whose paths take long to judge, lets a timer start the app with a window; a valid call close behind a refused one is answered success and dropped as the process exits; refused calls to a stopped app spend the unit's start limit. Also: the glob order differs from the database's rule (archive.tar.Z), a test variable for the database's folder is honored in a shipped process, --app is not held to the names' rule, and options that take a value are read in four places four ways.
  - Ruled by the coordinator: once a call has come only its outcome decides, never a timer; no caller is answered success for a launch not delivered; after a refusal the process stays as a quiet door for a stated time, so refusals cannot spend the start limit. A link's kind from the name given, and the swap between check and open, stay as designed and are written as limits.
  - The start-by-the-bus part goes back to reader two once after the revision.
- 2026-12-22T21:36Z The start by the bus, the design agreed before it is built: a guard notes a refusal on every way out of a call that has come, and no timer decides; the judging of paths runs on its own thread with a bound of 10 s (a disk that has spun down must get its folder; a mount that never answers is refused, under the bus's own 25 s), at most four stuck; after a refusal the start stays a quiet door for 30 s from the last call, takes a valid call as its first launch, and at the end still judges what was routed to it before its name was released. Two starts from refusals are at least 30 s apart, so they cannot spend a start limit of three a minute; a test reads both constants.
- 2026-12-22T21:48Z Reader one's six points and reader two's revision built, as the kit coordinator ruled (#3146, #3148, #3161), on kit/t558-opens at e72ad0ffb, merged with main at 5e2675d5a.
  - The start by the bus: a call that has come decides alone, with a guard on every way out. The wrong signature and an unknown method are now seen by the handler. After a refusal it stays 30 s (QUIET_FOR), then lets its name go, judging what was routed before the release.
  - An open is judged on a thread of its own within 10 s (JUDGE_WITHIN), at most four left stuck: Refusal Stalled. A forwarded open waits 12 s.
  - Globs ranked as the shared MIME-info specification says; the database always the image's (KIT_MIME_DIR gone: no check used it), read before the first path; bad lines skipped.
  - One table of options that take a value for every reader of the command line; --app with U+FFFD refused; names beginning with -- taken after --files; kit.opens bounded at 256 on both sides.
  - Tests: the judge at its real bound (3 s delivered, 10 s refused), the start-limit arithmetic read from both files, launches' from-bus part rewritten (refusals then a taken call, two at once, the quiet end read last), the refused loop paced by the limiter's window.
  - Remote job 20261222-214819-3838 started.
- 2026-12-22T21:54Z The OS coordinator tried the end of the quiet door on the lab machine with a stand-in: with the unit as generated today, a call arriving after the process lets its name go and before it exits hangs, and the app cannot be opened by the bus for two minutes. With Type=dbus and BusName= in the unit there is no gap: the next call is answered by a new process in 80 ms.
  - Decided by the coordinator: the generator writes Type=dbus and BusName= for an app that takes its name; a process never lets its name go while it lives; the quiet door ends by answering what it has read with a retryable error and exiting; our launcher tries once more.
- 2026-12-22T21:56Z Remote job 20261222-214819-3838 at 5e2675d5a passed: launches 67 PASS, 0 FAIL in 52 s (the quiet end at 30.05 s, status 0); files-home 49 PASS; cli 37/37; typecheck OK. kit-core 40 of 41: one test's own timing, fixed in 38b4a6aaa and being run again.
  - The OS side's trial (#3172, #3184, #3186): with Type=exec, a call between a release and the exit stalls the app's bus starts for two minutes. With Type=dbus and BusName, and the name kept until the exit, there is no stall.
  - The kit coordinator ruled Type=dbus, the name never let go while the process lives, and the Ending gate at the quiet end (#3177, #3180, #3182). My code check of it, with four open points (the closing on main, the retry on no-reply, StartUnit again after the owner goes, a test hook for a short quiet time), went in #3188. Waiting on the answer before building.
- 2026-12-22T22:51Z T579's branch merged into kit/t558-opens (58bc8aa4e), with the coordinator's split (#3189):
  - the quiet end is a closing's ending: the gate shut while the outcome is held, the name let go, what was routed answered (refused as refused, Ending where it would have been taken), exit 0; the manager's stop that follows is that ending (closing.rs, ending_unseen). leave_name is gone.
  - the cargo feature test-hooks (core, backend-rune, node-host): KIT_QUIET_FOR_MS and KIT_TEST_MIME_DIR, set by tests/ci/suite.sh's build only; test-hooks.test.mjs reads the image's build line and the default features.
  - new checks: launches.from-bus.across-the-quiet-end (bursts of valid opens at four offsets around a 300 ms quiet time), launches.opens.no-database; the quiet end read at 2 s.
  - opens.md: the end, NoReply's limit, the unit's yielded start, the bursts.
  - Job 20261222-225115-66c6 runs it.
- 2026-12-22T22:58Z Job 20261222-225115-66c6 at 58bc8aa4e:
  - cargo check clean, with and without test-hooks; kit-core 90 of 90 (the stuck-judge test now passes); cli 41 of 41; typecheck and addon OK.
  - launches 74 PASS, 1 FAIL, 42 s (was 52 s): quiet-end at 2016 ms, status 0, quiet_ms 2000; no-database passes.
  - The FAIL was the check's own: across-the-quiet-end sent the refused call and ten valid ones to one process within a second, past the 10 a caller may send (MAX_PER_SECOND). Fixed in 4e069ce2a (nine), with an unused function removed.
  - closing 12 PASS (ours UNJUDGED: no compositor in the slot).
  - Job 20261222-225840-c1ea reruns launches.
- 2026-12-22T23:05Z Job 20261222-225840-c1ea at 4e069ce2a: launches 75 PASS, 0 FAIL, 42 s.
  - from-bus.quiet-end: gone 2012 ms after its refused call, status 0, quiet_ms 2000.
  - from-bus.across-the-quiet-end: four rounds, every valid open delivered once, all statuses 0 (at 280 ms the start took the burst; from 300 ms on it ended and the bus's next start took them).
  - ci.md's time updated (87f0b840f). The workflow run waits for T579's landing.
- 2026-12-22T23:07Z The coordinator's point (#3275): the Ending answer and the launcher's retry were never produced by the bursts. Made deterministic in 28fac98e2:
  - under test-hooks only, KIT_HOLD_BEFORE_RELEASE_MS holds an ending between its gate and its name's release, traced as it begins;
  - launches.from-bus.ending-retried: our launcher's open sent into that window is answered Ending, sent again (a new trace line, what retry), delivered once by the next process; the ending start exits 0. The bursts stay beside it.
  - opens.md: what a caller that is not our launcher sees there (com.rougeos.Launch.Ending; a plain bus client must send it again or lose the open).
  - Job 20261222-230730-65dc runs it.
- 2026-12-22T23:12Z Job 20261222-230730-65dc at 28fac98e2 passed: cargo check with and without test-hooks clean; cli 41 of 41; launches 76 PASS, 0 FAIL, 45 s.
  - from-bus.ending-retried: the hold traced (1500 ms); the launcher's open answered Ending and sent again (its retry traced after com.rougeos.Launch.Ending); delivered once, by the launcher as the next process, which owns the name; the ending start's status 0, one start by the bus.
  - Head 0 after ci.md's time: see the next commit.
- 2026-12-22T23:12Z Head f6a4f5012 (ci.md's launches time: 45 s, 76 checks). Reported to the kit coordinator; on T579's landing, main is merged in.
- 2026-12-22T23:14Z The revision on top of the unit fix is at f6a4f5012: a start whose calls were all refused ends as a closing does, with a check that sends a call into the window between the gate shutting and the name being let go and sees it answered Ending, sent again by the launcher and delivered once by the next process. Build machine: launches 76 of 76, the cli's tests 41 of 41, kit-core 90 of 90.
  - The coordinator read the start-by-the-bus code whole (the locks' order between the serving thread and the starting one, the gate, the drain) and found nothing to change; it went to the second outside reader for its second look, with the reader's earlier findings by number. Its run waits for the unit fix's landing.
- 2026-12-22T23:28Z The second review's round (the kit coordinator, #3291), built in 249794558, main (T579) merged in 823bce401:
  - signals caught before the gate shuts (closing::ending_unseen first);
  - the serving thread's end in a guard (Ended): released and gone on every way out; a panic hook under test-hooks (KIT_TEST_PANIC_IN_CALL);
  - the drain pumps what is held first. From the library's source: release_name dispatches the calls it reads while it waits (connection.rs, call_message_with_options), and the reader reads one frame at a time (io.rs), so no whole call was held, and nothing was lost today;
  - from the gate on, every call answered Ending at the top of the handler, nothing read or judged (replaces refused-as-refused);
  - first_call's last wait bounded at 1 s (plus the checks' hold), then exit 0 with a line;
  - QUIET_FOR 60 s, no less than StartLimitIntervalSec; the cli test reads both;
  - came() notifies; the first wait also ends when the thread is gone;
  - the nine comments, opens.md's limits (the open-ended stub, the no-launch message, the windowless start to a stub, one client delaying others; T584 named there).
  - New checks: from-bus.stop-at-the-gate, from-bus.panic-in-call. Job 20261222-232743-47ab runs it.
- 2026-12-22T23:28Z bus.rs's last wait bound its guard to _, which the let_underscore_lock lint refuses (the apps side's build found it): fixed in 48cbda52c, the guard bound and dropped by name.
  - Job 20261222-232743-47ab, still queued at the faulty head, stopped by me for that reason; job 20261222-232833-f7b7 at 48cbda52c replaces it.
  - changes.md: Files will declare inode/directory when T557's handler lands (the apps coordinator's correction).
- 2026-12-22T23:31Z The coordinator's point (#3301): a call read the gate before came(), so one call could be judged after a start's end was decided. Fixed in eb94b8bef: came() first, the gate read after it, under the lock first_call decides with (the argument is in the comment). opens.md names the running app's closing window as a limit (T584).
  - Job 20261222-232833-f7b7 (still queued at 48cbda52c) stopped by me; job 20261222-233141-85ae at eb94b8bef replaces it.
  - eb94b8bef was pushed without [skip ci], so its push started workflow run 51198287670 (arm64, the macOS build, and x86_64 after arm64 because build-addon.sh changed).
- 2026-12-22T23:39Z Head 5f274e7e7 pushed: main merged twice (T533's ids, then sound at 32af5281), Files' reopen.py wants the refusal alone (the apps coordinator's ask).
  - Hosted run 51199725032 (push; arm64, macOS, x86_64 after arm64); run 51198287670 at eb94b8bef cancelled by the push, as the coordinator asked.
  - Jobs 20261222-233141-85ae (queued, stale) stopped; job 20261222-233849-d2c8 runs the merged head.
- 2026-12-22T23:50Z Remote job 20261222-233849-d2c8 on the merged head 5f274e7e7: passed.
  - cargo check clean with and without test-hooks; kit-core 90/90; addon and typecheck OK; cli 41/41.
  - launches 78 PASS / 0 FAIL in 45 s, all handoff.* and from-bus.* checks included.
  - Hosted run 51199725032 on the same head is still running.
- 2026-12-23T00:20Z Hosted run 51199725032 on 5f274e7e7 passed, every job, both architectures:
  - arm64: build, debug check, compositor, behaviour-1 to 4, conformance, unit-pictures.
  - macOS (arm64), 5m18s.
  - x86_64 after arm64: build, behaviour-1 to 4, conformance, unit-pictures.
  - Waiting for the coordinator's reading before I confirm the revision to the apps side.
- 2026-12-23T00:21Z checked: The declaration and the refusal, with checks: an app that declares nothing refuses an open launch with a named error and is not started; one that declares folders takes a folder and refuses a file
- 2026-12-23T00:21Z checked: kit/docs/changes.md says it, and the apps coordinator is told
- 2026-12-23T00:21Z done

## Result

Landed on main as a26397bb (one signed commit, 32 files; the landed files are byte for byte the branch's at 5f274e7e7).
An app declares what it opens (kit.opens), and a launch for anything else is refused with a named error before the app's code runs. A start made by the bus for a launch serves the app's name with none of the app's code until a launch is taken; when every call was refused it stays 60 s for a valid one, then ends as a closing.
Read by the coordinator: hosted run 51199725032, green on both architectures and macOS, no failure; the 32 opens and start-by-the-bus lines on each, among them refused-then-taken, quiet-end, across-the-quiet-end, ending-retried, stop-at-the-gate and panic-in-call. And the serving file whole, then each round's diff.
Two outside readings. The second found faults the coordinator's own reading had passed, fixed in this revision: the stop signal caught before the gate shuts; a guard on the serving thread's every way out; every call from the gate on answered Ending with nothing judged (the coordinator's earlier ruling, refused as refused during the ending, was reversed for it); a bounded last wait; the quiet time no shorter than the unit's start-limit interval. The coordinator added one from reading that round: the gate is read after a call is noted, under the lock the end is decided under, so no call is judged once a start's end is decided.
What it does not do, written in the design's limits and taken up in T584: a caller's read with no time limit, one rate for all callers, an open judged on the serving thread, a start with no window that meets a stub, and a message that is no launch starting the app with its window.
The apps' and the base system's coordinators are told; Files declares folders with the apps side's handler (T557).
