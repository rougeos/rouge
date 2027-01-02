---
id: T3216
title: Dev environments: the list of sessions says when it is not whole
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T10:44Z
---

## Goal

A program that asks for the sessions of an environment can tell "there is none" from "one did not answer in time".

Today a session whose holder does not answer within half a second is left out, and the answer does not say so. From desktop 99 on, Terminal starts a shell by itself when there is none (T3210). On a busy computer it could then start a second shell beside the one that the person had; the old one shows again at the next look.

Reported by the apps' coordinator, 2027-01-02. Seen in the code, not on a computer.

## Done when

- [x] The answer says when a session's holder did not answer in time, and the example and the page of the interface show it
- [x] A test with a holder that does not answer for a while is red without the change
- [ ] Apps knows the field's name and the image that has it

## Log

- 2027-01-02T10:05Z started
- 2027-01-02T10:43Z On a local branch, not pushed: the answers now name the sessions that did not answer in time (unanswered), and silent ones cost half a second together. The new test passes on arm64 and fails on the code before.
- 2027-01-02T10:44Z Built and read: the list names a session whose holder did not answer in time (field unanswered), and asks all holders at once, so that several silent ones cost half a second together. A test with a silent holder is red without it. Apps has the field's name and an example. Planned for image 49, together with the network of its own (T3199).
- 2027-01-02T10:44Z checked: The answer says when a session's holder did not answer in time, and the example and the page of the interface show it
- 2027-01-02T10:44Z checked: A test with a holder that does not answer for a while is red without the change
