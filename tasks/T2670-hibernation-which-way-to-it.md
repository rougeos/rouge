---
id: T2670
title: Hibernation: which way to it
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T14:13Z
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
- 2026-12-30T10:46Z owner: Ok wait... what does swap in ram mean? What's the point? Is it just to compress memory and uncompress it? So is the ideal system to do that + swap on disk? And why can't that be on the same partition? Why does it have to be on a separate partition? Why is it different to write to a file vs a partition?
  - Is that what macOS does btw? Three level of compressed memory, disk swap + hibernation? So with 32GB of ram, in the worst case I'm almost at 64GB used between memory + disk swap (32GB), and to hibernate I need yet again 32GB more on disk to copy the memory part? So that would mean reserving a partition of 32GB + reserving 32GB on the main disk? Or just reserving a partition of 64GB from the start?
- 2026-12-30T10:49Z agent: **Swap in memory is only compressing, yes.** What programs have not used for a while is packed smaller and stays in memory. The point is speed: unpacking is far faster than reading from a disk. In our test a computer with 4 GB held 5.3 GB of programs that way.
  - **Compressed memory first, then the disk, is the usual ideal.** But the disk brings us less than I had made it sound. In the same test 9.8 GB fitted with the disk, and the screen stood still for up to 2.4 seconds. So we pause the biggest app before that happens, and then the disk gave no more room at all. For us the space on the disk matters mainly for hibernation. This was a small virtual machine, not a real computer.
  - **A file or a partition: my earlier answer was too simple.** Linux can swap to a file almost as directly as to a partition. It notes once where the file lies on the disk, and then writes there. The difficulty is encryption. Linux encrypts a whole partition easily. For a file it has no such way built in, and the usual detour goes through the file system, which can get stuck when memory is full. So it does not have to be a partition of its own. It is the way that is safe with what Linux has today.
  - **macOS does have the three levels.** It compresses memory, then writes swap files, and saves the memory for hibernation. Both kinds of file share the free space with everything else, so nothing is set aside. It can do that because it encrypts swap by itself.
  - **Your sum is right as the worst case.** With 32 GB of memory full and 32 GB of swap full, hibernation needs up to 32 GB more. It is usually much less, as Linux drops what it can read again and packs the rest.
  - **I would do neither of your two.** Setting 64 GB aside takes it from you every day for a case that is rare.
  - The partition stays as it is, 32 GB at most.
  - When the memory does not fit there, the computer borrows room on the main disk just for that hibernation, and gives it back afterwards.
  - If the disk is full too, it turns off cleanly.
  - If borrowing works well, we can ask later whether the partition is needed at all, as on macOS.
  - **One thing I need from you.** Borrowing room is built but not tried. The trial runs for some minutes in a virtual machine on your Mac. When I wanted to start it, the request was declined, so I have left it. May I run it?
- 2026-12-30T11:09Z owner: - Ok I don't understand how disk swap doesn't give more advantages with the speed of SSDs these days. Apple manages to have a usable Macbook Neo with 8GB ram in large parts because they do swap to disk a lot. How come we're not seeing benefits from this? What dark magic are they doing with macOS?
  - You say "it encrypts swap by itself". Can we do that too? What does that mean.
  - Ok so the approach would be disk swap = memory size, and then encrypted hibernation file on disk. Only downside is if someone adds more ram and we want to also add more swap. What max disk swap does macOS allow? Also, sure we can write swap to same main disk?
- 2026-12-30T11:11Z agent: **You are right, and I drew too much from our test.** It had one program that filled the memory with random data as fast as it could. That is the worst case for swap. A real day is many open apps, most of them idle, and that is where a fast disk helps: the idle ones go to the disk, and the one you use gets the memory. We never measured that. So take back "for us the disk matters mainly for hibernation"; I do not know that. It is now a task of its own (T2780), with 8 GB of memory and a real SSD.
  - **What macOS does is no magic,** as far as its published source shows
  - It compresses first, and writes the compressed blocks to the disk. So less is written and read.
  - It does so in the background, a little at a time, and not only when memory is full.
  - Apple also controls the apps and the disk, and slows down apps that are hidden.
  - Linux has most of the parts, writing compressed blocks among them, since this year. We have not put them together yet.
  - **"Encrypts swap by itself" means** that the part of the system which writes memory out also locks it first, with a random key that exists only until the computer is turned off. Then it does not matter where it is written. Linux leaves that to a layer below, which works well for a partition and badly for a file. Yes, we can do it too. It is a change of ours to Linux, probably a small one, but in a sensitive place, so both outside reviewers would read it.
  - **How much macOS allows:** 100 files of 1 GB in its published source, so 100 GB, as long as the disk has room.
  - **Can swap be on the main partition? Yes, with that change.** It would be about as fast as a partition of its own. And it solves your point about adding memory: the computer just makes one more file. Nothing is set aside at all.
  - **So what I would aim for is what macOS does:** swap files that grow when needed and the hibernation file, both encrypted and both on the main partition. Until that is built and measured, the partition stays, as it does no harm. You get the figures before anything changes.
  - **Still open:** may I run the trial of the hibernation file in a virtual machine on your Mac? It is a part of this.
- 2026-12-30T11:25Z owner: Ok. Let's try to make it happen then, we can do it!!
- 2026-12-30T11:26Z owner: Go for custom system implementation then, matching macOS. You can do some testing in VM of course.
- 2026-12-30T11:26Z agent: **Going for it.** Two pieces start now, both in virtual machines only:
  - **Hibernation into a file** on the main partition. It is built, so the trial runs today.
  - **Swap files that grow as needed**, encrypted by Linux itself. This one is new: the design comes first, then a prototype (T2785).
  - Then we measure it with many idle apps on a real SSD, against the partition we have now.
  - **What to expect:** the virtual machine shows whether the idea is sound. Real computers come after that, and devices that do not wake up properly after hibernation are the part nobody can predict. What your M1 needs to become your main computer still goes first.
  - You hear from me when the hibernation trial has a result.
- 2026-12-30T11:31Z owner: Nice. Good luck!
- 2026-12-30T11:32Z agent: Thank you! Nothing is needed from you for now. The next message here is the trial's result.
- 2026-12-30T13:55Z agent: **The first result: hibernation into a file on the main partition works.** Tried today in a virtual machine with 2 GB of memory, also with the memory page size your M1 uses.
  - **It saves and comes back,** twice in a row, with the memory full and swap in use at the same time. Nothing was damaged.
  - **The file exists only while it is needed.** It is made just before hibernating and removed afterwards. Making one of 16 GB took under a hundredth of a second.
  - **It takes about half the memory's size:** about 8.5 GB for a computer with 16 GB.
  - **When something goes wrong, nothing is lost.** With too little disk space it stays on. When the power was cut in the middle of saving, it started normally and cleaned up. A changed or older file was refused.
  - **It took about 4 seconds** to turn off and 4 to come back there. That says little about a real computer.
  - **One case where it says no:** with memory full and swap three quarters full, there was no room to put the rest, and the computer stayed on. That is exactly what swap files that grow will solve, so the two halves belong together. Their design is being written now.
  - **Not shown yet:** a real computer, a PC's processor, and that nobody changed the disk while the computer slept. The last one still needs an idea.
  - Nothing is needed from you.
- 2026-12-30T14:13Z agent: **The design of the swap files is ready, and a first rough version ran.** Swapped memory came back right, also with 16 KiB memory pages as on your M1, and nothing readable was left on the disk.
  - **How it will work**
  - Swap files of 1 to 8 GB on the main partition, made when room gets short and removed when they are no longer needed.
  - Always some free space left for you and for updates. Nothing is set aside, and no new installation is needed.
  - Linux encrypts everything on its way to the disk, with a key that is never stored.
  - Apps you have not looked at for a while go to the disk while the computer has time.
  - **One correction.** I said Linux can write compressed blocks to the disk since this year. That is not so for files, and even where it can, it saves no room. So for the same memory we would write about two to three times as much as macOS. That is more work for the disk, not a danger to your data, and there will be a daily limit. We can look at closing that gap after the measurements.
  - **Next:** a proper prototype with hard tests, then the measurement with many idle apps. Nothing is needed from you.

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
- 2026-12-30T11:26Z The owner has chosen: swap and hibernation of our own, as macOS does it, with tests in virtual machines. The two halves are T2713 (hibernation) and T2785 (swap files); T2780 measures. Recorded as D571.
