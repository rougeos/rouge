---
id: T1297
title: Files — What should happen to the original after a move to another disk?
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T07:01Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T797
---

## Goal

On one volume Files can rename a file. Moving from Home to another disk needs a separate copy. T1295 found that the final name could still be absent after all the bytes had been written.

Decide what a person should expect after a verified copy of a regular file. A copy that cannot be verified, a changed source or an interrupted operation must leave the original alone.

## Choice

You choose Move to send a file from Home to another disk. Once Files verifies the new copy and confirms the original is unchanged, what should happen to the original?

I recommend moving it to Trash. The file leaves its old folder and can be recovered, but it still uses space until you empty Trash.

If the copy loses information, the original changes or Files cannot verify the result, keep the original and explain why.

1. Move the original to Trash automatically
2. Ask before moving the original to Trash
3. Remove the original permanently to free space
4. Offer Copy Instead and keep the original

Lean: 1

## Done when

- [ ] Record the choice and its limits in the Files spec. Keep the existing refusal until the full operation can meet those limits.

## Log

- 2026-12-24T07:01Z started
- 2026-12-24T07:01Z asked: You choose Move to send a file from Home to another disk. Once Files verifies the new copy and confirms the original is unchanged, what should happen to the original? I recommend moving it to Trash. The file leaves its old folder and can be recovered, but it still uses space until you empty Trash. If the copy loses information, the original changes or Files cannot verify the result, keep the original and explain why. (1: Move the original to Trash automatically; 2: Ask before moving the original to Trash; 3: Remove the original permanently to free space; 4: Offer Copy Instead and keep the original)
