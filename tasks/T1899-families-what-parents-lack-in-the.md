---
id: T1899
title: Families: what parents lack in the parental controls of today
status: done
owner: t-family-research
area: os
created: 2026-12-27
updated: 2026-12-28T09:17Z
---

## Goal

What parents lack in the parental controls of today, and what Rouge should offer for accounts that are not administrators.

The owner, 2026-12-27: "Also part of the vision: rich parental controls for non admin accounts. Also some research needed here. Maybe particularly on parents subreddits, to understand what parents lack today."

## Choice

Parental controls: what we aim at first, and five choices that are yours.

What parents complain about most, on Apple, Microsoft and Google: limits that stop working or reset by themselves; children who get around them through another app or browser; homework that is locked together with games; requests that never arrive, or a yes that opens an app for good.

The proposal aims at four things. In all of them the child sees every rule and what the parent can see.
- Limits that hold: bedtime and daily time that never let go after a restart or an update, and never lose the child's work.
- Study is not play: games and video have a time, school apps stay open.
- Nothing new without a yes: a child asks for an app, and a parent can say yes for this once.
- Requests that are no chore: one for each thing, and either parent can answer.

The choices, each with what I recommend:
a) A parent sees how long each app was used, never what was done in it. Yes, and the child sees the same page.
b) The first version works without any online account, answered at the computer. Yes. Answering from a phone comes later.
c) Never hidden monitoring, also when a parent asks: no reading of messages, no screenshots. Yes, and we say so publicly.
d) A child forgets the password: may a parent hold the key to the child's folder? Yes under 13, and the child's screen says so. Without it the files are lost.
e) New laws want a system to ask for an age when an account is made (California from January 1). Ask for an age group, keep it on the computer, and have a lawyer look before a public release. Yes. Systems with open source seem to be excepted there, which is not certain.

1. The four aims and all five as recommended
2. I answer point by point

Lean: 1

## Answer

- 2026-12-28T09:15Z option 1: The four aims and all five as recommended; For "asking an adult", an admin password can also be used. In general, we should probably let admins reset passwords for non admins. Yes to ask the age range (won't be necessary when using online accounts), also, we should work to provide age range info to apps. We should also integrate these limits and checks to our builtin browsers. Limit categories of websites, limit time on YouTube, etc.

## Done when

- [x] What parents complain about, by theme and by the child's age, each with its sources and how often it was seen
- [x] How children get around the controls of today, in general terms, and what parents say about trust and privacy
- [x] What Windows, macOS, ChromeOS and Linux offer today, side by side
- [x] The three to five gaps worth aiming at, each with what it asks of our base, and what we already have for it
- [ ] The choices that are the owner's, few and each with a recommendation

## Log

- 2026-12-27T01:44Z started
- 2026-12-27T01:44Z Started: reading our specs, then searching what parents lack
- 2026-12-27T01:45Z Searched complaints, products, laws; reading forum threads and reports next
- 2026-12-27T01:48Z Gathered evidence; writing the page and the source list. Reddit refuses automated reading, so it is not a source
- 2026-12-27T01:50Z Page and source list written under build/t1899. Four gaps and five questions for the owner. Parent subreddits could not be read; coordinator to review
- 2026-12-27T01:57Z Wrote build/t1899/spec-41.md, a proposal for specs/41-families.md, with the second search taken in; for the coordinator to review
- 2026-12-27T01:57Z Proposal for specs/41-families.md trimmed to the length asked; California text still not read from an official source
- 2026-12-27T01:57Z asked: Parental controls: what we aim at first, and five choices that are yours. What parents complain about most, on Apple, Microsoft and Google: limits that stop working or reset by themselves; children who get around them through another app or browser; homework that is locked together with games; requests that never arrive, or a yes that opens an app for good. The proposal aims at four things. In all of them the child sees every rule and what the parent can see. - Limits that hold: bedtime and daily time that never let go after a restart or an update, and never lose the child's work. - Study is not play: games and video have a time, school apps stay open. - Nothing new without a yes: a child asks for an app, and a parent can say yes for this once. - Requests that are no chore: one for each thing, and either parent can answer. The choices, each with what I recommend: a) A parent sees how long each app was used, never what was done in it. Yes, and the child sees the same page. b) The first version works without any online account, answered at the computer. Yes. Answering from a phone comes later. c) Never hidden monitoring, also when a parent asks: no reading of messages, no screenshots. Yes, and we say so publicly. d) A child forgets the password: may a parent hold the key to the child's folder? Yes under 13, and the child's screen says so. Without it the files are lost. e) New laws want a system to ask for an age when an account is made (California from January 1). Ask for an age group, keep it on the computer, and have a lawyer look before a public release. Yes. Systems with open source seem to be excepted there, which is not certain. (1: The four aims and all five as recommended; 2: I answer point by point)
- 2026-12-27T01:59Z For the design, from Apps:
  - The rule is enforced when an app is installed and when it starts. A yes holds for the exact source and build that was looked at: another build of the same name with more permissions asks again.
  - Permission to install and time to use are two things.
  - An age rating can be unknown. Groups go by fixed categories, not by the text the Store shows.
  - A waiting request survives a restart and is not sent twice.
- 2026-12-27T03:09Z Kit has read spec 41 for the desktop's part. For the text, once the owner has answered:
  - Counting an app's time is a new reader of what is in front, so it needs a sentence in a decision: for a child's account only, an app's name and seconds, no titles, and the child sees the same.
  - An app that is not allowed now keeps its place in the launcher, marked, and says why when pressed.
  - Warnings before the end come through Do Not Disturb and over a full screen app.
  - A parent's yes in the permission dialog is the administrator's question of D422 with another sentence; the dialog's design leaves room for it (T1734).
  - For the owner's word before anything is built:
  - What counts: the app with the keyboard, or every window in sight. Homework beside a playing video would count as homework.
  - A covered game still runs, plays sound and talks to its server, so covering goes with silencing it, and perhaps with pausing it.
  - "Time is up" is not the lock: the child's own password must not open it, and somebody else's may. It is the same question as a second person's password at a locked screen (T1276).
- 2026-12-28T09:15Z answered: option 1 (The four aims and all five as recommended); For "asking an adult", an admin password can also be used. In general, we should probably let admins reset passwords for non admins. Yes to ask the age range (won't be necessary when using online accounts), also, we should work to provide age range info to apps. We should also integrate these limits and checks to our builtin browsers. Limit categories of websites, limit time on YouTube, etc.
- 2026-12-28T09:17Z checked: What parents complain about, by theme and by the child's age, each with its sources and how often it was seen
- 2026-12-28T09:17Z checked: How children get around the controls of today, in general terms, and what parents say about trust and privacy
- 2026-12-28T09:17Z checked: What Windows, macOS, ChromeOS and Linux offer today, side by side
- 2026-12-28T09:17Z checked: The three to five gaps worth aiming at, each with what it asks of our base, and what we already have for it
- 2026-12-28T09:17Z done

## Result

The research is in specs/41-families.md, and the owner chose on 2026-12-28: four aims and five choices (D460).
  - The design of the first version is T2339, with the limits in our own browser. It comes after a first release of the system.
  - The age group of an account, and what apps may learn of it, is T2340. It comes before a public release.
  - Whether an administrator may set a new password for somebody else is asked in T2341.
