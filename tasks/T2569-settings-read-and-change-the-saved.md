---
id: T2569
title: Settings — Read and change the saved microphone answer through Kit
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T10:59Z
parent: T498
---

## Goal

Image 24 keeps microphone answers in the same service as notifications. After a person allows or refuses a recording, Settings needs to show and change that answer. The desktop 70 candidate’s AnswerWordName and reader still accept only notifications and reauthentication.

For example, if Answers.Read returns a microphone refusal and a notification approval for one app, Kit drops the microphone refusal. Settings cannot display it or send a typed change. Access.asks lists the first-launch questions and cannot tell Settings which apps already have a microphone answer.

Extend the existing Kit reader and writer and their test service for T498. Keep the first-use question and the launch question separate. The contract is in os/services/answers/README.md and specs/17-first-party-apps.md.

## Done when

- [x] The shared service preserves microphone alongside other answers and saves a single change with the account revision. Check an unanswered app, an older service without the word and a saved refusal beside an unrelated permission.
- [x] Tell Apps which commit to use for the installed Settings change.

## Log

- 2026-12-29T08:52Z Ready for the 71st build: kit/t2569-microphone e0b3a39618.
  - The reader and the writer know microphone beside notifications and reauthentication, and so does the test service.
  - Checked: an app that nobody answered for has no such word, also with an older service; a saved refusal stands beside another answer; one change leaves the others; an old revision is refused.
  - The package's 552 tests pass, and the new one fails without the change.
- 2026-12-29T08:52Z checked: The shared service preserves microphone alongside other answers and saves a single change with the account revision. Check an unanswered app, an older service without the word and a saved refusal beside an unrelated permission.
- 2026-12-29T09:11Z Apps received e0b3a39618 from Kit in #18388 and used it as the parent of d2ebb9c428. All four files match the desktop 71 candidate 8cb912968a. Both Settings trials passed (T498).
- 2026-12-29T09:11Z checked: Tell Apps which commit to use for the installed Settings change.
- 2026-12-29T10:59Z done

## Result

On main with the desktop's 71st build (7fa4482bd6). The saved answer about the microphone is read and changed beside the others, and Settings uses it (T498).
