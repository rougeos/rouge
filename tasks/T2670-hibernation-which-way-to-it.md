---
id: T2670
title: Hibernation: which way to it
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T06:53Z
waiting: the owner
parent: T086
priority: high
---

## Goal

The owner decided that Rouge gets hibernation (D165) and asked on 29 December that work on it goes on, on the Mac too.

Hibernation writes the memory to the disk and turns the computer off. Linux refuses that while our protection of the start is on, and the work that would allow it is not finished.

This task holds the choice of the way (Q115). The building is T086.

## Choice

Shall we build hibernation ourselves, and how much room does it get on the disk?

You asked whether we could do it without the two unfinished projects. The trial says yes.

**What works,** in a virtual machine so far
- The computer saves its open work to the disk, turns off, and comes back with it.
- Saved memory that was changed, copied or already used is refused. The computer then starts normally.
- The change to Linux is about 500 lines. The two public ones have 1,700 and 3,200.

**What it cannot promise.** It protects the saved memory. It does not notice when somebody changes the rest of the disk while the computer is off, for example with a rescue stick. That could damage files. We would add a check for the innocent case; it is not designed yet.

**What is left.** About 8 to 10 days of agents' work, then trials on real computers with a person beside them. Whether devices come back properly afterwards cannot be estimated. It is not tried on the M1, which needs another way to keep the key.

**One of two outside reviewers read it.** The other declined such work. The faults that were found are repaired, but nobody outside has read the repaired version yet.

**The room on the disk.** I told you one space is enough, then that it is not always. With the room of today (as much as the memory, 32 GB at most), hibernation can fail when the memory is nearly full. Nothing is lost then: the computer stays on, and turns itself off cleanly before the battery ends, but open work is closed. Twice the room makes that very rare, and costs up to 32 GB more of the disk.

**What I would do:** build it, after your move to the M1, and keep the room of today. The room cannot be changed easily on a computer that is already installed.

1. Build it after the move to the M1, with the room of today
2. Build it after the move to the M1, with twice the room
3. Do not build it; wait for Linux

Lean: 1

## Answer

- 2026-12-30T06:51Z wrote: Why can't the room easily be kept? Can't we store that on the main partition, within the user's encrypted space? Also, where is our swap? How much space do we reserve for swap?

## Thread

- 2026-12-30T03:39Z agent: Yes, I think we can, and it may be a better way than the four I gave you. I am having it checked before I ask you to decide.
  - **Why it may be easier for us.** The two groups write for every Linux computer, whatever starts it. We build and sign everything that runs from the power button to the sign-in screen, so we can leave out much of what they need.
  - **How it would work.** Linux refuses hibernation because somebody could change the saved memory on the disk, and the computer would then run it. Ours would lock the saved memory with a key that only our own signed start can get from the computer's security chip. Changed or copied memory would not open, and the computer would start normally instead.
  - **What it costs.** We would still change Linux itself, in a sensitive place, and look after that change at each new version. It should be much smaller than the other two, but I have no figure yet. Nobody outside would have checked it either, so both outside reviewers would read it.
  - **What happens now.** A small trial in a virtual machine: does it work, how large is the change, and can it be fooled. Then you get the question again, with real figures.
- 2026-12-30T03:47Z owner: Ok. Sounds good. Go! And so we would reserve twice the RAM space? Once for swap, and once for hibernation?
- 2026-12-30T03:57Z agent: No, once is enough. The space you decided on stays as it is: as much as the computer has memory, at least 8 and at most 32 GB (D426).
  - **Why one space serves both.** Hibernation does not save the whole memory. Linux first lets go of what it can read from the disk again, and saves at most half of the memory. On a computer with 16 GB it aims at about 6 GB, and packs that smaller still. The rest of the 16 GB is there for swap.
  - **When it can get tight.** If swap is already very full when the computer wants to hibernate, there may be no room. Then the computer has to turn itself off cleanly instead. The trial measures how often that would happen; if it is often, we limit how much of the space swap may take, and still reserve no more.
  - The trial has begun. You hear from me with its figures.
- 2026-12-30T05:47Z agent: The first result of the trial, and a correction of what I told you about the space.
  - **It works, in a virtual machine.** The computer saved its memory to the disk, turned off and came back twice in a row with its program intact. Changed, copied or older images were refused.
  - **The change to Linux is small:** about 400 lines, where the two public ones have 1,700 and 3,200.
  - **I was wrong that one space is always enough.** It is enough in ordinary use. On a very full computer it is not: with all memory in use, and data that packs badly, the saved image did not fit once swap held a quarter of the space. The computer then stays on and loses nothing, but it does not hibernate, and it would have to turn itself off cleanly when the battery ends.
  - **So there will be a choice for you:** accept that rare case, or reserve more room on the disk. I bring it with figures.
  - **Not known yet:** real computers, and whether it works on the M1 at all. The trial used the kind of security chip that PCs have.
  - Two outside reviewers read it now. After that you get the question again, with everything in it.
- 2026-12-30T06:53Z agent: I said the room cannot be changed easily. That is too strong, and your idea may make the question go away.
  - **Where our swap is today.** In memory only. Linux packs what is not in use into a smaller space there (up to the size of the memory, 16 GB at most, before packing). Nothing goes to the disk yet. An installation already sets a partition aside for swap on the disk: as large as the memory, at least 8 GB, at most 32 GB, and none on disks under 128 GB (D426). It is still unused.
  - **Why the room is hard to change.** It is a partition of its own at the end of the disk. To make it larger, the main partition has to shrink first. That can be done, but we have no tool for it, and it is a delicate step on a computer with your files on it. So we would rather choose it once.
  - **Can it be on the main partition instead? For hibernation, probably yes.** Our trial encrypts the saved memory by itself, so it does not need a partition that is encrypted. The computer could make a file there just before it hibernates, only when the partition is too small, and remove it afterwards. Then nothing more has to be reserved. If the disk is full too, it turns off cleanly instead. I am having this tried.
  - **Not within your own encrypted space, for two reasons**
  - The saved memory is the whole computer's: the system and everybody who is signed in, not one person's.
  - It has to be read before anybody has signed in, when your space is still locked. Opening your space would also change the disk under the computer that is about to come back.
  - It is encrypted all the same, with a key that only our own signed start can get.
  - **Everyday swap stays in the partition.** To write memory out into a file, the file system needs memory itself, at the very moment when there is none left. When we looked at a swap file before, we also found no safe way to encrypt it.
  - You need not decide now. You get the question again when the file has been tried.

## Done when

- [ ] The owner has chosen the way, and it is recorded
- [ ] The order of building in spec 22, section 5.1, is in tasks

## Log

- 2026-12-30T00:26Z asked: Which way do we take to hibernation? Hibernation saves your open work to the disk and turns the computer off, so that a laptop loses nothing in a bag for a week. **What stands in the way.** Linux refuses it while our protection of the start is on, because the saved memory could be changed on the disk. Two groups work on a safe form. Neither is finished, neither is in Linux, and there is no date. We read both on 29 December. **What we do in any case** - A laptop with an empty battery turns itself off cleanly, also when it sleeps. Today it just stops. This has begun (T2671). - Swap on the disk, encrypted. This has begun too (T086). - The Mac work tries whether the M1 bears hibernation at all. **What the way decides** is how soon, and how much unfinished security code we carry. The whole reading: specs/22-sleep-and-power.md, section 5.1. (1: Build all of our side now, and add Linux's part when it is accepted there. No date, and nothing unfinished on people's computers; 2: The same, and we also test the leading work on our computers and report in public, which may bring it sooner. It makes the project visible there; 3: Add the leading work to our own Linux now: some months, with about 3,200 lines that nobody has finished checking, in the part that protects the start; 4: Add the smaller work now: 1,700 lines, it encrypts by itself, but nobody has answered its author in more than three months)
- 2026-12-30T00:54Z priority: high
- 2026-12-30T03:38Z answered: Could we implement hibernation ourselves, without relying on the partial work?
- 2026-12-30T03:39Z The owner asked whether we could build it ourselves. Answered in the thread: probably yes; a trial in a virtual machine began (T2713), and the question comes back with real figures.
- 2026-12-30T03:57Z The owner, in the thread (2026-12-30): "Ok. Sounds good. Go! And so we would reserve twice the RAM space? Once for swap, and once for hibernation?" Answered: one space serves both; the size of D426 stays.
- 2026-12-30T06:43Z asked: Shall we build hibernation ourselves, and how much room does it get on the disk? You asked whether we could do it without the two unfinished projects. The trial says yes. **What works,** in a virtual machine so far - The computer saves its open work to the disk, turns off, and comes back with it. - Saved memory that was changed, copied or already used is refused. The computer then starts normally. - The change to Linux is about 500 lines. The two public ones have 1,700 and 3,200. **What it cannot promise.** It protects the saved memory. It does not notice when somebody changes the rest of the disk while the computer is off, for example with a rescue stick. That could damage files. We would add a check for the innocent case; it is not designed yet. **What is left.** About 8 to 10 days of agents' work, then trials on real computers with a person beside them. Whether devices come back properly afterwards cannot be estimated. It is not tried on the M1, which needs another way to keep the key. **One of two outside reviewers read it.** The other declined such work. The faults that were found are repaired, but nobody outside has read the repaired version yet. **The room on the disk.** I told you one space is enough, then that it is not always. With the room of today (as much as the memory, 32 GB at most), hibernation can fail when the memory is nearly full. Nothing is lost then: the computer stays on, and turns itself off cleanly before the battery ends, but open work is closed. Twice the room makes that very rare, and costs up to 32 GB more of the disk. **What I would do:** build it, after your move to the M1, and keep the room of today. The room cannot be changed easily on a computer that is already installed. (1: Build it after the move to the M1, with the room of today; 2: Build it after the move to the M1, with twice the room; 3: Do not build it; wait for Linux)
- 2026-12-30T06:51Z answered: Why can't the room easily be kept? Can't we store that on the main partition, within the user's encrypted space? Also, where is our swap? How much space do we reserve for swap?
