---
id: D460
title: For families, Rouge aims at four things first, asks for an age group and never watches in secret
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D434]
specs:
  - specs/41-families.md
---

# D460: What Rouge does first for families

The parental controls aim at four things. In all of them the child sees every rule and what the parent can see.

1. **Limits that hold:** bedtime and daily time that do not let go after a restart or an update, and never lose the child's work.
2. **Study is not play:** games and video have a time, school apps stay open.
3. **Nothing new without a yes:** a child asks for an app, and a parent can say yes for this once.
4. **Requests that are no chore:** one for each thing, and either parent can answer.

And these choices:

- **A parent sees how long each app was used, never what was done in it.** The child sees the same page.
- **The first version works without any online account.** A request is answered at the computer, with an administrator's password.
- **No hidden monitoring, also when a parent asks:** no reading of messages, no screenshots.
- **A parent may hold the key to the folder of a child under 13,** and the child's screen says so.
- **An age group is asked when an account is made,** and stays on the computer. Apps can learn the group.
- **Our own browser keeps to the limits too:** kinds of websites, and time on a site.

**Status:** decided on 2026-12-28 by the owner, answering task T1899. Not designed in detail, nothing built.

## Context

[D434](D434-rich-parental-controls.md) made parental controls a goal and asked for research on what parents lack. The research found, most often: limits that stop working or reset by themselves; children who get around them through another app or browser; homework that is locked together with games; and requests that never arrive, or a yes that opens an app for good. It is in [specs/41-families.md](../specs/41-families.md), with its sources and its limits.

## The owner's answer

> option 1: The four aims and all five as recommended; For "asking an adult", an admin password can also be used. In general, we should probably let admins reset passwords for non admins. Yes to ask the age range (won't be necessary when using online accounts), also, we should work to provide age range info to apps. We should also integrate these limits and checks to our builtin browsers. Limit categories of websites, limit time on YouTube, etc.

## Options considered

The question laid out one recommendation for each choice and left the owner to answer point by point. For the age group the other way was to wait, since the laws of 2027 may not apply to a system with open source.

## Why

The four aims answer what parents complain about most. The reasons for the choices are the ones given with the recommendations. The owner gave no reasons for what they added.

## What it costs

- Whoever wants to read a child's messages will not find it here.
- Time inside a browser can be told apart by site only in our own browser. So a child's account has no other one unless a parent allows it.
- Sorting websites into kinds needs a list that somebody keeps. Where it comes from is open.
- An app that hears an age group knows a little more about the person than before. It is a group and never a date.

## Open

- **An administrator who sets a new password for somebody else.** The owner leans to it for everybody who is not an administrator. It gives an administrator a way into that person's files, which [D158](D158-no-cross-user-data-access.md) rules out today, so it is asked by itself (T2341).
- Which age groups, and how an app asks (T2340).
- A lawyer looks at the laws on age before a public release.

## Links

- [specs/41-families.md](../specs/41-families.md)
- [D434](D434-rich-parental-controls.md), the goal; [D422](D422-a-restart-with-someone-else-signed-in.md), the question for an administrator's password
