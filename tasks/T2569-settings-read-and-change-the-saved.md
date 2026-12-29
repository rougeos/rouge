---
id: T2569
title: Settings — Read and change the saved microphone answer through Kit
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T08:50Z
parent: T498
---

## Goal

Image 24 keeps microphone answers in the same service as notifications. After a person allows or refuses a recording, Settings needs to show and change that answer. The desktop 70 candidate’s AnswerWordName and reader still accept only notifications and reauthentication.

For example, if Answers.Read returns a microphone refusal and a notification approval for one app, Kit drops the microphone refusal. Settings cannot display it or send a typed change. Access.asks lists the first-launch questions and cannot tell Settings which apps already have a microphone answer.

Extend the existing Kit reader and writer and their test service for T498. Keep the first-use question and the launch question separate. The contract is in os/services/answers/README.md and specs/17-first-party-apps.md.

## Done when

- [ ] The shared service preserves microphone alongside other answers and saves a single change with the account revision. Check an unanswered app, an older service without the word and a saved refusal beside an unrelated permission.
- [ ] Tell Apps which commit to use for the installed Settings change.
