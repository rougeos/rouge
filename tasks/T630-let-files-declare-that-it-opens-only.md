---
id: T630
title: Let Files declare that it opens only folders in Home and return refusals to callers
status: done
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-23T11:45Z
parent: T594
---

## Goal

The owner chose “Return an error so the requesting app can explain it” in T594.

Today Kit accepts the directory type before Files sees the request. An app asking to show /usr can get success even though Files declines the folder.

Please design a scope check before Kit answers, as suggested in T594. Home for Files is $HOME/user. Files keeps its own checks. Coordinate the declaration and error with Apps and OS.

## Done when

- [x] Tell Apps how to declare the scope and what error the caller receives. Avoid including private paths in errors.
- [x] Check refusal outside Home with no window and with a window open. Keep valid opens of Home and its child folders working.
- [x] Land and tell OS and Apps which revision enables the image check.

## Log

- 2026-12-23T06:07Z assigned: t486-app-lifetime
- 2026-12-23T06:07Z Taken by the kit coordinator, 2026-12-23. The owner's answer was read in T594's own file: "option 1: Return an error so the requesting app can explain it".
  - Given to the agent that built what an app opens (T558) and launch serving's bounds (T584), as a design first: the declaration's shape and the error's name come to the coordinator before any code.
  - The coordinator's lean for the shape: beside kit.opens, a declared place that opened paths must be under, named by a word the framework resolves (the person's home) and never by a path in the package file; judged where the kind is judged, before the call is answered, on the path as resolved (links followed), by the bounds T584 set for reading a caller's paths.
  - The error names the rule and not the path.
  - A new thing a caller can learn from the answer (whether a path is under the home): to be weighed in the design, since any local process can call.
- 2026-12-23T06:07Z started
- 2026-12-23T06:08Z Design sent to the kit coordinator (no code):
  - kit.opensWithin: "home" for the whole app, resolved by the framework as $HOME/user, canonical once at start;
  - judged per path before the kind, inside T584's bounds: lexically outside home refused with no disk read, inside made canonical (a link leaving home refused);
  - error com.rougeos.Launch.NotInHome, 'this app opens only what is in Home', no path;
  - a caller learns less than today outside home, the same inside; outside readers: a short review proposed, the coordinator's call;
  - Files declares opensWithin home (T632); the image check opens /usr and expects NotInHome (T631).
- 2026-12-23T06:09Z The design is accepted by the coordinator, with one correction: the home is kept in both forms, as the environment gives it and canonical, since an account's folder is commonly reached through a link and a path written the usual way would otherwise be refused; a check covers a home reached through a link. Both outside readers read the diff before it merges. Built on a branch cut after launch serving's step 3 lands. The shape was sent to the apps and OS coordinators: opensWithin: "home", the error com.rougeos.Launch.NotInHome.
- 2026-12-23T06:09Z Design accepted with five additions: both forms of the home (as written and canonical) for the lexical step, a home reached through a link checked; a line on a sandboxed app's home; both outside readers on the diff; built on kit/t630-opens-within from main after the train lands; the CLI's exit statuses and intl read first.
- 2026-12-23T06:11Z Read before building (kit/packages/cli/node/launch.mjs, claimInstance):
  - every refused launch from the command line arrives as the native claim's error and ends the same way: its message on one line, status 1, nothing sent; a NotInHome refusal will take that path with no change to the launcher;
  - the launcher's messages are plain English strings, none through the intl package; the refusal's sentence will match its neighbours, to be raised with the coordinator if the command line is to be localized.
- 2026-12-23T07:51Z Waits for T590, whose hosted run comes next: the same agent holds both, and this branch is built on it. Nothing is blocked on anyone else.
- 2026-12-23T07:51Z Building begins, on kit/t630-opens-within cut from main at b2051e51b (the T584 train landed). T590 keeps its priority: this goes on while its renderer commit is pending.
- 2026-12-23T07:55Z Written and pushed [skip ci] at 7bfe58e7a, not yet run on Linux:
  - kit.opensWithin: "home" read and checked by the launcher; the judging of a path's place in one function (Within::judge, kit_core::opens), before its kind, on the bus and on the command line;
  - the refusal com.rougeos.Launch.NotInHome, "this app opens only what is in Home", with no path;
  - unit tests, and the behaviour checks launches.within.* (no window, window open, the command line) and launches.from-bus.not-in-home (the app not running), all with a Home reached through a link;
  - opens.md ("The place"), app-structure.md, changes.md.
  - One slip: the launcher's declaration tests were run once on the owner's Mac (node only, small temporary folders it removes), against the brief's rule that nothing is tested there. They run on the build machine from now on.
  - Its first job on the build machine: 20261223-075548-1897.
- 2026-12-23T08:00Z Waiting for a slot on the build machine: job 20261223-075548-1897 was 11th in the line when sent, 10th now. The code, the checks, the documents and the outside readers' prompt are written; nothing else of T630 can go on before the job's result.
- 2026-12-23T08:19Z First job on Linux (20261223-075548-1897, at 7bfe58e7a):
  - the change's own checks all pass: launches.within.* 21 of 21, launches.from-bus.not-in-home, the core's unit tests (opens 24, launch 27) and the launcher's node tests (18);
  - 11 other checks of the launches part failed and 1 was unjudged. The job built the native module without the checks' hooks, my script's mistake, and several of the lines say so. That this explains all of them is not shown yet;
  - the whole part is run again with the hooks: 20261223-081931-4792.
- 2026-12-23T08:39Z Ready for the two outside readers, at 761af390e (main merged at 2b2d09d6c, pushed [skip ci]).
  - The whole launches part with the checks' hooks, at 7bfe58e7a before the merge: 133 PASS, 0 FAIL, 3 UNJUDGED (job 20261223-081931-4792). The first job's 11 failures were its build without the hooks.
  - The 3 unjudged need a root of their own, which that container lets no process make.
  - Home is looked for at each open, not once at the start as the design said: a Home made later is taken.
  - Left: the two readings, a hosted run on the merged head, the landing, then telling Apps (T632) and OS (T631) the revision.
- 2026-12-23T08:39Z checked: Check refusal outside Home with no window and with a window open. Keep valid opens of Home and its child folders working.
- 2026-12-23T08:47Z Both outside readers have read the change, 2026-12-23. Neither found a way for a path that leads outside Home to be opened.
  - One real fault: a Home reached through two links (kept on another disk, for one) would have refused the person's own folders. It is being fixed.
  - The other points are stronger tests and more exact words. One round, then a joint run with Files' side (T632).
- 2026-12-23T08:49Z Correction by the coordinator, 2026-12-23: the fault with a Home behind two links cannot happen on our system.
  - An account's top folder is a read-only mount and user is a subvolume in it (specs/04, section 1.1), so no link can stand on the way.
  - The change stays with its two forms, as written and as it leads; the note says what is not covered.
- 2026-12-23T08:50Z Both outside readers answered: no way for a path that leads outside Home to be accepted. Their round, as the coordinator ruled it, is written at 14946abf4, not run yet.
  - Code: a HOME written with .. names no place.
  - Checks: the kind of a refused path is never read (counted); a Home that is missing while its account's folder is there; the launcher's variables; another window stays in front; every line of the app's log; all six cases on the command line; the app's whole history after two refused calls.
  - A Home behind two links was taken, then withdrawn by the coordinator: on our system no link leads to Home. opens.md says so.
  - Next: one job, with the rule taken out as well, once T693's measurement has ended.
- 2026-12-23T09:10Z Its check waits for T693's, which goes first (the coordinator's order); one job of mine in line at a time.
- 2026-12-23T09:40Z main merged in (with T590, T656, T689): b89de8a9f, pushed.
  - kit-react package (T656) refuses a field it does not know, so opensWithin is now in DECLARED_FIELDS. Without it Files could not have been packaged; main's own test of that list would have failed.
  - Its check, once T693's has ended, runs all of the cli's tests.
- 2026-12-23T10:09Z main merged in again (T661's private /tmp, T642, T687, T530): d698c97a8. Its check is in line: 20261223-100918-a1e8
- 2026-12-23T10:44Z The merged head d698c97a8 on the build machine: the cli's 53 tests and kit-core's 26 of opens pass; the whole launches part 143 PASS, 0 FAIL, 4 UNJUDGED (the container makes no other root).
  - With the rule taken out 27 launches checks and 2 unit cases fail; with the kind read before the place, 1 unit case.
  - Sent to the coordinator for the joint branch with Files (T632).
- 2026-12-23T11:45Z done
- 2026-12-23T11:45Z checked: Tell Apps how to declare the scope and what error the caller receives. Avoid including private paths in errors.
- 2026-12-23T11:45Z checked: Land and tell OS and Apps which revision enables the image check.

## Result

On main at 91c3f27d (run 51313029983, green on both architectures). An app that declares opensWithin home is given only what is in Home; anything else is refused with com.rougeos.Launch.NotInHome.
