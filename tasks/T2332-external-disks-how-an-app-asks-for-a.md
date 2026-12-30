---
id: T2332
title: External disks: how an app asks for a drive, and how an agent uses one without a click
status: done
owner: t2034-external-disks
area: os
created: 2026-12-28
updated: 2026-12-30T03:51Z
parent: T2031
priority: high
---

## Goal

Some apps need an external drive: a backup, an import of photos, a film player. An agent may need one too, with nobody there to click.

The owner, 2026-12-28 (on T2034): "But for the whole "only available after click", we'll have to see how that feels in practice. Agents might want access without needing the user to click first. We also need to decide how an app requests access to an external drive."

Today an app gets a file or a folder on a drive when the person picks it in the Open or Save dialog, and only until the drive is closed. No app can ask for a drive, or get the same folder again when the drive comes back.

First a short page: how an app asks, what the person sees and what is remembered for a drive that comes back, how an agent of the person uses a drive without a click, and what other systems do. Then one question to the owner (Q402).

## Choice

Shall a drive open right away, after one question the first time?

You asked what speaks against it. With your dialog for a new drive: very little, and I would do it your way now.

**What the click does today**
- It stops a strange drive from being read before you say so. Your dialog does the same, and only once for each drive.
- It keeps apps away. But apps in the sandbox see nothing of an open drive anyway, only the folders you gave them.

**What is left against it**
- An open drive can be in use when somebody pulls it out. We already write to drives so that little can be lost, and Files says when it is safe.
- A drive cannot prove that it is yours. Somebody could copy your drive's identity onto another one and plug that in. It would open without a question, and a backup would write your files to it. That takes access to your drive and to your computer, so I would accept it. A drive with a password will close it, once we can open those.

**How it would be**
- A new drive: "Do you want to use this drive?", once for each person. No keeps it shut.
- A known drive opens as soon as it is plugged in, and Files shows it.
- While the screen is locked or nobody is signed in, nothing is opened. It opens when you unlock.
- Apps and agents have the folders you gave them as soon as the drive is open, without a click.

1. Yes, as described: one question for a new drive, then it opens by itself, also at the unlock and after a restart
2. The same, but a drive that was plugged in while the screen was locked needs one click. This closes most of the copied drive's way in, and costs a click after each restart for a drive that stays plugged in
3. Keep the click each time

Lean: 1

## Answer

- 2026-12-30T03:50Z option 1: Yes, as described: one question for a new drive, then it opens by itself, also at the unlock and after a restart

## Done when

- [x] A page with one recommendation, read by Apps and Kit and accepted by the coordinator
- [x] The owner's answer is recorded

## Log

- 2026-12-30T00:12Z started
- 2026-12-30T00:12Z A page with one recommendation and a draft of Q402 is written (specs/45, a local commit). It waits for the coordinator's reading.
- 2026-12-30T00:17Z The proposal is written (specs/45-external-drives-for-apps.md) and read by Apps, whose points are being worked in: one visit, reading and writing kept apart; what is allowed shown apart from what is in use; the switch for one volume. Then the owner's question goes out.
- 2026-12-30T00:23Z The readings of Apps and Kit are worked into the page, as a second local commit. Nothing is built or tried.
- 2026-12-30T00:23Z asked: May an external drive open without your click, when you allow it for that drive? Today a USB stick or disk is opened with a click, and until then no app can read it. You asked how that will feel for agents, and how an app asks for a drive. **What we propose in any case** - An app asks with the dialog that picks a folder. When you open the drive again, the app has its folder again, without a question. - Picking single photos or files gives no folder. - An agent gets one folder at a time, from you. Never a whole drive, and it never erases one. **What is yours to choose** - A backup at night, or an agent that works while you are away, may need the drive with nobody there to click. - No drive can prove that it is yours. A device that copies its identity would be opened too, and a backup would be written to it. So the first option opens only what was put in while you were there. The whole proposal: specs/45-external-drives-for-apps.md. The apps' and the desktop's coordinators have read it. (1: Yes, for each drive where you switch it on, if it was put in while you were at the unlocked computer. It stays usable when you lock the screen. A drive that stays plugged in needs one click after a restart; 2: No, always one click. After it, the apps and agents you allowed have their folders; 3: Yes where you switch it on, also for a drive put in while you were away: no click after a restart, but a look-alike put in at night would be opened; 4: Yes, for every drive you have given a folder on, without a switch)
- 2026-12-30T00:23Z checked: A page with one recommendation, read by Apps and Kit and accepted by the coordinator
- 2026-12-30T00:54Z priority: high
- 2026-12-30T03:46Z answered: What's the downside to mount right away, without waiting for a click? (Provided we maybe have a dialog to accept new device connection on first connection, like on mac)>
- 2026-12-30T03:47Z asked: Shall a drive open right away, after one question the first time? You asked what speaks against it. With your dialog for a new drive: very little, and I would do it your way now. **What the click does today** - It stops a strange drive from being read before you say so. Your dialog does the same, and only once for each drive. - It keeps apps away. But apps in the sandbox see nothing of an open drive anyway, only the folders you gave them. **What is left against it** - An open drive can be in use when somebody pulls it out. We already write to drives so that little can be lost, and Files says when it is safe. - A drive cannot prove that it is yours. Somebody could copy your drive's identity onto another one and plug that in. It would open without a question, and a backup would write your files to it. That takes access to your drive and to your computer, so I would accept it. A drive with a password will close it, once we can open those. **How it would be** - A new drive: "Do you want to use this drive?", once for each person. No keeps it shut. - A known drive opens as soon as it is plugged in, and Files shows it. - While the screen is locked or nobody is signed in, nothing is opened. It opens when you unlock. - Apps and agents have the folders you gave them as soon as the drive is open, without a click. (1: Yes, as described: one question for a new drive, then it opens by itself, also at the unlock and after a restart; 2: The same, but a drive that was plugged in while the screen was locked needs one click. This closes most of the copied drive's way in, and costs a click after each restart for a drive that stays plugged in; 3: Keep the click each time)
- 2026-12-30T03:50Z answered: option 1 (Yes, as described: one question for a new drive, then it opens by itself, also at the unlock and after a restart)
- 2026-12-30T03:51Z checked: The owner's answer is recorded
- 2026-12-30T03:51Z The owner's answer is recorded as D569, and the specs follow it. The disk service's half is T2715; the same question for all new USB devices is looked at in T2714.
- 2026-12-30T03:51Z done
