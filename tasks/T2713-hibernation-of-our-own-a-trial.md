---
id: T2713
title: Hibernation of our own: a trial
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2027-01-01T21:46Z
parent: T2670
---

## Goal

The owner asked on T2670 (2026-12-30): "Could we implement hibernation ourselves, without relying on the partial work?"

This is the trial that answers it: a design and a small prototype, in a virtual machine only. Nothing of it goes into an image before the owner has chosen.

## Done when

- [x] A design of our own is written down: who holds the key at each moment, what stops a changed, copied or old image, and what it leaves out against the two public series
- [x] In a virtual machine with a virtual security chip and the protection of the start on, a computer hibernates and comes back with its running work
- [x] A changed image, a copied disk and a second use of the same image are refused, and the computer starts normally
- [x] The size of the change to Linux is counted
- [ ] Both outside readers have read the design

## Log

- 2026-12-30T03:39Z started
- 2026-12-30T03:39Z Trial under way: design first, then a prototype in a virtual machine.
- 2026-12-30T03:52Z Design drafted; writing the change to Linux now. A virtual machine comes next.
- 2026-12-30T03:57Z The owner said go. Also to be found out: how much room an image takes beside swap that is in use.
- 2026-12-30T03:58Z The change to Linux is written. Added to the trial: figures on how much disk room hibernation needs.
- 2026-12-30T04:01Z Waiting for the one build slot; the tests are written meanwhile.
- 2026-12-30T05:06Z In the virtual machine: hibernation and resume work under lockdown, twice in a row; a used image is refused. Testing the attacks now.
- 2026-12-30T05:46Z Trial ended: it works in a virtual machine; changed, copied and old images are refused. Design and figures written; outside readers not yet asked.
- 2026-12-30T05:46Z Disk room: a partition as large as memory does not always fit the image when swap is in use; a refusal leaves the computer running.
- 2026-12-30T05:47Z assigned: os-coordinator
- 2026-12-30T05:47Z The trial works, in a virtual machine: the computer went to sleep on the disk and came back twice in a row with its program intact. A changed, copied or older image was refused, and so was every try of the running system to get the key.
  - The change to Linux is about 400 lines, against 1,700 and 3,200 of the two public ones.
  - Not shown: a PC's processor, real hardware, our signed start, the M1. Two outside readers have it now.
- 2026-12-30T05:55Z One outside reading is in, the other reader declined the task. The reading holds the idea to be sound and has points on the trial's order of steps and its error paths. They are being repaired and tried again before the owner is asked.
- 2026-12-30T05:55Z To be exact about the entry before: the reader found the encryption itself solid and gave a repair for each point. That the idea as a whole holds is the coordinator's own view, until the repairs have been tried.
- 2026-12-30T05:57Z An outside reading is in; judging its points and repairing the design and the prototype.
- 2026-12-30T06:42Z Outside reading judged; the prototype's faults repaired, each with a test seen failing first where it was one. Kept locally.
  - We can still do it ourselves. The saved memory can be protected; the rest of the disk while the computer sleeps cannot, yet.
- 2026-12-30T06:43Z Second round ended: the points of the reading are repaired and each has a test. The answer stays: we can do it ourselves. The owner has the question again on T2670. Nothing goes on until the answer.
- 2026-12-30T06:54Z One more short trial: keeping the saved memory in a file on the main partition, made just before hibernating.
- 2026-12-30T11:26Z The owner, 2026-12-30, on T2670: "Go for custom system implementation then, matching macOS. You can do some testing in VM of course." So the trial with a file on the main partition runs now.
- 2026-12-30T11:27Z Start: a trial in a virtual machine.
- 2026-12-30T13:55Z End: the trial in a virtual machine is done. Kept locally.
- 2026-12-30T13:55Z checked: A design of our own is written down: who holds the key at each moment, what stops a changed, copied or old image, and what it leaves out against the two public series
- 2026-12-30T13:55Z checked: In a virtual machine with a virtual security chip and the protection of the start on, a computer hibernates and comes back with its running work
- 2026-12-30T13:55Z checked: A changed image, a copied disk and a second use of the same image are refused, and the computer starts normally
- 2026-12-30T13:55Z checked: The size of the change to Linux is counted
- 2026-12-30T13:55Z Read by the coordinator: a file on the main partition works in a virtual machine, with 4 KiB and 16 KiB pages. The outside readers have not read the repaired version and the file; that comes with the swap half's design (T2785), as the two depend on each other.
- 2027-01-01T18:52Z A second round of review points is being repaired; the virtual machine setup is being rebuilt first.
- 2027-01-01T19:14Z The repairs of the second review are made and each has a virtual machine check; now running the earlier checks again and updating the notes.
- 2027-01-01T21:08Z On the M1 Air: the memory layout that hibernation needs is there already. The kernel still refuses it, because the security chip's connection cannot be carried over yet. A trial without that chip comes next, to see which devices come back; the connection is designed after it. The machine is back on image 42 and nothing was written.
- 2027-01-01T21:09Z The second review is repaired on the local branch: virtual machine checks pass with the repairs and fail without them; notes and handoff are updated. Left for the coordinator: a few design choices listed in the handoff.
- 2027-01-01T21:10Z The review points of our own hibernation's prototype are repaired, each with a check that failed before and passes now, in a virtual machine for arm64. A fresh outside reading is under way.
  - Not tried yet: x86_64, real hardware, Secure Boot with a signed image, more than one processor.
- 2027-01-01T21:19Z A third outside reading is done and each point judged. The prototype has answered its question, so it gets no further round now.
  - What the reading found is the list of conditions for the real implementation. Nothing of the prototype is in any image.
  - Next: the trial on the M1 Air without the security chip, which shows whether the devices come back at all.
- 2027-01-01T21:46Z In a trial the M1 Air was hibernated and came back three times out of three, once after five minutes, with its screen, keyboard, trackpad, network, sound, camera and graphics. A look over the whole disk found no error after each.
  - Going down and coming back took about 25 seconds together.
  - If the screen was already off when it went down, it stayed dark afterwards. That is a fault to repair.
  - How the saved memory is protected on this computer is open, so nothing of it is in an image.
