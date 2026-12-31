---
id: D464
title: An administrator can give a person a new password, unless that person turned on advanced protection
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D120, D158]
specs:
  - specs/26-account-service.md
---

# D464: A forgotten password, and what an administrator can do

When somebody who is not an administrator forgets their password, an administrator of the computer can set a new one, and all files are still there. An adult can turn that off for their own account, with a switch called advanced protection. Then only their own recovery key helps them. A child cannot turn it off.

The administrator who adds a person is shown that person's recovery key. When the person turns on advanced protection, they get a new key that the administrator does not have.

**Status:** decided on 2026-12-28 by the owner, answering task T2341. Built, and on `main` since 2026-12-28.

## Context

Each person's files are locked with their own password, and nobody else can open them ([D158](D158-no-cross-user-data-access.md)). Whoever forgot their password had one way back: the recovery key, a long code that is shown once ([D120](D120-tpm-bound-user-folders.md)). Whoever lost that too had lost their files.

The owner said on the same day, about families: "In general, we should probably let admins reset passwords for non admins."

An administrator who can set a new password can also sign in with it and read the files. So this and D158 could not both hold in full, and the owner was asked which one counts.

## The owner's answer

They chose "Yes, but each adult can switch it off for their own account", and added:

> Also to help with the flows: 1. When an admin creates a new account, they see the recovery key. The new user doesn't see it on first use. 2. When a non-child enables advanced protection, they see a new recovery key (that the admin doesn't have) and can write it down at this time.

## The options

- **For everybody who is not an administrator, and an adult can switch it off (chosen).** People do forget passwords, and an adult who wants full privacy can still have it.
- **Only for children's accounts.** Nobody could get into an adult's files. An adult who lost both the password and the recovery key would lose everything.
- **For everybody who is not an administrator, with no way out.** The simplest to explain. An adult who shares a computer could not keep their files from its administrator.

For the recovery key of a new person the coordinator had meant to show it to that person alone. The owner's flow is the other one: a new person has one thing less to deal with, and the key is kept by whoever looks after the computer.

## Details that are the coordinator's

- A new password from an administrator is told to the person at their next sign-in, and so is a sign-in with their recovery key. So neither happens unseen.
- With advanced protection on, the administrator's way in is taken out of the account, and the old recovery key opens nothing any more.
- It is said to a new person, in plain words, that the administrator of this computer can get into their account, and where to change that.

## What it costs

- D158 no longer holds in full: until a person turns on advanced protection, an administrator can get into their account. Every other account still cannot.
- Somebody who does not trust their administrator has to know about the switch.
- The administrator has to keep other people's recovery keys safe. Whoever finds one can sign in as that person.
- With advanced protection on, a lost password and a lost recovery key together still cost all files.

## Links

- [specs/26-account-service.md](../specs/26-account-service.md), section 18.4
- Tasks T2341, T1813 (adding a person in Settings)
- [D460](D460-families-what-comes-first.md), families
