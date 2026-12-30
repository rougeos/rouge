---
id: T2036
title: Files — Should a USB drive be ready to use as soon as you plug it in?
status: done
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-30T03:58Z
parent: T2031
---

## Goal

Decide whether the computer should make a USB drive’s files available to apps right away or wait until you choose it in Files or an Open or Save dialog.

This is about ordinary drives. A drive with a password still needs unlocking. Scheduled backups work separately.

## Choice

You plug in a USB drive full of photos. Its name appears in the Files sidebar either way. No window pops up.

Should the computer make the photos available right away, or wait until you click the drive? If it gets the drive ready right away, you need to eject it even if you never look at the photos. If it waits, you can unplug an unused drive without ejecting it.

Now imagine you’re looking at the photos and close your laptop. Some laptops briefly cut power to the drive during sleep. When you unlock the laptop, should the photos come back on their own?

I’d wait for the first click, then bring your photos back after sleep. That leaves unused drives alone and lets you pick up where you left off.

1. Wait for my click when I plug it in and again if it lost power during sleep.
2. Get every drive ready automatically when I plug it in and after sleep.
3. Wait for my first click. After sleep, reconnect only what I was using.

Lean: 3

## Answer

- 2026-12-28T06:07Z wrote: What do other OSes do? Also, I don't yet fully understand the pros and cons. Removable drives are a pain for users to use in Windows/MacOS because it's not clear when they need to eject or not, and when they try to, their often told that "some mysterious program" is using the drive. We need to solve ALL of these: - Have some indicator of whether the drive is in use or not, and whether it's safe to unplug (without ejecting potentially). - When trying to eject, have a clear message indicating WHAT is using it, and maybe offering to kill that process and eject after. - Do some research to better understand user frustrations so that we can properly solve this age old problem.

## Thread

- 2026-12-28T06:11Z agent: On a Mac you can usually use the drive right away, then you eject it. Windows normally uses Quick removal, which lets you skip Eject once work is finished. The tradeoff is slower writes. Windows also offers a faster mode that requires Eject. KDE lets you choose which drives to open automatically.
  - Opening right away helps photo importers find the drive. Waiting for a click leaves an unused drive alone. Neither tells you when it’s safe to pull the cable.
  - I’d make that visible on the drive itself, release idle previews automatically and name any app that still needs it. You could switch to that app or ask it to quit, save your work and let the system retry. We’re testing whether an idle drive can become safe on its own. No choice needed yet.
- 2026-12-28T07:41Z agent: We tried pulling virtual drives five seconds after a copy appeared to finish. On three file systems all 201 files disappeared. Closing the drive first preserved every file on all five.
  - We’ll try keeping the folder visible while the system finishes writing and closes the drive for you. The sidebar would say “Safe to unplug” only after the whole drive is ready. Your next click would reopen it. That took about a tenth to a quarter of a second on a fast virtual drive.
  - We still need to check slow drives and cases where another app keeps the drive busy. The first-click and wake choices remain open.

## Done when

- [x] Record the choice in the Files spec and tell OS and Kit which interactions they need to support.

## Log

- 2026-12-27T11:43Z asked: Imagine plugging in a drive with two volumes, Photos and Archive. Both appear in Files. When should the system mount them?
  - On demand keeps Archive idle if you only open Photos. Mounting both on connection makes them ready before your first click. Neither needs to open a new window.
  - (1: Mount each volume when I open it in Files or a file dialog.; 2: Mount eligible volumes automatically when I connect the disk.)
- 2026-12-27T12:32Z reworded: Your drive has two volumes, Photos and Archive. Both show up in Files immediately. When should their files be ready?
  - If the drive stays connected and powered through sleep, open volumes stay open. If USB power drops, the computer treats it as a new connection, even if you never unplugged it.
  - The third option would reopen Photos if you had it open and a matching volume returns shortly after wake. It would wait for you to unlock your screen. An identical copy could match.
  - No option resumes interrupted writes or renews old document access. If the wake trial falls short, the third option would require a click after power loss.
  - (1: Open each volume on first click, including after USB power loss.;
  - 2: Open all eligible volumes automatically on connection and after wake.;
  - 3: Open on first click. After wake, automatically reopen the volumes I was using.)
- 2026-12-28T03:06Z priority: high
- 2026-12-28T05:26Z answered: I have 0 idea what you're talking about or asking. You need to explain WAAYYYY better.
- 2026-12-28T05:29Z started: The owner asked for a clearer explanation. I’ll separate what happens when you plug in a drive from what happens after sleep.
- 2026-12-28T05:29Z reworded the title; it was: Files — When should a connected disk become available?
- 2026-12-28T05:29Z reworded the goal; it was:
  - Keep the disk visible when it is connected. Decide when Files should ask the system to mount an ordinary unlocked volume. This choice is independent of the checks for a safe eject.
  - A backup drive that someone has already set up has its own schedule. A locked volume still needs authorization.
- 2026-12-28T05:29Z asked: You plug in a USB drive full of photos. Its name appears in the Files sidebar either way. No window pops up. Should the computer make the photos available right away, or wait until you click the drive? If it gets the drive ready right away, you need to eject it even if you never look at the photos. If it waits, you can unplug an unused drive without ejecting it. Now imagine you’re looking at the photos and close your laptop. Some laptops briefly cut power to the drive during sleep. When you unlock the laptop, should the photos come back on their own? I’d wait for the first click, then bring your photos back after sleep. That leaves unused drives alone and lets you pick up where you left off. (1: Wait for my click when I plug it in and again if it lost power during sleep.; 2: Get every drive ready automatically when I plug it in and after sleep.; 3: Wait for my first click. After sleep, reconnect only what I was using.)
- 2026-12-28T06:07Z answered: What do other OSes do? Also, I don't yet fully understand the pros and cons. Removable drives are a pain for users to use in Windows/MacOS because it's not clear when they need to eject or not, and when they try to, their often told that "some mysterious program" is using the drive. We need to solve ALL of these: - Have some indicator of whether the drive is in use or not, and whether it's safe to unplug (without ejecting potentially). - When trying to eject, have a clear message indicating WHAT is using it, and maybe offering to kill that process and eject after. - Do some research to better understand user frustrations so that we can properly solve this age old problem.
- 2026-12-28T06:08Z priority: cleared
- 2026-12-28T06:08Z started: The owner asked for evidence before choosing. Compare how other systems open and eject drives, why people get stuck, and what Files could show before unplugging. Check how to identify the app and let the person close it without losing work.
- 2026-12-28T06:09Z The service on main can confirm safe removal after eject only. I asked OS about a guarantee for an unused drive and Kit about naming every holder, switching to it and asking it to quit normally. T2032 will show how that could feel without affecting any real app or disk.
- 2026-12-28T06:11Z Compared Microsoft’s two removal policies and general Eject advice, Apple’s Finder instructions, GNOME and KDE. User reports describe hidden preview and indexing work, unplugging after apparent completion, stale warnings and alerts after sleep. Sent these cases to OS for T2305 and Kit for T111.
  - T2305 is investigating safe removal without a manual eject. The indicator in T2032 will simulate the system confirming that state. Only a successful whole-disk eject qualifies on the current image.
- 2026-12-28T06:15Z The comparison is in specs/files-comparison.md under When can I unplug a drive? It covers five systems and six reports. In a separate KDE measurement a 128 MiB copy to a slow stick looked complete over a minute before the drive finished writing.
  - My recommendation is to show the drive at once, open it on first use and let the system make an idle drive safe if it can prove it. Keep Eject available. OS is measuring the time and cost in T2305.
  - Kit outlined the system dialog for T111. Show the app, ask it to quit normally, or cancel. Stop if the person cancels a save. T2032 illustrates the interaction. Force Quit and the choice after sleep remain open.
- 2026-12-28T06:17Z blocked: Waiting for T2305 to measure whether an idle drive can safely be unplugged without Eject. Bring the tradeoff back with those results and the T2032 review.
- 2026-12-28T06:24Z T2305 reported the first unused-drive trial. After a minute with none of its eight partitions opened, the virtual disk matched its original bytes. In 30 pairs of simultaneous opens, the service recorded in-use before all 60 opens.
  - Still to check are the delay visible in Files before an open, a failed eject and idle removal after actual writes. The installed service has no safe status for an unused drive yet.
- 2026-12-28T06:32Z Apps agreed to the proposed T2305 signal for the whole disk. The system can report safe, not safe or unknown. Only an explicit safe result for this connection and its current use qualifies. This is a proposal, not a capability of the installed service.
  - Files should clear the label as soon as it requests an open. Check the time to the first changed frame when another app opens the disk or a person resumes a session. Sharing the disk across accounts awaits the owner in T2034.
- 2026-12-28T06:36Z T2305 disconnected a virtual drive five seconds after writing 200 small files and one 40 MiB file. All 201 were missing on exFAT and NTFS. The exFAT check still found no filesystem fault. FAT retained the files and was marked unclean. Closing first preserved all files and left FAT and exFAT clean.
  - OS and Kit agreed on the three removal states. T2305 will check that the signal changes before an open and fails if that order is reversed. This is due no earlier than the eighteenth image. Wait for the post-write idle and performance results before deciding on automation.
- 2026-12-28T07:41Z OS tested 201 files on virtual drives. Pulling five seconds after copying lost all 201 on exFAT, NTFS and ext4 and 34 on Btrfs. FAT kept the files. Closing first kept every file and left all five file systems clean.
  - On a fast virtual drive, opening again took 90 to 250 ms. The whole drive was ready 5 to 11 seconds after copying. On slow exFAT the T2323 trial moved about 64 seconds of waiting from Eject to the copy itself.
  - Apps accepts trying an idle close after five seconds with an explicit opt-in. Only the service can confirm the whole disk is safe. Asked OS to test a development environment that still has access after the host closes the volume. The choices on connection and after power loss remain open.
- 2026-12-28T07:41Z blocked: Waiting for T2305 to check slow drives and extra mounts, and for the T2032 sidebar review. Revisit connection and power loss with those results.
- 2026-12-28T08:31Z The owner chose a first click for each person in T2034 (D456), subject to trying it on an installed system. The Files spec and Q542 now separate that choice from reopening after USB power loss. T2332 covers drive requests from apps and agents.
  - Told OS and Kit about the need to name another person on a refused eject. An idle close remains disabled while T2325 checks that a running app keeps its document access.
- 2026-12-28T08:31Z blocked: Waiting for the installed trial of opening a drive (T2031, T2305), the T2032 sidebar review and the proposal for access on reconnection (T2332). Reopening after power loss remains open.
- 2026-12-29T14:15Z The approved sidebar reached main in desktop 72 at 5d1470103d. It leaves first access to a click. Reopening after power loss still depends on the installed results and the OS proposal.
- 2026-12-29T14:15Z blocked: Waiting for the installed first click in T2031 and T2305, and the T2332 proposal for renewed app access. Reopening after power loss remains open.
- 2026-12-29T15:02Z In the arm64 image 27 VM with the newer Files bundle, both volumes stayed closed for 36 seconds after connection. The first click on Studio changed the disk to in use before the mount appeared. Studio opened alone. A replacement drive with the same labels stayed closed until another click.
  - This covers a virtual disk and one person opening the folder. The second account held a file without another desktop. Reopening after power loss and renewed access from an app remain open.
- 2026-12-29T15:02Z blocked: Check first access from the installed Files in two desktop sessions and on a physical drive. Await the T2332 proposal for renewed app access. Reopening after power loss remains open.
- 2026-12-30T00:17Z Reviewed the T2332 proposal for Files, Settings, backup, import and playback. OS accepted the Apps feedback for the draft. Q402 remains open.
  - Keep a one-time photo import separate from a remembered library. Keep the chosen access level and let Settings forget a folder even with the drive unplugged. Distinguish who is allowed from who is using it now. An open file or another grant can keep access after one permission is removed.
  - The proposed automatic opening would apply to one volume for one account. Reconnecting must not repeat an interrupted write. Test an update and a reinstall separately.
- 2026-12-30T00:17Z blocked: Waiting for the owner’s answer to Q402 in T2332 and the first-click trial on a physical drive in two desktop sessions. Whether Files reopens after power loss during sleep remains open in Q542.
- 2026-12-30T03:53Z unblocked: The owner chose option 1 on T2332. A new drive asks once per person. A known drive opens automatically. The installed checks continue in T2031.
- 2026-12-30T03:54Z Owner on T2332, December 29, 2026
  - “Yes, as described: one question for a new drive, then it opens by itself, also at the unlock and after a restart”
  - This replaces the first click and settles reopening after sleep. OS owns the disk service in T2715. The desktop asks the question when unlocked. Files shows the available drive, lets a person open a refused drive and provides Forget this drive.
- 2026-12-30T03:57Z Read the Files and external drive specs on main at f974b5e1fd against the owner’s choice on T2332. Confirmed the split with OS and Kit. T2718 covers the list of known drives in Files and Settings. Forget this drive restores the prompt for this person and preserves app folder permissions.
- 2026-12-30T03:58Z checked: Record the choice in the Files spec and tell OS and Kit which interactions they need to support.
- 2026-12-30T03:58Z done

## Result

The owner chose one question per person for a new drive. See D569 and the Files spec on main at f974b5e1fd.
OS supplies the service in T2715, the desktop asks in T2716, and Files and Settings list known drives in T2718. The installed checks stay in T2031. The current system still needs a click.
