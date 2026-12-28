---
id: T2341
title: Accounts: an administrator gives a new password to somebody who forgot theirs
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T09:16Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T1813
---

## Goal

Somebody who forgot their password gets a new one from an administrator of the computer, and their files are still there.

The owner on 2026-12-28, answering T1899: "In general, we should probably let admins reset passwords for non admins."

Today only the person's own recovery key helps. An administrator cannot open another person's folder (D158).

## Choice

Somebody forgets their password: for whom may an administrator set a new one?

You said that administrators should probably be able to do this. It changes a rule of yours, so I ask before it is built.

How it is today: each person's files are locked with their own password. Nobody else can open them, an administrator neither. That is your rule of December 16 ("I don't think we'll allow cross user data access at all."). Who forgets their password has one way back, the recovery key: a long code that they were shown once and should have written down. Without it their files are lost.

What a reset needs: the computer keeps a second key to that person's files, and an administrator's password releases it. So an administrator who can set a new password can also read the files, by setting one and signing in as that person.

An example: Paul is the administrator, Marie is not. Marie forgets her password. Paul types his own, gives her a new one, and all her files are there. Paul could do the same when Marie has not asked. He cannot do it unseen: her old password stops working, and her screen tells her.

On Windows and on a Mac an administrator can do this too.

a) For whom does it work?
- Recommended: for everybody who is not an administrator. The person is told so at their first sign-in. An adult can switch it off in Settings for themself, and then only their recovery key helps. In a child's account, and on a computer of an organization, only an administrator can switch it off.
- What it costs: somebody who shares a computer with an administrator they do not trust has to know about that switch.

b) Who sees the recovery key of a person whom an administrator adds?
- Recommended: only that person, at their first sign-in. If the administrator saw it, they could sign in as that person for good, without anybody noticing.

1. Both as recommended
2. A reset only for children's accounts, everybody else has their recovery key; b as recommended
3. A reset for everybody who is not an administrator, and nobody can switch it off; b as recommended
4. I answer point by point

Lean: 1

## Done when

- [ ] The owner has said for whom it works, and who sees a new person's recovery key
- [ ] The design says where the second key lies and what somebody with the computer in hand gains by it, read by both outside readers
- [ ] A reset with an administrator's password keeps all files, the old password opens nothing, and the person is told at their next sign-in, each shown by a test

## Log

- 2026-12-28T09:16Z asked: Somebody forgets their password: for whom may an administrator set a new one? You said that administrators should probably be able to do this. It changes a rule of yours, so I ask before it is built. How it is today: each person's files are locked with their own password. Nobody else can open them, an administrator neither. That is your rule of December 16 ("I don't think we'll allow cross user data access at all."). Who forgets their password has one way back, the recovery key: a long code that they were shown once and should have written down. Without it their files are lost. What a reset needs: the computer keeps a second key to that person's files, and an administrator's password releases it. So an administrator who can set a new password can also read the files, by setting one and signing in as that person. An example: Paul is the administrator, Marie is not. Marie forgets her password. Paul types his own, gives her a new one, and all her files are there. Paul could do the same when Marie has not asked. He cannot do it unseen: her old password stops working, and her screen tells her. On Windows and on a Mac an administrator can do this too. a) For whom does it work? - Recommended: for everybody who is not an administrator. The person is told so at their first sign-in. An adult can switch it off in Settings for themself, and then only their recovery key helps. In a child's account, and on a computer of an organization, only an administrator can switch it off. - What it costs: somebody who shares a computer with an administrator they do not trust has to know about that switch. b) Who sees the recovery key of a person whom an administrator adds? - Recommended: only that person, at their first sign-in. If the administrator saw it, they could sign in as that person for good, without anybody noticing. (1: Both as recommended; 2: A reset only for children's accounts, everybody else has their recovery key; b as recommended; 3: A reset for everybody who is not an administrator, and nobody can switch it off; b as recommended; 4: I answer point by point)
