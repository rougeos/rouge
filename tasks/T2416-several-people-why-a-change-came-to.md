---
id: T2416
title: Several people: why a change came to nothing is not shown hours later
status: done
owner: t2315-between-people
area: kit
created: 2026-12-28
updated: 2026-12-28T17:17Z
parent: T1939
---

## Goal

A person asks for somebody else on their locked screen, and a third session comes to the front meanwhile. The account service gives the change up and says so to the one who asked, who is behind by then.

Their screen kept the sign for it, and showed "Cannot change now" whenever it next came to the front, hours later too.

Found as the page with the lines was read against the account service's half (T1940).

## Done when

- [x] What is heard behind another session is not shown when that screen comes to the front; seen red once
- [x] On main, with the page that has the base's changes

## Log

- 2026-12-28T15:18Z Repaired on kit/t2315-sign-behind, bbca2de18, from main with the page's commit before it: what came of a change is shown only by a screen that is in front, as the same file did already where a change fails here.
  - The step between_people has one line more for it. Two hosted jobs run: (unit tests, clippy, the step, the sign-in screen's and the lock's), (the clean step, then the fault put back).
- 2026-12-28T15:18Z The two jobs' numbers, which are missing in the entry before: gh-52324276161 (clean) and gh-52324286859 (the fault).
- 2026-12-28T15:29Z Both jobs pass. gh-52324276161, clean: 556 unit tests, clippy both ways, between_people 94 lines, the sign-in screen's step 90, the lock's 366, none failed. gh-52324286859: with the fault put back one line is red, the one meant for it.
  - Head bbca2de18 is with the Kit coordinator for the 64th build. No whole desktop run and no x86_64 yet: the joint run has both.
- 2026-12-28T15:29Z checked: What is heard behind another session is not shown when that screen comes to the front; seen red once
- 2026-12-28T15:30Z Head bbca2de18 received by the coordinator for the 64th build: clean and with the fault (gh-52324276161, gh-52324286859).
- 2026-12-28T15:38Z The page has three more lines of the base's (T1940), in a commit of its own on kit/t2315-sign-behind after bbca2de18: with changes switched off the first line is today's, `lock` is said again until `locked`, and answers count only from the session that is brought forward.
  - Read against our half: it does all three already, so no code changes. Added to the third: `locked` counts from the session that was told `lock`.
- 2026-12-28T15:58Z The account service asked whether it must remember a `lock` that did not arrive, and say it again (T1940). Read in our half: no.
  - The connection's end takes back what `get_ready` and `open` gave, and leaving the front locks from every stage.
  - One limit, said to both coordinators: what `open` has opened stays open in front if the connection ends then. So the service must go on and switch away, and not take the lost connection as a reason to stay.
  - The page says `lock` once now, and the step between_people has the check that was missing: the connection ends in front, opened by the word, by the password, or only picked. Commit a5100f14a on kit/t2315-sign-behind, after what the 64th takes; it runs with two faults in gh-52331422074.
- 2026-12-28T16:14Z a5100f14a is proven: gh-52333212793, the clean step 95 lines, none failed. With a desktop that the service's word opened not locked as it leaves the front, two lines are red in a whole round, the new one among them.
  - The first try at this fault (gh-52331422074) was too wide and broke the step off, so it does not count. In the same job the other fault, what the word gave outlives the connection, was caught in a whole round.
  - The Kit coordinator takes it into the 64th with the rest.
- 2026-12-28T17:17Z checked: On main, with the page that has the base's changes
- 2026-12-28T17:17Z done

## Result

On main with the 64th build (642944739). Why a change came to nothing is not shown hours later.
