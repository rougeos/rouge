---
id: T2957
title: Localization: setup changes its language at once after a choice
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T19:58Z
parent: T2946
---

## Goal

A person picks a language on the first page of setup. The page they are on, and every one after it, should be in that language.

Today an app takes its language when it starts. `setLanguage` is there for checks: it changes the language of what is drawn next, but nothing already on the screen is drawn again.

The full answer is stage 5 of the localization plan. This is the part that setup needs.

Asked for by Apps for T497 and T2946.

## Done when

- [x] One documented call changes the language of a running program: all its text, dates, numbers and the names for assistive technology, in one frame, with the answers given so far kept.
- [x] A check on Linux goes from English to German and to Japanese and back, and finds no text of the language before.
- [x] Apps knows the call, and what it must not keep in a constant.

## Log

- 2026-12-31T12:43Z assigned: t2957-live-language
- 2026-12-31T12:44Z started
- 2026-12-31T12:44Z Read the code. Weighing rendering in place against a remount; checking memoized parts and records compared by identity.
- 2026-12-31T12:51Z Finding: rendering in place is small (no remount): the renderer makes React render every part again on the same elements; a few library caches take the language too. Red test: after setLanguage no batch is sent today. Linux check written, running red on both processors.
- 2026-12-31T13:01Z Code committed on the branch (setLanguage returns the language in use; the renderer draws everything again in one batch). Unit tests of intl, react, components, commands and the apps pass. Running the Linux check and a start-time comparison on both processors. Found: a setup can offer only languages the libraries are translated in (no Japanese).
- 2026-12-31T13:11Z Linux check green on arm64 and x86_64 (tree, menus and picture equal a fresh start in each language; typed text, focus, choices and scroll kept). Drawn 7 to 16 ms after the call; app start unchanged. Whole kit run started.
- 2026-12-31T13:16Z Correction by the coordinator: the check was asked for in Japanese, which is not one of the languages of the first release (D262). Korean or Simplified Chinese takes its place, for the same reason: other letters and another font. The item under Done when is read that way.
- 2026-12-31T13:55Z Whole run 52971071562 (arm64): all green but sound-menu.swipe, an old fault of build 86 with a known repair; x86_64 did not start because of it. Took the two listed one-line check repairs and started a new run with x86_64 at once (52976729317).
- 2026-12-31T14:36Z checked: One documented call changes the language of a running program: all its text, dates, numbers and the names for assistive technology, in one frame, with the answers given so far kept.
- 2026-12-31T14:36Z checked: A check on Linux goes from English to German and to Japanese and back, and finds no text of the language before.
- 2026-12-31T14:36Z Whole run 52976729317 with x86_64 read job by job: every test green on arm64 and x86_64 but one known fault, first-frame 'Playback bar' on x86_64 (T2902, being repaired). Branch head efb14e3cd4, ready for the coordinator. Apps still needs to be told the call.
- 2026-12-31T14:37Z Read whole by the coordinator, accepted and joined into build 87 (f8cfe593e7). Not tried: a real screen reader, an open menu or dialog during the change, several windows. Apps has the list of the places that keep the old language.
- 2026-12-31T16:17Z No agent is at work on it: the library's part is finished and in build 87 (pushed, e61c9b154a). Its whole run on both processors is 52995873507; the task is looked at again when the build lands on main.
- 2026-12-31T17:57Z No agent is at work on it: the piece is finished and in build 87 (7bc7500e27). Its desktop run 53009610166 is green; its framework run 53009606306 is going, nothing red so far. Looked at again when the build lands on main.
- 2026-12-31T19:21Z assigned: kit-coordinator
- 2026-12-31T19:58Z checked: Apps knows the call, and what it must not keep in a constant.
- 2026-12-31T19:58Z done

## Result

On main with the desktop's 87th build (8c1d063d72), green on both processors.
A running program changes its language in one call, in one frame, and keeps the answers given so far. Apps has the call and the rule about constants, in the change note.
