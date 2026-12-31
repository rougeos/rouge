---
id: T2629
title: Accounts: an open folder stays writable when the whole disk is filled past the reserve
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T14:39Z
---

## Goal

When the disk is filled to its last byte, the reserve included, an open folder must keep what it has accepted.

Seen once on main's run of image 25 (52522842964, stress part C), and not in image 27's run of the same test: after a program of the system's had filled data and bookkeeping, a write into the folder's own set-aside room failed. The folder's file system turned read-only, and the sign-out said that data may be lost. The files the test knew were all there at the next sign-in.

A person cannot fill the reserve; only the system itself can. So it is rare, but it is about people's files.

To find out first: whether a write into room that is already set aside can need new bookkeeping on the outer file system, and how much has to be kept free for it.

## Log

- 2026-12-29T14:58Z started
- 2026-12-29T14:58Z Reading what the test did, then a trial on a loop image; no code before the page is read.
- 2026-12-29T15:41Z Reproduced on a loop image: writes into set-aside room that was never written fail on a full disk, writes into written room do not. A page with the proposed repair is ready to be read.
- 2026-12-29T16:17Z Reproduced: on a disk filled to the last byte, writing into room that was set aside but never written fails after about 21,000 scattered writes. Writing over what was written before never fails.
  - Only a program of the system's own can fill the disk that far; people's folders have their limits.
  - Proposed: the account service keeps some bookkeeping room and lets it go when the disk has none left. It costs up to 512 MB of disk and about 80 lines.
  - Decided: it is built after image 30, once a trial with an encrypted folder on a disk of real size has shown the same.
- 2026-12-29T18:05Z Starting the trial: an encrypted folder with a file system inside, on a disk of real size.
- 2026-12-29T18:21Z Trial on a 1.5 GiB disk, encrypted folder with a file system inside: scattered writes into room set aside inside the folder end with the folder read-only, as on main. The churn of the stress test does not (its writes are sequential). Now the same on a 600 GB disk.
- 2026-12-29T18:29Z Step 1 done. 600 GB disk, global reserve 228 MiB, encrypted folder: without kept room the folder turns read-only after 20,608 scattered writes; with 260 MiB of kept bookkeeping let go when the disk can take no new file, all 100,000 writes succeed. Building the repair.
- 2026-12-29T18:43Z Repair built on branch base/books-reserve (local, not pushed): the account service keeps up to 256 MiB of bookkeeping room and lets it go when the disk can take no new file. New root test fails without the letting go (folder read-only at write 20,991) and passes with it; 558 unit tests and check-sources pass.
- 2026-12-29T18:44Z Read whole by the coordinator. The trial at the size of a real disk shows the fault, and shows it gone with the room kept: all 100,000 writes succeed, where the folder turned read-only after 20,608.
  - One round for what it costs everybody: less to read at each start, a look each second only when the room runs short, nothing made in the first minute.
  - Then the root tests on x86_64 and a booted system. Meant for image 31.
- 2026-12-29T19:24Z Costs cut for those who never meet the case: the first look at a start reads 1.4 MiB instead of 258 MiB (6 ms instead of 455). Public branch base/books-room (02e5c2eaa7); hosted root run 52595951435 and base run 52595956588 with the account tests are under way.
- 2026-12-29T19:51Z Hosted root run 52595951435 passed on x86_64. Base run 52595956588 (account tests in a booted system) is still under way and not read.
- 2026-12-29T19:51Z Coordinator: the repair is read and accepted for image 31 (base/books-room 02e5c2eaa7).
  - Found on a real size of 600 GB: when the system's own programs fill the disk to its last byte, a person's open folder could turn read-only. The system now keeps a little room for that moment, 256 MB at most.
  - The cost is small: 6 ms at a start, and no work in the first minute.
  - The root test passes on x86_64 and on arm64. The run in a whole system (52595956588) is still to be read.
- 2026-12-29T21:36Z blocked: Built and read; in image 31, which is put together once image 30 is on main.
- 2026-12-29T23:24Z The whole accounts run is green on the branch's head (52595956588), the row of the recovery key before the account included. Waits only for image 31.
- 2026-12-30T01:39Z Finished and merged into the branch of image 31. Nobody works on it now; it waits for that image's full run.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392). An open folder stays writable when the disk is filled past the reserve.
