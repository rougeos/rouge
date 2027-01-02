---
id: T3216
title: Dev environments: the list of sessions says when it is not whole
status: queued
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T09:07Z
---

## Goal

A program that asks for the sessions of an environment can tell "there is none" from "one did not answer in time".

Today a session whose holder does not answer within half a second is left out, and the answer does not say so. From desktop 99 on, Terminal starts a shell by itself when there is none (T3210). On a busy computer it could then start a second shell beside the one that the person had; the old one shows again at the next look.

Reported by the apps' coordinator, 2027-01-02. Seen in the code, not on a computer.

## Done when

- [ ] The answer says when a session's holder did not answer in time, and the example and the page of the interface show it
- [ ] A test with a holder that does not answer for a while is red without the change
- [ ] Apps knows the field's name and the image that has it
