---
id: T3101
title: Framework research: evaluate Effect (effect-ts) benefits vs complexity for kit/ and apps/
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T21:39Z
priority: high
---

## Goal

Research whether adopting Effect (effect-ts) in our TypeScript framework and apps (kit/ and apps/) would deliver net value vs the complexity, bundle size, and startup cost it adds.

Owner (2027-01-01): asked to do a round of research comparing how much we would benefit vs how much complexity Effect would add, noting that the reference app's codebase uses Effect heavily.

Evaluate concretely against both the reference app (read-only) and our current kit/ + apps/ codebases:
- Where Effect helps in the reference app (typed errors, structured concurrency/cancellation/interruption, retries/backpressure, scoped resource cleanup, Layers/DI) vs what Rouge already solves cleanly elsewhere (controller() + Fakes, synchronous SQLite live queries, Rust/OS services).
- Real pain points in our current TS controllers (apps/settings, apps/files, apps/app-store, apps/terminal, apps/notes, kit/packages/*) — e.g. stale async reply races, cancellation/teardown bugs, retry/debounce/error handling — and how much Effect would actually eliminate them.
- Measured costs: bundle size, cold-start time and memory overhead per sandboxed app window, type-check latency, React hook interop, and third-party developer ergonomics for apps built on Kit (since kit/ is our public MIT/Apache-2.0 framework).
- Compare options: (1) Stay Effect-free (add targeted small primitives where needed), (2) Selective Effect (internal/async controllers only, hidden from public Kit API), (3) Full Effect across kit/ and apps/ (matching the reference app).

Deliver a clear, concise recommendation and decision card for the owner (no code adoption before the owner decides).

## Choice

You asked whether Effect would help us more than it costs, as the reference app uses it heavily.

The short answer is no: it is cheap, but it would have prevented almost none of our faults.

- What it would have saved us: of 26 real faults of the last weeks, it would have made 1 impossible and a few easier to see. For about 20 it would have changed nothing. Most were a step that nobody had thought of, or a screen that moved under a press.
- What it costs, measured in Software with one part rewritten: 48 KB more, 4 to 5 ms later to the first picture, about half a megabyte of memory. That is little, so the price is not the reason.
- Why it can suit the reference app better: that does more of its work in TypeScript, where we have services in Rust.

What speaks for it: we write a lot of code by hand that cancels and cleans up, and a leak that nobody noticed is not in our list.

In place of it, two small helpers of our own would replace code that we have written again and again: trying again after a pause (10 copies), and doing only so many things at once (6 copies). The apps coordinator has read the research and agrees.

Shall we stay without Effect?

1. Yes: stay without Effect, and write the two small helpers
2. Use Effect inside some controllers only, never visible in Kit
3. Use Effect everywhere, in Kit and the apps

Lean: 1

## Answer

- 2027-01-01T21:30Z option 1: Yes: stay without Effect, and write the two small helpers; More effect questions: would it have helped for more deterministic tests, and help of testing (injecting mocks, more deterministic timing, etc)? Regardless of Effect or not, let's do a pass to identify places in the current codebase that could benefit from refactoring, using common helpers, moving files around for better structure.

## Done when

- [x] Read-only audit comparing the reference app's Effect usage against actual async/error/lifecycle patterns and pain points in kit/ and apps/
- [x] Measured bundle size, startup time, memory, and type-check cost of Effect on a representative Kit app
- [x] Clear comparison of stay Effect-free vs selective vs full adoption put to the owner as a choice card in the inbox

## Log

- 2027-01-01T19:25Z started
- 2027-01-01T19:25Z Given to an agent. The test is our own faults: of at least 15 from the last weeks, which would Effect have made impossible, which only look different? Then the price, measured on Software with one controller written anew, and the third way, a few small helpers of our own. Nothing lands before the owner decides
- 2027-01-01T19:25Z Began. Reading our faults (question 1) and our code (question 2).
- 2027-01-01T19:30Z Faults read from the task files and their commits; patterns in our code counted. The measurement runs on hosted arm64 and x86_64 (gh-53188181698, gh-53188190424).
- 2027-01-01T19:43Z Measured on hosted arm64 and x86_64 (gh-53188181698, gh-53188190424): Software with one controller in Effect.
  - Bundle +48 KB minified (+9%); first frame +4 to 5 ms; memory under +1 MB; type check +0.05 s and +43 MB.
  - Software's tests: 343 of 343 as it is, 341 with the trial (work handed on one event-loop turn later; one abort signal per read). Both passed locally once the test allowed for it.
  - 22 faults read: Effect would have made 1 impossible, 4 harder or easier to see, 1 only written differently, and done nothing for 16.
  - Recommendation handed to the coordinator: no Effect, three small helpers of our own. The choice card is not yet put to the owner.
  - The trial is on branch kit/t3101-effect (ff7602ce53); nothing of it lands.
- 2027-01-01T19:43Z checked: Read-only audit comparing the reference app's Effect usage against actual async/error/lifecycle patterns and pain points in kit/ and apps/
- 2027-01-01T19:43Z checked: Measured bundle size, startup time, memory, and type-check cost of Effect on a representative Kit app
- 2027-01-01T19:44Z The coordinator has read the result. The apps coordinator reads it now; the question to the owner follows that answer
- 2027-01-01T19:44Z asked: You asked whether Effect would help us more than it costs, as the reference app uses it heavily. The short answer is no: it is cheap, but it would have prevented almost none of our faults. - What it would have saved us: of 26 real faults of the last weeks, it would have made 1 impossible and a few easier to see. For about 20 it would have changed nothing. Most were a step that nobody had thought of, or a screen that moved under a press. - What it costs, measured in Software with one part rewritten: 48 KB more, 4 to 5 ms later to the first picture, about half a megabyte of memory. That is little, so the price is not the reason. - Why it can suit the reference app better: that does more of its work in TypeScript, where we have services in Rust. What speaks for it: we write a lot of code by hand that cancels and cleans up, and a leak that nobody noticed is not in our list. In place of it, two small helpers of our own would replace code that we have written again and again: trying again after a pause (10 copies), and doing only so many things at once (6 copies). The apps coordinator has read the research and agrees. Shall we stay without Effect? (1: Yes: stay without Effect, and write the two small helpers; 2: Use Effect inside some controllers only, never visible in Kit; 3: Use Effect everywhere, in Kit and the apps)
- 2027-01-01T19:44Z The apps coordinator agrees. Four more faults of the copy queue, found by readers before they landed: Effect does nothing for three and might make one easier. Two helpers would be used where the code is touched anyway; the third, one signal for the work of a visit, must first prove itself in two real controllers
- 2027-01-01T19:45Z priority: high
- 2027-01-01T19:45Z reworded: You asked whether Effect would help us more than it costs, as the reference app uses it heavily. The short answer is no: it is cheap, but it would have prevented almost none of our faults. - What it would have saved us: of 26 real faults of the last weeks, it would have made 1 impossible and a few easier to see. For about 20 it would have changed nothing. Most were a step that nobody had thought of, or a screen that moved under a press. - What it costs, measured in Software with one part rewritten: 48 KB more, 4 to 5 ms later to the first picture, about half a megabyte of memory. That is little, so the price is not the reason. - Why it can suit the reference app better: that does more of its work in TypeScript, where we have services in Rust. What speaks for it: we write a lot of code by hand that cancels and cleans up, and a leak that nobody noticed is not in our list. In place of it, two small helpers of our own would replace code that we have written again and again: trying again after a pause (10 copies), and doing only so many things at once (6 copies). The apps coordinator has read the research and agrees. Shall we stay without Effect? (1: Yes: stay without Effect, and write the two small helpers; 2: Use Effect inside some controllers only, never visible in Kit; 3: Use Effect everywhere, in Kit and the apps)
- 2027-01-01T21:30Z answered: option 1 (Yes: stay without Effect, and write the two small helpers); More effect questions: would it have helped for more deterministic tests, and help of testing (injecting mocks, more deterministic timing, etc)? Regardless of Effect or not, let's do a pass to identify places in the current codebase that could benefit from refactoring, using common helpers, moving files around for better structure.
- 2027-01-01T21:31Z checked: Clear comparison of stay Effect-free vs selective vs full adoption put to the owner as a choice card in the inbox
- 2027-01-01T21:32Z The owner's answer: no Effect, and the two small helpers. They are T3119, which first answers the question about tests. The pass over the code is T3120, by Kit for kit/ and desktop/ and by Apps for apps/
- 2027-01-01T21:39Z Recorded as D283. The question about tests is answered in T3119
- 2027-01-01T21:39Z done

## Result

No Effect, in the framework or the apps (D283). Two small helpers of our own are written in T3119, which also answers the question about tests: Effect would have prevented none of 28 chance failures. The pass over the code for better structure is T3120.
