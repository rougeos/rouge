---
id: T1117
title: Accounts: no request may become slow without a test failing
status: queued
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T23:51Z
parent: T1107
---

## Goal

Nothing a person waits for in the account service may become slow without a test failing.

The owner, 2026-12-23: "Make sure we have very robust testing in place for these things. 34s to create an account is never acceptable. We need to make sure we don't regress."

What is missing today:

- The tests judge the time of a sign-in and a sign-out on a 1 TB partition (O29, 10 s each). No test judges how long an account takes to be made.
- The service writes the time of every request to its own log. The tests read that log for other reasons and judge none of the times.
- The stall of T1107 came from a moment, not from a slow machine. It is found only by making that moment happen on purpose.

T1107 keeps its own two tests of the cause. This task is the net under all the others.

## Done when

- [ ] Every request in every accounts test is judged against a written limit for its kind, by the slowest one and not by the middle one; none of the limits is above 10 s without a reason beside it
- [ ] An account is made, signed in to, signed out of and wiped, and its password changed, under each hard condition: right after another commit, beside heavy writing, on a nearly full partition, two accounts at once, and right after a start
- [ ] A delay put in on purpose makes the tests fail, once for each kind of request
- [ ] Each run's report shows the slowest and the middle time of each kind beside those of main's last run
- [ ] The service itself writes a line to the journal when a request passes its limit, with the step that took the time
- [ ] Where the 5 s of an ordinary creation go is measured, with what would shorten it
- [ ] The other waits of a person that the image's tests already time (start, sign-in to desktop, sign-out, shut-down) are listed with the limit each has or lacks
