---
id: T2875
title: Accounts: the test that ends the service during a shrink finds no shrink to end
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-02T01:29Z
parent: T178
---

## Goal

The image test S-C-died ends the account service while it makes a person's folder smaller, and checks that nothing in the folder is lost. It is there because a crash at that moment must never cost anybody a file.

It judged nothing in two runs on image 34, nor in one on an earlier image. Each time it reports 'no try ended the service while a shrink ran'. The folder has the same size before and after, so perhaps no shrink begins at all.

This task finds out why, and makes the test catch the moment again. If the cause is in the service and not in the test, that is reported first.

## Done when

- [x] The cause is known, shown by a measurement and not guessed
- [ ] The test ends the service during a real shrink, in five runs of five on a hosted machine
- [x] It turns red when the protection is taken out

## Log

- 2026-12-31T06:50Z started
- 2026-12-31T06:54Z Trial started on a hosted runner (gh-52919279634, image of run 52900441777): the test now records the folder, the partition and the service's own lines while it waits for a shrink.
- 2026-12-31T07:02Z The first measuring run stopped before the test (a wrong part name in my script); started again.
- 2026-12-31T07:28Z Measured: the shrink the test waits for is never started. The account service decides not to ask for it, so the cause is in the service and not only in the test. Reported to the coordinator; nothing changed.
- 2026-12-31T07:28Z checked: The cause is known, shown by a measurement and not guessed
- 2026-12-31T07:43Z Measured on btrfs: chunks that deleted files left wholly empty are freed at once on request and by themselves within about 35 s. In the state the test makes, the chunks are partly filled and this frees almost nothing, so the planned repair would not be enough. Stopped and reported.
- 2026-12-31T07:44Z Coordinator: measured before building. Asking btrfs for its empty chunks first gains at most about half a minute, since they go by themselves; it is not built.
  - What holds a folder back is chunks that are all partly filled. Only moving data between them would lift that; it costs 1 to 12 seconds of disk work in the trials and is not built now.
  - The harm is small: the space comes back at the sign-out, no data is lost, and by the code sign-ins, new accounts and updates get their room another way.
  - To do: a line in the journal when it happens, the test repaired so that it cannot pass without a shrink, and the limit written into the spec.
- 2026-12-31T08:37Z Built, local only: the journal says once when a folder is held back, and the test now makes the shrink happen and fails when there is none. Unit tests, the space manager's root tests (78) and the source checks pass; the image test itself has not run.
- 2026-12-31T08:37Z Coordinator: the repaired test and the journal line are read and accepted (base/shrink-gives). The test now fails when no shrink was under way, where it used to say nothing.
  - It is being tried on the build of image 35: once as it is, once with the shrinks switched off, which has to fail, and then four more times.
- 2026-12-31T08:39Z Runs started on image 35: the test green (52932986007), with the shrink switched off (52932989240), and the parts that use the same filling (52932992578).
- 2026-12-31T09:27Z On image 35 the repaired test passes: the shrink was interrupted at the first try and cancelled. The parts that use the same filling pass too. The first red trial failed for another reason (the trial's own switch) and is run again, beside two repeats.
- 2026-12-31T10:16Z Runs of the repaired test on image 35, each with the test ending the service during a shrink:
  - 52932986007: passed. A shrink was under way and was cancelled; the folder kept its size (3148 MiB); everything whole.
  - 52939550362, a repeat: passed, the same way (2764 MiB).
  - 52939553644, a repeat: passed, the same way (3085 MiB).
  - 52939546909, a deliberate trial with the shrinking switched off: that one row failed, since no shrink was under way; all other rows passed.
  - 52932992578, the other tests that use the same filling: passed, as in the image's own run.
  - 52932989240, the first such trial: failed for a fault of the trial itself, so it shows nothing.
  - Left: two more repeats, and the journal line, which needs a new image.
- 2026-12-31T10:19Z Coordinator: accepted for image 36 (commit 3684552841). With the shrink switched off on purpose the test is red, for that row alone; with the repair it was green three times out of three.
  - It repairs the test. What protects the folder when the service dies was right all along and has not changed.
- 2026-12-31T11:59Z assigned: os-coordinator
- 2026-12-31T11:59Z checked: It turns red when the protection is taken out
- 2026-12-31T11:59Z The repair is finished and waits in image 36, with the coordinator. The image's own runs on both processors give the repeats that are left (three of five are green).
- 2027-01-02T01:29Z Seen in run 53215136108: the row was red in its own preparation, not in what it tests. In the third try the test's balance ended with 'Invalid argument', before the service was ended. If it comes again, the test prints the kernel's lines there and tries again with other chunks.
